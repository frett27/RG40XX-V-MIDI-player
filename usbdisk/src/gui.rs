//! Display, drawn by the GPU: the whole screen on the console, a window on the
//! laptop.

use std::error::Error;
use std::io;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use egui::{Context, Ui, ViewportCommand};
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;

use crate::app::{App, Event, View};
use crate::buttons;
use crate::screens;
use crate::volume;

/// Created after the first image. On the console, the other services wait for it
/// (`player-first.service`).
const DRAWN_FILE: &str = "/run/player-drawn";

pub struct Options {
    pub files: std::path::PathBuf,
}

pub fn run(options: Options) -> Result<(), Box<dyn Error>> {
    #[cfg(not(target_arch = "aarch64"))]
    if window::has_desktop() {
        return window::run(options);
    }

    let display = egui_mali::Display::open(&egui_mali::Options {
        output: std::env::var("PLAYER_OUTPUT").ok(),
        background: screens::BACKGROUND,
        ..Default::default()
    })?;
    let mut gui = Gui::start(display.context(), options)?;
    display.run(|ui| gui.draw(ui))?;
    Ok(())
}

struct Gui {
    latest: Arc<Mutex<Option<View>>>,
    view: Option<View>,
    is_first_drawn: bool,
    wrote_drawn: bool,
    events: Sender<Event>,
    app: Option<JoinHandle<()>>,
}

impl Gui {
    fn start(context: &Context, options: Options) -> io::Result<Self> {
        screens::set_fonts(context);
        let console = volume::on_console();
        if console {
            if !volume::waits_for_vbus() || volume::link() == volume::Link::Connected {
                volume::prepare_console()?;
            } else {
                // Keep the disk mounted for the Files screen until a cable
                // brings VBUS. The gadget is started only then: otherwise the
                // UDC never leaves "not attached", and a later plug is missed.
                let _ = volume::stop_gadget();
                volume::remount_local()?;
            }
        }

        let (events, received) = mpsc::channel();
        let button_events = events.clone();
        let devices = buttons::watch(move |button, down| {
            let _ = button_events.send(Event::Button(button, down));
        });
        println!(
            "Buttons: {}",
            if devices.is_empty() {
                "none".into()
            } else {
                devices.join(", ")
            }
        );

        let mut signals = Signals::new([SIGHUP, SIGINT, SIGTERM])?;
        let quit = events.clone();
        thread::spawn(move || {
            for _ in signals.forever() {
                let _ = quit.send(Event::Quit);
            }
        });

        let app = App::new(options.files, console);
        let latest = Arc::new(Mutex::new(None));
        let to_draw = latest.clone();
        let context = context.clone();
        let app = thread::spawn(move || {
            app.run(&received, |view| {
                *to_draw.lock().unwrap() = Some(view);
                context.request_repaint();
            });
            context.send_viewport_cmd(ViewportCommand::Close);
        });

        Ok(Self {
            latest,
            view: None,
            is_first_drawn: false,
            wrote_drawn: false,
            events,
            app: Some(app),
        })
    }

    fn draw(&mut self, ui: &mut Ui) {
        if let Some(view) = self.latest.lock().unwrap().take() {
            self.view = Some(view);
        }
        if let Some(view) = &self.view {
            screens::draw(ui.painter(), view);
            if !self.is_first_drawn {
                // The next call comes once this image is on the screen.
                self.is_first_drawn = true;
                ui.ctx().request_repaint();
            } else if !self.wrote_drawn {
                println!("First image");
                let _ = std::fs::write(DRAWN_FILE, "");
                self.wrote_drawn = true;
            }
        }
    }
}

impl Drop for Gui {
    fn drop(&mut self) {
        let _ = self.events.send(Event::Quit);
        if let Some(app) = self.app.take() {
            let _ = app.join();
        }
    }
}

#[cfg(not(target_arch = "aarch64"))]
mod window {
    use std::error::Error;

    use eframe::glow::{HasContext, RENDERER};
    use egui::{Key, Ui, ViewportBuilder};

    use super::{Gui, Options};
    use crate::app::Event;
    use crate::buttons::Button;
    use crate::screens;

    pub fn has_desktop() -> bool {
        ["WAYLAND_DISPLAY", "DISPLAY"]
            .iter()
            .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
    }

    pub fn run(options: Options) -> Result<(), Box<dyn Error>> {
        let native = eframe::NativeOptions {
            viewport: ViewportBuilder::default()
                .with_inner_size([screens::WIDTH, screens::HEIGHT])
                .with_resizable(false),
            ..Default::default()
        };
        eframe::run_native(
            "RG40XX V MIDI disk",
            native,
            Box::new(|creation| {
                let gl = creation.gl.as_ref().ok_or("no OpenGL")?;
                let _gpu = unsafe { gl.get_parameter_string(RENDERER) };
                let gui = Gui::start(&creation.egui_ctx, options)?;
                Ok(Box::new(Window(gui)))
            }),
        )?;
        Ok(())
    }

    struct Window(Gui);

    impl eframe::App for Window {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let keys: Vec<_> = ui.input(|input| {
                let keys = input.events.iter().filter_map(|event| match event {
                    egui::Event::Key {
                        key,
                        pressed,
                        repeat: false,
                        ..
                    } => Some((button(*key)?, *pressed)),
                    _ => None,
                });
                keys.collect()
            });
            for (button, down) in keys {
                let _ = self.0.events.send(Event::Button(button, down));
            }
            self.0.draw(ui);
        }
    }

    fn button(key: Key) -> Option<Button> {
        Some(match key {
            Key::ArrowUp => Button::Up,
            Key::ArrowDown => Button::Down,
            Key::ArrowLeft => Button::Left,
            Key::ArrowRight => Button::Right,
            Key::Tab => Button::Select,
            Key::Escape => Button::Menu,
            Key::Enter | Key::L => Button::A,
            Key::K => Button::B,
            Key::I => Button::X,
            Key::Q => Button::L1,
            Key::E => Button::R1,
            Key::Space => Button::Start,
            _ => return None,
        })
    }
}
