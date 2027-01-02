#!/usr/bin/env python3
"""Printable front of the R36S MIDI Player packaging, 103 x 163 mm.

Drawn in VectorCraft. The French front is black and white, for a laser printer.
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
CLI = Path("/home/use/vectorcraft/target/release/vectorcraft-cli")
BUILD = ROOT / ".build"

W = 103 * 72 / 25.4
H = 163 * 72 / 25.4

FONT = "DejaVu Sans"
BOOK = "Book"
BOLD = "Bold"

FR = {
    "stem": "R36S_MIDI_Player_Front_FR",
    "title": "Lecteur MIDI",
    "tag": "Une console de poche qui fait jouer le piano.",
    "features": [
        ("Lire un fichier MIDI", "L'instrument joue le morceau."),
        ("Jouer avec les boutons", "Huit boutons, une gamme."),
        ("L'entendre sur la console", "Haut-parleur ou casque."),
    ],
    "otg": "Adaptateur MIDI sur le port OTG",
    "fn": "Tenir FN à l'allumage pour ajouter des fichiers",
}


class Doc:
    def __init__(self) -> None:
        self.cmds: list[dict] = []

    def add(self, command: str, **params) -> None:
        self.cmds.append({"command": command, "params": params})

    def appear(self, fill: str | None, stroke: str | None = None, weight: float = 1.0) -> None:
        params: dict = {
            "fill": {"none": True} if fill is None else {"color": fill},
            "stroke": {"none": True} if stroke is None else {"color": stroke},
        }
        if stroke is not None:
            params["weight"] = weight
        self.add("appearance.setNewArt", **params)

    def rect(self, x, y, w, h, fill, stroke=None, weight=1.0, radius=0) -> None:
        self.appear(fill, stroke, weight)
        params = {"x": x, "y": y, "width": w, "height": h, "select": True}
        if radius:
            params["radius"] = radius
        self.add("shape.rectangle", **params)

    def ellipse(self, x, y, w, h, fill, stroke=None, weight=1.0) -> None:
        self.appear(fill, stroke, weight)
        self.add("shape.ellipse", x=x, y=y, width=w, height=h, select=True)

    def text(self, x, y, text, size=11, color="#000000", style=BOOK, justify="left") -> None:
        self.add(
            "text.create",
            x=x,
            y=y,
            text=text,
            size=size,
            font=FONT,
            style=style,
            color=color,
            justify=justify,
        )

    def path(self, anchors: list[dict], stroke: str = "#000000", weight: float = 1.5) -> None:
        self.appear(None, stroke, weight)
        self.add("path.create", anchors=anchors)


def draw_screen(doc: Doc, x: float, y: float, w: float, h: float) -> None:
    """A simple Play screen in black and white, readable on a laser printer."""
    doc.rect(x, y, w, h, "#ffffff", "#000000", 0.8, 2)
    header_h = h * 0.16
    doc.rect(x, y, w, header_h, "#000000")
    doc.text(x + w / 2, y + header_h * 0.72, "Jouer", header_h * 0.55, "#ffffff", BOLD, "center")

    piano_h = h * 0.22
    ky = y + h - piano_h - 1.5
    mid_y = (y + header_h + ky) / 2
    radius = min(w, h) * 0.075
    left_cx = x + w * 0.26
    right_cx = x + w * 0.74
    dx = w * 0.125
    dy = (ky - y - header_h) * 0.30
    pads = (
        (left_cx - dx, mid_y, True),
        (left_cx, mid_y - dy, False),
        (left_cx, mid_y + dy, False),
        (left_cx + dx, mid_y, False),
        (right_cx - dx, mid_y, True),
        (right_cx, mid_y - dy, False),
        (right_cx, mid_y + dy, False),
        (right_cx + dx, mid_y, False),
    )
    for px, py, on in pads:
        doc.ellipse(px - radius, py - radius, radius * 2, radius * 2, "#000000" if on else "#ffffff", "#000000", 0.6)
    doc.text(x + w / 2, mid_y + 2, "4", h * 0.16, "#000000", BOLD, "center")

    doc.rect(x + 2, ky, w - 4, piano_h, "#ffffff", "#000000", 0.5)
    whites = 14
    key_w = (w - 6) / whites
    for i in range(whites):
        doc.rect(x + 3 + i * key_w, ky + 0.6, key_w - 0.3, piano_h - 1.2, "#ffffff", "#000000", 0.3)
    for i in (0, 1, 3, 4, 5, 7, 8, 10, 11, 12):
        doc.rect(x + 3 + i * key_w + key_w * 0.62, ky + 0.6, key_w * 0.48, piano_h * 0.58, "#000000")


def draw_r36s(doc: Doc, x: float, y: float, s: float) -> tuple[float, float]:
    """Vertical R36S, black and white. Returns the USB plug under the OTG port."""
    w, h = 168 * s, 280 * s
    doc.rect(x, y, w, h, "#f2f2f2", "#000000", 1.2, 14 * s)
    sx, sy, sw, sh = x + 14 * s, y + 16 * s, 140 * s, 100 * s
    draw_screen(doc, sx, sy, sw, sh)
    dx, dy = x + 46 * s, y + 156 * s
    doc.rect(dx - 8 * s, dy - 24 * s, 16 * s, 48 * s, "#ffffff", "#000000", 0.8, 2)
    doc.rect(dx - 24 * s, dy - 8 * s, 48 * s, 16 * s, "#ffffff", "#000000", 0.8, 2)
    ax, ay = x + 122 * s, y + 156 * s
    for px, py, lab in (
        (ax, ay - 16 * s, "X"),
        (ax + 16 * s, ay, "A"),
        (ax, ay + 16 * s, "B"),
        (ax - 16 * s, ay, "Y"),
    ):
        doc.ellipse(px - 8 * s, py - 8 * s, 16 * s, 16 * s, "#ffffff", "#000000", 0.8)
        doc.text(px, py + 2.5 * s, lab, 6 * s, "#000000", BOLD, "center")
    doc.ellipse(x + 22 * s, y + 214 * s, 28 * s, 28 * s, "#ffffff", "#000000", 1.0)
    doc.ellipse(x + 31 * s, y + 223 * s, 10 * s, 10 * s, "#000000")
    doc.ellipse(x + 118 * s, y + 214 * s, 28 * s, 28 * s, "#ffffff", "#000000", 1.0)
    doc.ellipse(x + 127 * s, y + 223 * s, 10 * s, 10 * s, "#000000")
    for i in range(3):
        bx = x + 58 * s + i * 18 * s
        doc.ellipse(bx, y + 226 * s, 16 * s, 8 * s, "#ffffff", "#000000", 0.7)
    for i, lab in enumerate(("L2", "L1", "R1", "R2")):
        bx = x + (14 + i * 36) * s
        doc.rect(bx, y - 7 * s, 30 * s, 9 * s, "#ffffff", "#000000", 0.8, 2)
        doc.text(bx + 15 * s, y - 0.5 * s, lab, 5.5 * s, "#000000", BOLD, "center")
    # Bottom edge, front view: DC left, jack, OTG right.
    doc.rect(x + 28 * s, y + h - 3 * s, 22 * s, 5 * s, "#ffffff", "#000000", 0.6, 1)
    doc.ellipse(x + 80 * s, y + h - 4 * s, 7 * s, 7 * s, "#ffffff", "#000000", 0.6)
    otg_x = x + 118 * s
    doc.rect(otg_x, y + h - 3 * s, 22 * s, 5 * s, "#000000", "#000000", 0.7, 1)
    plug_x = otg_x + 4 * s
    plug_y = y + h + 1 * s
    doc.rect(plug_x, plug_y, 14 * s, 9 * s, "#ffffff", "#000000", 0.8, 1.2)
    doc.text(plug_x - 4, plug_y + 8, "OTG", 7, "#000000", BOLD, "right")
    return plug_x + 7 * s, plug_y + 9 * s


def draw_instrument(doc: Doc, x: float, y: float, w: float, h: float) -> tuple[float, float]:
    """A small keyboard, the external MIDI device. Returns the USB port on its left."""
    doc.rect(x, y, w, h, "#f2f2f2", "#000000", 1.1, 4)
    doc.text(x + w / 2, y - 8, "Instrument", 8, "#000000", BOLD, "center")
    ky = y + 10
    kh = h - 18
    doc.rect(x + 6, ky, w - 12, kh, "#ffffff", "#000000", 0.6)
    whites = 10
    key_w = (w - 14) / whites
    for i in range(whites):
        doc.rect(x + 7 + i * key_w, ky + 1, key_w - 0.4, kh - 2, "#ffffff", "#000000", 0.35)
    for i in (0, 1, 3, 4, 5, 7, 8):
        doc.rect(x + 7 + i * key_w + key_w * 0.62, ky + 1, key_w * 0.48, kh * 0.58, "#000000")
    port_x, port_y = x - 5, y + h * 0.42
    doc.rect(port_x, port_y, 7, 9, "#000000")
    return port_x, port_y + 4.5


def draw_usb_cable(doc: Doc, x0: float, y0: float, x1: float, y1: float) -> None:
    """USB cable from the console OTG plug to the instrument."""
    drop = max(y0, y1) + 16
    doc.path(
        [
            {"x": x0, "y": y0, "out": [x0, y0 + 14]},
            {"x": x0, "y": drop, "in": [x0, drop - 10], "out": [x0 + 12, drop]},
            {"x": x1, "y": drop, "in": [x1 - 12, drop], "out": [x1, drop - 10]},
            {"x": x1, "y": y1, "in": [x1, y1 + 12]},
        ],
        weight=2.0,
    )
    doc.text((x0 + x1) / 2, drop - 5, "USB", 7, "#000000", BOLD, "center")


def build_fr() -> Doc:
    t = FR
    doc = Doc()
    doc.add(
        "file.new",
        name=t["stem"],
        width="103 mm",
        height="163 mm",
        units="Millimeters",
        artboards=1,
        backgroundContents="white",
    )
    doc.rect(0, 0, W, H, "#ffffff", "#000000", 1.4)
    doc.rect(0, 0, W, 7, "#000000")
    doc.rect(0, H - 7, W, 7, "#000000")

    doc.text(W / 2, 32, "R36S", 11, "#000000", BOLD, "center")
    doc.text(W / 2, 62, t["title"], 24, "#000000", BOLD, "center")
    doc.text(W / 2, 82, t["tag"], 8.5, "#000000", BOOK, "center")

    scale = 0.52
    dx, dy = 14, 98
    plug_x, plug_y = draw_r36s(doc, dx, dy, scale)
    inst_x, inst_y, inst_w, inst_h = 172, 162, 104, 56
    port_x, port_y = draw_instrument(doc, inst_x, inst_y, inst_w, inst_h)
    draw_usb_cable(doc, plug_x, plug_y, port_x, port_y)

    y = dy + 280 * scale + 50
    for title, line in t["features"]:
        doc.rect(16, y, 3.5, 24, "#000000")
        doc.text(26, y + 11, title, 10, "#000000", BOLD)
        doc.text(26, y + 23, line, 8, "#000000")
        y += 30

    doc.rect(16, H - 48, W - 32, 0.8, "#000000")
    doc.text(W / 2, H - 32, t["otg"], 8, "#000000", BOOK, "center")
    doc.text(W / 2, H - 18, t["fn"], 8, "#000000", BOLD, "center")
    return doc


def run(doc: Doc, stem: str) -> None:
    native = ROOT / f"{stem}.vectorcraft"
    pdf = ROOT / f"{stem}.pdf"
    png = ROOT / f"{stem}.png"
    doc.add("file.saveAs", path=str(native), format="vectorcraft")
    doc.add("document.export", path=str(pdf), format="pdf", useArtboards=True)
    doc.add(
        "document.export",
        path=str(png),
        format="png",
        artboard=0,
        ppi=300,
        background="white",
        colorModel="gray",
    )
    commands = BUILD / f"{stem}.json"
    commands.write_text(json.dumps(doc.cmds))
    result = subprocess.run(
        [str(CLI), "run", "--commands", str(commands)],
        capture_output=True,
        text=True,
    )
    (BUILD / f"{stem}.log").write_text(result.stdout + "\n" + result.stderr)
    if result.returncode != 0:
        sys.stderr.write(result.stdout[-3000:] + result.stderr[-3000:])
        raise SystemExit("vectorcraft-cli failed")
    print(f"wrote {native.name}, {pdf.name}, {png.name}")


def main() -> None:
    if not CLI.is_file():
        raise SystemExit(f"VectorCraft CLI not found: {CLI}")
    BUILD.mkdir(parents=True, exist_ok=True)
    run(build_fr(), FR["stem"])


if __name__ == "__main__":
    main()
