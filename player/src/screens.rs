//! What the 640 x 480 screen of the RG40XX V shows. This only draws the `View`
//! it receives: the logic is in `app.rs`.

use std::sync::Arc;
use std::time::Duration;

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{
    pos2, vec2, Align2, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily,
    FontId, Galley, Painter, Pos2, Rect, Stroke, StrokeKind,
};

use crate::app::{pad_key, PowerOff, Screen, Setting, View, PADS};
use crate::message::note_name;
use crate::sound;
use crate::texts::{texts, Texts};

pub const WIDTH: f32 = 640.0;
pub const HEIGHT: f32 = 480.0;

const HEADER_HEIGHT: f32 = 46.0;
const FOOTER_TOP: f32 = HEIGHT - 30.0;

pub const BACKGROUND: Color32 = Color32::from_rgb(0x11, 0x14, 0x1a);
const PANEL: Color32 = Color32::from_rgb(0x1b, 0x20, 0x29);
const LINE: Color32 = Color32::from_rgb(0x2c, 0x34, 0x42);
const TEXT: Color32 = Color32::from_rgb(0xe8, 0xec, 0xf2);
const DIM: Color32 = Color32::from_rgb(0x8b, 0x95, 0xa5);
const ACCENT: Color32 = Color32::from_rgb(0x35, 0xc2, 0xa5);
const WARNING: Color32 = Color32::from_rgb(0xf0, 0xa0, 0x40);
const WHITE_KEY: Color32 = Color32::from_rgb(0xd9, 0xde, 0xe6);
const BLACK_KEY: Color32 = Color32::from_rgb(0x1a, 0x1d, 0x23);

const BOLD: &str = "bold";

/// Lines of the file list.
const FILE_ROWS: usize = 8;
/// First and last keys of the piano, A0 and C8, and its number of white keys.
const PIANO: std::ops::RangeInclusive<u8> = 21..=108;
const WHITE_KEYS: f32 = 52.0;

/// To call once, before the first drawing.
pub fn set_fonts(context: &Context) {
    let mut fonts = FontDefinitions::empty();
    let files: [(FontFamily, &str, &[u8]); 2] = [
        (
            FontFamily::Proportional,
            "DejaVu Sans",
            include_bytes!("../fonts/DejaVuSans.ttf"),
        ),
        (
            FontFamily::Name(BOLD.into()),
            "DejaVu Sans Bold",
            include_bytes!("../fonts/DejaVuSans-Bold.ttf"),
        ),
    ];
    for (family, name, data) in files {
        let data = Arc::new(FontData::from_static(data));
        fonts.font_data.insert(name.into(), data);
        fonts.families.insert(family, vec![name.into()]);
    }
    // egui wants a font for this family, even if nothing uses it.
    let monospace = vec!["DejaVu Sans".into()];
    fonts.families.insert(FontFamily::Monospace, monospace);
    context.set_fonts(fonts);
}

/// `gpu` is the line that names what draws.
pub fn draw(painter: &Painter, view: &View, gpu: &str) {
    painter.rect_filled(area(0.0, 0.0, WIDTH, HEIGHT), 0, BACKGROUND);
    if let Some(power_off) = view.power_off {
        return draw_power_off(painter, power_off, texts(view.lang));
    }
    draw_header(painter, view);
    match view.screen {
        Screen::Devices => draw_devices(painter, view, gpu),
        Screen::Monitor => draw_monitor(painter, view),
        Screen::Play => draw_play(painter, view),
        Screen::Files => draw_files(painter, view),
        Screen::Settings => draw_settings(painter, view),
    }
    draw_footer(painter, view);
}

/// Alone on the screen: no button has its usual effect.
fn draw_power_off(painter: &Painter, power_off: PowerOff, texts: &Texts) {
    let title = match power_off {
        PowerOff::In(seconds) => texts.turning_off_in.replace("{}", &seconds.to_string()),
        PowerOff::Now => texts.turning_off.into(),
    };
    let center = pos2(WIDTH / 2.0, 200.0);
    let style = bold(34.0, WARNING);
    write(painter, center, Align2::CENTER_CENTER, &title, style);
    if power_off == PowerOff::Now {
        return;
    }
    let lines = [
        (256.0, texts.stay_on, regular(20.0, TEXT)),
        (300.0, texts.idle, regular(14.0, DIM)),
    ];
    for (y, text, style) in lines {
        let center = pos2(WIDTH / 2.0, y);
        write(painter, center, Align2::CENTER_CENTER, text, style);
    }
}

