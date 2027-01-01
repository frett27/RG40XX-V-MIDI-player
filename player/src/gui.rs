//! Display, drawn by the GPU: the whole screen on the console, a window on the
//! laptop. This runs in the main thread and only draws, see `screens.rs`.

use std::error::Error;
use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use egui::{Context, Ui, ViewportCommand};
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;

use crate::app::{App, Event, View};
use crate::buttons;
use crate::console::Console;
use crate::screens;
use crate::sound;

/// Created after the first image. On the console, the other services wait for it
/// (`player-first.service`).
const DRAWN_FILE: &str = "/run/player-drawn";
/// The sound does not wait longer for a display that draws nothing.
const DISPLAY_TIMEOUT: Duration = Duration::from_secs(10);

pub struct Options {
    pub soundfont: String,
    pub audio: String,
    pub gain: f32,
    /// Folder of the MIDI files.
    pub files: PathBuf,
}

pub fn run(options: Options) -> Result<(), Box<dyn Error>> {
    #[cfg(not(target_arch = "aarch64"))]
    if window::has_desktop() {
        return window::run(options);
    }

    let display = egui_mali::Display::open(&egui_mali::Options {
        // For a console with a television plugged in.
        output: std::env::var("PLAYER_OUTPUT").ok(),
        background: screens::BACKGROUND,
        ..Default::default()
    })?;
    let mut gui = Gui::start(display.context(), display.gpu(), options)?;
    display.run(|ui| gui.draw(ui))?;
    Ok(())
}

/// The application, running in its threads, and what the display needs. When
/// dropped, it waits for the application to release the notes of the device.
struct Gui {
    /// The last view of the application, until the display takes it.
    latest: Arc<Mutex<Option<View>>>,
    view: Option<View>,
    gpu: String,
    /// Used once, after the first image.
    drawn: Option<Sender<()>>,
    is_first_drawn: bool,
    events: Sender<Event>,
    app: Option<JoinHandle<()>>,
}

impl Gui {
    fn start(context: &Context, gpu: &str, options: Options) -> io::Result<Self> {
        screens::set_fonts(context);
        let gpu = describe_gpu(gpu);
        println!("{gpu}");

        let (events, received) = mpsc::channel();
        let (commands, to_play) = mpsc::channel();
        let (drawn, is_drawn) = mpsc::channel();
        let sound_events = events.clone();
        thread::spawn(move || {
            // The SoundFont is large and the card is slow: read at the same
            // time, it would delay the first image by several seconds.
            let _ = is_drawn.recv_timeout(DISPLAY_TIMEOUT);
            let Options {
                soundfont,
                audio,
                gain,
                ..
            } = options;
            sound::run(&soundfont, &audio, gain, &to_play, |state| {
                let _ = sound_events.send(Event::Sound(state));
            });
        });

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

        // A shutdown or an update stops us with a signal: the device must not
        // keep a note.
        let mut signals = Signals::new([SIGHUP, SIGINT, SIGTERM])?;
        let quit = events.clone();
        thread::spawn(move || {
            for _ in signals.forever() {
                let _ = quit.send(Event::Quit);
            }
        });

        let mut app = App::new(commands, events.clone(), options.files);
        if let Some(console) = Console::find() {
            app = app.on_console(console);
        }
        let latest = Arc::new(Mutex::new(None));
        let to_draw = latest.clone();
        let context = context.clone();
        let app = thread::spawn(move || {
            // A late display skips the views in between and draws the last one.
            app.run(&received, |view| {
                *to_draw.lock().unwrap() = Some(view);
                context.request_repaint();
            });
            context.send_viewport_cmd(ViewportCommand::Close);
        });

        Ok(Self {
            latest,
            view: None,
            gpu,
            drawn: Some(drawn),
            is_first_drawn: false,
            events,
            app: Some(app),
        })
    }

    fn draw(&mut self, ui: &mut Ui) {
        if self.is_first_drawn {
            if let Some(drawn) = self.drawn.take() {
                println!("First image");
                let _ = drawn.send(());
                // Only root can, as on the console.
                let _ = std::fs::write(DRAWN_FILE, "");
            }
        }
        if let Some(view) = self.latest.lock().unwrap().take() {
            self.view = Some(view);
        }
        if let Some(view) = &self.view {
            screens::draw(ui.painter(), view, &self.gpu);
            if !self.is_first_drawn {
                // The next call comes once this image is on the screen.
                self.is_first_drawn = true;
                ui.ctx().request_repaint();
            }
        }
    }
}

impl Drop for Gui {
    fn drop(&mut self) {
        // The window was closed, or the display failed.
        let _ = self.events.send(Event::Quit);
        if let Some(app) = self.app.take() {
            let _ = app.join();
        }
    }
}

/// Mesa can fall back to the processor without an error, for example when the
/// `panfrost` driver is not loaded.
fn describe_gpu(name: &str) -> String {
    let is_software = ["llvmpipe", "softpipe", "swrast"]
        .iter()
        .any(|software| name.contains(software));
    if is_software {
        format!("GPU: none, drawn by the processor ({name})")
    } else {
        format!("GPU: {name}")
    }
}

/// On the laptop, a window, and the keyboard replaces the buttons.
#[cfg(not(target_arch = "aarch64"))]
mod window {
    use std::error::Error;

    use eframe::glow::{HasContext, RENDERER};
    use egui::{Key, Ui, ViewportBuilder};

    use super::{Gui, Options};
    use crate::app::Event;
    use crate::buttons::Button;
    use crate::screens;

    /// If not, the laptop draws like the console: on the whole screen.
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
            "RG40XX V MIDI player",
            native,
            Box::new(|creation| {
                let gl = creation.gl.as_ref().ok_or("no OpenGL")?;
                // Safety: eframe calls us with its OpenGL context active.
                let gpu = unsafe { gl.get_parameter_string(RENDERER) };
                let gui = Gui::start(&creation.egui_ctx, &gpu, options)?;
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
            Key::I => Button::X,
            Key::J => Button::Y,
            Key::K => Button::B,
            Key::Q => Button::L1,
            Key::E => Button::R1,
            Key::Num1 => Button::L2,
            Key::Num3 => Button::R2,
            Key::Space => Button::Start,
            Key::Plus | Key::Equals => Button::VolumeUp,
            Key::Minus => Button::VolumeDown,
            _ => return None,
        })
    }
}
