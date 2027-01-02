#!/usr/bin/env python3
"""Build the French and English user manuals with VectorCraft.

The drawings and the pages are VectorCraft documents. This script only
writes the commands, then asks vectorcraft-cli to draw, save and export.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
REPO = ROOT.parent
CLI = Path("/home/use/vectorcraft/target/release/vectorcraft-cli")
BUILD = ROOT / ".build"

A4_W = 595.2755905511812
A4_H = 841.8897637795277
GAP = 24.0
PAGES = 12

INK = "#1b2430"
MUTED = "#5b6770"
TEAL = "#1f9d84"
TEAL_DARK = "#14705e"
NAVY = "#1c2b3a"
PAPER = "#f4f7f6"
CARD = "#ffffff"
LINE = "#d5dedb"
WARN = "#8a3b12"
BODY = "#24303a"
SOFT = "#e7f4f0"

FONT = "DejaVu Sans"
REGULAR = "Book"
BOLD = "Bold"


def oy(page: int) -> float:
    return page * (A4_H + GAP)


class Doc:
    def __init__(self) -> None:
        self.cmds: list[dict] = []

    def add(self, command: str, **params) -> None:
        self.cmds.append({"command": command, "params": params})

    def new(
        self,
        name: str,
        *,
        width: str = "210 mm",
        height: str = "297 mm",
        artboards: int = PAGES,
        rows: int | None = None,
    ) -> None:
        params: dict = {
            "name": name,
            "width": width,
            "height": height,
            "units": "Millimeters",
            "artboards": artboards,
            "backgroundContents": "white",
        }
        if artboards > 1:
            params["artboardLayout"] = {
                "layout": "gridByColumn",
                "rows": rows if rows is not None else artboards,
                "spacing": GAP,
            }
        self.add("file.new", **params)

    def appear(self, fill: str | None, stroke: str | None = None, weight: float = 1.0) -> None:
        params: dict = {}
        if fill is None:
            params["fill"] = {"none": True}
        else:
            params["fill"] = {"color": fill}
        if stroke is None:
            params["stroke"] = {"none": True}
        else:
            params["stroke"] = {"color": stroke}
            params["weight"] = weight
        self.add("appearance.setNewArt", **params)

    def rect(
        self,
        page: int,
        x: float,
        y: float,
        w: float,
        h: float,
        fill: str | None,
        stroke: str | None = None,
        weight: float = 1.0,
        radius: float = 0,
    ) -> None:
        self.appear(fill, stroke, weight)
        params = {"x": x, "y": oy(page) + y, "width": w, "height": h, "select": True}
        if radius:
            params["radius"] = radius
        self.add("shape.rectangle", **params)

    def ellipse(
        self,
        page: int,
        x: float,
        y: float,
        w: float,
        h: float,
        fill: str | None,
        stroke: str | None = None,
        weight: float = 1.0,
    ) -> None:
        self.appear(fill, stroke, weight)
        self.add(
            "shape.ellipse",
            x=x,
            y=oy(page) + y,
            width=w,
            height=h,
            select=True,
        )

    def line(
        self,
        page: int,
        x1: float,
        y1: float,
        x2: float,
        y2: float,
        color: str = TEAL,
        weight: float = 1.0,
    ) -> None:
        self.appear(None, color, weight)
        self.add(
            "path.create",
            anchors=[{"x": x1, "y": oy(page) + y1}, {"x": x2, "y": oy(page) + y2}],
            closed=False,
        )
        self.add("stroke.set", weight=weight, cap="round")
        self.add("paint.setStroke", color=color)

    def arrow(
        self,
        page: int,
        x1: float,
        y1: float,
        x2: float,
        y2: float,
        color: str = TEAL,
        weight: float = 0.9,
    ) -> None:
        self.appear(None, color, weight)
        self.add(
            "path.create",
            anchors=[{"x": x1, "y": oy(page) + y1}, {"x": x2, "y": oy(page) + y2}],
            closed=False,
        )
        self.add("stroke.set", weight=weight, cap="round", endArrow="Triangle")
        self.add("paint.setStroke", color=color)

    def text(
        self,
        page: int,
        x: float,
        y: float,
        text: str,
        size: float = 11,
        color: str = BODY,
        style: str = REGULAR,
        justify: str = "left",
        width: float | None = None,
        height: float | None = None,
    ) -> None:
        params: dict = {
            "x": x,
            "y": oy(page) + y,
            "text": text,
            "size": size,
            "font": FONT,
            "style": style,
            "color": color,
            "justify": justify,
        }
        if width is not None:
            params["area"] = {
                "width": width,
                "height": height if height is not None else size * 4,
                "fit": "autoHeight",
            }
        self.add("text.create", **params)

    def place(self, page: int, path: Path, x: float, y: float, w: float, h: float) -> None:
        self.add(
            "file.place",
            path=str(path),
            link=False,
            rect=[x, oy(page) + y, w, h],
            showImportOptions=False,
        )

    def save_and_export(self, native: Path, pdf: Path, png_stem: Path) -> None:
        self.add("file.saveAs", path=str(native), format="vectorcraft")
        self.add("document.export", path=str(pdf), format="pdf", useArtboards=True)
        self.add(
            "document.export",
            path=str(png_stem) + ".png",
            format="png",
            useArtboards=True,
            ppi=120,
            background="white",
        )


def header(doc: Doc, page: int, left: str, right: str) -> None:
    doc.rect(page, 0, 0, A4_W, 36, NAVY)
    doc.text(page, 36, 23, left, 9, "#d7efe8", "Bold")
    doc.text(page, A4_W - 36, 23, right, 9, "#d7efe8", REGULAR, "right")
    doc.rect(page, 0, 36, A4_W, 4, TEAL)


def footer(doc: Doc, page: int, label: str) -> None:
    doc.rect(page, 0, A4_H - 28, A4_W, 28, NAVY)
    doc.text(page, 36, A4_H - 10, label, 8, "#d7efe8")
    doc.text(page, A4_W - 36, A4_H - 10, f"{page + 1:02d}  /  {PAGES:02d}", 8, TEAL, "Bold", "right")


def title_block(doc: Doc, page: int, kicker: str, title: str, lead: str) -> None:
    doc.text(page, 36, 64, kicker, 9, TEAL, "Bold")
    doc.text(page, 36, 90, title, 22, INK, "Bold")
    doc.text(page, 36, 112, lead, 11, MUTED, width=523, height=36)


def card(doc: Doc, page: int, x: float, y: float, w: float, h: float) -> None:
    doc.rect(page, x, y, w, h, CARD, LINE, 0.8, 8)


def button_pill(doc: Doc, page: int, x: float, y: float, label: str, fill: str = TEAL) -> None:
    w = max(28, 8 + 7.2 * len(label))
    doc.rect(page, x, y, w, 18, fill, radius=9)
    doc.text(page, x + w / 2, y + 13, label, 8, "#ffffff", "Bold", "center")


def draw_rg40(doc: Doc, page: int, x: float, y: float, s: float = 1.0) -> dict[str, tuple[float, float]]:
    """Front of the RG40XX V. Returns named points for callouts."""
    w, h = 168 * s, 292 * s
    doc.rect(page, x, y, w, h, "#ece7dc", "#c8c0b2", 1.2, 18 * s)
    # screen
    sx, sy, sw, sh = x + 16 * s, y + 16 * s, 136 * s, 102 * s
    doc.rect(page, sx, sy, sw, sh, "#12181c", radius=4 * s)
    doc.rect(page, sx + 6 * s, sy + 6 * s, sw - 12 * s, sh - 12 * s, "#1a2428", radius=2 * s)
    # d-pad
    dx, dy = x + 48 * s, y + 168 * s
    doc.rect(page, dx - 10 * s, dy - 28 * s, 20 * s, 56 * s, "#d9d3c7", radius=3 * s)
    doc.rect(page, dx - 28 * s, dy - 10 * s, 56 * s, 20 * s, "#d9d3c7", radius=3 * s)
    # ABXY
    ax, ay = x + 122 * s, y + 168 * s
    for px, py, lab in (
        (ax, ay - 18 * s, "X"),
        (ax + 18 * s, ay, "A"),
        (ax, ay + 18 * s, "B"),
        (ax - 18 * s, ay, "Y"),
    ):
        doc.ellipse(page, px - 9 * s, py - 9 * s, 18 * s, 18 * s, "#f7f4ee", "#b7b0a4", 0.8)
        doc.text(page, px, py + 3 * s, lab, 7 * s, INK, "Bold", "center")
    # stick
    doc.ellipse(page, x + 28 * s, y + 214 * s, 36 * s, 36 * s, "#d5efe8", TEAL, 2.2 * s)
    doc.ellipse(page, x + 38 * s, y + 224 * s, 16 * s, 16 * s, TEAL)
    # select start menu
    for i, lab in enumerate(("SEL", "STA", "MEN")):
        bx = x + 78 * s + i * 26 * s
        doc.ellipse(page, bx, y + 226 * s, 20 * s, 10 * s, "#d9d3c7")
        doc.text(page, bx + 10 * s, y + 234 * s, lab, 5 * s, MUTED, "Bold", "center")
    # speaker
    for i in range(5):
        doc.rect(page, x + 128 * s, y + 248 * s + i * 6 * s, 22 * s, 2.2 * s, "#c8c0b2", radius=1)
    # shoulders hint on top
    doc.rect(page, x + 18 * s, y - 8 * s, 28 * s, 10 * s, "#d9d3c7", radius=3)
    doc.rect(page, x + 50 * s, y - 8 * s, 28 * s, 10 * s, "#d9d3c7", radius=3)
    doc.rect(page, x + 90 * s, y - 8 * s, 28 * s, 10 * s, "#d9d3c7", radius=3)
    doc.rect(page, x + 122 * s, y - 8 * s, 28 * s, 10 * s, "#d9d3c7", radius=3)
    doc.text(page, x + 32 * s, y - 1 * s, "L2", 6, MUTED, "Bold", "center")
    doc.text(page, x + 64 * s, y - 1 * s, "L1", 6, MUTED, "Bold", "center")
    doc.text(page, x + 104 * s, y - 1 * s, "R1", 6, MUTED, "Bold", "center")
    doc.text(page, x + 136 * s, y - 1 * s, "R2", 6, MUTED, "Bold", "center")
    return {
        "l2": (x + 32 * s, y - 8 * s),
        "l1": (x + 64 * s, y - 8 * s),
        "r1": (x + 104 * s, y - 8 * s),
        "r2": (x + 136 * s, y - 8 * s),
        "screen": (sx + sw / 2, sy + sh / 2),
        "dpad": (dx, dy),
        "abxy": (ax, ay),
        "stick": (x + 46 * s, y + 232 * s),
        "select": (x + 88 * s, y + 231 * s),
        "start": (x + 114 * s, y + 231 * s),
        "menu": (x + 140 * s, y + 231 * s),
        "speaker": (x + 139 * s, y + 262 * s),
        "body": (x + w / 2, y + h),
    }


def draw_r36s(doc: Doc, page: int, x: float, y: float, s: float = 1.0) -> dict[str, tuple[float, float]]:
    """Front of the vertical R36S. Returns named points for callouts."""
    w, h = 168 * s, 280 * s
    doc.rect(page, x, y, w, h, "#2a2d32", "#1a1c20", 1.2, 16 * s)
    sx, sy, sw, sh = x + 16 * s, y + 16 * s, 136 * s, 102 * s
    doc.rect(page, sx, sy, sw, sh, "#0e1214", radius=3 * s)
    doc.rect(page, sx + 5 * s, sy + 5 * s, sw - 10 * s, sh - 10 * s, "#1a2428", radius=2 * s)
    dx, dy = x + 46 * s, y + 158 * s
    doc.rect(page, dx - 9 * s, dy - 26 * s, 18 * s, 52 * s, "#4a4f57", radius=2 * s)
    doc.rect(page, dx - 26 * s, dy - 9 * s, 52 * s, 18 * s, "#4a4f57", radius=2 * s)
    ax, ay = x + 122 * s, y + 158 * s
    for px, py, lab in (
        (ax, ay - 17 * s, "X"),
        (ax + 17 * s, ay, "A"),
        (ax, ay + 17 * s, "B"),
        (ax - 17 * s, ay, "Y"),
    ):
        doc.ellipse(page, px - 8 * s, py - 8 * s, 16 * s, 16 * s, "#3a3f46", "#8b919a", 0.7)
        doc.text(page, px, py + 3 * s, lab, 6.5 * s, "#f0f2f4", "Bold", "center")
    doc.ellipse(page, x + 22 * s, y + 214 * s, 30 * s, 30 * s, "#3a3f46", "#8b919a", 1.2)
    doc.ellipse(page, x + 31 * s, y + 223 * s, 12 * s, 12 * s, "#6b7280")
    doc.ellipse(page, x + 116 * s, y + 214 * s, 30 * s, 30 * s, "#3a3f46", "#8b919a", 1.2)
    doc.ellipse(page, x + 125 * s, y + 223 * s, 12 * s, 12 * s, "#6b7280")
    for i, lab in enumerate(("SEL", "STA", "FN")):
        bx = x + 58 * s + i * 18 * s
        doc.ellipse(page, bx, y + 226 * s, 16 * s, 8 * s, "#4a4f57")
        doc.text(page, bx + 8 * s, y + 232 * s, lab, 4 * s, "#d0d4da", "Bold", "center")
    for i, lab in enumerate(("L2", "L1", "R1", "R2")):
        bx = x + (14 + i * 36) * s
        doc.rect(page, bx, y - 8 * s, 30 * s, 10 * s, "#4a4f57", radius=3)
        doc.text(page, bx + 15 * s, y - 1 * s, lab, 6, "#d0d4da", "Bold", "center")
    return {
        "l2": (x + 29 * s, y - 8 * s),
        "l1": (x + 65 * s, y - 8 * s),
        "r1": (x + 101 * s, y - 8 * s),
        "r2": (x + 137 * s, y - 8 * s),
        "screen": (sx + sw / 2, sy + sh / 2),
        "dpad": (dx, dy),
        "abxy": (ax, ay),
        "lstick": (x + 37 * s, y + 229 * s),
        "rstick": (x + 131 * s, y + 229 * s),
        "select": (x + 66 * s, y + 230 * s),
        "start": (x + 84 * s, y + 230 * s),
        "fn": (x + 102 * s, y + 230 * s),
        "body": (x + w / 2, y + h),
    }


def callout(
    doc: Doc,
    page: int,
    src: tuple[float, float],
    tx: float,
    ty: float,
    label: str,
    align: str = "left",
    width: float = 150,
) -> None:
    end_x = tx + width if align == "right" else tx
    doc.line(page, src[0], src[1], end_x, ty + 6, TEAL, 0.9)
    doc.ellipse(page, src[0] - 2.2, src[1] - 2.2, 4.4, 4.4, TEAL)
    if align == "right":
        doc.text(page, tx, ty + 2, label, 8, INK, BOLD, width=width, height=32)
    else:
        doc.text(page, tx, ty + 2, label, 8, INK, BOLD, width=width, height=32)


def cover(doc: Doc, t: dict, lang: str) -> None:
    p = 0
    doc.rect(p, 0, 0, A4_W, A4_H, NAVY)
    doc.rect(p, 0, 0, 10, A4_H, TEAL)
    doc.text(p, 40, 78, t["cover_kicker"], 11, TEAL, "Bold")
    doc.text(p, 40, 128, t["cover_title"], 32, "#ffffff", "Bold")
    doc.text(p, 40, 168, t["cover_sub"], 13, "#d7efe8", width=500, height=48)
    draw_rg40(doc, p, 70, 240, 0.92)
    draw_r36s(doc, p, 300, 248, 0.92)
    doc.rect(p, 40, 700, 515, 2, TEAL)
    doc.text(p, 40, 728, t["cover_foot"], 10, "#d7efe8")
    doc.text(p, 40, 752, t["cover_date"], 10, TEAL, "Bold")
    doc.text(p, 40, 800, "RG40XX V  ·  R36S", 10, "#d7efe8")


def contents(doc: Doc, t: dict) -> None:
    p = 1
    header(doc, p, t["run_left"], t["contents"])
    footer(doc, p, t["run_foot"])
    title_block(doc, p, t["how_kicker"], t["contents"], t["contents_lead"])
    y = 160
    for num, title, blurb in t["toc"]:
        doc.text(p, 36, y + 16, num, 16, TEAL, "Bold")
        doc.text(p, 78, y + 12, title, 13, INK, "Bold")
        doc.text(p, 78, y + 30, blurb, 10, MUTED, width=470, height=20)
        y += 50


def overview(doc: Doc, t: dict) -> None:
    p = 2
    header(doc, p, t["run_left"], t["toc"][0][1])
    footer(doc, p, t["run_foot"])
    title_block(doc, p, t["over_kicker"], t["over_title"], t["over_lead"])
    y = 160
    for title, body in t["over_cards"]:
        card(doc, p, 36, y, 523, 78)
        doc.rect(p, 36, y, 6, 78, TEAL)
        doc.text(p, 56, y + 24, title, 12, INK, "Bold")
        doc.text(p, 56, y + 44, body, 10, BODY, width=488, height=36)
        y += 90
    doc.place(p, REPO / "images" / "play.png", 36, 530, 250, 188)
    doc.place(p, REPO / "images" / "files.png", 309, 530, 250, 188)
    doc.text(p, 36, 732, t["over_need"], 10, MUTED, width=523, height=48)


def buttons_rg40(doc: Doc, t: dict) -> None:
    p = 3
    header(doc, p, t["run_left"], t["toc"][1][1])
    footer(doc, p, t["run_foot"])
    title_block(doc, p, t["btn_kicker"], t["rg_title"], t["rg_lead"])
    pts = draw_rg40(doc, p, 214, 168, 1.0)
    callout(doc, p, pts["l1"], 28, 148, t["c_l1"], "right", 168)
    callout(doc, p, pts["l2"], 28, 176, t["c_l2"], "right", 168)
    callout(doc, p, pts["dpad"], 28, 248, t["c_dpad"], "right", 168)
    callout(doc, p, pts["stick"], 28, 328, t["c_stick"], "right", 168)
    callout(doc, p, pts["r1"], 400, 148, t["c_r1"], "left", 168)
    callout(doc, p, pts["r2"], 400, 176, t["c_r2"], "left", 168)
    callout(doc, p, pts["abxy"], 400, 248, t["c_abxy"], "left", 168)
    callout(doc, p, pts["menu"], 400, 318, t["c_menu"], "left", 168)
    callout(doc, p, pts["select"], 400, 346, t["c_select"], "left", 168)
    callout(doc, p, pts["start"], 400, 374, t["c_start"], "left", 168)
    # table
    y = 500
    doc.text(p, 36, y, t["always_title"], 12, INK, "Bold")
    y += 16
    for name, role in t["always_rows"]:
        doc.rect(p, 36, y, 523, 22, SOFT if (y // 22) % 2 == 0 else CARD)
        doc.text(p, 46, y + 15, name, 9, TEAL_DARK, "Bold")
        doc.text(p, 150, y + 15, role, 9, BODY)
        y += 22
    doc.text(p, 36, 760, t["rg_ports"], 9, MUTED, width=523, height=36)


def buttons_r36s(doc: Doc, t: dict) -> None:
    p = 4
    header(doc, p, t["run_left"], t["toc"][2][1])
    footer(doc, p, t["run_foot"])
    title_block(doc, p, t["btn_kicker"], t["r36_title"], t["r36_lead"])
    pts = draw_r36s(doc, p, 214, 168, 1.0)
    callout(doc, p, pts["l1"], 28, 148, t["c_l1"], "right", 168)
    callout(doc, p, pts["l2"], 28, 176, t["c_l2"], "right", 168)
    callout(doc, p, pts["dpad"], 28, 248, t["c_dpad"], "right", 168)
    callout(doc, p, pts["lstick"], 28, 328, t["c_stick"], "right", 168)
    callout(doc, p, pts["r1"], 400, 148, t["c_r1"], "left", 168)
    callout(doc, p, pts["r2"], 400, 176, t["c_r2"], "left", 168)
    callout(doc, p, pts["abxy"], 400, 248, t["c_abxy"], "left", 168)
    callout(doc, p, pts["fn"], 400, 318, t["c_fn"], "left", 168)
    callout(doc, p, pts["select"], 400, 346, t["c_select"], "left", 168)
    callout(doc, p, pts["start"], 400, 374, t["c_start"], "left", 168)
    y = 500
    doc.text(p, 36, y, t["r36_diff_title"], 12, INK, "Bold")
    y += 18
    for title, body in t["r36_diffs"]:
        card(doc, p, 36, y, 523, 62)
        doc.rect(p, 36, y, 6, 62, TEAL)
        doc.text(p, 54, y + 22, title, 11, INK, "Bold")
        doc.text(p, 54, y + 40, body, 10, BODY, width=490, height=24)
        y += 72
    doc.text(p, 36, 760, t["r36_ports"], 9, MUTED, width=523, height=36)


def everyday(doc: Doc, t: dict) -> None:
    p = 5
    header(doc, p, t["run_left"], t["toc"][3][1])
    footer(doc, p, t["run_foot"])
    title_block(doc, p, t["day_kicker"], t["day_title"], t["day_lead"])
    y = 158
    for i, (title, body) in enumerate(t["day_steps"], 1):
        doc.ellipse(p, 36, y, 26, 26, TEAL)
        doc.text(p, 49, y + 18, str(i), 11, "#ffffff", "Bold", "center")
        doc.text(p, 74, y + 12, title, 12, INK, "Bold")
        doc.text(p, 74, y + 30, body, 10, BODY, width=480, height=36)
        y += 72
    card(doc, p, 36, 600, 523, 150)
    doc.rect(p, 36, 600, 6, 150, TEAL)
    doc.text(p, 56, 626, t["day_connect_title"], 12, INK, "Bold")
    doc.text(p, 56, 648, t["day_connect"], 10, BODY, width=488, height=90)


def screens(doc: Doc, t: dict) -> None:
    p = 6
    header(doc, p, t["run_left"], t["toc"][4][1])
    footer(doc, p, t["run_foot"])
    title_block(doc, p, t["scr_kicker"], t["scr_title"], t["scr_lead"])
    # five screen chips
    names = t["screen_names"]
    x = 36
    for i, name in enumerate(names):
        doc.rect(p, x, 156, 96, 36, TEAL if i == 0 else SOFT, radius=6)
        doc.text(p, x + 48, 179, name, 9, "#ffffff" if i == 0 else TEAL_DARK, "Bold", "center")
        if i < 4:
            doc.text(p, x + 100, 179, "›", 14, TEAL, "Bold")
        x += 106
    doc.text(p, 36, 214, t["scr_lr"], 10, BODY, width=523, height=28)
    shots = [
        (REPO / "images" / "devices.png", t["screen_names"][0], t["scr_dev"]),
        (REPO / "images" / "play.png", t["screen_names"][2], t["scr_play"]),
        (REPO / "images" / "library.png", t["screen_names"][3], t["scr_files"]),
        (REPO / "images" / "settings.png", t["screen_names"][4], t["scr_set"]),
    ]
    positions = [(36, 250), (309, 250), (36, 500), (309, 500)]
    for (path, name, blurb), (x, y) in zip(shots, positions):
        doc.place(p, path, x, y, 250, 188)
        doc.text(p, x, y + 204, name, 10, INK, "Bold")
        doc.text(p, x, y + 218, blurb, 8, MUTED, width=250, height=22)


def play_notes(doc: Doc, t: dict) -> None:
    p = 7
    header(doc, p, t["run_left"], t["toc"][5][1])
    footer(doc, p, t["run_foot"])
    title_block(doc, p, t["play_kicker"], t["play_title"], t["play_lead"])
    # note map
    notes = t["note_map"]
    # d-pad cluster
    dpad = [("left", 90, 250), ("up", 150, 200), ("down", 150, 300), ("right", 210, 250)]
    face = [("Y", 360, 250), ("X", 420, 200), ("B", 420, 300), ("A", 480, 250)]
    for key, x, y in dpad + face:
        lab, note = notes[key]
        doc.ellipse(p, x - 28, y - 28, 56, 56, SOFT, TEAL, 1.4)
        doc.text(p, x, y - 2, note, 14, INK, "Bold", "center")
        doc.text(p, x, y + 14, lab, 8, MUTED, "Regular", "center")
    doc.ellipse(p, 232, 222, 56, 56, NAVY)
    doc.text(p, 260, 246, t["octave"], 8, "#d7efe8", "Bold", "center")
    doc.text(p, 260, 262, "4", 16, "#ffffff", "Bold", "center")
    doc.place(p, REPO / "images" / "play.png", 36, 360, 250, 188)
    card(doc, p, 309, 360, 250, 188)
    doc.text(p, 325, 386, t["play_how_title"], 12, INK, "Bold")
    yy = 408
    for line in t["play_how"]:
        doc.text(p, 325, yy, line, 10, BODY, width=218, height=28)
        yy += 32
    doc.text(p, 36, 580, t["play_table_title"], 12, INK, "Bold")
    y = 596
    for name, role in t["play_rows"]:
        doc.rect(p, 36, y, 523, 22, SOFT if (y // 22) % 2 == 0 else CARD)
        doc.text(p, 46, y + 15, name, 9, TEAL_DARK, "Bold")
        doc.text(p, 150, y + 15, role, 9, BODY)
        y += 22


def files_page(doc: Doc, t: dict) -> None:
    p = 8
    header(doc, p, t["run_left"], t["toc"][6][1])
    footer(doc, p, t["run_foot"])
    title_block(doc, p, t["files_kicker"], t["files_title"], t["files_lead"])
    doc.place(p, REPO / "images" / "library.png", 36, 156, 250, 188)
    doc.place(p, REPO / "images" / "files.png", 309, 156, 250, 188)
    y = 364
    for name, role in t["files_rows"]:
        doc.rect(p, 36, y, 523, 24, SOFT if (y // 24) % 2 == 0 else CARD)
        doc.text(p, 46, y + 16, name, 9, TEAL_DARK, "Bold")
        doc.text(p, 170, y + 16, role, 9, BODY)
        y += 24
    card(doc, p, 36, 620, 523, 130)
    doc.rect(p, 36, 620, 6, 130, TEAL)
    doc.text(p, 56, 646, t["files_note_title"], 12, INK, "Bold")
    doc.text(p, 56, 668, t["files_note"], 10, BODY, width=488, height=70)


def other_screens(doc: Doc, t: dict) -> None:
    p = 9
    header(doc, p, t["run_left"], t["toc"][7][1])
    footer(doc, p, t["run_foot"])
    title_block(doc, p, t["oth_kicker"], t["oth_title"], t["oth_lead"])
    doc.place(p, REPO / "images" / "devices.png", 36, 156, 250, 188)
    doc.place(p, REPO / "images" / "settings.png", 309, 156, 250, 188)
    y = 364
    doc.text(p, 36, y, t["dev_title"], 12, INK, "Bold")
    y += 14
    for name, role in t["dev_rows"]:
        doc.rect(p, 36, y, 523, 22, SOFT if (y // 22) % 2 == 0 else CARD)
        doc.text(p, 46, y + 15, name, 9, TEAL_DARK, "Bold")
        doc.text(p, 170, y + 15, role, 9, BODY)
        y += 22
    y += 28
    doc.text(p, 36, y, t["set_title"], 12, INK, "Bold")
    y += 14
    for name, role in t["set_rows"]:
        doc.rect(p, 36, y, 523, 22, SOFT if (y // 22) % 2 == 0 else CARD)
        doc.text(p, 46, y + 15, name, 9, TEAL_DARK, "Bold")
        doc.text(p, 170, y + 15, role, 9, BODY)
        y += 22
    doc.text(p, 36, 760, t["mon_note"], 9, MUTED, width=523, height=36)


def usbdisk(doc: Doc, t: dict) -> None:
    p = 10
    header(doc, p, t["run_left"], t["toc"][8][1])
    footer(doc, p, t["run_foot"])
    title_block(doc, p, t["usb_kicker"], t["usb_title"], t["usb_lead"])
    y = 156
    for i, line in enumerate(t["usb_steps"], 1):
        doc.ellipse(p, 36, y, 22, 22, TEAL)
        doc.text(p, 47, y + 15, str(i), 10, "#ffffff", "Bold", "center")
        doc.text(p, 68, y + 4, line, 10, BODY, width=490, height=40)
        y += 50
    doc.place(p, REPO / "images" / "usbdisk-help.png", 36, 468, 250, 150)
    doc.place(p, REPO / "images" / "usbdisk-files.png", 309, 468, 250, 150)
    y = 632
    for name, role in t["usb_rows"]:
        doc.rect(p, 36, y, 523, 22, SOFT if (y // 22) % 2 == 0 else CARD)
        doc.text(p, 46, y + 15, name, 9, TEAL_DARK, "Bold")
        doc.text(p, 170, y + 15, role, 9, BODY)
        y += 22


def problems(doc: Doc, t: dict) -> None:
    p = 11
    header(doc, p, t["run_left"], t["toc"][9][1])
    footer(doc, p, t["run_foot"])
    title_block(doc, p, t["pb_kicker"], t["pb_title"], t["pb_lead"])
    y = 158
    for seen, todo in t["pb_rows"]:
        card(doc, p, 36, y, 523, 70)
        doc.rect(p, 36, y, 6, 70, TEAL)
        doc.text(p, 54, y + 24, seen, 11, INK, "Bold")
        doc.text(p, 54, y + 44, todo, 10, BODY, width=490, height=28)
        y += 80
    card(doc, p, 36, 650, 523, 110)
    doc.rect(p, 36, 650, 6, 110, "#c45c26")
    doc.text(p, 54, 674, t["safe_title"], 12, WARN, "Bold")
    doc.text(p, 54, 694, t["safe_body"], 10, BODY, width=490, height=56)


FR = {
    "cover_kicker": "MANUEL D'UTILISATION",
    "cover_title": "MIDI Player",
    "cover_sub": "Les boutons, les écrans et les gestes, pour la RG40XX V et la R36S.",
    "cover_foot": "Documentation illustrée, dessinée dans VectorCraft",
    "cover_date": "Janvier 2027",
    "run_left": "MIDI PLAYER",
    "run_foot": "Manuel  ·  RG40XX V et R36S",
    "contents": "Sommaire",
    "how_kicker": "COMMENT LIRE CE LIVRET",
    "contents_lead": "Un manuel A4 pour tenir la console, brancher un instrument et trouver chaque fonction.",
    "toc": [
        ("03", "La console devient une boîte MIDI", "Ce qu'elle fait, et ce qu'il faut brancher."),
        ("04", "Boutons de la RG40XX V", "Le rôle de chaque touche, dessiné sur la console."),
        ("05", "Boutons de la R36S", "Même logiciel, autre boîtier : FN, sticks, ports DC et OTG."),
        ("06", "Gestes de tous les jours", "Allumer, brancher, couper le son, tout arrêter, éteindre."),
        ("07", "Les cinq écrans", "L1 et R1 font le tour de l'interface."),
        ("08", "Jouer des notes", "La croix et A B X Y deviennent un petit clavier."),
        ("09", "Lire un morceau", "Bibliothèque, lecture, pause, tempo."),
        ("10", "Appareils, moniteur, réglages", "Choisir l'instrument, voir les messages, changer la langue."),
        ("11", "Ajouter des fichiers", "Tenir Menu ou FN au démarrage : la console devient un disque USB."),
        ("12", "Si quelque chose ne va pas", "Note bloquée, écran MUET, adaptateur trop bon marché."),
    ],
    "over_kicker": "VUE D'ENSEMBLE",
    "over_title": "Une console, un instrument",
    "over_lead": "La console démarre dans le lecteur. Pas de menu de jeux. Elle envoie du MIDI, et joue le son elle-même.",
    "over_cards": [
        ("Lire un fichier MIDI", "Parcourir les dossiers, lancer un morceau, changer le tempo de 50 à 150 %. Sur un Disklavier, les touches du piano bougent."),
        ("Jouer avec les boutons", "Huit boutons jouent une gamme. L'octave, le canal et la vélocité se règlent."),
        ("Écouter aussi", "Les notes reçues s'affichent au Moniteur. Select les fait entendre dans le haut-parleur."),
        ("Aucune note coincée", "Menu, ou FN sur la R36S, arrête tout. Pause, stop et sortie relâchent notes et pédales."),
    ],
    "over_need": "Il faut la console avec notre système, sur une carte à part, et pour un instrument un adaptateur USB MIDI. La RG40XX V demande aussi un adaptateur USB-C OTG. Sur la R36S, l'adaptateur va dans le port marqué OTG, pas DC. L'installation de la carte est dans le README du dépôt.",
    "btn_kicker": "LES BOUTONS",
    "rg_title": "RG40XX V, vue de face",
    "rg_lead": "Les noms sont ceux imprimés sur la console. Le stick ne sert pas au lecteur.",
    "r36_title": "R36S, vue de face",
    "r36_lead": "Même application. La touche Menu s'appelle FN. Les deux sticks ne servent pas.",
    "c_l1": "L1  écran précédent",
    "c_l2": "L2  octave / tempo −",
    "c_r1": "R1  écran suivant",
    "c_r2": "R2  octave / tempo +",
    "c_dpad": "Croix  notes ou déplacement",
    "c_abxy": "A B X Y  notes ou A confirmer",
    "c_stick": "Stick  inutilisé",
    "c_menu": "Menu  tout arrêter",
    "c_fn": "FN  tout arrêter",
    "c_select": "Select  haut-parleur",
    "c_start": "Start  lecture / pause",
    "always_title": "Boutons qui agissent depuis n'importe quel écran",
    "always_rows": [
        ("L1 / R1", "Écran précédent / suivant"),
        ("Select", "Coupe ou rend le haut-parleur, sans arrêter le MIDI"),
        ("Start", "Lecture ou pause du morceau"),
        ("Menu", "Arrête le morceau et envoie « toutes notes coupées »"),
        ("Volume", "Volume du synthétiseur"),
        ("Power", "Un appui bref éteint proprement. Le maintenir coupe le courant."),
    ],
    "rg_ports": "Le port USB-C sert à l'adaptateur OTG, donc à l'instrument, ou au câble vers l'ordinateur en mode disque. Les deux ne peuvent pas être branchés ensemble. Les touches de volume sont sur le côté.",
    "r36_diff_title": "Ce qui change par rapport à la RG40XX V",
    "r36_diffs": [
        ("FN à la place de Menu", "Dans le lecteur, FN arrête le morceau et coupe toutes les notes. Au démarrage, la tenir ouvre le disque USB."),
        ("Deux ports USB-C", "DC charge seulement. OTG est le port de données : adaptateur MIDI, ou câble vers l'ordinateur."),
        ("Deux sticks", "Comme le stick de la RG40XX V, ils ne commandent rien dans cette version."),
    ],
    "r36_ports": "Les libellés à l'écran disent Menu : sur cette console, c'est la touche FN. Le volume est sur le côté.",
    "day_kicker": "PREMIERS GESTES",
    "day_title": "Allumer, jouer, éteindre",
    "day_lead": "La carte de notre système est dans l'emplacement 1. La carte d'origine reste de côté.",
    "day_steps": [
        ("Allumer", "Sur la RG40XX V l'écran reste noir environ 7 secondes, puis une image. L'interface suit vers 20 secondes. La R36S montre aussi l'image, puis le lecteur."),
        ("Choisir un écran", "R1 avance : Appareils, Moniteur, Jouer, Fichiers, Réglages. L1 revient en arrière."),
        ("Brancher l'instrument", "L'adaptateur peut être branché avant ou après le démarrage. Le haut-parleur se coupe alors : l'écran affiche MUET."),
        ("Tout arrêter", "Menu, ou FN, arrête le morceau et relâche toutes les notes. À utiliser si une touche du piano reste enfoncée."),
        ("Éteindre", "Après 5 minutes sans bouton, sans morceau et sans note reçue, la console s'éteint. Un avertissement dure 30 secondes : un bouton la laisse allumée."),
    ],
    "day_connect_title": "Haut-parleur et instrument",
    "day_connect": "Sans instrument, les boutons et les fichiers jouent dans le haut-parleur. Avec un instrument branché, le son de la console se coupe, parce que l'instrument joue déjà. Select le rallume, jusqu'au prochain démarrage. Le haut-parleur revient tout seul quand l'adaptateur est retiré. Un casque coupe le haut-parleur.",
    "scr_kicker": "L'INTERFACE",
    "scr_title": "Cinq écrans, deux gâchettes",
    "scr_lead": "Le nom de l'écran est en haut. La batterie est à droite. En bas, une ligne rappelle les boutons utiles.",
    "screen_names": ["Appareils", "Moniteur", "Jouer", "Fichiers", "Réglages"],
    "scr_lr": "L1 et R1 tournent dans cet ordre, et reviennent au premier après le dernier. Le reste des boutons dépend de l'écran.",
    "scr_dev": "Liste des ports MIDI. A connecte ou déconnecte.",
    "scr_play": "Les huit boutons de notes, l'octave, le clavier de 88 touches.",
    "scr_files": "Dossiers, morceaux, lecture en cours.",
    "scr_set": "Canal, vélocité, arrêt automatique, langue.",
    "play_kicker": "ÉCRAN JOUER",
    "play_title": "Huit boutons, une gamme",
    "play_lead": "À l'écran Jouer, la croix et A B X Y n'envoient plus un déplacement : ils jouent des notes. Relâcher le bouton coupe la note.",
    "octave": "Octave",
    "note_map": {
        "left": ("gauche", "C"),
        "down": ("bas", "D"),
        "up": ("haut", "E"),
        "right": ("droite", "F"),
        "Y": ("Y", "G"),
        "B": ("B", "A"),
        "X": ("X", "B"),
        "A": ("A", "C"),
    },
    "play_how_title": "Sur cet écran",
    "play_how": [
        "L2 baisse l'octave, R2 la monte. De 0 à 8.",
        "Le canal et la vélocité se règlent dans Réglages.",
        "Select coupe le haut-parleur. Menu, ou FN, coupe toutes les notes.",
        "Hors de Jouer, A confirme et B revient en arrière.",
    ],
    "play_table_title": "Rappel",
    "play_rows": [
        ("Croix", "Do, ré, mi, fa de l'octave affichée"),
        ("Y B X A", "Sol, la, si, do de l'octave suivante"),
        ("L2 / R2", "Octave − / +"),
        ("Select", "Haut-parleur coupé ou non"),
        ("Menu / FN", "Toutes notes coupées"),
    ],
    "files_kicker": "ÉCRAN FICHIERS",
    "files_title": "Choisir et lire un morceau",
    "files_lead": "Les dossiers sont ceux de la bibliothèque. Un morceau part vers l'instrument, ou vers le haut-parleur s'il n'y en a pas.",
    "files_rows": [
        ("Haut / bas", "Ligne précédente / suivante"),
        ("Gauche / droite", "Sauter de huit lignes"),
        ("A", "Ouvrir un dossier, ou lire le fichier"),
        ("B", "Revenir au dossier parent"),
        ("Start", "Pause ou reprise, même depuis un autre écran"),
        ("L2 / R2", "Tempo − / +, de 50 à 150 %, par pas de 5"),
        ("Menu / FN", "Arrêter le morceau et relâcher notes et pédales"),
    ],
    "files_note_title": "Pendant la lecture",
    "files_note": "Le bas de l'écran montre le titre, le temps et le tempo. Start met en pause sans quitter l'écran où vous êtes. Pour ajouter ou retirer des fichiers, voir la page du disque USB. Les titres viennent d'une transcription automatique : certains sont faux.",
    "oth_kicker": "LES AUTRES ÉCRANS",
    "oth_title": "Appareils, moniteur, réglages",
    "oth_lead": "Appareils choisit l'instrument. Moniteur liste ce qui arrive. Réglages garde le canal, la vélocité, l'arrêt et la langue.",
    "dev_title": "Appareils",
    "dev_rows": [
        ("Haut / bas", "Choisir un port dans la liste"),
        ("A", "Connecter, ou déconnecter s'il l'est déjà"),
        ("Un seul appareil", "Il est connecté tout seul à l'arrivée"),
    ],
    "set_title": "Réglages",
    "set_rows": [
        ("Haut / bas", "Choisir la ligne"),
        ("Gauche / droite", "Changer la valeur"),
        ("A", "Comme droite, pour l'arrêt automatique et la langue"),
        ("Langue", "English, français, Deutsch, Nederlands, español, italiano"),
        ("Arrêt auto", "Oui par défaut. Non le désactive. Le choix est gardé."),
    ],
    "mon_note": "Moniteur : les messages MIDI défilent, avec le canal et les valeurs. Select et Menu, ou FN, restent actifs. L'écran Jouer fonctionne sans adaptateur.",
    "usb_kicker": "DISQUE USB",
    "usb_title": "Ajouter ou retirer des morceaux",
    "usb_lead": "Tenir Menu, ou FN sur la R36S, dès l'allumage, jusqu'à l'écran du disque. L'image de démarrage le rappelle.",
    "usb_steps": [
        "Débrancher l'adaptateur MIDI. Le port de données ne peut pas parler à l'ordinateur et à l'adaptateur en même temps.",
        "Lire l'écran Aide. L1 ou R1 ouvre Fichiers, pour parcourir ou supprimer sur la console.",
        "Brancher un câble USB de données, pas un câble de charge seule. Sur la R36S : port OTG.",
        "L'ordinateur voit un disque nommé MIDI. Copier les fichiers .mid dans les dossiers des compositeurs.",
        "Éjecter le disque sur l'ordinateur, puis débrancher le câble.",
        "Appuyer sur Start, confirmer, et redémarrer sans tenir Menu ni FN.",
    ],
    "usb_rows": [
        ("L1 / R1", "Aide ou Fichiers"),
        ("A", "Ouvrir un dossier"),
        ("B", "Dossier parent"),
        ("X", "Demander la suppression, puis A pour confirmer"),
        ("Start", "Demander le redémarrage vers le lecteur"),
    ],
    "pb_kicker": "EN CAS DE PROBLÈME",
    "pb_title": "Ce que l'écran montre",
    "pb_lead": "Le premier réflexe, si une note ne s'arrête pas : Menu, ou FN sur la R36S.",
    "pb_rows": [
        ("Une note ne s'arrête pas", "Appuyer sur Menu, ou FN. Si le piano garde la touche, éteindre l'instrument."),
        ("Pas de son, et MUET à l'écran", "Normal avec un instrument branché. Select rallume le haut-parleur."),
        ("Du texte à la place de l'image", "L'application n'a pas démarré. Le texte dit pourquoi. Elle réessaie toutes les 2 secondes."),
        ("Avertissement d'arrêt", "Il reste 30 secondes. N'importe quel bouton laisse la console allumée."),
        ("Autre chose", "Éteindre, puis rallumer. L'installation et les journaux sont dans le README du dépôt."),
    ],
    "safe_title": "Adaptateurs très bon marché",
    "safe_body": "Certains câbles USB MIDI perdent des messages quand beaucoup de notes arrivent. Une note peut rester jouée, ou une touche de piano tenue. Essayer un adaptateur neuf avec un morceau dense, rester près de l'instrument, et ne pas laisser un piano mécanique sans surveillance.",
}

EN = {
    "cover_kicker": "USER MANUAL",
    "cover_title": "MIDI Player",
    "cover_sub": "Buttons, screens and everyday steps, for the RG40XX V and the R36S.",
    "cover_foot": "Illustrated documentation, drawn in VectorCraft",
    "cover_date": "January 2027",
    "run_left": "MIDI PLAYER",
    "run_foot": "Manual  ·  RG40XX V and R36S",
    "contents": "Contents",
    "how_kicker": "HOW TO READ THIS BOOKLET",
    "contents_lead": "An A4 manual to hold the console, plug in an instrument, and find each function.",
    "toc": [
        ("03", "The console becomes a MIDI box", "What it does, and what to plug in."),
        ("04", "Buttons of the RG40XX V", "The role of each control, drawn on the console."),
        ("05", "Buttons of the R36S", "Same software, other case: FN, sticks, DC and OTG ports."),
        ("06", "Everyday steps", "Turn on, connect, mute, stop everything, turn off."),
        ("07", "The five screens", "L1 and R1 walk through the interface."),
        ("08", "Play notes", "The D-pad and A B X Y become a small keyboard."),
        ("09", "Play a piece", "Library, playback, pause, tempo."),
        ("10", "Devices, monitor, settings", "Choose the instrument, watch messages, change the language."),
        ("11", "Add files", "Hold Menu or FN at power-on: the console becomes a USB disk."),
        ("12", "If something goes wrong", "Stuck note, MUTED screen, cheap adapter."),
    ],
    "over_kicker": "OVERVIEW",
    "over_title": "One console, one instrument",
    "over_lead": "The console starts into the player. No game menu. It sends MIDI, and it can make the sound itself.",
    "over_cards": [
        ("Play a MIDI file", "Browse folders, start a piece, change the tempo from 50 to 150%. On a Disklavier, the piano keys move."),
        ("Play with the buttons", "Eight buttons play a scale. Octave, channel and velocity can be set."),
        ("Listen as well", "Received notes appear on Monitor. Select plays them on the speaker."),
        ("No stuck note", "Menu, or FN on the R36S, stops everything. Pause, stop and leave release notes and pedals."),
    ],
    "over_need": "You need the console with our system, on a spare card, and a USB MIDI adapter to reach an instrument. The RG40XX V also needs a USB-C OTG adapter. On the R36S the adapter goes in the port marked OTG, not DC. Writing the card is in the repository README.",
    "btn_kicker": "THE BUTTONS",
    "rg_title": "RG40XX V, front view",
    "rg_lead": "The names are those printed on the console. The stick is unused by the player.",
    "r36_title": "R36S, front view",
    "r36_lead": "Same application. The Menu key is marked FN. Both sticks are unused.",
    "c_l1": "L1  previous screen",
    "c_l2": "L2  octave / tempo −",
    "c_r1": "R1  next screen",
    "c_r2": "R2  octave / tempo +",
    "c_dpad": "D-pad  notes or move",
    "c_abxy": "A B X Y  notes, or A confirms",
    "c_stick": "Stick  unused",
    "c_menu": "Menu  stop everything",
    "c_fn": "FN  stop everything",
    "c_select": "Select  speaker",
    "c_start": "Start  play / pause",
    "always_title": "Buttons that work from any screen",
    "always_rows": [
        ("L1 / R1", "Previous / next screen"),
        ("Select", "Mute or unmute the speaker, without stopping MIDI"),
        ("Start", "Play or pause the song"),
        ("Menu", "Stop the song and send all notes off"),
        ("Volume", "Volume of the synthesizer"),
        ("Power", "A brief press shuts down cleanly. Holding it cuts the power."),
    ],
    "rg_ports": "The USB-C port takes the OTG adapter, and so the instrument, or the cable to the computer in disk mode. Both cannot be plugged in together. The volume keys are on the side.",
    "r36_diff_title": "What changes from the RG40XX V",
    "r36_diffs": [
        ("FN instead of Menu", "In the player, FN stops the song and releases every note. At power-on, holding it opens the USB disk."),
        ("Two USB-C ports", "DC only charges. OTG is the data port: MIDI adapter, or cable to the computer."),
        ("Two sticks", "Like the stick of the RG40XX V, they do nothing in this version."),
    ],
    "r36_ports": "On-screen hints say Menu: on this console, that is the FN key. Volume is on the side.",
    "day_kicker": "FIRST STEPS",
    "day_title": "Turn on, play, turn off",
    "day_lead": "The card of our system goes in slot 1. The original card stays aside.",
    "day_steps": [
        ("Turn on", "On the RG40XX V the screen stays black for about 7 seconds, then a picture. The interface follows at about 20 seconds. The R36S also shows the picture, then the player."),
        ("Choose a screen", "R1 moves on: Devices, Monitor, Play, Files, Settings. L1 goes back."),
        ("Plug in the instrument", "The adapter may be plugged before or after the start. The speaker then turns off: the screen shows MUTED."),
        ("Stop everything", "Menu, or FN, stops the song and releases every note. Use it if a piano key stays down."),
        ("Turn off", "After 5 minutes without a button, a song or a received note, the console turns off. A warning lasts 30 seconds: any button keeps it on."),
    ],
    "day_connect_title": "Speaker and instrument",
    "day_connect": "Without an instrument, the buttons and the files play on the speaker. With an instrument connected, the console sound turns off, because the instrument already plays. Select turns it back on, until the next start. The speaker returns when the adapter is unplugged. Headphones turn the speaker off.",
    "scr_kicker": "THE INTERFACE",
    "scr_title": "Five screens, two shoulders",
    "scr_lead": "The screen name is at the top. The battery is on the right. At the bottom, a line recalls the useful buttons.",
    "screen_names": ["Devices", "Monitor", "Play", "Files", "Settings"],
    "scr_lr": "L1 and R1 walk this list, and return to the first after the last. The other buttons depend on the screen.",
    "scr_dev": "List of MIDI ports. A connects or disconnects.",
    "scr_play": "The eight note buttons, the octave, the 88-key keyboard.",
    "scr_files": "Folders, pieces, playback in progress.",
    "scr_set": "Channel, velocity, automatic power-off, language.",
    "play_kicker": "PLAY SCREEN",
    "play_title": "Eight buttons, one scale",
    "play_lead": "On the Play screen, the D-pad and A B X Y no longer move a cursor: they play notes. Releasing the button stops the note.",
    "octave": "Octave",
    "note_map": {
        "left": ("left", "C"),
        "down": ("down", "D"),
        "up": ("up", "E"),
        "right": ("right", "F"),
        "Y": ("Y", "G"),
        "B": ("B", "A"),
        "X": ("X", "B"),
        "A": ("A", "C"),
    },
    "play_how_title": "On this screen",
    "play_how": [
        "L2 lowers the octave, R2 raises it. From 0 to 8.",
        "Channel and velocity are set in Settings.",
        "Select mutes the speaker. Menu, or FN, releases every note.",
        "Outside Play, A confirms and B goes back.",
    ],
    "play_table_title": "Reminder",
    "play_rows": [
        ("D-pad", "C, D, E, F of the octave shown"),
        ("Y B X A", "G, A, B, C of the next octave"),
        ("L2 / R2", "Octave − / +"),
        ("Select", "Speaker muted or not"),
        ("Menu / FN", "All notes off"),
    ],
    "files_kicker": "FILES SCREEN",
    "files_title": "Choose and play a piece",
    "files_lead": "The folders are those of the library. A song goes to the instrument, or to the speaker when there is none.",
    "files_rows": [
        ("Up / down", "Previous / next line"),
        ("Left / right", "Jump eight lines"),
        ("A", "Open a folder, or play the file"),
        ("B", "Back to the parent folder"),
        ("Start", "Pause or resume, even from another screen"),
        ("L2 / R2", "Tempo − / +, from 50 to 150%, in steps of 5"),
        ("Menu / FN", "Stop the song and release notes and pedals"),
    ],
    "files_note_title": "While a song plays",
    "files_note": "The bottom of the screen shows the title, the time and the tempo. Start pauses without leaving the screen you are on. To add or remove files, see the USB disk page. Titles come from an automatic transcription: some are wrong.",
    "oth_kicker": "THE OTHER SCREENS",
    "oth_title": "Devices, monitor, settings",
    "oth_lead": "Devices chooses the instrument. Monitor lists what arrives. Settings keep channel, velocity, power-off and language.",
    "dev_title": "Devices",
    "dev_rows": [
        ("Up / down", "Choose a port in the list"),
        ("A", "Connect, or disconnect if it already is"),
        ("A single device", "It is connected on its own when it appears"),
    ],
    "set_title": "Settings",
    "set_rows": [
        ("Up / down", "Choose the line"),
        ("Left / right", "Change the value"),
        ("A", "Same as right, for automatic power-off and language"),
        ("Language", "English, French, German, Dutch, Spanish, Italian"),
        ("Auto off", "On by default. Off disables it. The choice is kept."),
    ],
    "mon_note": "Monitor: MIDI messages scroll, with channel and values. Select and Menu, or FN, stay active. The Play screen works without an adapter.",
    "usb_kicker": "USB DISK",
    "usb_title": "Add or remove pieces",
    "usb_lead": "Hold Menu, or FN on the R36S, from power-on until the disk screen. The start-up picture reminds you of this.",
    "usb_steps": [
        "Unplug the MIDI adapter. The data port cannot talk to the computer and to the adapter at the same time.",
        "Read the Help screen. L1 or R1 opens Files, to browse or delete on the console.",
        "Plug a data USB cable, not a charge-only cable. On the R36S: the OTG port.",
        "The computer sees a disk named MIDI. Copy .mid files into the composer folders.",
        "Eject the disk on the computer, then unplug the cable.",
        "Press Start, confirm, and restart without holding Menu or FN.",
    ],
    "usb_rows": [
        ("L1 / R1", "Help or Files"),
        ("A", "Open a folder"),
        ("B", "Parent folder"),
        ("X", "Ask to delete, then A to confirm"),
        ("Start", "Ask to restart into the player"),
    ],
    "pb_kicker": "IF SOMETHING GOES WRONG",
    "pb_title": "What the screen shows",
    "pb_lead": "The first reflex, if a note does not stop: Menu, or FN on the R36S.",
    "pb_rows": [
        ("A note does not stop", "Press Menu, or FN. If the piano keeps the key down, turn the instrument off."),
        ("No sound, and MUTED on the screen", "Normal with an instrument connected. Select turns the speaker back on."),
        ("Text in place of the picture", "The application did not start. The text says why. It tries again every 2 seconds."),
        ("Power-off warning", "30 seconds remain. Any button keeps the console on."),
        ("Anything else", "Turn off, then on again. Install and logs are in the repository README."),
    ],
    "safe_title": "Very cheap adapters",
    "safe_body": "Some USB MIDI cables lose messages when many notes arrive at once. A note may keep playing, or a piano key stay down. Try a new adapter with a dense piece, stay near the instrument, and do not leave a player piano unattended.",
}


def build_doc(texts: dict, lang: str) -> Doc:
    doc = Doc()
    name = "MIDI_Player_Manuel_FR" if lang == "fr" else "MIDI_Player_Manual_EN"
    doc.new(name)
    cover(doc, texts, lang)
    contents(doc, texts)
    overview(doc, texts)
    buttons_rg40(doc, texts)
    buttons_r36s(doc, texts)
    everyday(doc, texts)
    screens(doc, texts)
    play_notes(doc, texts)
    files_page(doc, texts)
    other_screens(doc, texts)
    usbdisk(doc, texts)
    problems(doc, texts)
    return doc


def run_cli(commands: Path) -> None:
    result = subprocess.run(
        [str(CLI), "run", "--commands", str(commands)],
        capture_output=True,
        text=True,
    )
    log = BUILD / (commands.stem + ".log")
    log.write_text(result.stdout + "\n" + result.stderr)
    if result.returncode != 0:
        sys.stderr.write(result.stdout[-4000:] + result.stderr[-4000:])
        raise SystemExit(f"vectorcraft-cli failed for {commands}")
    for line in result.stdout.splitlines():
        if not line.strip():
            continue
        try:
            step = json.loads(line)
        except json.JSONDecodeError:
            continue
        if step.get("ok") is False or "error" in step and "result" not in step:
            raise SystemExit(f"step failed: {line[:500]}")


def build_one(lang: str, texts: dict) -> None:
    out = ROOT / lang
    pages = out / "pages"
    out.mkdir(parents=True, exist_ok=True)
    pages.mkdir(parents=True, exist_ok=True)
    stem = "MIDI_Player_Manuel_FR" if lang == "fr" else "MIDI_Player_Manual_EN"
    native = out / f"{stem}.vectorcraft"
    pdf = out / f"{stem}.pdf"
    png_stem = pages / stem
    doc = build_doc(texts, lang)
    doc.save_and_export(native, pdf, png_stem)
    commands = BUILD / f"{lang}.json"
    commands.write_text(json.dumps(doc.cmds))
    print(f"{lang}: {len(doc.cmds)} commands")
    run_cli(commands)
    # VectorCraft names multi-artboard PNGs stem-1.png …
    for i in range(1, PAGES + 1):
        src = pages / f"{stem}-Artboard-{i}.png"
        dst = pages / f"{i:02d}.png"
        if src.exists():
            shutil.move(src, dst)
    print(f"{lang}: wrote {native.name} and {pdf.name}")


def main() -> None:
    if not CLI.is_file():
        raise SystemExit(f"VectorCraft CLI not found: {CLI}")
    BUILD.mkdir(parents=True, exist_ok=True)
    langs = sys.argv[1:] or ["fr", "en"]
    mapping = {"fr": FR, "en": EN}
    for lang in langs:
        if lang not in mapping:
            raise SystemExit(f"unknown language {lang}")
        build_one(lang, mapping[lang])
    from sheet import main as sheet_main

    sheet_main(langs)


if __name__ == "__main__":
    main()
