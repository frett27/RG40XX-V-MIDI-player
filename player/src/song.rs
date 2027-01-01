//! MIDI files: reading, and playing in time.

use std::error::Error;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use midly::{MetaMessage, Smf, Timing, TrackEventKind};

use crate::realtime;

/// Time left to the last notes to fade.
const TAIL: Duration = Duration::from_secs(1);

/// Channel messages in order, each with its time at normal tempo. The song
/// starts at its first note, without the silence many files begin with.
#[derive(Debug, PartialEq, Eq)]
pub struct Song {
    messages: Vec<(Duration, Vec<u8>)>,
}

impl Song {
    pub fn load(path: &Path) -> Result<Self, Box<dyn Error>> {
        Self::parse(&std::fs::read(path)?)
    }

    fn parse(file: &[u8]) -> Result<Self, Box<dyn Error>> {
        let file = Smf::parse(file)?;
        let mut events = Vec::new();
        for track in &file.tracks {
            let mut tick = 0u64;
            for event in track {
                tick += u64::from(event.delta.as_int());
                events.push((tick, event.kind));
            }
        }
        // Stable: at the same tick, the tempo track stays first.
        events.sort_by_key(|(tick, _)| *tick);

        // Without a tempo, 120 beats per minute.
        let mut beat = 500_000.0;
        let mut time = 0.0;
        let mut last_tick = 0;
        let mut messages = Vec::new();
        for (tick, kind) in events {
            let tick_length = match file.header.timing {
                Timing::Metrical(per_beat) => beat / f64::from(per_beat.as_int()),
                Timing::Timecode(rate, per_frame) => {
                    1e6 / f64::from(rate.as_f32()) / f64::from(per_frame)
                }
            };
            time += (tick - last_tick) as f64 * tick_length;
            last_tick = tick;
            match kind {
                TrackEventKind::Meta(MetaMessage::Tempo(tempo)) => beat = f64::from(tempo.as_int()),
                TrackEventKind::Midi { .. } => {
                    let mut bytes = Vec::new();
                    if let Some(event) = kind.as_live_event() {
                        event.write_std(&mut bytes)?;
                    }
                    messages.push((Duration::from_micros(time as u64), bytes));
                }
                // SysEx is not sent: it can change the settings of the device.
                _ => {}
            }
        }

        let first_note = messages
            .iter()
            .find(|(_, bytes)| bytes[0] & 0xf0 == 0x90 && bytes[2] > 0)
            .map(|(time, _)| *time)
            .ok_or(NoNote)?;
        for (time, _) in &mut messages {
            *time = time.saturating_sub(first_note);
        }
        Ok(Self { messages })
    }

    pub fn length(&self) -> Duration {
        self.messages.last().map_or(Duration::ZERO, |last| last.0)
    }
}

/// The file is valid, and has nothing to play.
#[derive(Debug)]
pub struct NoNote;

impl std::fmt::Display for NoNote {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("no note in this file")
    }
}

impl Error for NoNote {}

/// What a song does while it plays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Report {
    Message(Vec<u8>),
    /// Every note and pedal must be released: pause, stop or end.
    Release,
    /// Sent each second of the song.
    Position(Duration),
    End,
}

enum Control {
    Pause(bool),
    Tempo(u8),
}

/// A song being played, in its own thread. Dropping it stops the song.
pub struct Playback {
    control: Option<Sender<Control>>,
    thread: Option<JoinHandle<()>>,
}

impl Playback {
    /// `tempo` is a percentage of the written one.
    pub fn start(song: Song, tempo: u8, mut report: impl FnMut(Report) + Send + 'static) -> Self {
        let (control, orders) = mpsc::channel();
        let thread = thread::spawn(move || {
            realtime::prioritize();
            let is_finished = play(&song, tempo, &orders, &mut report);
            report(Report::Release);
            if is_finished {
                report(Report::End);
            }
        });
        Self {
            control: Some(control),
            thread: Some(thread),
        }
    }

    pub fn pause(&self, is_paused: bool) {
        self.order(Control::Pause(is_paused));
    }

    pub fn set_tempo(&self, tempo: u8) {
        self.order(Control::Tempo(tempo));
    }

    fn order(&self, control: Control) {
        if let Some(sender) = &self.control {
            // Fails only when the song has just ended.
            let _ = sender.send(control);
        }
    }
}

