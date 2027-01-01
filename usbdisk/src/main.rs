//! USB disk mode for the RG40XX V: the MIDI folder, seen by a computer.

mod app;
mod buttons;
mod files;
mod gui;
mod screens;
mod texts;
mod volume;

use std::error::Error;
use std::process::ExitCode;

const USAGE: &str = "\
Usage: usbdisk [options]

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
    let mut files = "/var/lib/player/midi".to_string();
    while let Some(option) = args.next() {
        let value = args.next().ok_or(USAGE)?;
        match option.as_str() {
            "--files" => files = value,
            _ => return Err(USAGE.into()),
        }
    }
    gui::run(gui::Options {
        files: files.into(),
    })
}
