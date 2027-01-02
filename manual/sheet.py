#!/usr/bin/env python3
"""One A4 landscape page: buttons, every screen, arrows on the explanations.

Drawn in VectorCraft, like the full manuals. See build.py.
"""

from __future__ import annotations

import json
import shutil

from build import (
    BODY,
    BOLD,
    BUILD,
    CARD,
    CLI,
    Doc,
    INK,
    LINE,
    MUTED,
    NAVY,
    REGULAR,
    ROOT,
    SOFT,
    TEAL,
    TEAL_DARK,
    WARN,
    draw_r36s,
    draw_rg40,
    run_cli,
)

LAND_W = 841.8897637795277
LAND_H = 595.2755905511812

SCREEN = "#11141a"
PANEL = "#1b2029"
DIM = "#8b95a5"
ACCENT = "#35c2a5"
TEXT = "#e8ecf2"

FR = {
    "kicker": "CONDENSÉ",
    "title": "MIDI Player",
    "sub": "Les écrans, avec une flèche sur chaque explication.",
    "rg": "RG40XX V",
    "r36": "R36S",
    "ports": "RG : Menu, USB-C.  R36S : FN, OTG.",
    "always": "Depuis tout écran",
    "always_rows": [
        ("L1 / R1", "Écran − / +"),
        ("Select", "Haut-parleur"),
        ("Start", "Lecture / pause"),
        ("Menu / FN", "Tout arrêter"),
        ("Volume", "Volume"),
    ],
    "nav": "L1 et R1 passent d'un écran à l'autre",
    "tabs": ["Appareils", "Moniteur", "Jouer", "Fichiers", "Réglages"],
    "usb_tabs": ["Aide", "Fichiers"],
    "screens": [
        {
            "kind": "devices",
            "title": "Appareils",
            "arrows": [
                ("A connecte ou déconnecte", 0.55, 0.42),
                ("MUET si un instrument est là", 0.90, 0.18),
            ],
        },
        {
            "kind": "monitor",
            "title": "Moniteur",
            "arrows": [
                ("Messages MIDI reçus", 0.42, 0.38),
                ("Select : les entendre", 0.78, 0.88),
            ],
        },
        {
            "kind": "play",
            "title": "Jouer",
            "arrows": [
                ("Croix et A B X Y : notes", 0.28, 0.42),
                ("L2 / R2 : octave", 0.52, 0.40),
            ],
        },
        {
            "kind": "files",
            "title": "Fichiers",
            "arrows": [
                ("A ouvre ou lit, B revient", 0.48, 0.42),
                ("Start pause, L2/R2 tempo", 0.55, 0.78),
            ],
        },
        {
            "kind": "settings",
            "title": "Réglages",
            "arrows": [
                ("Haut / bas : la ligne", 0.40, 0.38),
                ("Gauche / droite : la valeur", 0.78, 0.62),
            ],
        },
        {
            "kind": "usb",
            "title": "Disque USB",
            "arrows": [
                ("Tenir Menu ou FN au démarrage", 0.30, 0.14),
                ("L1 / R1 : Aide ou Fichiers", 0.55, 0.14),
            ],
        },
    ],
    "device": "DOREMiDi  MIDI 1",
    "connected": "Connecté",
    "monitor_lines": ["1  Note  C4", "1  Note  E4", "1  Note  G4"],
    "folder": "Chopin",
    "file_lines": ["Ballade Op. 23", "Etude Op. 10 No. 1", "Etude Op. 10 No. 2"],
    "settings": [
        ("Canal", "1"),
        ("Vélocité", "100"),
        ("Arrêt auto", "Oui"),
        ("Langue", "Français"),
    ],
    "usb_help": ["Débrancher l'adaptateur.", "Câble de données.", "Disque MIDI.", "Éjecter, puis Start."],
    "stop": "Note bloquée : Menu ou FN. Select si MUET.",
    "foot": "Condensé  ·  RG40XX V et R36S  ·  français",
}

