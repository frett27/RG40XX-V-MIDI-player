//! What only a console has: settings kept on the card, and the power-off.
//!
//! The laptop runs the same application, and must never be turned off by it.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use lang::{setting, Lang, SETTINGS_FILE};

/// Installed by the images of both consoles, and only by them.
const LAUNCHER: &str = "/usr/local/sbin/player-boot";

/// What is kept after the power-off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub auto_off: bool,
    pub lang: Lang,
}

impl Settings {
    /// What is missing or damaged takes its default value.
    fn parse(text: &str) -> Self {
        Self {
            auto_off: setting(text, "auto_off") != Some("off"),
            lang: Lang::from_settings(text),
        }
    }
}

pub struct Console {
    settings: PathBuf,
    power_off: Box<dyn Fn() -> io::Result<()> + Send>,
}

impl Console {
    /// None on a laptop.
    pub fn find() -> Option<Self> {
        Path::new(LAUNCHER)
            .is_file()
            .then(|| Self::new(SETTINGS_FILE.into(), power_off))
    }

    pub fn new(settings: PathBuf, power_off: impl Fn() -> io::Result<()> + Send + 'static) -> Self {
        Self {
            settings,
            power_off: Box::new(power_off),
        }
    }

    /// Ask the system to shut down. It then stops us with a signal.
    pub fn power_off(&self) -> io::Result<()> {
        (self.power_off)()
    }

    pub fn settings(&self) -> Settings {
        Settings::parse(&fs::read_to_string(&self.settings).unwrap_or_default())
    }

    /// Written beside and renamed, so that a power cut leaves the old file or
    /// the new one.
    pub fn save(&self, settings: Settings) -> io::Result<()> {
        let new = self.settings.with_extension("new");
        let mut file = File::create(&new)?;
        let auto_off = if settings.auto_off { "on" } else { "off" };
        writeln!(file, "auto_off={auto_off}")?;
        writeln!(file, "language={}", settings.lang.code())?;
        file.sync_all()?;
        fs::rename(&new, &self.settings)
    }
}

/// systemd on the RG40XX V, BusyBox on the R36S.
fn power_off() -> io::Result<()> {
    let mut command = if Path::new("/bin/systemctl").exists() {
        let mut command = Command::new("/bin/systemctl");
        command.args(["--no-block", "poweroff"]);
        command
    } else {
        Command::new("/sbin/poweroff")
    };
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("power-off failed, {status}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_are_read_back() {
        let path = std::env::temp_dir().join(format!("player-settings-{}", std::process::id()));
        let console = Console::new(path.clone(), || Ok(()));
        let default = Settings {
            auto_off: true,
            lang: Lang::English,
        };
        assert_eq!(console.settings(), default);
        let chosen = Settings {
            auto_off: false,
            lang: Lang::Italian,
        };
        console.save(chosen).unwrap();
        assert_eq!(console.settings(), chosen);
        // From the version without languages.
        fs::write(&path, "auto_off=off\n").unwrap();
        assert!(!console.settings().auto_off);
        fs::write(&path, "damaged").unwrap();
        assert_eq!(console.settings(), default);
        fs::remove_file(path).unwrap();
    }
}
