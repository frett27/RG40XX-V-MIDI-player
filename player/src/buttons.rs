//! Buttons of the console, through the Linux input devices.
//!
//! The codes are those of the console's device tree. The gamepad and the
//! volume keys are two separate devices.

use std::thread;

use evdev::{Device, EventSummary, KeyCode};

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
    Menu,
    VolumeUp,
    VolumeDown,
}

/// Call `on_button` for each press (`true`) and release (`false`), from one
/// thread per device. Returns the names of the devices found.
pub fn watch(on_button: impl Fn(Button, bool) + Clone + Send + 'static) -> Vec<String> {
    let mut names = Vec::new();
    for (_, mut device) in evdev::enumerate() {
        let is_ours = device.supported_keys().is_some_and(|keys| {
            keys.contains(KeyCode::BTN_SOUTH) || keys.contains(KeyCode::KEY_VOLUMEUP)
        });
        if !is_ours {
            continue;
        }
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
            let EventSummary::Key(_, code, value) = event.destructure() else {
                continue;
            };
            let Some(button) = button(code) else {
                continue;
            };
            // 2 is the automatic repeat of a held key, useful for the volume only.
            let is_volume = matches!(button, Button::VolumeUp | Button::VolumeDown);
            if value != 2 || is_volume {
                on_button(button, value != 0);
            }
        }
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
        KeyCode::BTN_MODE => Button::Menu,
        KeyCode::KEY_VOLUMEUP => Button::VolumeUp,
        KeyCode::KEY_VOLUMEDOWN => Button::VolumeDown,
        _ => return None,
    })
}