EN = {
    "kicker": "QUICK SHEET",
    "title": "MIDI Player",
    "sub": "Every screen, with an arrow on each explanation.",
    "rg": "RG40XX V",
    "r36": "R36S",
    "ports": "RG: Menu, USB-C.  R36S: FN, OTG.",
    "always": "From any screen",
    "always_rows": [
        ("L1 / R1", "Screen − / +"),
        ("Select", "Speaker"),
        ("Start", "Play / pause"),
        ("Menu / FN", "Stop all"),
        ("Volume", "Volume"),
    ],
    "nav": "L1 and R1 move from one screen to the next",
    "tabs": ["Devices", "Monitor", "Play", "Files", "Settings"],
    "usb_tabs": ["Help", "Files"],
    "screens": [
        {
            "kind": "devices",
            "title": "Devices",
            "arrows": [
                ("A connects or disconnects", 0.55, 0.42),
                ("MUTED if an instrument is in", 0.90, 0.18),
            ],
        },
        {
            "kind": "monitor",
            "title": "Monitor",
            "arrows": [
                ("Received MIDI messages", 0.42, 0.38),
                ("Select: hear them", 0.78, 0.88),
            ],
        },
        {
            "kind": "play",
            "title": "Play",
            "arrows": [
                ("D-pad and A B X Y: notes", 0.28, 0.42),
                ("L2 / R2: octave", 0.52, 0.40),
            ],
        },
        {
            "kind": "files",
            "title": "Files",
            "arrows": [
                ("A opens or plays, B back", 0.48, 0.42),
                ("Start pause, L2/R2 tempo", 0.55, 0.78),
            ],
        },
        {
            "kind": "settings",
            "title": "Settings",
            "arrows": [
                ("Up / down: the line", 0.40, 0.38),
                ("Left / right: the value", 0.78, 0.62),
            ],
        },
        {
            "kind": "usb",
            "title": "USB disk",
            "arrows": [
                ("Hold Menu or FN at start", 0.30, 0.14),
                ("L1 / R1: Help or Files", 0.55, 0.14),
            ],
        },
    ],
    "device": "DOREMiDi  MIDI 1",
    "connected": "Connected",
    "monitor_lines": ["1  Note  C4", "1  Note  E4", "1  Note  G4"],
    "folder": "Chopin",
    "file_lines": ["Ballade Op. 23", "Etude Op. 10 No. 1", "Etude Op. 10 No. 2"],
    "settings": [
        ("Channel", "1"),
        ("Velocity", "100"),
        ("Auto off", "On"),
        ("Language", "English"),
    ],
    "usb_help": ["Unplug the adapter.", "Data cable.", "MIDI disk.", "Eject, then Start."],
    "stop": "Stuck note: Menu or FN. Select if MUTED.",
    "foot": "Quick sheet  ·  RG40XX V and R36S  ·  English",
}


def rows(doc: Doc, x: float, y: float, w: float, items: list[tuple[str, str]], name_w: float = 62) -> float:
    for i, (name, role) in enumerate(items):
        doc.rect(0, x, y, w, 14, SOFT if i % 2 == 0 else CARD)
        doc.text(0, x + 4, y + 10, name, 6.5, TEAL_DARK, BOLD)
        doc.text(0, x + name_w, y + 10, role, 6.5, BODY)
        y += 14
    return y


def mini_header(doc: Doc, t: dict, x: float, y: float, w: float, active: int, usb: bool = False) -> None:
    doc.rect(0, x, y, w, 16, PANEL)
    tabs = t["usb_tabs"] if usb else t["tabs"]
    doc.text(0, x + 8, y + 11, "L1", 5, DIM, BOLD)
    slot = (w - 36) / len(tabs)
    for i, name in enumerate(tabs):
        cx = x + 20 + slot * i + slot / 2
        on = i == active
        doc.text(0, cx, y + 11, name, 4.5, TEXT if on else DIM, BOLD if on else REGULAR, "center")
        if on:
            doc.rect(0, cx - 12, y + 13, 24, 1.5, ACCENT)
    doc.text(0, x + w - 8, y + 11, "R1", 5, DIM, BOLD, "right")


