#!/usr/bin/env python3
"""Make the picture shown while the console starts.

    ./make-splash.py            draw ours
    ./make-splash.py PICTURE    use another one, cropped to 640 x 480

Needs Pillow. Writes splash.png, to look at, and the same pixels in the format
of the console's screen, for the image.
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, ImageOps

HERE = Path(__file__).resolve().parent
FONTS = HERE / "../../player/fonts"
RAW = HERE / "../shared/splash.raw"
RG40_RAW = HERE / "userpatches/overlay/player/usr/local/share/player/splash.raw"
SIZE = (640, 480)
SMOOTH = 4

# The colours of the interface, see player/src/screens.rs.
BACKGROUND, WHITE, DIM, ACCENT = "#11141a", "#e8ecf2", "#8b95a5", "#35c2a5"


def draw():
    image = Image.new("RGB", [side * SMOOTH for side in SIZE], BACKGROUND)
    pen = ImageDraw.Draw(image)

    def key(x, y, width, height, colour):
        box = [side * SMOOTH for side in (x, y, x + width, y + height)]
        corners = (False, False, True, True)
        pen.rounded_rectangle(box, 5 * SMOOTH, colour, corners=corners)

    # One octave, with a C major chord.
    left, top = 180, 120
    for index in range(7):
        colour = ACCENT if index in (0, 2, 4) else WHITE
        key(left + index * 40, top, 37, 150, colour)
    for index in (0, 1, 3, 4, 5):
        key(left + index * 40 + 27, top, 23, 92, BACKGROUND)

    def text(y, words, font, size, colour):
        font = ImageFont.truetype(FONTS / font, size * SMOOTH)
        pen.text((320 * SMOOTH, y * SMOOTH), words, colour, font, anchor="mm")

    text(322, "MIDI Player", "DejaVuSans-Bold.ttf", 34, WHITE)
    text(362, "Starting", "DejaVuSans.ttf", 17, DIM)
    text(400, "Hold Menu to add files by USB", "DejaVuSans.ttf", 16, ACCENT)
    return image.resize(SIZE, Image.LANCZOS)


image = draw()
if len(sys.argv) > 1:
    image = ImageOps.fit(Image.open(sys.argv[1]).convert("RGB"), SIZE)
image.save(HERE / "splash.png", optimize=True)
pixels = image.convert("RGBA").tobytes("raw", "BGRA")
RAW.parent.mkdir(parents=True, exist_ok=True)
RAW.write_bytes(pixels)
RG40_RAW.parent.mkdir(parents=True, exist_ok=True)
RG40_RAW.write_bytes(pixels)
