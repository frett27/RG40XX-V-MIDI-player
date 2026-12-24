//! MIDI ports, through ALSA raw MIDI.
//!
//! Not the ALSA sequencer: it is not enabled in the kernel configuration
//! chosen for the console (see `functional.md`).

use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use alsa::{card, ctl::Ctl, poll, rawmidi, Direction, Rawmidi};

use crate::realtime;

/// Longest time to notice that an `Input` is dropped.
const STOP_CHECK_MS: i32 = 100;
/// "Nothing to read yet", from Linux.
const EAGAIN: i32 = 11;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    /// ALSA name, for example `hw:1,0,0`.
    pub id: String,
    pub name: String,
    pub is_input: bool,
}

/// What the user connects to: an input, an output, or both under one name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub has_input: bool,
    pub has_output: bool,
}

/// Every MIDI device of the machine.
pub fn devices() -> Result<Vec<Device>, alsa::Error> {
    Ok(group(ports()?))
}

/// The input and the output of a device have the same ALSA name.
fn group(ports: Vec<Port>) -> Vec<Device> {
    let mut devices: Vec<Device> = Vec::new();
    for port in ports {
        let index = devices.iter().position(|device| device.id == port.id);
        let index = index.unwrap_or_else(|| {
            devices.push(Device {
                id: port.id,
                name: port.name,
                has_input: false,
                has_output: false,
            });
            devices.len() - 1
        });
        if port.is_input {
            devices[index].has_input = true;
        } else {
            devices[index].has_output = true;
        }
    }
    devices
}

/// Every MIDI port of the machine.
pub fn ports() -> Result<Vec<Port>, alsa::Error> {
    let mut ports = Vec::new();
    for card in card::Iter::new() {
        let card = card?;
        let ctl = Ctl::from_card(&card, false)?;
        for info in rawmidi::Iter::new(&ctl) {
            let info = info?;
            let (card_name, port_name) = (card.get_name()?, info.get_subdevice_name()?);
            ports.push(Port {
                id: format!(
                    "hw:{},{},{}",
                    card.get_index(),
                    info.get_device(),
                    info.get_subdevice()
                ),
                // USB devices usually repeat the card name in the port name.
                name: if port_name.starts_with(&card_name) {
                    port_name
                } else {
                    format!("{card_name} {port_name}")
                },
                is_input: info.get_stream() == Direction::Capture,
            });
        }
    }
    Ok(ports)
}