def mini_screen(doc: Doc, t: dict, kind: str, x: float, y: float, w: float, h: float) -> None:
    doc.rect(0, x, y, w, h, SCREEN, "#2c3442", 0.7, 3)
    if kind == "usb":
        mini_header(doc, t, x, y, w, 0, usb=True)
        ly = y + 28
        for line in t["usb_help"]:
            doc.text(0, x + 8, ly, line, 6, TEXT)
            ly += 12
        doc.rect(0, x, y + h - 12, w, 12, PANEL)
        doc.text(0, x + 6, y + h - 3, "L1/R1    Start", 5, DIM)
        return

    active = {"devices": 0, "monitor": 1, "play": 2, "files": 3, "settings": 4}[kind]
    mini_header(doc, t, x, y, w, active)
    doc.rect(0, x, y + h - 12, w, 12, PANEL)

    if kind == "devices":
        doc.rect(0, x + 6, y + 28, w - 12, 18, None, ACCENT, 0.8, 2)
        doc.text(0, x + 10, y + 40, t["device"], 6, TEXT)
        doc.text(0, x + w - 10, y + 40, t["connected"], 5.5, ACCENT, BOLD, "right")
        doc.text(0, x + w - 8, y + 24, "MUET" if t["kicker"] == "CONDENSÉ" else "MUTED", 5, "#f0a040", BOLD, "right")
        doc.text(0, x + 6, y + h - 3, "A connect", 5, DIM)
    elif kind == "monitor":
        ly = y + 28
        for line in t["monitor_lines"]:
            doc.text(0, x + 8, ly, line, 6, TEXT)
            ly += 12
        for i in range(14):
            doc.rect(0, x + 8 + i * ((w - 16) / 14), y + h - 28, (w - 18) / 14, 12, "#d9dee6" if i % 2 == 0 else "#1a1d23")
        doc.text(0, x + 6, y + h - 3, "Select mute", 5, DIM)
    elif kind == "play":
        pads = [
            (28, 58, "C"),
            (48, 40, "E"),
            (48, 76, "D"),
            (68, 58, "F"),
            (118, 58, "G"),
            (138, 40, "B"),
            (138, 76, "A"),
            (158, 58, "C"),
        ]
        for px, py, lab in pads:
            doc.ellipse(0, x + px - 8, y + py - 8, 16, 16, PANEL, ACCENT, 0.7)
            doc.text(0, x + px, y + py + 3, lab, 6, TEXT, BOLD, "center")
        doc.text(0, x + 93, y + 62, "4", 9, TEXT, BOLD, "center")
        doc.text(0, x + 6, y + h - 3, "L2/R2 octave", 5, DIM)
    elif kind == "files":
        doc.text(0, x + 8, y + 26, t["folder"], 6, DIM)
        ly = y + 36
        for i, line in enumerate(t["file_lines"]):
            if i == 1:
                doc.rect(0, x + 6, ly - 8, w - 12, 12, None, ACCENT, 0.7, 2)
                doc.text(0, x + 10, ly, line, 6, ACCENT, BOLD)
            else:
                doc.text(0, x + 10, ly, line, 6, TEXT)
            ly += 13
        doc.rect(0, x + 6, y + h - 26, w - 12, 12, PANEL, radius=2)
        doc.rect(0, x + 10, y + h - 22, 36, 3, ACCENT, radius=1)
        doc.text(0, x + 6, y + h - 3, "A play  Start pause", 5, DIM)
    elif kind == "settings":
        ly = y + 24
        for i, (name, value) in enumerate(t["settings"]):
            if i == 3:
                doc.rect(0, x + 6, ly - 2, w - 12, 14, None, ACCENT, 0.7, 2)
            doc.text(0, x + 10, ly + 8, name, 6, TEXT)
            doc.text(0, x + w - 10, ly + 8, value, 6, ACCENT if i == 3 else TEXT, BOLD, "right")
            ly += 16
        doc.text(0, x + 6, y + h - 3, "D-pad choose", 5, DIM)


def explain(doc: Doc, text: str, lx: float, ly: float, tx: float, ty: float) -> None:
    doc.arrow(0, lx + 6, ly - 8, tx, ty)
    doc.text(0, lx, ly, text, 6.5, BODY, width=190, height=12)


