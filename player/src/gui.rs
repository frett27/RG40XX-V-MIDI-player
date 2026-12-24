//! Display, drawn by the GPU: OpenGL ES through KMS/DRM on the console, a
//! window on the laptop. This runs in the main thread and only draws.

use std::error::Error;
use std::ffi::{c_char, c_void, CStr};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use slint::platform::Key;
use slint::{ComponentHandle, GraphicsAPI, Model, ModelRc, RenderingState, VecModel};

use crate::app::{pad_key, App, Event, Screen, Setting, View, PADS};
use crate::buttons::{self, Button};
use crate::message::note_name;
use crate::sound;

slint::include_modules!();

/// Lines of the file list.
const FILE_ROWS: usize = 8;
/// First and last keys of the piano, A0 and C8.
const PIANO: std::ops::RangeInclusive<u8> = 21..=108;
/// Created after the first image. On the console, the other services wait for it
/// (`player-first.service`).
const DRAWN_FILE: &str = "/run/player-drawn";
/// The sound does not wait longer for a display that draws nothing.
const DISPLAY_TIMEOUT: Duration = Duration::from_secs(10);

pub fn run(
    soundfont: String,
    audio: String,
    gain: f32,
    files: PathBuf,
) -> Result<(), Box<dyn Error>> {
    #[cfg(muos)]
    crate::fbdev::install()?;
    let window = MainWindow::new()?;
    window.set_ports(empty_model());
    window.set_log(empty_model());
    window.set_files(empty_model());
    window.set_white_keys(empty_model());
    window.set_black_keys(empty_model());
    window.set_pads(empty_model());
    let (drawn, is_drawn) = mpsc::channel();
    watch_rendering(&window, drawn)?;

    let (events, received) = mpsc::channel();

    let (commands, to_play) = mpsc::channel();
    let sound_events = events.clone();
    thread::spawn(move || {
        // The SoundFont is large and the card is slow: read at the same time,
        // it would delay the first image by several seconds.
        let _ = is_drawn.recv_timeout(DISPLAY_TIMEOUT);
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
    forward_keyboard(&window, events.clone());

    // A shutdown or an update stops us with a signal: the device must not keep
    // a note.
    let mut signals = Signals::new([SIGHUP, SIGINT, SIGTERM])?;
    let quit = events.clone();
    thread::spawn(move || {
        for _ in signals.forever() {
            let _ = quit.send(Event::Quit);
        }
    });

    let app = App::new(commands, events.clone(), files);
    let publish = publisher(&window);
    let app = thread::spawn(move || {
        app.run(&received, publish);
        let _ = slint::quit_event_loop();
    });

    let result = window.run();
    // The window was closed, or the display failed: `app` still has to finish.
    let _ = events.send(Event::Quit);
    let _ = app.join();
    Ok(result?)
}

/// Hand a `View` to the display thread. When the display is late, it skips the
/// views in between and draws the last one.
fn publisher(window: &MainWindow) -> impl Fn(View) {
    let window = window.as_weak();
    let latest = Arc::new(Mutex::new(None));
    move |view| {
        let is_scheduled = latest.lock().unwrap().replace(view).is_some();
        if is_scheduled {
            return;
        }
        let to_draw = latest.clone();
        let scheduled = window.upgrade_in_event_loop(move |window| {
            let view = to_draw.lock().unwrap().take();
            if let Some(view) = view {
                draw(&window, &view);
            }
        });
        if scheduled.is_err() {
            latest.lock().unwrap().take();
        }
    }
}

fn draw(window: &MainWindow, view: &View) {
    window.set_screen(match view.screen {
        Screen::Devices => 0,
        Screen::Monitor => 1,
        Screen::Play => 2,
        Screen::Files => 3,
        Screen::Settings => 4,
    });
    window.set_cursor(view.cursor as i32);
    window.set_octave(view.octave.into());
    window.set_channel(i32::from(view.channel) + 1);
    window.set_velocity(view.velocity.into());
    window.set_setting(match view.setting {
        Setting::Channel => 0,
        Setting::Velocity => 1,
    });
    window.set_volume(view.volume.into());
    window.set_muted(view.muted);

    let (status, warning) = match (&view.error, &view.sound) {
        (Some(error), _) => (error.clone(), true),
        (None, sound::State::Failed(error)) => (format!("No sound: {error}"), true),
        (None, sound::State::Loading) => ("Loading the sounds".into(), false),
        (None, sound::State::Ready) => (String::new(), false),
    };
    window.set_status(status.into());
    window.set_warning(warning);

    update(
        &window.get_ports(),
        view.devices.iter().map(|device| PortRow {
            name: device.name.as_str().into(),
            direction: match (device.has_input, device.has_output) {
                (true, true) => "in + out",
                (true, false) => "in",
                _ => "out",
            }
            .into(),
            connected: view.connected.as_ref() == Some(&device.id),
        }),
    );
    draw_files(window, view);
    update(
        &window.get_log(),
        view.log.iter().map(|line| LogRow {
            channel: line.channel.map_or(0, |channel| i32::from(channel) + 1),
            kind: line.kind.into(),
            detail: line.detail.as_str().into(),
        }),
    );
    update(
        &window.get_pads(),
        PADS.iter().map(|(button, label, _)| Pad {
            button: (*label).into(),
            note: pad_key(*button, view.octave)
                .map(note_name)
                .unwrap_or_default()
                .into(),
            down: view.held.iter().any(|(held, _)| held == button),
        }),
    );

    let mut white = Vec::new();
    let mut black = Vec::new();
    for key in PIANO {
        // The lowest channel that holds the key gives its colour.
        let channels = view.notes[usize::from(key)];
        let channel = if channels == 0 {
            0
        } else {
            channels.trailing_zeros() as i32 + 1
        };
        if matches!(key % 12, 1 | 3 | 6 | 8 | 10) {
            black.push(BlackKey {
                position: white.len() as i32,
                channel,
            });
        } else {
            white.push(channel);
        }
    }
    update(&window.get_white_keys(), white.into_iter());
    update(&window.get_black_keys(), black.into_iter());
}

fn draw_files(window: &MainWindow, view: &View) {
    // The cursor stays in the middle, except near the ends of the list.
    let first = view
        .file_cursor
        .saturating_sub(FILE_ROWS / 2)
        .min(view.files.len().saturating_sub(FILE_ROWS));
    let song = view.song.as_ref();
    update(
        &window.get_files(),
        view.files
            .iter()
            .skip(first)
            .take(FILE_ROWS)
            .map(|entry| FileRow {
                name: entry.name.as_str().into(),
                is_folder: entry.is_folder,
                playing: song.is_some_and(|song| song.path == entry.path),
            }),
    );
    window.set_file_cursor((view.file_cursor - first) as i32);
    window.set_folder(view.folder_name.as_str().into());
    window.set_file_position(if view.files.is_empty() {
        "empty".into()
    } else {
        format!("{} / {}", view.file_cursor + 1, view.files.len()).into()
    });
    window.set_tempo(view.tempo.into());
    window.set_song(song.map_or(Song::default(), |song| Song {
        name: song.name.as_str().into(),
        paused: song.is_paused,
        progress: song.position.as_secs_f32() / song.length.as_secs_f32().max(1.0),
        time: format!("{} / {}", minutes(song.position), minutes(song.length)).into(),
    }));
}

fn minutes(time: Duration) -> String {
    format!("{}:{:02}", time.as_secs() / 60, time.as_secs() % 60)
}

fn empty_model<T: Clone + 'static>() -> ModelRc<T> {
    Rc::new(VecModel::<T>::default()).into()
}

/// Change only the rows that differ, so that only they are drawn again.
fn update<T: Clone + PartialEq + 'static>(model: &ModelRc<T>, rows: impl Iterator<Item = T>) {
    let model = model
        .as_any()
        .downcast_ref::<VecModel<T>>()
        .expect("every model is made by empty_model");
    let mut count = 0;
    for (index, row) in rows.enumerate() {
        match model.row_data(index) {
            Some(current) if current == row => {}
            Some(_) => model.set_row_data(index, row),
            None => model.push(row),
        }
        count = index + 1;
    }
    while model.row_count() > count {
        model.remove(model.row_count() - 1);
    }
}

