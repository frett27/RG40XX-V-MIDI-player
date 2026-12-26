//! Buttons of the console, through the Linux input devices.
//!
//! The codes are those of the console's device tree. The gamepad and the
//! volume keys are two separate devices.

use std::thread;

use evdev::{AbsoluteAxisCode, Device, EventSummary, KeyCode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    X,
    Y,
    L1,
    L2,
    R1,
    R2,
    Select,
    Start,
    Menu,
    VolumeUp,
    VolumeDown,
}

/// Call `on_button` for each press (`true`) and release (`false`), from one
/// thread per device. Returns the names of the devices found.
pub fn watch(on_button: impl Fn(Button, bool) + Clone + Send + 'static) -> Vec<String> {
    let is_ours = |device: &Device| {
        device.supported_keys().is_some_and(|keys| {
            keys.contains(KeyCode::BTN_SOUTH) || keys.contains(KeyCode::KEY_VOLUMEUP)
        })
    };
    let devices: Vec<Device> = evdev::enumerate()
        .map(|(_, device)| device)
        .filter(is_ours)
        .collect();

    let mut names = Vec::new();
    for mut device in devices {
        names.push(device.name().unwrap_or("unnamed").to_string());
        let on_button = on_button.clone();
        thread::spawn(move || read(&mut device, &on_button));
    }
    names
}

fn read(device: &mut Device, on_button: &impl Fn(Button, bool)) {
    loop {
        let events = match device.fetch_events() {
            Ok(events) => events,
            Err(error) => {
                eprintln!("Buttons stopped: {error}");
                return;
            }
        };
        for event in events {
            let (code, value) = match event.destructure() {
                EventSummary::Key(_, code, value) => (code, value),
                EventSummary::AbsoluteAxis(_, axis, value) => {
                    if let Some((low, high)) = hat(axis) {
                        on_button(low, value < 0);
                        on_button(high, value > 0);
                    }
                    continue;
                }
                _ => continue,
            };
            let Some(button) = button(code) else {
                continue;
            };
            if value != 2 {
                on_button(button, value != 0);
            }
        }
    }
}

fn hat(axis: AbsoluteAxisCode) -> Option<(Button, Button)> {
    match axis {
        AbsoluteAxisCode::ABS_HAT0X => Some((Button::Left, Button::Right)),
        AbsoluteAxisCode::ABS_HAT0Y => Some((Button::Up, Button::Down)),
        _ => None,
    }
}

fn button(code: KeyCode) -> Option<Button> {
    Some(match code {
        KeyCode::BTN_DPAD_UP => Button::Up,
        KeyCode::BTN_DPAD_DOWN => Button::Down,
        KeyCode::BTN_DPAD_LEFT => Button::Left,
        KeyCode::BTN_DPAD_RIGHT => Button::Right,
        KeyCode::BTN_EAST => Button::A,
        KeyCode::BTN_SOUTH => Button::B,
        KeyCode::BTN_NORTH => Button::X,
        KeyCode::BTN_WEST => Button::Y,
        KeyCode::BTN_TL => Button::L1,
        KeyCode::BTN_TL2 => Button::L2,
        KeyCode::BTN_TR => Button::R1,
        KeyCode::BTN_TR2 => Button::R2,
        KeyCode::BTN_SELECT => Button::Select,
        KeyCode::BTN_START => Button::Start,
        KeyCode::BTN_MODE => Button::Menu,
        // linux-r36s publishes Select, Start and FN as F-keys.
        KeyCode::BTN_TRIGGER_HAPPY1 => Button::Select,
        KeyCode::BTN_TRIGGER_HAPPY2 => Button::Start,
        KeyCode::BTN_TRIGGER_HAPPY5 => Button::Menu,
        KeyCode::KEY_VOLUMEUP => Button::VolumeUp,
        KeyCode::KEY_VOLUMEDOWN => Button::VolumeDown,
        _ => return None,
    })
}
