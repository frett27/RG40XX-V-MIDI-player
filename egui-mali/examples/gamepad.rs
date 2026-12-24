//! A menu used with the buttons of a gamepad or of a console: the D-pad moves,
//! A presses. Start quits.
//!
//! Run it from a text console, not from a desktop: `cargo run --example gamepad`

use std::thread;

use egui::{Key, Modifiers, ViewportCommand};
use evdev::{Device, EventSummary, KeyCode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let display = egui_mali::Display::open(&egui_mali::Options::default())?;
    let [width, height] = display.size();
    let gpu = display.gpu().to_string();
    println!("{width} x {height}, drawn by {gpu}");

    for (_, device) in evdev::enumerate() {
        let is_gamepad = device
            .supported_keys()
            .is_some_and(|keys| keys.contains(KeyCode::BTN_SOUTH));
        if is_gamepad {
            let events = display.events();
            let context = display.context().clone();
            thread::spawn(move || read(device, &events, &context));
        }
    }

    let mut count = 0;
    display.run(move |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui.heading(format!("{width} x {height}, drawn by {gpu}"));
            ui.add_space(20.0);
            if ui.button("One more").clicked() {
                count += 1;
            }
            if ui.button("One less").clicked() {
                count -= 1;
            }
            ui.label(format!("{count}"));
            ui.spinner(); // always moving: shows the speed of the display
            if ui.button("Quit").clicked() {
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            }
        });
    })?;
    Ok(())
}

/// Give the buttons to egui as the keys that move the focus.
fn read(mut device: Device, events: &egui_mali::Events, context: &egui::Context) {
    while let Ok(received) = device.fetch_events() {
        for event in received {
            let EventSummary::Key(_, code, value) = event.destructure() else {
                continue;
            };
            let key = match code {
                KeyCode::BTN_DPAD_UP => Key::ArrowUp,
                KeyCode::BTN_DPAD_DOWN => Key::ArrowDown,
                KeyCode::BTN_EAST => Key::Enter,
                KeyCode::BTN_START => {
                    context.send_viewport_cmd(ViewportCommand::Close);
                    continue;
                }
                _ => continue,
            };
            events.send(egui::Event::Key {
                key,
                physical_key: None,
                pressed: value != 0,
                repeat: value == 2,
                modifiers: Modifiers::NONE,
            });
        }
    }
}
