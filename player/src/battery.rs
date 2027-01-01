//! Battery level from the Linux power supplies.
//!
//! The RG40XX V and the R36S both publish a battery under
//! `/sys/class/power_supply`. The name of that supply changes with the board,
//! so the first supply whose type is Battery is used.
//!
//! The RG40XX V fills `capacity`. The R36S can leave `capacity` and
//! `charge_now` at 0 while `voltage_avg` is still usable, so the same reader
//! falls back to the charge counters, then to the voltage.

use std::fs;
use std::path::Path;

/// What the header shows. Absent on a laptop without a battery supply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Battery {
    /// 0 to 100.
    pub percent: u8,
    pub charging: bool,
}

const SUPPLIES: &str = "/sys/class/power_supply";
const DEFAULT_MIN_UV: u64 = 3_500_000;
const DEFAULT_MAX_UV: u64 = 4_200_000;

pub fn read() -> Option<Battery> {
    read_from(Path::new(SUPPLIES))
}

fn read_from(folder: &Path) -> Option<Battery> {
    let entries = fs::read_dir(folder).ok()?;
    let charger = charger_online(folder);
    for entry in entries.flatten() {
        if let Some(mut battery) = read_supply(&entry.path()) {
            battery.charging |= charger;
            return Some(battery);
        }
    }
    None
}

fn read_supply(folder: &Path) -> Option<Battery> {
    let kind = read_trim(&folder.join("type"))?;
    if kind != "Battery" {
        return None;
    }
    // A wireless mouse also publishes type Battery, with scope Device.
    if read_trim(&folder.join("scope")).as_deref() == Some("Device") {
        return None;
    }
    let percent = percent(folder)?;
    let status = read_trim(&folder.join("status")).unwrap_or_default();
    Some(Battery {
        percent,
        charging: status == "Charging" || status == "Full",
    })
}

fn charger_online(folder: &Path) -> bool {
    let Ok(entries) = fs::read_dir(folder) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(kind) = read_trim(&path.join("type")) else {
            continue;
        };
        if kind != "Mains" && kind != "USB" {
            continue;
        }
        if read_trim(&path.join("online")).as_deref() == Some("1") {
            return true;
        }
    }
    false
}

fn percent(folder: &Path) -> Option<u8> {
    let capacity = read_trim(&folder.join("capacity")).and_then(|value| value.parse::<u8>().ok());
    let charge = charge_percent(folder);
    let voltage = voltage_percent(folder);

    if let Some(capacity) = capacity {
        // A stuck fuel gauge reports 0% while the voltage is still above empty.
        if capacity == 0 && charge.unwrap_or(0) == 0 {
            if let Some(voltage) = voltage {
                if voltage > 0 {
                    return Some(voltage);
                }
            }
        }
        return Some(capacity.min(100));
    }
    charge.or(voltage)
}

fn charge_percent(folder: &Path) -> Option<u8> {
    let now = number(&folder.join("charge_now")).or_else(|| number(&folder.join("energy_now")))?;
    let full =
        number(&folder.join("charge_full")).or_else(|| number(&folder.join("energy_full")))?;
    if full == 0 {
        return None;
    }
    Some(((now * 100) / full).min(100) as u8)
}

fn voltage_percent(folder: &Path) -> Option<u8> {
    let voltage =
        number(&folder.join("voltage_now")).or_else(|| number(&folder.join("voltage_avg")))?;
    let min = number(&folder.join("voltage_min_design")).unwrap_or(DEFAULT_MIN_UV);
    let max = number(&folder.join("voltage_max_design")).unwrap_or(DEFAULT_MAX_UV);
    if max <= min {
        return None;
    }
    if voltage <= min {
        return Some(0);
    }
    if voltage >= max {
        return Some(100);
    }
    Some((((voltage - min) * 100) / (max - min)) as u8)
}

fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|text| text.trim().to_string())
}

fn number(path: &Path) -> Option<u64> {
    read_trim(path)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn folder() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("player-battery-{stamp}"));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn write(folder: &Path, name: &str, value: &str) {
        fs::write(folder.join(name), value).unwrap();
    }

    #[test]
    fn reads_the_battery_and_ignores_the_usb_supply() {
        let root = folder();
        let usb = root.join("usb");
        let battery = root.join("battery");
        fs::create_dir_all(&usb).unwrap();
        fs::create_dir_all(&battery).unwrap();
        write(&usb, "type", "USB\n");
        write(&usb, "online", "1\n");
        let mouse = root.join("mouse");
        fs::create_dir_all(&mouse).unwrap();
        write(&mouse, "type", "Battery\n");
        write(&mouse, "scope", "Device\n");
        write(&mouse, "capacity", "10\n");
        write(&battery, "type", "Battery\n");
        write(&battery, "capacity", "73\n");
        write(&battery, "status", "Charging\n");

        assert_eq!(
            read_from(&root),
            Some(Battery {
                percent: 73,
                charging: true,
            })
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn capacity_can_come_from_charge_counters() {
        let root = folder();
        let battery = root.join("battery");
        fs::create_dir_all(&battery).unwrap();
        write(&battery, "type", "Battery\n");
        write(&battery, "charge_now", "1500\n");
        write(&battery, "charge_full", "3000\n");
        write(&battery, "status", "Discharging\n");

        assert_eq!(
            read_from(&root),
            Some(Battery {
                percent: 50,
                charging: false,
            })
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_stuck_zero_capacity_falls_back_to_voltage() {
        let root = folder();
        let battery = root.join("battery");
        fs::create_dir_all(&battery).unwrap();
        write(&battery, "type", "Battery\n");
        write(&battery, "capacity", "0\n");
        write(&battery, "charge_now", "0\n");
        write(&battery, "charge_full", "3000000\n");
        write(&battery, "voltage_avg", "3800000\n");
        write(&battery, "voltage_min_design", "3500000\n");
        write(&battery, "voltage_max_design", "4100000\n");
        write(&battery, "status", "Discharging\n");

        assert_eq!(
            read_from(&root),
            Some(Battery {
                percent: 50,
                charging: false,
            })
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_mains_charger_marks_the_battery_as_charging() {
        let root = folder();
        let mains = root.join("mains");
        let battery = root.join("battery");
        fs::create_dir_all(&mains).unwrap();
        fs::create_dir_all(&battery).unwrap();
        write(&mains, "type", "Mains\n");
        write(&mains, "online", "1\n");
        write(&battery, "type", "Battery\n");
        write(&battery, "capacity", "40\n");
        write(&battery, "status", "Discharging\n");

        assert_eq!(
            read_from(&root),
            Some(Battery {
                percent: 40,
                charging: true,
            })
        );
        let _ = fs::remove_dir_all(root);
    }
}
