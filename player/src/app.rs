//! State and logic of the application, in one thread.
//!
//! The display only receives a `View` to draw. Buttons and MIDI never wait for
//! it: a frame can take 16 ms, more than the target for a note.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use lang::Lang;

use crate::battery::{self, Battery};
use crate::buttons::Button;
use crate::console::{Console, Settings};
use crate::files::{self, Entry};
use crate::message::{note_name, Message, Parser};
use crate::midi::{self, Device, Input, Output};
use crate::song::{NoNote, Playback, Report, Song};
use crate::sound::{self, Command};
use crate::texts::texts;

/// Lines of the monitor.
const LOG_ROWS: usize = 10;
const VOLUME_MAX: u8 = 10;
const VELOCITY_STEP: u8 = 10;
/// Files skipped by left and right.
const PAGE: usize = 8;
/// Percent.
const TEMPO_STEP: u8 = 5;
/// Time between two looks at the MIDI ports, to see them come and go.
const SCAN_PERIOD: Duration = Duration::from_secs(1);
/// Without a button or music for this long, the console turns itself off.
const IDLE_LIMIT: Duration = Duration::from_secs(5 * 60);
/// The screen announces it this long before.
const IDLE_WARNING: Duration = Duration::from_secs(30);

/// Note buttons and their distance in semitones from C: a major scale.
pub const PADS: [(Button, u8); 8] = [
    (Button::Left, 0),
    (Button::Down, 2),
    (Button::Up, 4),
    (Button::Right, 5),
    (Button::Y, 7),
    (Button::B, 9),
    (Button::X, 11),
    (Button::A, 12),
];

pub enum Event {
    Button(Button, bool),
    Midi(Vec<u8>),
    /// The port opened with this number went away.
    MidiLost(u32),
    Sound(sound::State),
    /// From the song started with this number.
    Song(u32, Report),
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Devices,
    Monitor,
    Play,
    Files,
    Settings,
}

const SCREENS: [Screen; 5] = [
    Screen::Devices,
    Screen::Monitor,
    Screen::Play,
    Screen::Files,
    Screen::Settings,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Channel,
    Velocity,
    AutoOff,
    Language,
}

const SETTINGS: [Setting; 4] = [
    Setting::Channel,
    Setting::Velocity,
    Setting::AutoOff,
    Setting::Language,
];

/// The automatic power-off, once it is close.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerOff {
    /// Seconds left.
    In(u64),
    Now,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    /// 0 to 15, none for a system message.
    pub channel: Option<u8>,
    pub kind: &'static str,
    pub detail: String,
}

/// The song being played.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongView {
    pub path: PathBuf,
    pub name: String,
    pub position: Duration,
    pub length: Duration,
    pub is_paused: bool,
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
    /// Empty at the top of the files.
    pub folder_name: String,
    pub files: Vec<Entry>,
    pub file_cursor: usize,
    pub song: Option<SongView>,
    /// Percentage of the tempo written in the file.
    pub tempo: u8,
    pub volume: u8,
    pub muted: bool,
    pub sound: sound::State,
    pub error: Option<String>,
    /// Absent when the machine has no battery supply.
    pub battery: Option<Battery>,
    /// Turn the console off when nobody uses it.
    pub auto_off: bool,
    pub lang: Lang,
    /// Takes the whole screen.
    pub power_off: Option<PowerOff>,
}

pub struct App {
    view: View,
    sound: Sender<Command>,
    events: Sender<Event>,
    input: Option<Input>,
    output: Option<Output>,
    connection_number: u32,
    parser: Parser,
    top_folder: PathBuf,
    folder: PathBuf,
    playback: Option<Playback>,
    song_number: u32,
    song_parser: Parser,
    /// Off once the user has disconnected the device by hand.
    auto_connect: bool,
    /// Mute, without and with a device to play on. An instrument makes its own
    /// sound, and the synth takes a large part of the processor.
    muted_alone: bool,
    muted_with_device: bool,
    /// Absent on a laptop, which is never turned off.
    console: Option<Console>,
    last_activity: Instant,
}

