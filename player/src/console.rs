//! What only a console has: a setting kept on the card, and the power-off.
//!
//! The laptop runs the same application, and must never be turned off by it.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Installed by the images of both consoles, and only by them.
const LAUNCHER: &str = "/usr/local/sbin/player-boot";
/// On the card, outside the MIDI folder that a computer sees.
const SETTINGS: &str = "/var/lib/player/settings";
const AUTO_OFF: &str = "auto_off";

pub struct Console {
    settings: PathBuf,
    power_off: Box<dyn Fn() -> io::Result<()> + Send>,
}

impl Console {
    /// None on a laptop.
    pub fn find() -> Option<Self> {
        Path::new(LAUNCHER)
            .is_file()
            .then(|| Self::new(SETTINGS.into(), power_off))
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

    /// On, unless the user has turned it off.
    pub fn auto_off(&self) -> bool {
        let text = fs::read_to_string(&self.settings).unwrap_or_default();
        !text
            .lines()
            .filter_map(|line| line.split_once('='))
            .any(|(name, value)| name.trim() == AUTO_OFF && value.trim() == "off")
    }

    /// Written beside and renamed, so that a power cut leaves the old file or
    /// the new one.
    pub fn save_auto_off(&self, is_on: bool) -> io::Result<()> {
        let new = self.settings.with_extension("new");
        let mut file = File::create(&new)?;
        writeln!(file, "{AUTO_OFF}={}", if is_on { "on" } else { "off" })?;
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
    fn the_automatic_power_off_is_on_until_the_user_turns_it_off() {
        let path = std::env::temp_dir().join(format!("player-settings-{}", std::process::id()));
        let console = || Console::new(path.clone(), || Ok(()));
        assert!(console().auto_off());
        console().save_auto_off(false).unwrap();
        assert!(!console().auto_off());
        console().save_auto_off(true).unwrap();
        assert!(console().auto_off());
        fs::write(&path, "damaged").unwrap();
        assert!(console().auto_off());
        fs::remove_file(path).unwrap();
    }
}
