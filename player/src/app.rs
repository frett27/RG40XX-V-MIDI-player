//! State and logic of the application, in one thread.
//!
//! The display only receives a `View` to draw. Buttons and MIDI never wait for
//! it: a frame can take 16 ms, more than the target for a note.

use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use crate::buttons::Button;
use crate::message::{note_name, Message, Parser};
use crate::midi::{self, Device, Input, Output};
use crate::sound::{self, Command};

/// Lines of the monitor.
const LOG_ROWS: usize = 10;
const VOLUME_MAX: u8 = 10;
const VELOCITY_STEP: u8 = 10;
/// Time between two looks at the MIDI ports, to see them come and go.
const SCAN_PERIOD: Duration = Duration::from_secs(1);

/// Note buttons and their distance in semitones from C: a major scale.
pub const PADS: [(Button, &str, u8); 8] = [
    (Button::Left, "left", 0),
    (Button::Down, "down", 2),
    (Button::Up, "up", 4),
    (Button::Right, "right", 5),
    (Button::Y, "Y", 7),
    (Button::B, "B", 9),
    (Button::X, "X", 11),
    (Button::A, "A", 12),
];

pub enum Event {
    Button(Button, bool),
    Midi(Vec<u8>),
    /// The port opened with this number went away.
    MidiLost(u32),
    Sound(sound::State),
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Devices,
    Monitor,
    Play,
    Settings,
}

const SCREENS: [Screen; 4] = [
    Screen::Devices,
    Screen::Monitor,
    Screen::Play,
    Screen::Settings,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Channel,
    Velocity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    /// 0 to 15, none for a system message.
    pub channel: Option<u8>,
    pub kind: &'static str,
    pub detail: String,
}

/// Everything the display shows.
#[derive(Clone, PartialEq)]
pub struct View {
    pub screen: Screen,
    pub devices: Vec<Device>,
    pub cursor: usize,
    pub connected: Option<String>,
    pub log: VecDeque<LogLine>,
    /// For each key, one bit per channel that holds it.
    pub notes: [u16; 128],
    pub octave: u8,
    /// Channel of the note buttons, 0 to 15.
    pub channel: u8,
    pub velocity: u8,
    /// The line selected in the settings.
    pub setting: Setting,
    /// Buttons that hold a note, and that note.
    pub held: Vec<(Button, u8)>,
    pub volume: u8,
    pub muted: bool,
    pub sound: sound::State,
    pub error: Option<String>,
}

pub struct App {
    view: View,
    sound: Sender<Command>,
    events: Sender<Event>,
    input: Option<Input>,
    output: Option<Output>,
    connection_number: u32,
    parser: Parser,
    /// Off once the user has disconnected the device by hand.
    auto_connect: bool,
}

impl App {
    /// `events` is given to the MIDI input, to send its messages to `run`.
    pub fn new(sound: Sender<Command>, events: Sender<Event>) -> Self {
        Self {
            view: View {
                screen: Screen::Devices,
                devices: Vec::new(),
                cursor: 0,
                connected: None,
                log: VecDeque::new(),
                notes: [0; 128],
                octave: 4,
                channel: 0,
                velocity: 100,
                setting: Setting::Channel,
                held: Vec::new(),
                volume: 8,
                muted: false,
                sound: sound::State::Loading,
                error: None,
            },
            sound,
            events,
            input: None,
            output: None,
            connection_number: 0,
            parser: Parser::default(),
            auto_connect: true,
        }
    }

