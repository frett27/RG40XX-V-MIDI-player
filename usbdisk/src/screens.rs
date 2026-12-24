//! What the 640 x 480 screen of the RG40XX V shows.

use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{
    pos2, vec2, Align2, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Painter,
    Pos2, Rect, Stroke, StrokeKind,
};

use crate::app::{Screen, View};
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
    painter.rect_filled(area(0.0, 0.0, WIDTH, HEIGHT), 0, BACKGROUND);
    draw_header(painter, view);
    match view.screen {
        Screen::Help => draw_help(painter, view),
        Screen::Files => draw_files(painter, view),
    }
    draw_footer(painter, view);
    if view.confirm_delete {
        draw_confirm(painter, "Delete this item?", "A  delete    B  keep");
    }
    if view.confirm_restart {
        draw_confirm(
            painter,
            "Restart into the MIDI player?",
            "A  restart    B  stay",
        );
    }
}

fn draw_header(painter: &Painter, view: &View) {
    painter.rect_filled(area(0.0, 0.0, WIDTH, HEADER_HEIGHT), 0, PANEL);
    let titles = [(Screen::Help, "Help"), (Screen::Files, "Files")];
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
        Link::Connected => "Computer",
        Link::Waiting => "No computer",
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
    let lines = [
        "Unplug the MIDI adapter. This port cannot do both.",
        "Plug a data USB cable from the console to the computer.",
        "The computer sees a disk named MIDI.",
        "Copy .mid files into folders, as on the Files screen.",
        "Eject the disk on the computer before unplugging.",
        "Then press Start, and restart without holding Menu.",
        "Use a data cable, not a charge-only cable.",
        "Windows and Linux both read this disk.",
    ];
    for (index, line) in lines.into_iter().enumerate() {
        write(
            painter,
            pos2(28.0, HEADER_HEIGHT + 28.0 + index as f32 * 28.0),
            Align2::LEFT_TOP,
            line,
            regular(16.0, TEXT),
        );
    }
    let space = match (view.local, view.free_mb) {
        (true, Some(free)) => format!("{free} MB free on the MIDI disk"),
        (false, _) => "The computer is using the disk.".into(),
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
    if !view.local {
        write(
            painter,
            pos2(WIDTH / 2.0, HEIGHT / 2.0),
            Align2::CENTER_CENTER,
            "Eject the disk on the computer, then unplug the cable.",
            regular(16.0, TEXT),
        );
        return;
    }
    let folder = if view.folder_name.is_empty() {
        "MIDI files"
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
            "This folder is empty",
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
    painter.rect_filled(area(0.0, FOOTER_TOP, WIDTH, HEIGHT - FOOTER_TOP), 0, PANEL);
    let hint = match view.screen {
        Screen::Help => "L1 / R1  files    Start  restart into the player",
        Screen::Files => "A  open    B  back    X  delete    Start  restart",
    };
    write(
        painter,
        pos2(14.0, (FOOTER_TOP + HEIGHT) / 2.0),
        Align2::LEFT_CENTER,
        hint,
        regular(13.0, DIM),
    );
    if let Some(error) = &view.error {
        write(
            painter,
            pos2(WIDTH - 14.0, (FOOTER_TOP + HEIGHT) / 2.0),
            Align2::RIGHT_CENTER,
            error,
            regular(13.0, WARNING),
        );
    }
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