/// Print and show which GPU draws. Mesa can fall back to the processor without
/// an error, for example when the `panfrost` driver is not loaded.
///
/// `drawn` gets a message after the first image.
fn watch_rendering(window: &MainWindow, drawn: Sender<()>) -> Result<(), Box<dyn Error>> {
    let weak = window.as_weak();
    let mut drawn = Some(drawn);
    window.window().set_rendering_notifier(move |state, api| {
        if let RenderingState::AfterRendering = state {
            if let Some(drawn) = drawn.take() {
                println!("First image");
                let _ = drawn.send(());
                // Only root can, as on the console.
                let _ = std::fs::write(DRAWN_FILE, "");
            }
        }
        let (RenderingState::RenderingSetup, GraphicsAPI::NativeOpenGL { get_proc_address }) =
            (state, api)
        else {
            return;
        };
        let name = gl_renderer(get_proc_address).unwrap_or_else(|| "unknown".into());
        let is_software = ["llvmpipe", "softpipe", "swrast"]
            .iter()
            .any(|software| name.contains(software));
        let text = if is_software {
            format!("GPU: none, drawn by the processor ({name})")
        } else {
            format!("GPU: {name}")
        };
        println!("{text}");
        // Not during the rendering itself.
        let weak = weak.clone();
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            if let Some(window) = weak.upgrade() {
                window.set_gpu(text.into());
            }
        });
    })?;
    Ok(())
}