    /// Handle the events until `Quit`, then release the notes of the device.
    /// `publish` is called each time there is something new to draw.
    pub fn run(mut self, events: &Receiver<Event>, publish: impl Fn(View)) {
        let mut next_scan = Instant::now();
        let mut published = None;
        loop {
            if Instant::now() >= next_scan {
                self.scan();
                next_scan = Instant::now() + SCAN_PERIOD;
            }
            if published.as_ref() != Some(&self.view) {
                publish(self.view.clone());
                published = Some(self.view.clone());
            }
            match events.recv_timeout(next_scan.saturating_duration_since(Instant::now())) {
                Ok(event) => {
                    // A burst of messages needs a single drawing.
                    for event in std::iter::once(event).chain(events.try_iter()) {
                        if matches!(event, Event::Quit) {
                            return self.disconnect();
                        }
                        self.handle(event);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::Button(button, true) => self.press(button),
            Event::Button(button, false) => self.release(button),
            // The sound thread already has these bytes.
            Event::Midi(bytes) => {
                for byte in bytes {
                    if let Some(message) = self.parser.push(byte) {
                        self.show(message);
                    }
                }
            }
            Event::MidiLost(number) if number == self.connection_number => self.disconnect(),
            Event::MidiLost(_) | Event::Quit => {}
            Event::Sound(state) => {
                self.view.sound = state;
                self.send_gain();
            }
        }
    }

    fn press(&mut self, button: Button) {
        match button {
            Button::L1 => self.change_screen(SCREENS.len() - 1),
            Button::R1 => self.change_screen(1),
            Button::Select => {
                self.view.muted = !self.view.muted;
                self.send_gain();
            }
            Button::Menu => self.silence(),
            Button::VolumeUp => {
                self.view.volume = (self.view.volume + 1).min(VOLUME_MAX);
                self.send_gain();
            }
            Button::VolumeDown => {
                self.view.volume = self.view.volume.saturating_sub(1);
                self.send_gain();
            }
            _ => match self.view.screen {
                Screen::Devices => self.press_in_devices(button),
                Screen::Monitor => {}
                Screen::Play => self.press_in_play(button),
                Screen::Settings => self.press_in_settings(button),
            },
        }
    }

    fn press_in_devices(&mut self, button: Button) {
        let last = self.view.devices.len().saturating_sub(1);
        match button {
            Button::Up => self.view.cursor = self.view.cursor.saturating_sub(1),
            Button::Down => self.view.cursor = (self.view.cursor + 1).min(last),
            Button::A => {
                let Some(device) = self.view.devices.get(self.view.cursor).cloned() else {
                    return;
                };
                let was_connected = self.view.connected.as_ref() == Some(&device.id);
                self.disconnect();
                self.auto_connect = !was_connected;
                if !was_connected {
                    self.connect(&device);
                }
            }
            _ => {}
        }
    }

    fn press_in_play(&mut self, button: Button) {
        match button {
            Button::L2 => self.view.octave = self.view.octave.saturating_sub(1),
            Button::R2 => self.view.octave = (self.view.octave + 1).min(8),
            _ => {
                let Some(key) = pad_key(button, self.view.octave) else {
                    return;
                };
                self.release(button);
                self.view.held.push((button, key));
                self.play(Message::NoteOn {
                    channel: self.view.channel,
                    key,
                    velocity: self.view.velocity,
                });
            }
        }
    }

    /// No note can be held here: leaving the play screen releases them.
    fn press_in_settings(&mut self, button: Button) {
        let view = &mut self.view;
        match (button, view.setting) {
            (Button::Up, _) => view.setting = Setting::Channel,
            (Button::Down, _) => view.setting = Setting::Velocity,
            (Button::Left, Setting::Channel) => view.channel = view.channel.saturating_sub(1),
            (Button::Right, Setting::Channel) => view.channel = (view.channel + 1).min(15),
            // A velocity of 0 would be a Note Off.
            (Button::Left, Setting::Velocity) => {
                view.velocity = view.velocity.saturating_sub(VELOCITY_STEP).max(1);
            }
            (Button::Right, Setting::Velocity) => {
                view.velocity = (view.velocity + VELOCITY_STEP).min(127);
            }
            _ => {}
        }
    }

    /// Release the note this button started, whatever the octave is now.
    fn release(&mut self, button: Button) {
        if let Some(index) = self.view.held.iter().position(|(held, _)| *held == button) {
            let (_, key) = self.view.held.remove(index);
            self.play(Message::NoteOff {
                channel: self.view.channel,
                key,
            });
        }
    }

    fn change_screen(&mut self, step: usize) {
        while let Some((button, _)) = self.view.held.last().copied() {
            self.release(button);
        }
        let index = SCREENS
            .iter()
            .position(|screen| *screen == self.view.screen);
        self.view.screen = SCREENS[(index.unwrap_or(0) + step) % SCREENS.len()];
    }

    /// Play a note of the console itself, on the device and on the synth.
    fn play(&mut self, message: Message) {
        if let Some(output) = &mut self.output {
            match message {
                Message::NoteOn {
                    channel,
                    key,
                    velocity,
                } => output.note_on(channel, key, velocity),
                Message::NoteOff { channel, key } => output.note_off(channel, key),
                _ => {}
            }
        }
        let bytes = match message {
            Message::NoteOn {
                channel,
                key,
                velocity,
            } => vec![0x90 | channel, key, velocity],
            Message::NoteOff { channel, key } => vec![0x80 | channel, key, 0],
            _ => return,
        };
        self.send(Command::Midi(bytes));
        self.track(message);
    }

    /// Release every note, of the device and of the synth.
    fn silence(&mut self) {
        if let Some(output) = &mut self.output {
            output.all_notes_off();
        }
        self.send(Command::Silence);
        self.view.held.clear();
        self.view.notes = [0; 128];
    }

    fn send_gain(&self) {
        let volume = if self.view.muted { 0 } else { self.view.volume };
        // Squared, because loudness is not heard linearly.
        let level = f32::from(volume) / f32::from(VOLUME_MAX);
        self.send(Command::Volume(level * level));
    }

    /// The sound thread is absent when the audio output failed: the rest of
    /// the application still works, and the display shows the error.
    fn send(&self, command: Command) {
        let _ = self.sound.send(command);
    }

    fn scan(&mut self) {
        // A card that appears or goes away during the scan can fail it: keep
        // the last list, the next scan is close.
        let Ok(devices) = midi::devices() else {
            return;
        };
        self.view.cursor = self.view.cursor.min(devices.len().saturating_sub(1));
        self.view.devices = devices;
        if let ([device], None, true) = (
            &self.view.devices[..],
            &self.view.connected,
            self.auto_connect,
        ) {
            let device = device.clone();
            self.connect(&device);
        }
    }

    fn connect(&mut self, device: &Device) {
        self.connection_number += 1;
        match self.open(device) {
            Ok(()) => {
                self.parser = Parser::default();
                self.view.connected = Some(device.id.clone());
                self.view.error = None;
            }
            Err(error) => {
                self.input = None;
                self.output = None;
                self.view.error = Some(format!("{}: {error}", device.name));
            }
        }
    }

    fn open(&mut self, device: &Device) -> Result<(), alsa::Error> {
        let number = self.connection_number;
        let on_lost = || {
            let events = self.events.clone();
            move || {
                let _ = events.send(Event::MidiLost(number));
            }
        };
        if device.has_output {
            self.output = Some(Output::open(&device.id, on_lost())?);
        }
        if device.has_input {
            let sound = self.sound.clone();
            let events = self.events.clone();
            let on_bytes = move |bytes: &[u8]| {
                // Sound first: the display can wait.
                let _ = sound.send(Command::Midi(bytes.to_vec()));
                let _ = events.send(Event::Midi(bytes.to_vec()));
            };
            self.input = Some(Input::open(&device.id, on_bytes, on_lost())?);
        }
        Ok(())
    }

    /// Notes held by the device will never be released, so silence them.
    /// Closing the output releases those we sent.
    fn disconnect(&mut self) {
        self.view.error = None;
        if self.view.connected.take().is_some() {
            self.output = None;
            self.input = None;
            self.silence();
        }
    }

    fn show(&mut self, message: Message) {
        self.track(message);
        if let Some(line) = describe(message) {
            if self.view.log.len() == LOG_ROWS {
                self.view.log.pop_front();
            }
            self.view.log.push_back(line);
        }
    }

    /// Keep the list of held notes up to date.
    fn track(&mut self, message: Message) {
        match message {
            Message::NoteOn { channel, key, .. } => {
                self.view.notes[usize::from(key)] |= 1 << channel;
            }
            Message::NoteOff { channel, key } => {
                self.view.notes[usize::from(key)] &= !(1 << channel);
            }
            // All sound off, all notes off.
            Message::Control {
                channel,
                controller: 120 | 123,
                ..
            } => {
                for channels in &mut self.view.notes {
                    *channels &= !(1 << channel);
                }
            }
            _ => {}
        }
    }
}

/// The MIDI key a note button plays.
pub fn pad_key(button: Button, octave: u8) -> Option<u8> {
    let (_, _, offset) = PADS.iter().find(|(pad, _, _)| *pad == button)?;
    Some((octave + 1) * 12 + offset)
}

/// The monitor line of a message, none for those that would flood it.
fn describe(message: Message) -> Option<LogLine> {
    let (channel, kind, detail) = match message {
        Message::NoteOn {
            channel,
            key,
            velocity,
        } => (
            Some(channel),
            "Note On",
            format!("{}  velocity {velocity}", note_name(key)),
        ),
        Message::NoteOff { channel, key } => (Some(channel), "Note Off", note_name(key)),
        Message::KeyPressure {
            channel,
            key,
            value,
        } => (
            Some(channel),
            "Key pressure",
            format!("{}  {value}", note_name(key)),
        ),
        Message::Control {
            channel,
            controller,
            value,
        } => (
            Some(channel),
            "Control Change",
            format!("{controller} = {value}"),
        ),
        Message::Program { channel, program } => {
            (Some(channel), "Program Change", format!("{}", program + 1))
        }
        Message::ChannelPressure { channel, value } => {
            (Some(channel), "Channel pressure", format!("{value}"))
        }
        Message::PitchBend { channel, value } => (Some(channel), "Pitch Bend", format!("{value}")),
        Message::SysEx { length } => (None, "SysEx", format!("{length} bytes")),
        // Clock and active sensing: up to 100 per second, all the time.
        Message::System(0xf8 | 0xfe) => return None,
        Message::System(status) => {
            let detail = match status {
                0xfa => "Start",
                0xfb => "Continue",
                0xfc => "Stop",
                0xff => "Reset",
                _ => "",
            };
            (None, "System", format!("{status:X} {detail}"))
        }
    };
    Some(LogLine {
        channel,
        kind,
        detail,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;
    use crate::midi::tests::{all_off, Received};

    fn app() -> (App, Receiver<Command>) {
        let (sound, commands) = mpsc::channel();
        let (events, _) = mpsc::channel();
        (App::new(sound, events), commands)
    }

    fn midi(commands: &Receiver<Command>) -> Vec<Vec<u8>> {
        commands
            .try_iter()
            .filter_map(|command| match command {
                Command::Midi(bytes) => Some(bytes),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_note_is_released_after_an_octave_change() {
        let (mut app, commands) = app();
        app.view.screen = Screen::Play;
        app.press(Button::Left);
        app.press(Button::R2);
        app.release(Button::Left);
        assert_eq!(midi(&commands), [vec![0x90, 60, 100], vec![0x80, 60, 0]]);
        assert_eq!(app.view.notes, [0; 128]);
    }

    #[test]
    fn leaving_the_play_screen_releases_its_notes() {
        let (mut app, commands) = app();
        app.view.screen = Screen::Play;
        app.press(Button::Left);
        app.press(Button::A);
        app.press(Button::L1);
        assert_eq!(app.view.screen, Screen::Monitor);
        assert_eq!(midi(&commands).len(), 4);
        assert!(app.view.held.is_empty());
    }

    #[test]
    fn note_buttons_are_silent_on_the_other_screens() {
        let (mut app, commands) = app();
        app.press(Button::A);
        assert!(midi(&commands).is_empty());
    }

    #[test]
    fn note_buttons_play_the_device_on_the_chosen_channel() {
        let (mut app, _commands) = app();
        let device = Received::default();
        app.output = Some(device.output());
        app.view.connected = Some("hw:1,0,0".into());
        app.view.screen = Screen::Settings;
        app.press(Button::Right);
        app.press(Button::Down);
        app.press(Button::Left);
        app.press(Button::L1);
        app.press(Button::Left);
        app.release(Button::Left);
        app.press(Button::A);
        app.disconnect();
        assert_eq!(
            device.between_sequences(),
            [0x91, 60, 90, 0x81, 60, 0, 0x91, 72, 90, 0x81, 72, 0]
        );
    }

    #[test]
    fn menu_releases_the_notes_of_the_device() {
        let (mut app, _commands) = app();
        let device = Received::default();
        app.output = Some(device.output());
        app.view.screen = Screen::Play;
        app.press(Button::Left);
        app.press(Button::Menu);
        app.release(Button::Left);
        app.output = None;
        let expected = [vec![0x90, 60, 100, 0x80, 60, 0], all_off()].concat();
        assert_eq!(device.between_sequences(), expected);
    }

    #[test]
    fn mute_keeps_the_volume() {
        let (mut app, commands) = app();
        app.press(Button::Select);
        app.press(Button::Select);
        let volumes: Vec<f32> = commands
            .try_iter()
            .filter_map(|command| match command {
                Command::Volume(level) => Some(level),
                _ => None,
            })
            .collect();
        assert_eq!(volumes[0], 0.0);
        assert!((volumes[1] - 0.64).abs() < 1e-6);
    }

    #[test]
    fn the_monitor_keeps_the_last_messages_and_skips_the_clock() {
        let (mut app, _commands) = app();
        for key in 0..20 {
            app.handle(Event::Midi(vec![0xf8, 0x92, key, 64]));
        }
        assert_eq!(app.view.log.len(), LOG_ROWS);
        assert_eq!(app.view.log[LOG_ROWS - 1].detail, "G0  velocity 64");
        assert_eq!(app.view.notes[19], 1 << 2);
    }

    #[test]
    fn the_highest_pad_is_a_valid_key() {
        assert_eq!(pad_key(Button::A, 8), Some(120));
    }
}
