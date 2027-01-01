//! What the 640 x 480 screen of the RG40XX V shows.

use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{
    pos2, vec2, Align2, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Painter,
    Pos2, Rect, Stroke, StrokeKind,
};

use crate::app::{Screen, View};
use crate::texts::texts;
use crate::volume::Link;

pub const WIDTH: f32 = 640.0;
pub const HEIGHT: f32 = 480.0;

const HEADER_HEIGHT: f32 = 46.0;
const FOOTER_TOP: f32 = HEIGHT - 30.0;
const FILE_ROWS: usize = 8;

pub const BACKGROUND: Color32 = Color32::from_rgb(0x11, 0x14, 0x1a);
const PANEL: Color32 = Color32::from_rgb(0x1b, 0x20, 0x29);
const LINE: Color32 = Color32::from_rgb(0x2c, 0x34, 0x42);
const TEXT: Color32 = Color32::from_rgb(0xe8, 0xec, 0xf2);
const DIM: Color32 = Color32::from_rgb(0x8b, 0x95, 0xa5);
const ACCENT: Color32 = Color32::from_rgb(0x35, 0xc2, 0xa5);
const WARNING: Color32 = Color32::from_rgb(0xf0, 0xa0, 0x40);
const BOLD: &str = "bold";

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
    let monospace = vec!["DejaVu Sans".into()];
    fonts.families.insert(FontFamily::Monospace, monospace);
    context.set_fonts(fonts);
}

pub fn draw(painter: &Painter, view: &View) {
    let texts = texts(view.lang);
    painter.rect_filled(area(0.0, 0.0, WIDTH, HEIGHT), 0, BACKGROUND);
    draw_header(painter, view);
    match view.screen {
        Screen::Help => draw_help(painter, view),
        Screen::Files => draw_files(painter, view),
    }
    draw_footer(painter, view);
    if view.confirm_delete {
        draw_confirm(painter, texts.delete, texts.delete_hint);
    }
    if view.confirm_restart {
        draw_confirm(painter, texts.restart, texts.restart_hint);
    }
}

fn draw_header(painter: &Painter, view: &View) {
    let texts = texts(view.lang);
    painter.rect_filled(area(0.0, 0.0, WIDTH, HEADER_HEIGHT), 0, PANEL);
    let titles = [(Screen::Help, texts.help), (Screen::Files, texts.files)];
    for (index, (screen, title)) in titles.into_iter().enumerate() {
        let x = 80.0 + index as f32 * 160.0;
        let color = if view.screen == screen { TEXT } else { DIM };
        write(
            painter,
            pos2(x, HEADER_HEIGHT / 2.0),
            Align2::CENTER_CENTER,
            title,
            bold(18.0, color),
        );
    }
    let status = match view.link {
        Link::Connected => texts.computer,
        Link::Waiting => texts.no_computer,
    };
    write(
        painter,
        pos2(WIDTH - 16.0, HEADER_HEIGHT / 2.0),
        Align2::RIGHT_CENTER,
        status,
        regular(
            14.0,
            if view.link == Link::Connected {
                ACCENT
            } else {
                DIM
            },
        ),
    );
}

fn draw_help(painter: &Painter, view: &View) {
    let texts = texts(view.lang);
    for (index, line) in texts.help_lines.into_iter().enumerate() {
        write(
            painter,
            pos2(28.0, HEADER_HEIGHT + 28.0 + index as f32 * 28.0),
            Align2::LEFT_TOP,
            line,
            regular(16.0, TEXT),
        );
    }
    let space = match (view.local, view.free_mb) {
        (true, Some(free)) => texts.free.replace("{}", &free.to_string()),
        (false, _) => texts.in_use.into(),
        _ => String::new(),
    };
    if !space.is_empty() {
        write(
            painter,
            pos2(28.0, FOOTER_TOP - 36.0),
            Align2::LEFT_BOTTOM,
            &space,
            regular(15.0, DIM),
        );
    }
}

fn draw_files(painter: &Painter, view: &View) {
    let texts = texts(view.lang);
    if !view.local {
        write(
            painter,
            pos2(WIDTH / 2.0, HEIGHT / 2.0),
            Align2::CENTER_CENTER,
            texts.eject_and_unplug,
            regular(16.0, TEXT),
        );
        return;
    }
    let folder = if view.folder_name.is_empty() {
        texts.midi_files
    } else {
        &view.folder_name
    };
    write(
        painter,
        pos2(16.0, HEADER_HEIGHT + 10.0),
        Align2::LEFT_TOP,
        folder,
        regular(14.0, DIM),
    );
    if view.files.is_empty() {
        write(
            painter,
            pos2(WIDTH / 2.0, HEIGHT / 2.0),
            Align2::CENTER_CENTER,
            texts.empty,
            regular(18.0, DIM),
        );
        return;
    }
    let first = view
        .cursor
        .saturating_sub(FILE_ROWS / 2)
        .min(view.files.len().saturating_sub(FILE_ROWS));
    for (line, (index, entry)) in view
        .files
        .iter()
        .enumerate()
        .skip(first)
        .take(FILE_ROWS)
        .enumerate()
    {
        let row = draw_row(painter, line, index == view.cursor);
        let name = if entry.is_folder {
            format!("{}/", entry.name)
        } else {
            entry.name.clone()
        };
        write(
            painter,
            row.left_center(),
            Align2::LEFT_CENTER,
            &name,
            regular(17.0, TEXT),
        );
    }
}

