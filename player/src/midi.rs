//! MIDI ports, through ALSA raw MIDI.
//!
//! Not the ALSA sequencer: it is not enabled in the kernel configuration
//! chosen for the console (see `functional.md`).

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use alsa::{card, ctl::Ctl, poll, rawmidi, Direction, Rawmidi};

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