fn draw_header(painter: &Painter, view: &View) {
    let texts = texts(view.lang);
    const MIDDLE: f32 = HEADER_HEIGHT / 2.0;
    painter.rect_filled(area(0.0, 0.0, WIDTH, HEADER_HEIGHT), 0, PANEL);

    // The names have different lengths in each language: share what is left.
    let screens = [
        Screen::Devices,
        Screen::Monitor,
        Screen::Play,
        Screen::Files,
        Screen::Settings,
    ];
    let left = if view.battery.is_some() { 122.0 } else { 50.0 };
    let fit = |size: f32| {
        let width = |title: &str| {
            let galley = layout(painter, title, bold(size, TEXT), f32::INFINITY);
            galley.size().x
        };
        let widths = texts.tabs.map(width);
        let gap = (488.0 - left - widths.iter().sum::<f32>()) / widths.len() as f32;
        (size, widths, gap)
    };
    let (size, widths, gap) = match fit(16.0) {
        (_, _, gap) if gap < 10.0 => fit(15.0),
        fits => fits,
    };
    let mut x = left;
    for ((screen, title), width) in screens.into_iter().zip(texts.tabs).zip(widths) {
        let tab = area(x, 0.0, width + gap, HEADER_HEIGHT);
        x = tab.max.x;
        let is_active = screen == view.screen;
        let style = if is_active {
            bold(size, TEXT)
        } else {
            regular(size, DIM)
        };
        write(painter, tab.center(), Align2::CENTER_CENTER, title, style);
        if is_active {
            let line = tab.with_min_y(tab.max.y - 3.0);
            painter.rect_filled(line.shrink2(vec2(gap / 2.0 - 2.0, 0.0)), 0, ACCENT);
        }
    }
    for (x, name) in [(12.0, "L1"), (490.0, "R1")] {
        let keycap = area(x, MIDDLE - 11.0, 34.0, 22.0);
        painter.rect_filled(keycap, 5, LINE);
        let style = bold(13.0, DIM);
        write(painter, keycap.center(), Align2::CENTER_CENTER, name, style);
    }

    if let Some(battery) = view.battery {
        draw_battery(painter, battery, 50.0, MIDDLE);
    }

    if view.muted {
        let right = pos2(WIDTH - 14.0, MIDDLE);
        let style = bold(15.0, WARNING);
        write(painter, right, Align2::RIGHT_CENTER, texts.muted, style);
    } else {
        for step in 0..10 {
            let bar = area(539.0 + f32::from(step) * 9.0, MIDDLE - 9.0, 6.0, 18.0);
            let color = if step < view.volume { ACCENT } else { LINE };
            painter.rect_filled(bar, 2, color);
        }
    }
}

fn draw_battery(painter: &Painter, battery: crate::battery::Battery, left: f32, middle: f32) {
    let color = if battery.percent <= 15 { WARNING } else { TEXT };
    let body = area(left, middle - 7.0, 22.0, 14.0);
    painter.rect_stroke(body, 2, Stroke::new(1.5, color), StrokeKind::Inside);
    painter.rect_filled(area(body.max.x, middle - 3.0, 3.0, 6.0), 1, color);
    let fill_width = (body.width() - 4.0) * f32::from(battery.percent) / 100.0;
    if fill_width > 0.0 {
        let fill = if battery.charging { ACCENT } else { color };
        painter.rect_filled(
            area(
                body.min.x + 2.0,
                body.min.y + 2.0,
                fill_width,
                body.height() - 4.0,
            ),
            1,
            fill,
        );
    }
    write(
        painter,
        pos2(body.max.x + 6.0, middle),
        Align2::LEFT_CENTER,
        &format!("{}%", battery.percent),
        bold(13.0, color),
    );
}