/// An open MIDI input. Dropping it closes the port.
pub struct Input {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Input {
    /// Read `port` in its own thread. `on_bytes` is called for each read, then
    /// `on_lost` if the port goes away by itself.
    pub fn open(
        port: &str,
        mut on_bytes: impl FnMut(&[u8]) + Send + 'static,
        on_lost: impl FnOnce() + Send + 'static,
    ) -> Result<Self, alsa::Error> {
        let input = Rawmidi::new(port, Direction::Capture, true)?;
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let thread = thread::spawn(move || {
            realtime::prioritize();
            let mut buffer = [0u8; 256];
            while !stopped.load(Ordering::Relaxed) {
                if let Err(error) = poll::poll_all(&[&input], STOP_CHECK_MS) {
                    eprintln!("MIDI input stopped: {error}");
                    return on_lost();
                }
                match input.io().read(&mut buffer) {
                    Ok(0) => return on_lost(),
                    Ok(count) => on_bytes(&buffer[..count]),
                    // The `alsa` crate gives the code with its sign reversed.
                    Err(error) if error.raw_os_error().map(i32::abs) == Some(EAGAIN) => {}
                    Err(error) => {
                        eprintln!("MIDI input stopped: {error}");
                        return on_lost();
                    }
                }
            }
        });
        Ok(Self {
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Pedals of a piano: sustain, sostenuto, soft. On a player piano they move.
const PEDALS: [u8; 3] = [64, 66, 67];

/// An open MIDI output. It releases every note and pedal of the device when it
/// is opened, because a crash or an unplugged cable may have left some, and
/// when dropped.
pub struct Output {
    sender: OutputSender,
    thread: Option<JoinHandle<()>>,
}

/// Sends to an `Output`, from any thread. Does nothing once it is closed.
#[derive(Clone)]
pub struct OutputSender(Sender<ToSend>);

enum ToSend {
    Message(Vec<u8>),
    Release,
    Close,
}

impl OutputSender {
    /// Send one whole message.
    pub fn send(&self, message: &[u8]) {
        let _ = self.0.send(ToSend::Message(message.to_vec()));
    }

    /// Release every note and pedal.
    pub fn release(&self) {
        let _ = self.0.send(ToSend::Release);
    }
}

impl Output {
    /// `on_lost` is called if the port goes away by itself.
    pub fn open(port: &str, on_lost: impl FnOnce() + Send + 'static) -> Result<Self, alsa::Error> {
        let output = Rawmidi::new(port, Direction::Playback, false)?;
        Ok(Self::start(RawOutput(output), on_lost))
    }

    /// Write in a thread: a DIN link takes 1 ms per message, and the caller
    /// must not wait.
    pub fn start(
        mut writer: impl Write + Send + 'static,
        on_lost: impl FnOnce() + Send + 'static,
    ) -> Self {
        let (sender, to_send) = mpsc::channel();
        let thread = thread::spawn(move || {
            realtime::prioritize();
            if let Err(error) = write(&mut writer, &to_send) {
                eprintln!("MIDI output stopped: {error}");
                on_lost();
            }
        });
        Self {
            sender: OutputSender(sender),
            thread: Some(thread),
        }
    }

    pub fn sender(&self) -> &OutputSender {
        &self.sender
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        let _ = self.sender.0.send(ToSend::Close);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn write(writer: &mut impl Write, to_send: &Receiver<ToSend>) -> io::Result<()> {
    // Channel and key of the notes sent and not released.
    let mut active = Vec::new();
    writer.write_all(&release(&mut active))?;
    for item in to_send {
        match item {
            ToSend::Message(bytes) => {
                if let [status, key, velocity] = bytes[..] {
                    let note = (status & 0x0f, key);
                    if matches!(status & 0xf0, 0x80 | 0x90) {
                        active.retain(|other| *other != note);
                    }
                    if status & 0xf0 == 0x90 && velocity > 0 {
                        active.push(note);
                    }
                }
                writer.write_all(&bytes)?;
            }
            ToSend::Release => writer.write_all(&release(&mut active))?,
            ToSend::Close => break,
        }
    }
    writer.write_all(&release(&mut active))?;
    writer.flush()
}

/// Some instruments ignore "all notes off" (123), others only know "all sound
/// off" (120), so release each active note and the pedals, then send both.
fn release(active: &mut Vec<(u8, u8)>) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (channel, key) in active.drain(..) {
        bytes.extend([0x80 | channel, key, 0]);
    }
    for channel in 0..16 {
        for controller in PEDALS.into_iter().chain([123, 120]) {
            bytes.extend([0xb0 | channel, controller, 0]);
        }
    }
    bytes
}

struct RawOutput(Rawmidi);

impl Write for RawOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.io().write(bytes)
    }

    /// Wait until the last byte has left.
    fn flush(&mut self) -> io::Result<()> {
        self.0.drain().map_err(io::Error::other)
    }
}

#[cfg(test)]
pub mod tests {
    use std::sync::Mutex;

    use super::*;

    /// Stands for the device: keeps what it receives.
    #[derive(Clone, Default)]
    pub struct Received(Arc<Mutex<Vec<u8>>>);

    impl Received {
        pub fn output(&self) -> Output {
            Output::start(self.clone(), || {})
        }

        /// What came between the sequences of the opening and of the closing.
        /// To be called once the output is dropped.
        pub fn between_sequences(&self) -> Vec<u8> {
            let bytes = self.0.lock().unwrap();
            let bytes = bytes.strip_prefix(&all_off()[..]).unwrap();
            bytes.strip_suffix(&all_off()[..]).unwrap().to_vec()
        }
    }

    impl Write for Received {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    pub fn all_off() -> Vec<u8> {
        release(&mut Vec::new())
    }

    #[test]
    fn a_held_note_is_released_when_the_output_closes() {
        let device = Received::default();
        let output = device.output();
        output.sender().send(&[0x92, 60, 100]);
        output.sender().send(&[0x92, 64, 100]);
        // A velocity of 0 is a release.
        output.sender().send(&[0x92, 60, 0]);
        drop(output);
        assert_eq!(
            device.between_sequences(),
            [0x92, 60, 100, 0x92, 64, 100, 0x92, 60, 0, 0x82, 64, 0]
        );
    }

    #[test]
    fn the_pedals_are_released() {
        assert!(all_off().starts_with(&[0xb0, 64, 0, 0xb0, 66, 0, 0xb0, 67, 0]));
    }

    #[test]
    fn a_lost_port_is_reported() {
        struct Unplugged;
        impl Write for Unplugged {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::Error::other("no such device"))
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let (lost, is_lost) = mpsc::channel();
        let output = Output::start(Unplugged, move || lost.send(()).unwrap());
        drop(output);
        assert!(is_lost.try_recv().is_ok());
    }

    #[test]
    fn the_two_ports_of_an_adapter_are_one_device() {
        let port = |id: &str, is_input| Port {
            id: id.into(),
            name: "adapter".into(),
            is_input,
        };
        let devices = group(vec![
            port("hw:1,0,0", true),
            port("hw:1,0,0", false),
            port("hw:2,0,0", false),
        ]);
        let directions: Vec<_> = devices
            .iter()
            .map(|device| (device.has_input, device.has_output))
            .collect();
        assert_eq!(directions, [(true, true), (false, true)]);
    }
}