fn gl_renderer(get_proc_address: &dyn Fn(&CStr) -> *const c_void) -> Option<String> {
    const GL_RENDERER: u32 = 0x1f01;
    type GetString = unsafe extern "C" fn(u32) -> *const c_char;

    let address = get_proc_address(c"glGetString");
    if address.is_null() {
        return None;
    }
    // Safety: this is the signature of glGetString, and Slint calls us with its
    // OpenGL context active. The string belongs to the driver and is copied.
    unsafe {
        let get_string = std::mem::transmute::<*const c_void, GetString>(address);
        let name = get_string(GL_RENDERER);
        (!name.is_null()).then(|| CStr::from_ptr(name).to_string_lossy().into_owned())
    }
}

/// On the laptop, the keyboard replaces the buttons of the console.
fn forward_keyboard(window: &MainWindow, events: Sender<Event>) {
    window.on_key(move |text, down| {
        let button = text.chars().next().and_then(keyboard_button);
        if let Some(button) = button {
            let _ = events.send(Event::Button(button, down));
        }
    });
}

fn keyboard_button(key: char) -> Option<Button> {
    let arrows = [
        (Key::UpArrow, Button::Up),
        (Key::DownArrow, Button::Down),
        (Key::LeftArrow, Button::Left),
        (Key::RightArrow, Button::Right),
        (Key::Tab, Button::Select),
        (Key::Escape, Button::Menu),
        (Key::Return, Button::A),
    ];
    if let Some((_, button)) = arrows
        .into_iter()
        .find(|(arrow, _)| char::from(*arrow) == key)
    {
        return Some(button);
    }
    Some(match key.to_ascii_lowercase() {
        'i' => Button::X,
        'j' => Button::Y,
        'k' => Button::B,
        'l' => Button::A,
        'q' => Button::L1,
        'e' => Button::R1,
        '1' => Button::L2,
        '3' => Button::R2,
        ' ' => Button::Start,
        '+' | '=' => Button::VolumeUp,
        '-' => Button::VolumeDown,
        _ => return None,
    })
}