fn draw_footer(painter: &Painter, view: &View) {
    let texts = texts(view.lang);
    painter.rect_filled(area(0.0, FOOTER_TOP, WIDTH, HEIGHT - FOOTER_TOP), 0, PANEL);
    let middle = (FOOTER_TOP + HEIGHT) / 2.0;
    let hint = match view.screen {
        Screen::Devices => texts.devices_hint,
        Screen::Monitor => texts.monitor_hint,
        Screen::Play => texts.play_hint,
        Screen::Files => texts.files_hint,
        Screen::Settings => texts.settings_hint,
    };
    let left = pos2(14.0, middle);
    let hint = write(painter, left, Align2::LEFT_CENTER, hint, regular(13.0, DIM));

    let (status, color) = match (&view.error, &view.sound) {
        (Some(error), _) => (error.clone(), WARNING),
        (None, sound::State::Failed(error)) => (format!("{}: {error}", texts.no_sound), WARNING),
        (None, sound::State::Loading) => (texts.loading.into(), DIM),
        (None, sound::State::Ready) => return,
    };
    let right = pos2(WIDTH - 14.0, middle);
    let width = right.x - hint.max.x - 12.0;
    let style = regular(13.0, color);
    write_within(painter, right, Align2::RIGHT_CENTER, &status, style, width);
}

fn draw_devices(painter: &Painter, view: &View, gpu: &str) {
    let texts = texts(view.lang);
    if view.devices.is_empty() {
        let lines = [
            (234.0, texts.no_device, regular(24.0, TEXT)),
            (267.0, texts.plug_in, regular(15.0, DIM)),
        ];
        for (y, text, style) in lines {
            let center = pos2(WIDTH / 2.0, y);
            write(painter, center, Align2::CENTER_CENTER, text, style);
        }
    }
    for (index, device) in view.devices.iter().enumerate() {
        let row = draw_row(painter, index, index == view.cursor);
        let mut right = row.right_center();
        if view.connected.as_ref() == Some(&device.id) {
            let style = regular(15.0, ACCENT);
            let written = write(painter, right, Align2::RIGHT_CENTER, texts.connected, style);
            right.x = written.min.x;
        }
        right.x -= 12.0;
        let direction = match (device.has_input, device.has_output) {
            (true, true) => texts.both,
            (true, false) => texts.input,
            _ => texts.output,
        };
        let style = regular(15.0, DIM);
        let direction = write(painter, right, Align2::RIGHT_CENTER, direction, style);
        let width = direction.min.x - 12.0 - row.min.x;
        let (left, style) = (row.left_center(), regular(17.0, TEXT));
        write_within(
            painter,
            left,
            Align2::LEFT_CENTER,
            &device.name,
            style,
            width,
        );
    }

    let bottom = pos2(16.0, FOOTER_TOP - 10.0);
    write(
        painter,
        bottom,
        Align2::LEFT_BOTTOM,
        gpu,
        regular(12.0, DIM),
    );
}

fn draw_settings(painter: &Painter, view: &View) {
    let texts = texts(view.lang);
    let rows = [
        (
            Setting::Channel,
            texts.pad_channel,
            (view.channel + 1).to_string(),
        ),
        (
            Setting::Velocity,
            texts.pad_velocity,
            view.velocity.to_string(),
        ),
        (
            Setting::AutoOff,
            texts.auto_off,
            if view.auto_off { texts.on } else { texts.off }.to_string(),
        ),
        (
            Setting::Language,
            texts.language,
            view.lang.name().to_string(),
        ),
    ];
    for (index, (setting, name, value)) in rows.into_iter().enumerate() {
        let is_active = setting == view.setting;
        let row = draw_row(painter, index, is_active);
        let style = regular(17.0, TEXT);
        write(painter, row.left_center(), Align2::LEFT_CENTER, name, style);
        let style = bold(20.0, if is_active { ACCENT } else { TEXT });
        let right = row.right_center();
        write(painter, right, Align2::RIGHT_CENTER, &value, style);
    }
}

/// A line of the devices or of the settings. Returns the place for its text.
fn draw_row(painter: &Painter, index: usize, is_selected: bool) -> Rect {
    let top = HEADER_HEIGHT + 16.0 + index as f32 * 60.0;
    let row = area(16.0, top, WIDTH - 32.0, 52.0);
    painter.rect(row, 8, PANEL, cursor(is_selected), StrokeKind::Inside);
    row.shrink2(vec2(16.0, 0.0))
}