fn draw_footer(painter: &Painter, view: &View) {
    let texts = texts(view.lang);
    painter.rect_filled(area(0.0, FOOTER_TOP, WIDTH, HEIGHT - FOOTER_TOP), 0, PANEL);
    let hint = match view.screen {
        Screen::Help => texts.help_hint,
        Screen::Files => texts.files_hint,
    };
    // The next button clears the error, and shows the hint again.
    let (text, color) = match &view.error {
        Some(error) => (&error[..], WARNING),
        None => (hint, DIM),
    };
    write(
        painter,
        pos2(14.0, (FOOTER_TOP + HEIGHT) / 2.0),
        Align2::LEFT_CENTER,
        text,
        regular(13.0, color),
    );
}

fn draw_confirm(painter: &Painter, title: &str, hint: &str) {
    let box_ = area(80.0, 180.0, WIDTH - 160.0, 120.0);
    painter.rect(box_, 8, PANEL, Stroke::new(2.0, ACCENT), StrokeKind::Inside);
    write(
        painter,
        pos2(WIDTH / 2.0, 220.0),
        Align2::CENTER_CENTER,
        title,
        bold(18.0, TEXT),
    );
    write(
        painter,
        pos2(WIDTH / 2.0, 260.0),
        Align2::CENTER_CENTER,
        hint,
        regular(15.0, DIM),
    );
}

fn draw_row(painter: &Painter, index: usize, is_selected: bool) -> Rect {
    let top = HEADER_HEIGHT + 36.0 + index as f32 * 46.0;
    let row = area(16.0, top, WIDTH - 32.0, 42.0);
    let stroke = if is_selected {
        Stroke::new(2.0, ACCENT)
    } else {
        Stroke::new(1.0, LINE)
    };
    painter.rect(row, 8, PANEL, stroke, StrokeKind::Inside);
    row.shrink2(vec2(16.0, 0.0))
}

fn area(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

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

fn write(painter: &Painter, position: Pos2, anchor: Align2, text: &str, style: Style) -> Rect {
    let family = if style.is_bold {
        FontFamily::Name(BOLD.into())
    } else {
        FontFamily::Proportional
    };
    let format = TextFormat::simple(FontId::new(style.size, family), style.color);
    let mut job = LayoutJob::single_section(text.to_string(), format);
    job.wrap = TextWrapping::truncate_at_width(WIDTH - 40.0);
    let galley = painter.layout_job(job);
    let place = anchor.anchor_size(position, galley.size());
    painter.galley(place.min, galley, style.color);
    place
}

#[cfg(test)]
mod tests {
    use lang::Lang;

    use super::*;

    /// The translations are complete on every screen: not cut, no overlap.
    #[test]
    fn every_language_fits() {
        let view = |screen, link, local| View {
            lang: Lang::English,
            screen,
            link,
            local,
            free_mb: Some(12345),
            folder_name: String::new(),
            files: Vec::new(),
            cursor: 0,
            confirm_delete: false,
            confirm_restart: false,
            error: None,
        };
        for lang in Lang::ALL {
            let texts = texts(lang);
            let mut views = vec![
                view(Screen::Help, Link::Waiting, true),
                view(Screen::Help, Link::Connected, false),
                view(Screen::Files, Link::Waiting, true),
                view(Screen::Files, Link::Connected, false),
            ];
            for error in [texts.eject_first, texts.unplug_first, texts.not_empty] {
                let mut view = view(Screen::Files, Link::Connected, false);
                view.error = Some(error.into());
                views.push(view);
            }
            for mut view in views {
                view.lang = lang;
                check(&view, area(0.0, 0.0, WIDTH, HEIGHT));
            }
            // Over the screen behind, in its box.
            for (title, hint) in [
                (texts.delete, texts.delete_hint),
                (texts.restart, texts.restart_hint),
            ] {
                let places = draw_texts(|painter| draw_confirm(painter, title, hint));
                for (place, text, is_cut) in places {
                    let is_inside = area(90.0, 180.0, WIDTH - 180.0, 120.0).contains_rect(place);
                    assert!(is_inside && !is_cut, "{lang:?}: {text} at {place}");
                }
            }
        }
    }

    fn check(view: &View, screen: Rect) {
        let texts = draw_texts(|painter| draw(painter, view));
        for (index, (place, text, is_cut)) in texts.iter().enumerate() {
            let lang = view.lang;
            assert!(!is_cut, "{lang:?}: {text} is cut");
            assert!(screen.contains_rect(*place), "{lang:?}: {text} at {place}");
            for (other, neighbour, _) in &texts[index + 1..] {
                let overlap = place.intersect(*other);
                let is_apart = overlap.width() <= 0.0 || overlap.height() <= 0.0;
                assert!(is_apart, "{lang:?}: {text} over {neighbour}");
            }
        }
    }

    /// Each text, its place, and whether it was cut.
    fn draw_texts(draw: impl Fn(&Painter)) -> Vec<(Rect, String, bool)> {
        let context = Context::default();
        set_fonts(&context);
        let input = egui::RawInput {
            screen_rect: Some(area(0.0, 0.0, WIDTH, HEIGHT)),
            ..Default::default()
        };
        let mut output = context.run_ui(input, |ui| draw(ui.painter()));
        output.textures_delta.clear(); // nothing to paint them on
        let texts = output.shapes.iter().filter_map(|clipped| {
            let egui::Shape::Text(text) = &clipped.shape else {
                return None;
            };
            let galley = &text.galley;
            let place = Rect::from_min_size(text.pos, galley.size());
            Some((place, galley.text().to_string(), galley.elided))
        });
        texts.collect()
    }
}