impl Drop for Playback {
    fn drop(&mut self) {
        self.control = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Returns true at the end of the song, false when stopped before.
fn play(
    song: &Song,
    mut tempo: u8,
    orders: &Receiver<Control>,
    report: &mut impl FnMut(Report),
) -> bool {
    let end = song.length() + TAIL;
    let mut messages = song.messages.iter().peekable();
    // `position` in the song was reached at `since`.
    let mut position = Duration::ZERO;
    let mut since = Instant::now();
    let mut is_paused = false;
    let mut next_second = Duration::ZERO;
    let mut worst_delay = Duration::ZERO;
    loop {
        let mut wait = Duration::MAX;
        if !is_paused {
            let now = position + since.elapsed() * u32::from(tempo) / 100;
            while let Some((time, bytes)) = messages.next_if(|(time, _)| *time <= now) {
                worst_delay = worst_delay.max(now - *time);
                report(Report::Message(bytes.clone()));
            }
            if now >= next_second {
                report(Report::Position(next_second.min(song.length())));
                next_second += Duration::from_secs(1);
            }
            if now >= end {
                println!("Song played, latest message {worst_delay:?} after its time");
                return true;
            }
            let next = messages.peek().map_or(end, |(time, _)| *time);
            wait = next.min(next_second).saturating_sub(now) * 100 / u32::from(tempo);
        }
        let order = match orders.recv_timeout(wait) {
            Ok(order) => order,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return false,
        };
        if !is_paused {
            position += since.elapsed() * u32::from(tempo) / 100;
        }
        since = Instant::now();
        match order {
            Control::Tempo(new) => tempo = new,
            Control::Pause(new) => {
                is_paused = new;
                if is_paused {
                    report(Report::Release);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two tracks at 100 ticks per beat: tempos, then notes.
    fn file() -> Vec<u8> {
        let tempos = [
            0, 0xff, 0x51, 3, 0x01, 0x86, 0xa0, // 0.1 s per beat
            100, 0xff, 0x51, 3, 0x03, 0x0d, 0x40, // then 0.2 s
            0, 0xff, 0x2f, 0,
        ];
        let notes = [
            50, 0x90, 60, 80, // before the change of tempo
            100, 0x80, 60, 0, // half a beat after it
            0, 0xff, 0x2f, 0,
        ];
        let mut file = b"MThd\0\0\0\x06\0\x01\0\x02\0\x64".to_vec();
        for track in [&tempos[..], &notes[..]] {
            file.extend(b"MTrk");
            file.extend((track.len() as u32).to_be_bytes());
            file.extend(track);
        }
        file
    }

    #[test]
    fn a_tempo_change_applies_to_every_track() {
        let song = Song::parse(&file()).unwrap();
        // 50 ms of silence removed, then 50 ms at the first tempo and 100 ms
        // at the second.
        let expected = [
            (Duration::ZERO, vec![0x90, 60, 80]),
            (Duration::from_millis(150), vec![0x80, 60, 0]),
        ];
        assert_eq!(song.messages, expected);
    }

    #[test]
    fn a_broken_file_is_an_error() {
        assert!(Song::parse(b"not a MIDI file").is_err());
        assert!(Song::parse(&file()[..40]).is_err());
    }

    #[test]
    fn a_stopped_song_releases_its_notes() {
        let (sender, reports) = mpsc::channel();
        let song = Song {
            messages: vec![
                (Duration::ZERO, vec![0x90, 60, 80]),
                (Duration::from_secs(60), vec![0x80, 60, 0]),
            ],
        };
        let playback = Playback::start(song, 100, move |report| sender.send(report).unwrap());
        assert_eq!(reports.recv().unwrap(), Report::Message(vec![0x90, 60, 80]));
        drop(playback);
        let last = reports.iter().last();
        assert_eq!(last, Some(Report::Release));
    }

    #[test]
    fn the_tempo_changes_the_speed() {
        let (sender, reports) = mpsc::channel();
        let song = Song {
            messages: vec![
                (Duration::ZERO, vec![0x90, 60, 80]),
                (Duration::from_millis(100), vec![0x80, 60, 0]),
            ],
        };
        let start = Instant::now();
        let _playback = Playback::start(song, 50, move |report| {
            let _ = sender.send(report);
        });
        let note_off = Report::Message(vec![0x80, 60, 0]);
        while reports.recv().unwrap() != note_off {}
        assert!(start.elapsed() >= Duration::from_millis(200));
    }
}