fn draw_monitor(painter: &Painter, view: &View) {
    let texts = texts(view.lang);
    if view.log.is_empty() {
        let top = pos2(WIDTH / 2.0, HEADER_HEIGHT + 120.0);
        let (text, style) = (texts.waiting, regular(18.0, DIM));
        write(painter, top, Align2::CENTER_TOP, text, style);
    }
    for (index, line) in view.log.iter().enumerate() {
        let middle = HEADER_HEIGHT + 23.0 + index as f32 * 26.0;
        if let Some(channel) = line.channel {
            let badge = area(16.0, middle - 10.0, 30.0, 20.0);
            painter.rect_filled(badge, 4, channel_color(channel, 0.95));
            let (number, style) = ((channel + 1).to_string(), bold(13.0, BACKGROUND));
            write(
                painter,
                badge.center(),
                Align2::CENTER_CENTER,
                &number,
                style,
            );
        }
        for (x, text, color) in [(60.0, line.kind, TEXT), (236.0, &line.detail[..], DIM)] {
            let left = pos2(x, middle);
            write(
                painter,
                left,
                Align2::LEFT_CENTER,
                text,
                regular(15.0, color),
            );
        }
    }
    draw_piano(painter, &view.notes);
}

/// The eight note buttons, placed as on the console.
fn draw_play(painter: &Painter, view: &View) {
    let texts = texts(view.lang);
    const MIDDLE: f32 = HEADER_HEIGHT + 142.0;
    let shifts = [
        vec2(-76.0, 0.0),
        vec2(0.0, 66.0),
        vec2(0.0, -66.0),
        vec2(76.0, 0.0),
    ];
    let [left, down, up, right] = texts.directions;
    let labels = [left, down, up, right, "Y", "B", "X", "A"];
    for (index, (button, _)) in PADS.into_iter().enumerate() {
        let group = pos2(if index < 4 { 160.0 } else { 480.0 }, MIDDLE);
        let center = group + shifts[index % 4];
        let is_down = view.held.iter().any(|(held, _)| *held == button);
        let [fill, border, note_color, label_color] = if is_down {
            [ACCENT, ACCENT, BACKGROUND, BACKGROUND]
        } else {
            [PANEL, LINE, TEXT, DIM]
        };
        painter.circle(center, 37.0, fill, Stroke::new(2.0, border));
        let note = pad_key(button, view.octave)
            .map(note_name)
            .unwrap_or_default();
        let top = center - vec2(0.0, 24.0);
        let style = bold(22.0, note_color);
        write(painter, top, Align2::CENTER_TOP, &note, style);
        let top = center + vec2(0.0, 8.0);
        let style = regular(13.0, label_color);
        write(painter, top, Align2::CENTER_TOP, labels[index], style);
    }

    let lines = [
        (152.0, texts.octave.to_string(), regular(14.0, DIM)),
        (176.0, view.octave.to_string(), bold(34.0, TEXT)),
        (
            224.0,
            format!("{} {}", texts.channel, view.channel + 1),
            regular(14.0, DIM),
        ),
    ];
    for (y, text, style) in lines {
        let top = pos2(WIDTH / 2.0, y);
        write(painter, top, Align2::CENTER_TOP, &text, style);
    }
    draw_piano(painter, &view.notes);
}

/// The 88 keys of a piano. A held key takes the colour of its channel, the
/// lowest one if several hold it.
fn draw_piano(painter: &Painter, notes: &[u16; 128]) {
    let piano = area(8.0, FOOTER_TOP - 94.0, WIDTH - 16.0, 84.0);
    let step = piano.width() / WHITE_KEYS;
    let corners = CornerRadius {
        sw: 2,
        se: 2,
        ..CornerRadius::ZERO
    };
    let holder = |key: u8| match notes[usize::from(key)] {
        0 => None,
        channels => Some(channels.trailing_zeros() as u8),
    };

    let mut black = Vec::new();
    let mut x = piano.min.x;
    for key in PIANO {
        if matches!(key % 12, 1 | 3 | 6 | 8 | 10) {
            black.push((x, key));
            continue;
        }
        let color = holder(key).map_or(WHITE_KEY, |channel| channel_color(channel, 0.95));
        let rect = area(x, piano.min.y, step - 1.0, piano.height());
        painter.rect_filled(rect, corners, color);
        x += step;
    }
    // Over the white ones.
    let size = vec2(step, piano.height()) * 0.62;
    for (x, key) in black {
        let color = holder(key).map_or(BLACK_KEY, |channel| channel_color(channel, 0.76));
        let min = pos2(x - size.x / 2.0 - 0.5, piano.min.y);
        painter.rect_filled(Rect::from_min_size(min, size), corners, color);
    }
}

