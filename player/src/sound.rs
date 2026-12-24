//! Synth and audio output. One thread owns both, so no lock is needed.

use std::error::Error;
use std::sync::mpsc::{Receiver, TryRecvError};

use alsa::pcm::{Access, Format, HwParams, PCM};
use alsa::{Direction, ValueOr};
use fluidsynth_rs::{Settings, Synth};

use crate::realtime;

const SAMPLE_RATE: u32 = 48_000;
/// Frames rendered at a time, 2.7 ms.
const PERIOD: usize = 128;
/// Frames waiting in the audio device, 10.7 ms. This is most of the latency.
const BUFFER: usize = 4 * PERIOD;
/// Voices at once. On the console, 28 take 66% of a core and 32 take 75%. More
/// than one core is not possible, and the rest is for the peaks.
const POLYPHONY: usize = 28;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// What the sound thread can be asked, while it plays.
pub enum Command {
    /// Raw MIDI bytes.
    Midi(Vec<u8>),
    /// 0 to 1. At 0 nothing is computed, but MIDI messages are still followed.
    Volume(f32),
    /// Release every note.
    Silence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Loading,
    Ready,
    Failed(String),
}

/// Open the output, then follow `commands` until their channel closes.
pub fn run(
    soundfont: &str,
    device: &str,
    gain: f32,
    commands: &Receiver<Command>,
    report: impl Fn(State),
) {
    let result = Sound::open(soundfont, device, gain).and_then(|mut sound| {
        // Loading takes time: do not play at once all that came meanwhile.
        while commands.try_recv().is_ok() {}
        report(State::Ready);
        sound.play(commands)
    });
    if let Err(error) = result {
        report(State::Failed(error.to_string()));
    }
}

pub struct Sound {
    /// Synth gain at full volume.
    gain: f32,
    synth: Synth,
    pcm: PCM,
    mix: Vec<f32>,
    samples: Vec<i16>,
    is_muted: bool,
}

impl Sound {
    pub fn open(soundfont: &str, device: &str, gain: f32) -> Result<Self> {
        let mut synth = new_synth(gain);
        synth
            .load_soundfont_file(soundfont)
            .map_err(|error| format!("{soundfont}: {error}"))?;

        let pcm = PCM::new(device, Direction::Playback, false)?;
        {
            let params = HwParams::any(&pcm)?;
            params.set_access(Access::RWInterleaved)?;
            params.set_format(Format::s16())?;
            params.set_channels(2)?;
            params.set_rate(SAMPLE_RATE, ValueOr::Nearest)?;
            params.set_period_size_near(PERIOD as i64, ValueOr::Nearest)?;
            params.set_buffer_size_near(BUFFER as i64)?;
            pcm.hw_params(&params)?;
        }
        let (buffer, period) = pcm.get_params()?;
        {
            // Start with a full buffer, also after a dropout. By default the
            // device starts at the first period, and the next one is late.
            let params = pcm.sw_params_current()?;
            params.set_start_threshold(buffer as i64)?;
            pcm.sw_params(&params)?;
        }
        println!(
            "Audio: {SAMPLE_RATE} Hz, period {period} frames, buffer {buffer} frames ({:.1} ms)",
            buffer as f32 * 1000.0 / SAMPLE_RATE as f32
        );

        Ok(Self {
            gain,
            synth,
            pcm,
            mix: vec![0.0; PERIOD * 2],
            samples: vec![0; PERIOD * 2],
            is_muted: false,
        })
    }

    /// Follow `commands` until their channel closes.
    pub fn play(&mut self, commands: &Receiver<Command>) -> Result<()> {
        realtime::prioritize();
        loop {
            let command = if self.is_muted {
                commands.recv().map_err(TryRecvError::from)
            } else {
                commands.try_recv()
            };
            match command {
                Ok(Command::Midi(bytes)) => send(&mut self.synth, &bytes),
                Ok(Command::Volume(level)) => {
                    self.synth.set_gain(self.gain * level);
                    self.mute(level == 0.0)?;
                }
                Ok(Command::Silence) => all_notes_off(&mut self.synth),
                Err(TryRecvError::Empty) => self.render()?,
                Err(TryRecvError::Disconnected) if self.is_muted => return Ok(()),
                Err(TryRecvError::Disconnected) => {
                    all_notes_off(&mut self.synth);
                    return self.finish(0.5);
                }
            }
        }
    }

