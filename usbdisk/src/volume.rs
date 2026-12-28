//! The MIDI FAT image, and the USB gadget that shows it to a computer.

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

const MOUNT: &str = "/var/lib/player/midi";
const GADGET: &str = "/usr/local/sbin/usbdisk-gadget";
const VOLUME: &str = "/usr/local/sbin/player-midi-volume";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// No cable, or the computer has not enumerated the disk.
    Waiting,
    /// The computer sees the disk.
    Connected,
}

pub fn on_console() -> bool {
    Path::new(GADGET).is_file() && Path::new(VOLUME).is_file()
}

pub fn link() -> Link {
    if cable_online() || udc_configured() {
        Link::Connected
    } else {
        Link::Waiting
    }
}

/// The RG40XX V reports VBUS through the AXP USB supply. The R36S does not, so
/// the gadget is bound at once and the UDC state shows the computer.
pub fn waits_for_vbus() -> bool {
    Path::new("/sys/class/power_supply/axp20x-usb").exists()
}

pub fn computer_attached() -> bool {
    udc_configured()
}

/// The computer is supplying VBUS. This is visible even before the gadget is
/// bound, unlike the UDC state.
fn cable_online() -> bool {
    if fs::read_to_string("/sys/class/power_supply/axp20x-usb/online")
        .unwrap_or_default()
        .trim()
        == "1"
    {
        return true;
    }
    fs::read_to_string("/sys/class/extcon/extcon0/state")
        .unwrap_or_default()
        .lines()
        .any(|line| line.trim() == "USB=1")
}

fn udc_configured() -> bool {
    let Ok(entries) = fs::read_dir("/sys/class/udc") else {
        return false;
    };
    entries.flatten().any(|entry| {
        matches!(
            fs::read_to_string(entry.path().join("state"))
                .unwrap_or_default()
                .trim(),
            "configured" | "addressed"
        )
    })
}

pub fn mounted() -> bool {
    fs::read_to_string("/proc/mounts")
        .unwrap_or_default()
        .lines()
        .any(|line| line.split_whitespace().nth(1) == Some(MOUNT))
}

/// Free space of the mounted MIDI folder, in megabytes.
pub fn free_mb() -> Option<u64> {
    if !mounted() {
        return None;
    }
    let mut stat = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    let path = std::ffi::CString::new(MOUNT).ok()?;
    let ok = unsafe { libc::statvfs(path.as_ptr(), stat.as_mut_ptr()) };
    if ok != 0 {
        return None;
    }
    let stat = unsafe { stat.assume_init() };
    Some(stat.f_bavail * stat.f_frsize / 1_048_576)
}

pub fn prepare_console() -> io::Result<()> {
    run(VOLUME, &["export"])
}

pub fn remount_local() -> io::Result<()> {
    run(VOLUME, &["mount"])
}

pub fn release_local() -> io::Result<()> {
    run(VOLUME, &["unmount"])
}

pub fn stop_gadget() -> io::Result<()> {
    run(GADGET, &["stop"])
}

pub fn start_gadget() -> io::Result<()> {
    run(GADGET, &["start"])
}

pub fn reboot() -> io::Result<()> {
    let _ = stop_gadget();
    let _ = remount_local();
    if Path::new("/bin/systemctl").exists() {
        run("/bin/systemctl", &["reboot"])
    } else {
        run("/sbin/reboot", &[])
    }
}

fn run(program: &str, args: &[&str]) -> io::Result<()> {
    let status = Command::new(program).args(args).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "{program} {} failed",
            args.join(" ")
        )))
    }
}

pub fn wait_step() -> Duration {
    Duration::from_millis(400)
}