fn draw_files(painter: &Painter, view: &View) {
    let texts = texts(view.lang);
    let (left, right) = (16.0, WIDTH - 16.0);
    let top = HEADER_HEIGHT + 10.0;
    let style = regular(14.0, DIM);
    let folder = match &view.folder_name[..] {
        "" => texts.midi_files,
        name => name,
    };
    write_within(
        painter,
        pos2(left, top),
        Align2::LEFT_TOP,
        folder,
        style,
        480.0,
    );
    let position = if view.files.is_empty() {
        texts.empty.into()
    } else {
        format!("{} / {}", view.file_cursor + 1, view.files.len())
    };
    write(
        painter,
        pos2(right, top),
        Align2::RIGHT_TOP,
        &position,
        style,
    );

    // The cursor stays in the middle, except near the ends of the list.
    let first = view
        .file_cursor
        .saturating_sub(FILE_ROWS / 2)
        .min(view.files.len().saturating_sub(FILE_ROWS));
    let playing = view.song.as_ref().map(|song| &song.path);
    let entries = view.files.iter().enumerate().skip(first).take(FILE_ROWS);
    for (line, (index, entry)) in entries.enumerate() {
        let top = HEADER_HEIGHT + 34.0 + line as f32 * 35.0;
        let row = area(12.0, top, WIDTH - 24.0, 33.0);
        if index == view.file_cursor {
            painter.rect(row, 6, PANEL, cursor(true), StrokeKind::Inside);
        }
        let color = if playing == Some(&entry.path) {
            ACCENT
        } else {
            TEXT
        };
        let (left, style) = (pos2(24.0, row.center().y), regular(16.0, color));
        let width = row.width() - 44.0;
        write_within(
            painter,
            left,
            Align2::LEFT_CENTER,
            &entry.name,
            style,
            width,
        );
        if entry.is_folder {
            let left = pos2(row.max.x - 24.0, row.center().y);
            write(painter, left, Align2::LEFT_CENTER, ">", regular(16.0, DIM));
        }
    }
    draw_song(painter, view);
}

/// The song being played, under the list of files.
fn draw_song(painter: &Painter, view: &View) {
    let texts = texts(view.lang);
    let panel = area(12.0, FOOTER_TOP - 80.0, WIDTH - 24.0, 72.0);
    painter.rect_filled(panel, 8, PANEL);
    let (left, right) = (panel.min.x + 14.0, panel.max.x - 14.0);

    let mut progress = 0.0;
    let top = pos2(left, panel.min.y + 10.0);
    if let Some(song) = &view.song {
        progress = song.position.as_secs_f32() / song.length.as_secs_f32().max(1.0);
        let style = regular(16.0, TEXT);
        write_within(painter, top, Align2::LEFT_TOP, &song.name, style, 440.0);
        let (time, color) = if song.is_paused {
            (texts.paused.into(), WARNING)
        } else {
            let time = format!("{} / {}", minutes(song.position), minutes(song.length));
            (time, DIM)
        };
        let (top, style) = (pos2(right, panel.min.y + 11.0), regular(14.0, color));
        write(painter, top, Align2::RIGHT_TOP, &time, style);
    } else {
        let style = regular(16.0, DIM);
        write(painter, top, Align2::LEFT_TOP, texts.nothing_playing, style);
    }

    let bar = area(left, panel.min.y + 47.0, 480.0, 6.0);
    painter.rect_filled(bar, 3, LINE);
    let done = bar.width() * progress.clamp(0.0, 1.0);
    painter.rect_filled(bar.with_max_x(bar.min.x + done), 3, ACCENT);

    let color = if view.tempo == 100 { DIM } else { ACCENT };
    let (top, tempo) = (
        pos2(right, panel.min.y + 41.0),
        format!("{} {}%", texts.tempo, view.tempo),
    );
    write(
        painter,
        top,
        Align2::RIGHT_TOP,
        &tempo,
        regular(14.0, color),
    );
}

fn minutes(time: Duration) -> String {
    format!("{}:{:02}", time.as_secs() / 60, time.as_secs() % 60)
}

fn area(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(width, height))
}