    /// Stop or start the audio device. The instruments and the pedals stay up
    /// to date in between, but notes from before are not heard afterwards.
    fn mute(&mut self, is_muted: bool) -> Result<()> {
        if is_muted == self.is_muted {
            return Ok(());
        }
        self.is_muted = is_muted;
        if is_muted {
            self.pcm.drop()?;
        } else {
            all_sound_off(&mut self.synth);
            self.pcm.prepare()?;
        }
        Ok(())
    }

    /// Play a short arpeggio, to check the speaker without any MIDI device.
    pub fn demo(&mut self) -> Result<()> {
        for key in [60, 64, 67, 72] {
            send(&mut self.synth, &[0x90, key, 100]);
            self.wait(0.3)?;
        }
        self.wait(0.7)?;
        all_notes_off(&mut self.synth);
        self.finish(1.0)
    }

    fn finish(&mut self, seconds: f32) -> Result<()> {
        self.wait(seconds)?;
        self.pcm.drain()?;
        Ok(())
    }

    fn wait(&mut self, seconds: f32) -> Result<()> {
        let periods = (seconds * SAMPLE_RATE as f32 / PERIOD as f32).ceil() as usize;
        for _ in 0..periods {
            self.render()?;
        }
        Ok(())
    }

    /// Render one period and hand it to the audio device, waiting for room.
    fn render(&mut self) -> Result<()> {
        self.synth.render(&mut self.mix);
        for (sample, value) in self.samples.iter_mut().zip(&self.mix) {
            *sample = (value.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
        }
        let output = self.pcm.io_i16()?;
        let mut left = &self.samples[..];
        while !left.is_empty() {
            match output.writei(left) {
                Ok(frames) => left = &left[frames * 2..],
                Err(error) => {
                    eprintln!("Audio dropout: {error}");
                    self.pcm.try_recover(error, true)?;
                }
            }
        }
        Ok(())
    }
}

fn new_synth(gain: f32) -> Synth {
    Synth::new(Settings {
        sample_rate: SAMPLE_RATE as f32,
        polyphony: POLYPHONY,
        gain,
        ..Settings::default()
    })
}

/// Feed raw MIDI bytes to the synth.
///
/// One byte at a time: `handle_bytes` stops at the first message that fails,
/// such as a note on a missing preset, and would drop the Note Offs after it.
fn send(synth: &mut Synth, bytes: &[u8]) {
    for byte in bytes {
        if let Err(error) = synth.handle_bytes(&[*byte]) {
            eprintln!("MIDI message ignored: {error}");
        }
    }
}

/// Release the sustain pedal, then every note, on all channels.
fn all_notes_off(synth: &mut Synth) {
    for channel in 0..16 {
        send(synth, &[0xb0 | channel, 64, 0, 0xb0 | channel, 123, 0]);
    }
}

/// Cut every note at once, on all channels. The pedals do not move.
fn all_sound_off(synth: &mut Synth) {
    for channel in 0..16 {
        send(synth, &[0xb0 | channel, 120, 0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synth() -> Synth {
        let mut synth = new_synth(1.0);
        synth
            .load_soundfont(&fluidsynth_rs::builtin_sine_font())
            .unwrap();
        synth
    }

    fn peak(synth: &mut Synth, seconds: usize) -> f32 {
        let mut audio = vec![0.0; SAMPLE_RATE as usize * 2 * seconds];
        synth.render(&mut audio);
        audio.iter().fold(0.0, |peak, value| value.abs().max(peak))
    }

    #[test]
    fn a_note_split_over_two_reads_is_heard() {
        let mut synth = synth();
        assert_eq!(peak(&mut synth, 1), 0.0);
        send(&mut synth, &[0x90, 60]);
        send(&mut synth, &[100]);
        assert!(peak(&mut synth, 1) > 0.01);
    }

    #[test]
    fn all_notes_off_ends_a_note_held_by_the_pedal() {
        let mut synth = synth();
        send(&mut synth, &[0xb0, 64, 127, 0x90, 60, 100, 0x80, 60, 0]);
        peak(&mut synth, 5);
        assert_eq!(synth.active_voices(), 1);
        all_notes_off(&mut synth);
        peak(&mut synth, 5);
        assert_eq!(synth.active_voices(), 0);
    }

    #[test]
    fn notes_played_while_muted_are_not_heard_afterwards() {
        let mut synth = synth();
        for key in 0..100 {
            send(&mut synth, &[0xb0, 64, 127, 0x90, key, 100]);
        }
        all_sound_off(&mut synth);
        assert_eq!(peak(&mut synth, 1), 0.0);
        send(&mut synth, &[0x90, 60, 100]);
        assert!(peak(&mut synth, 1) > 0.01);
    }
}