impl App {
    /// `events` is given to the MIDI input, to send its messages to `run`.
    /// `files` is the folder of the MIDI files.
    pub fn new(sound: Sender<Command>, events: Sender<Event>, files: PathBuf) -> Self {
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
                folder_name: String::new(),
                files: files::list(&files),
                file_cursor: 0,
                song: None,
                tempo: 100,
                volume: 8,
                muted: false,
                sound: sound::State::Loading,
                error: None,
                battery: battery::read(),
                auto_off: true,
                lang: Lang::default(),
                power_off: None,
            },
            sound,
            events,
            input: None,
            output: None,
            connection_number: 0,
            parser: Parser::default(),
            top_folder: files.clone(),
            folder: files,
            playback: None,
            song_number: 0,
            song_parser: Parser::default(),
            auto_connect: true,
            muted_alone: false,
            muted_with_device: true,
            console: None,
            last_activity: Instant::now(),
        }
    }

    pub fn on_console(mut self, console: Console) -> Self {
        let Settings { auto_off, lang } = console.settings();
        self.view.auto_off = auto_off;
        self.view.lang = lang;
        self.console = Some(console);
        self
    }

    /// Handle the events until `Quit`, then release the notes of the device.
    /// `publish` is called each time there is something new to draw.
    pub fn run(mut self, events: &Receiver<Event>, publish: impl Fn(View)) {
        let mut next_scan = Instant::now();
        let mut published = None;
        loop {
            if Instant::now() >= next_scan {
                self.scan();
                self.check_idle(Instant::now());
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
                            self.stop_song();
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
            Event::Button(button, true) => {
                // This press only answers the warning.
                let is_warned = self.view.power_off.is_some();
                self.note_activity();
                if !is_warned {
                    self.press(button);
                }
            }
            Event::Button(button, false) => self.release(button),
            // The sound thread already has these bytes.
            Event::Midi(bytes) => {
                for byte in bytes {
                    if let Some(message) = self.parser.push(byte) {
                        // The others come without anyone at the instrument.
                        if !matches!(message, Message::System(_) | Message::SysEx { .. }) {
                            self.note_activity();
                        }
                        self.show(message);
                    }
                }
            }
            Event::MidiLost(number) if number == self.connection_number => self.disconnect(),
            Event::Song(number, report) if number == self.song_number => self.follow_song(report),
            Event::MidiLost(_) | Event::Song(..) | Event::Quit => {}
            Event::Sound(state) => {
                self.view.sound = state;
                self.send_gain();
            }
        }
    }

    /// Someone uses the console or plays the instrument.
    fn note_activity(&mut self) {
        if self.view.power_off != Some(PowerOff::Now) {
            self.last_activity = Instant::now();
            self.view.power_off = None;
        }
    }

    fn check_idle(&mut self, now: Instant) {
        let Some(console) = &self.console else {
            return;
        };
        if self.view.power_off == Some(PowerOff::Now) {
            return;
        }
        let is_playing = self.view.song.as_ref().is_some_and(|song| !song.is_paused);
        if is_playing || !self.view.auto_off {
            self.last_activity = now;
        }
        let left = IDLE_LIMIT.saturating_sub(now.saturating_duration_since(self.last_activity));
        self.view.power_off = if left > IDLE_WARNING {
            None
        } else if !left.is_zero() {
            Some(PowerOff::In(left.as_secs_f32().ceil() as u64))
        } else if let Err(error) = console.power_off() {
            let title = texts(self.view.lang).power_off_failed;
            self.view.error = Some(format!("{title}: {error}"));
            self.last_activity = now;
            None
        } else {
            // The system now stops us with a signal, as for the power
            // button: `run` then releases the notes of the device.
            println!(
                "Turned off after {} s without activity",
                IDLE_LIMIT.as_secs()
            );
            Some(PowerOff::Now)
        };
    }

    fn press(&mut self, button: Button) {
        match button {
            Button::L1 => self.change_screen(SCREENS.len() - 1),
            Button::R1 => self.change_screen(1),
            Button::Select => {
                let muted = self.mute_choice();
                *muted = !*muted;
                self.apply_mute();
            }
            Button::Menu => {
                self.stop_song();
                self.silence();
            }
            Button::Start => self.pause_or_play(),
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
                Screen::Files => self.press_in_files(button),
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

    fn press_in_files(&mut self, button: Button) {
        let last = self.view.files.len().saturating_sub(1);
        let cursor = self.view.file_cursor;
        match button {
            Button::Up => self.view.file_cursor = cursor.saturating_sub(1),
            Button::Down => self.view.file_cursor = (cursor + 1).min(last),
            Button::Left => self.view.file_cursor = cursor.saturating_sub(PAGE),
            Button::Right => self.view.file_cursor = (cursor + PAGE).min(last),
            Button::A => match self.view.files.get(cursor).cloned() {
                Some(entry) if entry.is_folder => self.open_folder(entry.path),
                Some(entry) => self.play_song(&entry),
                None => {}
            },
            Button::B if self.folder != self.top_folder => {
                let left = self.folder.clone();
                self.open_folder(left.parent().unwrap_or(&self.top_folder).to_path_buf());
                let index = self.view.files.iter().position(|entry| entry.path == left);
                self.view.file_cursor = index.unwrap_or(0);
            }
            Button::L2 => self.set_tempo(self.view.tempo.saturating_sub(TEMPO_STEP).max(50)),
            Button::R2 => self.set_tempo((self.view.tempo + TEMPO_STEP).min(150)),
            _ => {}
        }
    }

    fn open_folder(&mut self, folder: PathBuf) {
        self.view.files = files::list(&folder);
        self.view.file_cursor = 0;
        self.view.folder_name = folder
            .strip_prefix(&self.top_folder)
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.folder = folder;
    }

    fn set_tempo(&mut self, tempo: u8) {
        self.view.tempo = tempo;
        if let Some(playback) = &self.playback {
            playback.set_tempo(tempo);
        }
    }

    /// From any screen: pause the song, or play the selected file.
    fn pause_or_play(&mut self) {
        if let (Some(song), Some(playback)) = (&mut self.view.song, &self.playback) {
            song.is_paused = !song.is_paused;
            playback.pause(song.is_paused);
        } else if self.view.screen == Screen::Files {
            if let Some(entry) = self.view.files.get(self.view.file_cursor).cloned() {
                if !entry.is_folder {
                    self.play_song(&entry);
                }
            }
        }
    }

    fn play_song(&mut self, entry: &Entry) {
        self.stop_song();
        let song = match Song::load(&entry.path) {
            Ok(song) => song,
            Err(error) => {
                let error = if error.is::<NoNote>() {
                    texts(self.view.lang).no_note.to_string()
                } else {
                    error.to_string()
                };
                self.view.error = Some(format!("{}: {error}", entry.name));
                return;
            }
        };
        self.view.error = None;
        self.view.song = Some(SongView {
            path: entry.path.clone(),
            name: entry.name.clone(),
            position: Duration::ZERO,
            length: song.length(),
            is_paused: false,
        });
        self.song_parser = Parser::default();
        let number = self.song_number;
        let sound = self.sound.clone();
        let device = self.output.as_ref().map(|output| output.sender().clone());
        let events = self.events.clone();
        let report = move |report: Report| {
            match &report {
                Report::Message(bytes) => {
                    if let Some(device) = &device {
                        device.send(bytes);
                    }
                    let _ = sound.send(Command::Midi(bytes.clone()));
                }
                Report::Release => {
                    if let Some(device) = &device {
                        device.release();
                    }
                    let _ = sound.send(Command::Silence);
                }
                Report::Position(_) | Report::End => {}
            }
            let _ = events.send(Event::Song(number, report));
        };
        self.playback = Some(Playback::start(song, self.view.tempo, report));
    }

    /// Its thread releases the notes before it ends.
    fn stop_song(&mut self) {
        // What it has reported and is not handled yet is out of date.
        self.song_number += 1;
        self.view.song = None;
        if self.playback.take().is_some() {
            self.view.notes = [0; 128];
        }
    }

    fn follow_song(&mut self, report: Report) {
        match report {
            Report::Message(bytes) => {
                for byte in bytes {
                    if let Some(message) = self.song_parser.push(byte) {
                        self.track(message);
                    }
                }
            }
            Report::Release => self.view.notes = [0; 128],
            Report::Position(position) => {
                if let Some(song) = &mut self.view.song {
                    song.position = position;
                }
            }
            Report::End => self.stop_song(),
        }
    }

    /// No note can be held here: leaving the play screen releases them.
    fn press_in_settings(&mut self, button: Button) {
        let view = &mut self.view;
        let line = SETTINGS.iter().position(|line| *line == view.setting);
        let line = line.unwrap_or(0);
        match (button, view.setting) {
            (Button::Up, _) => view.setting = SETTINGS[line.saturating_sub(1)],
            (Button::Down, _) => view.setting = SETTINGS[(line + 1).min(SETTINGS.len() - 1)],
            (Button::Left, Setting::Channel) => view.channel = view.channel.saturating_sub(1),
            (Button::Right, Setting::Channel) => view.channel = (view.channel + 1).min(15),
            // A velocity of 0 would be a Note Off.
            (Button::Left, Setting::Velocity) => {
                view.velocity = view.velocity.saturating_sub(VELOCITY_STEP).max(1);
            }
            (Button::Right, Setting::Velocity) => {
                view.velocity = (view.velocity + VELOCITY_STEP).min(127);
            }
            (Button::Left | Button::Right | Button::A, Setting::AutoOff) => {
                view.auto_off = !view.auto_off;
                self.save_settings();
            }
            (Button::Left, Setting::Language) => {
                view.lang = view.lang.previous();
                self.save_settings();
            }
            (Button::Right | Button::A, Setting::Language) => {
                view.lang = view.lang.next();
                self.save_settings();
            }
            _ => {}
        }
    }

    fn save_settings(&mut self) {
        let Some(console) = &self.console else {
            return;
        };
        let saved = console.save(Settings {
            auto_off: self.view.auto_off,
            lang: self.view.lang,
        });
        let title = texts(self.view.lang).not_saved;
        self.view.error = saved.err().map(|error| format!("{title}: {error}"));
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
        let bytes = match message {
            Message::NoteOn {
                channel,
                key,
                velocity,
            } => vec![0x90 | channel, key, velocity],
            Message::NoteOff { channel, key } => vec![0x80 | channel, key, 0],
            _ => return,
        };
        if let Some(output) = &self.output {
            output.sender().send(&bytes);
        }
        self.send(Command::Midi(bytes));
        self.track(message);
    }

    /// Release every note, of the device and of the synth.
    fn silence(&mut self) {
        if let Some(output) = &self.output {
            output.sender().release();
        }
        self.send(Command::Silence);
        self.view.held.clear();
        self.view.notes = [0; 128];
    }

    fn mute_choice(&mut self) -> &mut bool {
        if self.output.is_some() {
            &mut self.muted_with_device
        } else {
            &mut self.muted_alone
        }
    }

    /// To call when the output or the choice of the user changes.
    fn apply_mute(&mut self) {
        self.view.muted = *self.mute_choice();
        self.send_gain();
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
        self.view.battery = battery::read();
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
        // A song keeps the output it started with.
        self.stop_song();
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
        self.apply_mute();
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
            self.stop_song();
            self.output = None;
            self.input = None;
            self.silence();
            self.apply_mute();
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
    let (_, offset) = PADS.iter().find(|(pad, _)| *pad == button)?;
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
        (App::new(sound, events, PathBuf::new()), commands)
    }

    impl App {
        pub fn view(&self) -> View {
            self.view.clone()
        }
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
    fn menu_stops_the_song_and_releases_its_notes() {
        // One note of 100 beats, 50 seconds.
        let file = b"MThd\0\0\0\x06\0\0\0\x01\0\x64MTrk\0\0\0\x0d\
            \0\x90\x3c\x50\xce\x10\x80\x3c\0\0\xff\x2f\0";
        let path = std::env::temp_dir().join(format!("player-song-{}.mid", std::process::id()));
        std::fs::write(&path, file).unwrap();
        let (sound, _commands) = mpsc::channel();
        let (events, received) = mpsc::channel();
        let mut app = App::new(sound, events, PathBuf::new());
        let device = Received::default();
        app.output = Some(device.output());
        app.play_song(&Entry {
            path: path.clone(),
            name: "test".into(),
            is_folder: false,
        });
        std::fs::remove_file(path).unwrap();
        assert_eq!(app.view.error, None);
        app.handle(received.recv().unwrap());
        assert_eq!(app.view.notes[60], 1);
        app.press(Button::Menu);
        assert_eq!(app.view.song, None);
        // Late reports of the stopped song.
        for event in received.try_iter() {
            app.handle(event);
        }
        assert_eq!(app.view.notes, [0; 128]);
        app.output = None;
        let note = [0x90, 60, 80, 0x80, 60, 0];
        assert!(device.between_sequences().starts_with(&note));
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
    fn the_synth_is_off_with_a_device_unless_select_is_pressed() {
        let (mut app, _commands) = app();
        let device = Received::default();
        let plug = |app: &mut App| {
            app.output = Some(device.output());
            app.view.connected = Some("hw:1,0,0".into());
            app.apply_mute();
        };
        plug(&mut app);
        assert!(app.view.muted);
        app.disconnect();
        assert!(!app.view.muted);
        plug(&mut app);
        app.press(Button::Select);
        assert!(!app.view.muted);
        app.disconnect();
        plug(&mut app);
        assert!(!app.view.muted);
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

    /// An application that counts its power-offs, and its settings file.
    fn on_console(name: &str) -> (App, Receiver<()>, PathBuf) {
        let path = std::env::temp_dir().join(format!("player-{name}-{}", std::process::id()));
        let (off, offs) = mpsc::channel();
        let console = Console::new(path.clone(), move || {
            off.send(()).unwrap();
            Ok(())
        });
        (app().0.on_console(console), offs, path)
    }

    #[test]
    fn the_console_turns_off_once_after_a_warning() {
        let (mut app, offs, _) = on_console("idle");
        let start = app.last_activity;
        app.check_idle(start + IDLE_LIMIT - IDLE_WARNING - SCAN_PERIOD);
        assert_eq!(app.view.power_off, None);
        app.check_idle(start + IDLE_LIMIT - IDLE_WARNING);
        assert_eq!(app.view.power_off, Some(PowerOff::In(30)));
        assert_eq!(offs.try_iter().count(), 0);
        app.check_idle(start + IDLE_LIMIT);
        app.handle(Event::Button(Button::A, true));
        app.check_idle(start + IDLE_LIMIT * 2);
        assert_eq!(app.view.power_off, Some(PowerOff::Now));
        assert_eq!(offs.try_iter().count(), 1);
    }

    #[test]
    fn a_button_answers_the_warning_and_does_nothing_else() {
        let (mut app, offs, _) = on_console("answer");
        app.check_idle(app.last_activity + IDLE_LIMIT - SCAN_PERIOD);
        assert_eq!(app.view.power_off, Some(PowerOff::In(1)));
        app.handle(Event::Button(Button::R1, true));
        assert_eq!(app.view.power_off, None);
        assert_eq!(app.view.screen, Screen::Devices);
        app.handle(Event::Button(Button::R1, true));
        assert_eq!(app.view.screen, Screen::Monitor);
        assert_eq!(offs.try_iter().count(), 0);
    }

    #[test]
    fn notes_keep_the_console_on_but_not_the_clock() {
        let (mut app, _offs, _) = on_console("notes");
        let warn = |app: &mut App| app.check_idle(app.last_activity + IDLE_LIMIT - SCAN_PERIOD);
        warn(&mut app);
        app.handle(Event::Midi(vec![0xf8, 0xfe]));
        assert_eq!(app.view.power_off, Some(PowerOff::In(1)));
        app.handle(Event::Midi(vec![0x90, 60, 64]));
        assert_eq!(app.view.power_off, None);
    }

    #[test]
    fn a_song_keeps_the_console_on_unless_it_is_paused() {
        let (mut app, offs, _) = on_console("song");
        let start = app.last_activity;
        app.view.song = Some(SongView {
            path: PathBuf::new(),
            name: String::new(),
            position: Duration::ZERO,
            length: Duration::ZERO,
            is_paused: false,
        });
        app.check_idle(start + IDLE_LIMIT * 3);
        assert_eq!(app.view.power_off, None);
        app.view.song.as_mut().unwrap().is_paused = true;
        app.check_idle(start + IDLE_LIMIT * 4);
        assert_eq!(offs.try_iter().count(), 1);
    }

    #[test]
    fn the_settings_can_disable_the_power_off() {
        let (mut app, offs, path) = on_console("setting");
        app.view.screen = Screen::Settings;
        app.press(Button::Down);
        app.press(Button::Down);
        app.press(Button::Left);
        assert!(!app.view.auto_off);
        assert_eq!(app.view.error, None);
        app.check_idle(app.last_activity + IDLE_LIMIT * 2);
        assert_eq!(app.view.power_off, None);
        // Kept for the next start.
        assert!(!Console::new(path.clone(), || Ok(())).settings().auto_off);
        // Turned on again, the five minutes start from now.
        app.press(Button::Right);
        app.check_idle(app.last_activity + SCAN_PERIOD);
        assert_eq!(app.view.power_off, None);
        assert_eq!(offs.try_iter().count(), 0);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn the_language_is_kept_with_the_other_settings() {
        let (mut app, _offs, path) = on_console("language");
        app.view.screen = Screen::Settings;
        app.press(Button::Down);
        app.press(Button::Down);
        app.press(Button::A);
        app.press(Button::Down);
        app.press(Button::Right);
        assert_eq!(app.view.lang, Lang::French);
        app.press(Button::Left);
        app.press(Button::Left);
        assert_eq!(app.view.lang, Lang::Italian);
        let next = Console::new(path.clone(), || Ok(()));
        let next = super::tests::app().0.on_console(next);
        assert_eq!((next.view.lang, next.view.auto_off), (Lang::Italian, false));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_laptop_is_never_turned_off() {
        let (mut app, _commands) = app();
        app.check_idle(app.last_activity + IDLE_LIMIT * 2);
        assert_eq!(app.view.power_off, None);
    }

    #[test]
    fn a_failed_power_off_is_shown() {
        let (app, _commands) = app();
        let fail = || Err(std::io::Error::other("refused"));
        let mut app = app.on_console(Console::new("/nonexistent/settings".into(), fail));
        app.check_idle(app.last_activity + IDLE_LIMIT);
        assert_eq!(app.view.power_off, None);
        assert_eq!(app.view.error, Some("Power-off failed: refused".into()));
    }

    #[test]
    fn the_highest_pad_is_a_valid_key() {
        assert_eq!(pad_key(Button::A, 8), Some(120));
    }
}