/// The border of the selected line.
fn cursor(is_selected: bool) -> Stroke {
    if is_selected {
        Stroke::new(2.0, ACCENT)
    } else {
        Stroke::NONE
    }
}

/// One colour per MIDI channel, 0 to 15, far from those of its neighbours.
fn channel_color(channel: u8, brightness: f32) -> Color32 {
    let hue = (f32::from(channel) * 137.5 + 165.0) / 360.0;
    let rgb = egui::ecolor::rgb_from_hsv((hue.fract(), 0.65, brightness));
    let [red, green, blue] = rgb.map(|level| (level * 255.0).round() as u8);
    Color32::from_rgb(red, green, blue)
}

#[derive(Clone, Copy)]
struct Style {
    size: f32,
    is_bold: bool,
    color: Color32,
}

fn regular(size: f32, color: Color32) -> Style {
    Style {
        size,
        is_bold: false,
        color,
    }
}

fn bold(size: f32, color: Color32) -> Style {
    Style {
        size,
        is_bold: true,
        color,
    }
}

/// `anchor` says which point of the text is at `position`. Returns the place
/// the text takes.
fn write(painter: &Painter, position: Pos2, anchor: Align2, text: &str, style: Style) -> Rect {
    write_within(painter, position, anchor, text, style, f32::INFINITY)
}

/// Like `write`, on one line, cut with "…" at `width`.
fn write_within(
    painter: &Painter,
    position: Pos2,
    anchor: Align2,
    text: &str,
    style: Style,
    width: f32,
) -> Rect {
    let galley = layout(painter, text, style, width);
    let place = anchor.anchor_size(position, galley.size());
    painter.galley(place.min, galley, style.color);
    place
}

