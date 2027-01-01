//! MIDI player for the RG40XX V. See `functional.md`.

mod app;
mod battery;
mod buttons;
mod console;
mod files;
mod gui;
mod message;
mod midi;
mod realtime;
mod screens;
mod song;
mod sound;
mod texts;

use std::error::Error;
use std::process::ExitCode;
use std::sync::mpsc;

use sound::{Command, Sound};

const USAGE: &str = "\
Usage: player <command> [options]

Commands:
  gui       Start the full-screen interface
  list      List the MIDI ports
  demo      Play a few notes, to check the speaker
  listen    Play the notes received from a MIDI input

Options:
  --soundfont FILE   Default: /usr/share/sounds/sf2/FluidR3_GM.sf2
  --port NAME        MIDI input, as shown by `list`. Default: the first one
  --audio NAME       ALSA audio output. Default: default
  --gain NUMBER      Synth level. Default: 2.0
  --files FOLDER     MIDI files. Default: /var/lib/player/midi";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let command = args.next().ok_or(USAGE)?;
    let mut soundfont = "/usr/share/sounds/sf2/FluidR3_GM.sf2".to_string();
    let mut audio = "default".to_string();
    let mut gain = 2.0;
    let mut files = "/var/lib/player/midi".to_string();
    let mut port = None;
    while let Some(option) = args.next() {
        let value = args.next().ok_or(USAGE)?;
        match option.as_str() {
            "--soundfont" => soundfont = value,
            "--audio" => audio = value,
            "--files" => files = value,
            "--port" => port = Some(value),
            "--gain" => gain = value.parse().map_err(|_| USAGE)?,
            _ => return Err(USAGE.into()),
        }
    }

    match command.as_str() {
        "gui" => gui::run(gui::Options {
            soundfont,
            audio,
            gain,
            files: files.into(),
        }),
        "list" => list(),
        "demo" => Sound::open(&soundfont, &audio, gain)?.demo(),
        "listen" => {
            let port = match port {
                Some(port) => port,
                None => first_input()?,
            };
            let mut sound = Sound::open(&soundfont, &audio, gain)?;
            let (sender, commands) = mpsc::channel();
            // The channel closes, and the sound stops, when the port goes away.
            let _input = midi::Input::open(
                &port,
                move |bytes| {
                    let _ = sender.send(Command::Midi(bytes.to_vec()));
                },
                || {},
            )
            .map_err(|error| format!("{port}: {error}"))?;
            println!("Listening to {port}. Ctrl+C to stop.");
            sound.play(&commands)
        }
        _ => Err(USAGE.into()),
    }
}

fn list() -> Result<(), Box<dyn Error>> {
    let ports = midi::ports()?;
    if ports.is_empty() {
        println!("No MIDI port found.");
    }
    for port in ports {
        let direction = if port.is_input { "in " } else { "out" };
        println!("{direction} {} {}", port.id, port.name);
    }
    Ok(())
}

fn first_input() -> Result<String, Box<dyn Error>> {
    midi::ports()?
        .into_iter()
        .find(|port| port.is_input)
        .map(|port| port.id)
        .ok_or_else(|| "No MIDI input found.".into())
}
