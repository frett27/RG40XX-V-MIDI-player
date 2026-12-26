#!/usr/bin/env python3
"""Draw the usbdisk screens used by the documentation.

The pictures follow usbdisk/src/screens.rs: 640 x 480, same colours and texts.
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FONTS = ROOT / "usbdisk/fonts"
OUT = ROOT / "images"
SIZE = (640, 480)
SMOOTH = 2

BACKGROUND = (0x11, 0x14, 0x1A)
PANEL = (0x1B, 0x20, 0x29)
LINE = (0x2C, 0x34, 0x42)
TEXT = (0xE8, 0xEC, 0xF2)
DIM = (0x8B, 0x95, 0xA5)
ACCENT = (0x35, 0xC2, 0xA5)
WARNING = (0xF0, 0xA0, 0x40)

HEADER = 46
FOOTER = 450


def font(name, size):
    return ImageFont.truetype(str(FONTS / name), size * SMOOTH)


def new():
    image = Image.new("RGB", (SIZE[0] * SMOOTH, SIZE[1] * SMOOTH), BACKGROUND)
    return image, ImageDraw.Draw(image)


def rect(pen, box, fill, outline=None, width=1, radius=8):
    scaled = [v * SMOOTH for v in box]
    pen.rounded_rectangle(scaled, radius * SMOOTH, fill, outline, width * SMOOTH)


def text(pen, xy, words, face, size, colour, anchor="lt"):
    pen.text((xy[0] * SMOOTH, xy[1] * SMOOTH), words, colour, font(face, size), anchor=anchor)


def header(pen, active, computer):
    pen.rectangle([0, 0, SIZE[0] * SMOOTH, HEADER * SMOOTH], PANEL)
    for index, title in enumerate(("Help", "Files")):
        colour = TEXT if title == active else DIM
        text(pen, (80 + index * 160, HEADER / 2), title, "DejaVuSans-Bold.ttf", 18, colour, "mm")
    status = "Computer" if computer else "No computer"
    text(pen, (624, HEADER / 2), status, "DejaVuSans.ttf", 14, ACCENT if computer else DIM, "rm")


def footer(pen, hint, error=None):
    pen.rectangle([0, FOOTER * SMOOTH, SIZE[0] * SMOOTH, SIZE[1] * SMOOTH], PANEL)
    text(pen, (14, (FOOTER + SIZE[1]) / 2), hint, "DejaVuSans.ttf", 13, DIM, "lm")
    if error:
        text(pen, (626, (FOOTER + SIZE[1]) / 2), error, "DejaVuSans.ttf", 13, WARNING, "rm")


def save(image, name):
    OUT.mkdir(parents=True, exist_ok=True)
    image.resize(SIZE, Image.LANCZOS).save(OUT / name, optimize=True)


def help_waiting():
    image, pen = new()
    header(pen, "Help", False)
    lines = [
        "Unplug the MIDI adapter. This port cannot do both.",
        "Plug a data USB cable from the console to the computer.",
        "The computer sees a disk named MIDI.",
        "Copy .mid files into folders, as on the Files screen.",
        "Eject the disk on the computer before unplugging.",
        "Then press Start, and restart without holding Menu.",
        "Use a data cable, not a charge-only cable.",
        "Windows and Linux both read this disk.",
    ]
    for index, line in enumerate(lines):
        text(pen, (28, HEADER + 28 + index * 28), line, "DejaVuSans.ttf", 16, TEXT)
    text(pen, (28, FOOTER - 36), "24100 MB free on the MIDI disk", "DejaVuSans.ttf", 15, DIM, "lb")
    footer(pen, "L1 / R1  files    Start  restart into the player")
    save(image, "usbdisk-help.png")


def help_computer():
    image, pen = new()
    header(pen, "Help", True)
    lines = [
        "Unplug the MIDI adapter. This port cannot do both.",
        "Plug a data USB cable from the console to the computer.",
        "The computer sees a disk named MIDI.",
        "Copy .mid files into folders, as on the Files screen.",
        "Eject the disk on the computer before unplugging.",
        "Then press Start, and restart without holding Menu.",
        "Use a data cable, not a charge-only cable.",
        "Windows and Linux both read this disk.",
    ]
    for index, line in enumerate(lines):
        text(pen, (28, HEADER + 28 + index * 28), line, "DejaVuSans.ttf", 16, TEXT)
    text(pen, (28, FOOTER - 36), "The computer is using the disk.", "DejaVuSans.ttf", 15, DIM, "lb")
    footer(pen, "L1 / R1  files    Start  restart into the player")
    save(image, "usbdisk-computer.png")


def files_list(name, folder, entries, cursor, computer=False, confirm=False, blocked=False):
    image, pen = new()
    header(pen, "Files", computer)
    if blocked:
        text(
            pen,
            (320, 240),
            "Eject the disk on the computer, then unplug the cable.",
            "DejaVuSans.ttf",
            16,
            TEXT,
            "mm",
        )
    else:
        text(pen, (16, HEADER + 10), folder, "DejaVuSans.ttf", 14, DIM)
        for line, (label, selected) in enumerate(entries):
            top = HEADER + 36 + line * 46
            rect(
                pen,
                (16, top, 624, top + 42),
                PANEL,
                ACCENT if selected else LINE,
                2 if selected else 1,
            )
            text(pen, (32, top + 21), label, "DejaVuSans.ttf", 17, TEXT, "lm")
    footer(pen, "A  open    B  back    X  delete    Start  restart")
    if confirm:
        rect(pen, (80, 180, 560, 300), PANEL, ACCENT, 2)
        text(pen, (320, 220), "Delete this item?", "DejaVuSans-Bold.ttf", 18, TEXT, "mm")
        text(pen, (320, 260), "A  delete    B  keep", "DejaVuSans.ttf", 15, DIM, "mm")
    save(image, name)


def desktop():
    image = Image.new("RGB", (960, 540), (0x2B, 0x2E, 0x33))
    pen = ImageDraw.Draw(image)
    face = ImageFont.truetype(str(FONTS / "DejaVuSans.ttf"), 16)
    bold = ImageFont.truetype(str(FONTS / "DejaVuSans-Bold.ttf"), 18)
    small = ImageFont.truetype(str(FONTS / "DejaVuSans.ttf"), 13)
    pen.rounded_rectangle([40, 28, 920, 512], 10, (0xF4, 0xF5, 0xF7))
    pen.rectangle([40, 28, 920, 76], (0xE4, 0xE7, 0xEC))
    pen.text((60, 52), "MIDI", (0x22, 0x26, 0x2C), bold, anchor="lm")
    pen.text((900, 52), "USB disk of the console", (0x5C, 0x65, 0x70), small, anchor="rm")
    folders = [
        "Albéniz",
        "Bach",
        "Beethoven",
        "Chopin",
        "Debussy",
        "Liszt",
        "Mozart",
        "Ravel",
        "Satie",
        "Schubert",
    ]
    for index, name in enumerate(folders):
        col, row = index % 5, index // 5
        x, y = 80 + col * 170, 108 + row * 150
        pen.rounded_rectangle([x, y, x + 70, y + 54], 6, (0xF0, 0xC0, 0x4A))
        pen.rectangle([x, y + 16, x + 70, y + 54], (0xE0, 0xA8, 0x2E))
        pen.text((x + 35, y + 78), name, (0x22, 0x26, 0x2C), face, anchor="mt")
    pen.text(
        (480, 478),
        "Copy .mid files into these folders, then eject the disk.",
        (0x5C, 0x65, 0x70),
        small,
        anchor="mm",
    )
    image.save(OUT / "usbdisk-desktop.png", optimize=True)


def main():
    help_waiting()
    help_computer()
    files_list(
        "usbdisk-files.png",
        "MIDI files",
        [
            ("Albéniz/", False),
            ("Bach/", False),
            ("Beethoven/", False),
            ("Chopin/", True),
            ("Debussy/", False),
            ("Liszt/", False),
            ("Mozart/", False),
            ("Ravel/", False),
        ],
        3,
    )
    files_list(
        "usbdisk-folder.png",
        "Chopin",
        [
            ("Ballade Op. 23 No. 1", False),
            ("Ballade Op. 38 No. 2 in F major", False),
            ("Etude Op. 10 No. 1 in C major", True),
            ("Etude Op. 10 No. 2", False),
            ("Etude Op. 10 No. 3 in E major", False),
            ("Nocturne Op. 9 No. 2", False),
            ("Prelude Op. 28 No. 15", False),
            ("Waltz Op. 64 No. 1", False),
        ],
        2,
    )
    files_list(
        "usbdisk-delete.png",
        "Chopin",
        [
            ("Ballade Op. 23 No. 1", False),
            ("Etude Op. 10 No. 1 in C major", True),
            ("Nocturne Op. 9 No. 2", False),
        ],
        1,
        confirm=True,
    )
    files_list("usbdisk-busy.png", "MIDI files", [], 0, computer=True, blocked=True)
    desktop()
    print("wrote", OUT)


if __name__ == "__main__":
    main()