fn layout(painter: &Painter, text: &str, style: Style, width: f32) -> Arc<Galley> {
    let family = if style.is_bold {
        FontFamily::Name(BOLD.into())
    } else {
        FontFamily::Proportional
    };
    let format = TextFormat::simple(FontId::new(style.size, family), style.color);
    let mut job = LayoutJob::single_section(text.to_string(), format);
    job.wrap = TextWrapping::truncate_at_width(width);
    painter.layout_job(job)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;
    use crate::app::{App, SongView};
    use crate::files::Entry;
    use crate::midi::Device;

    /// Draw one screen, and return each text with its place.
    fn galleys(view: &View) -> Vec<(Rect, Arc<Galley>)> {
        let context = Context::default();
        set_fonts(&context);
        let input = egui::RawInput {
            screen_rect: Some(area(0.0, 0.0, WIDTH, HEIGHT)),
            ..Default::default()
        };
        let mut output = context.run_ui(input, |ui| draw(ui.painter(), view, "GPU: test"));
        output.textures_delta.clear(); // nothing to paint them on
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => {
                    let place = Rect::from_min_size(text.pos, text.galley.size());
                    Some((place, text.galley.clone()))
                }
                _ => None,
            })
            .collect()
    }

    fn texts(view: &View) -> Vec<(Rect, String)> {
        galleys(view)
            .into_iter()
            .map(|(place, galley)| (place, galley.text().to_string()))
            .collect()
    }

    fn assert_apart(texts: &[(Rect, String)], name: &str) {
        for (index, (place, text)) in texts.iter().enumerate() {
            let is_inside = area(0.0, 0.0, WIDTH, HEIGHT).contains_rect(*place);
            assert!(is_inside, "{name}: {text} at {place}");
            for (other, neighbour) in &texts[index + 1..] {
                let overlap = place.intersect(*other);
                let is_apart = overlap.width() <= 0.0 || overlap.height() <= 0.0;
                assert!(is_apart, "{name}: {text} over {neighbour}");
            }
        }
    }

    /// The translations are complete on every screen: not cut, no overlap.
    #[test]
    fn every_language_fits() {
        let (sound, _) = mpsc::channel();
        let (events, _) = mpsc::channel();
        let empty = App::new(sound, events, "/nonexistent".into()).view();
        let mut full = empty.clone();
        full.battery = Some(crate::battery::Battery {
            percent: 100,
            charging: false,
        });
        full.muted = true;
        full.connected = Some("hw:1".into());
        full.devices = vec![Device {
            id: "hw:1".into(),
            name: "USB MIDI".into(),
            has_input: true,
            has_output: true,
        }];
        full.song = Some(SongView {
            path: "/song".into(),
            name: "Waltz".into(),
            position: Duration::ZERO,
            length: Duration::from_secs(60),
            is_paused: true,
        });
        let mut warned = empty.clone();
        warned.power_off = Some(PowerOff::In(30));
        let mut off = empty.clone();
        off.power_off = Some(PowerOff::Now);

        for lang in lang::Lang::ALL {
            for mut view in [&empty, &full, &warned, &off].map(View::clone) {
                view.lang = lang;
                for screen in [
                    Screen::Devices,
                    Screen::Monitor,
                    Screen::Play,
                    Screen::Files,
                    Screen::Settings,
                ] {
                    view.screen = screen;
                    let name = format!("{lang:?}, {screen:?}");
                    for (_, galley) in galleys(&view) {
                        assert!(!galley.elided, "{name}: {} is cut", galley.text());
                    }
                    assert_apart(&texts(&view), &name);
                }
            }
        }
    }

    /// Names come from devices and files: they can be longer than the screen.
    #[test]
    fn long_names_stay_on_the_screen_and_do_not_overlap() {
        let long = "A very long name ".repeat(20);
        let (sound, _) = mpsc::channel();
        let (events, _) = mpsc::channel();
        let mut view = App::new(sound, events, "/nonexistent".into()).view();
        view.error = Some(long.clone());
        view.folder_name = long.clone();
        view.connected = Some("hw:1".into());
        view.devices = vec![Device {
            id: "hw:1".into(),
            name: long.clone(),
            has_input: true,
            has_output: true,
        }];
        view.files = vec![
            Entry {
                path: "/song".into(),
                name: long.clone(),
                is_folder: true,
            };
            20
        ];
        view.song = Some(SongView {
            path: "/song".into(),
            name: long.clone(),
            position: Duration::from_secs(3599),
            length: Duration::from_secs(3600),
            is_paused: false,
        });
        view.battery = Some(crate::battery::Battery {
            percent: 100,
            charging: true,
        });

        for screen in [
            Screen::Devices,
            Screen::Monitor,
            Screen::Play,
            Screen::Files,
            Screen::Settings,
        ] {
            view.screen = screen;
            let texts = texts(&view);
            assert!(texts.iter().any(|(_, text)| *text == long));
            for (index, (place, text)) in texts.iter().enumerate() {
                let is_inside = area(0.0, 0.0, WIDTH, HEIGHT).contains_rect(*place);
                assert!(is_inside, "{screen:?}: {text} at {place}");
                for (other, name) in &texts[index + 1..] {
                    let overlap = place.intersect(*other);
                    let is_apart = overlap.width() <= 0.0 || overlap.height() <= 0.0;
                    assert!(is_apart, "{screen:?}: {text} over {name}");
                }
            }
        }
    }

    #[test]
    fn the_power_off_warning_is_alone_on_the_screen() {
        let (sound, _) = mpsc::channel();
        let (events, _) = mpsc::channel();
        let mut view = App::new(sound, events, "/nonexistent".into()).view();
        view.power_off = Some(PowerOff::In(30));
        let texts = texts(&view);
        assert_eq!(texts.len(), 3);
        assert_eq!(texts[0].1, "Turning off in 30 s");
        for (place, text) in texts {
            let is_inside = area(0.0, 0.0, WIDTH, HEIGHT).contains_rect(place);
            assert!(is_inside, "{text} at {place}");
        }
    }

    #[test]
    fn the_battery_level_is_shown_in_the_header() {
        let (sound, _) = mpsc::channel();
        let (events, _) = mpsc::channel();
        let mut view = App::new(sound, events, "/nonexistent".into()).view();
        view.battery = Some(crate::battery::Battery {
            percent: 42,
            charging: false,
        });
        let texts = texts(&view);
        assert!(texts.iter().any(|(_, text)| text == "42%"));
        for (place, text) in &texts {
            assert!(
                area(0.0, 0.0, WIDTH, HEIGHT).contains_rect(*place),
                "{text} at {place}"
            );
        }
        for (index, (place, text)) in texts.iter().enumerate() {
            for (other, name) in &texts[index + 1..] {
                let overlap = place.intersect(*other);
                let is_apart = overlap.width() <= 0.0 || overlap.height() <= 0.0;
                assert!(is_apart, "{text} over {name}");
            }
        }
    }
}