def build_sheet(t: dict, lang: str) -> Doc:
    doc = Doc()
    name = "MIDI_Player_Condense_FR" if lang == "fr" else "MIDI_Player_Quick_EN"
    doc.new(name, width="297 mm", height="210 mm", artboards=1)

    doc.rect(0, 0, 0, LAND_W, 28, NAVY)
    doc.rect(0, 0, 28, LAND_W, 3, TEAL)
    doc.text(0, 16, 19, t["kicker"], 8, TEAL, BOLD)
    doc.text(0, 88, 20, t["title"], 13, "#ffffff", BOLD)
    doc.text(0, LAND_W - 16, 19, t["sub"], 8, "#d7efe8", REGULAR, "right")

    # Left: consoles and always-on buttons
    doc.rect(0, 12, 38, 176, 528, CARD, LINE, 0.7, 6)
    doc.rect(0, 12, 38, 5, 528, TEAL)
    doc.text(0, 24, 54, t["rg"], 9, INK, BOLD)
    draw_rg40(doc, 0, 52, 60, 0.40)
    doc.text(0, 24, 186, t["r36"], 9, INK, BOLD)
    draw_r36s(doc, 0, 58, 196, 0.32)
    doc.text(0, 24, 292, t["ports"], 6.5, MUTED, width=152, height=20)
    doc.text(0, 24, 316, t["always"], 8, INK, BOLD)
    rows(doc, 24, 324, 152, t["always_rows"], 58)
    doc.rect(0, 24, 404, 152, 36, "#f8eee8", radius=4)
    doc.text(0, 30, 418, t["stop"], 6.5, WARN, width=140, height=20)

    # Screens with arrows
    doc.text(0, 200, 48, t["nav"], 8, INK, BOLD)
    doc.text(0, 700, 48, "L1", 8, TEAL, BOLD)
    doc.arrow(0, 718, 44, 688, 44)
    doc.arrow(0, 738, 44, 768, 44)
    doc.text(0, 774, 48, "R1", 8, TEAL, BOLD)

    positions = [
        (200, 68),
        (412, 68),
        (624, 68),
        (200, 292),
        (412, 292),
        (624, 292),
    ]
    sw, sh = 196, 122
    for spec, (sx, sy) in zip(t["screens"], positions):
        doc.text(0, sx, sy - 6, spec["title"], 8, INK, BOLD)
        mini_screen(doc, t, spec["kind"], sx, sy, sw, sh)
        for i, (label, px, py) in enumerate(spec["arrows"]):
            explain(doc, label, sx, sy + sh + 16 + i * 16, sx + sw * px, sy + sh * py)

    doc.rect(0, 0, LAND_H - 20, LAND_W, 20, NAVY)
    doc.text(0, 16, LAND_H - 7, t["foot"], 7, "#d7efe8")
    doc.text(0, LAND_W - 16, LAND_H - 7, "A4", 7, TEAL, BOLD, "right")
    return doc


def export_sheet(lang: str, texts: dict) -> None:
    out = ROOT / lang
    pages = out / "pages"
    out.mkdir(parents=True, exist_ok=True)
    pages.mkdir(parents=True, exist_ok=True)
    stem = "MIDI_Player_Condense_FR" if lang == "fr" else "MIDI_Player_Quick_EN"
    native = out / f"{stem}.vectorcraft"
    pdf = out / f"{stem}.pdf"
    png = pages / f"{stem}.png"
    doc = build_sheet(texts, lang)
    doc.add("file.saveAs", path=str(native), format="vectorcraft")
    doc.add("document.export", path=str(pdf), format="pdf", useArtboards=True)
    doc.add(
        "document.export",
        path=str(png),
        format="png",
        artboard=0,
        ppi=140,
        background="white",
    )
    commands = BUILD / f"sheet-{lang}.json"
    commands.write_text(json.dumps(doc.cmds))
    print(f"sheet {lang}: {len(doc.cmds)} commands")
    run_cli(commands)
    alt = pages / f"{stem}-Artboard-1.png"
    if alt.exists():
        shutil.move(alt, png)
    print(f"sheet {lang}: wrote {native.name} and {pdf.name}")


def main(langs: list[str] | None = None) -> None:
    if not CLI.is_file():
        raise SystemExit(f"VectorCraft CLI not found: {CLI}")
    BUILD.mkdir(parents=True, exist_ok=True)
    mapping = {"fr": FR, "en": EN}
    for lang in langs or ["fr", "en"]:
        export_sheet(lang, mapping[lang])


if __name__ == "__main__":
    import sys

    main(sys.argv[1:] or None)
