#!/usr/bin/env python3
"""Choose piano pieces from the Aria-MIDI dataset and give them readable names.

    ./select-aria-midi.py ~/Téléchargements/aria-midi-v1-ext ../midi

Writes one folder per composer. The titles come from the metadata of the
dataset, which was made automatically: some are wrong.
"""

import json
import shutil
import sys
from collections import defaultdict
from pathlib import Path

MIN_SCORE = 0.97  # quality of the recording, given by the dataset
MIN_RECORDINGS = 2  # a title seen once is often a mistake
MIN_PIECES = 5  # per composer
MAX_PIECES = 120

# Other spellings found in the dataset.
COMPOSERS = {
    "albeniz": "Albéniz", "bartok": "Bartók", "burgmuller": "Burgmüller",
    "dvorak": "Dvořák", "faure": "Fauré", "gliere": "Glière", "händel": "Handel",
    "liadov": "Lyadov", "macdowell": "MacDowell", "moshkovsky": "Moszkowski",
    "rachmaninov": "Rachmaninoff", "saint-saens": "Saint-Saëns",
    "skrjabin": "Scriabin", "skryabin": "Scriabin",
}
# Catalogues that are not opus numbers.
CATALOGUES = {"bach": "BWV", "mozart": "K.", "scarlatti": "K.", "handel": "HWV"}
FORMS = {"valse": "waltz", "sonatine": "sonatina", "variation": "variations"}


def title(piece):
    composer = piece["composer"]
    form = piece["form"]
    text = FORMS.get(form, form).capitalize()
    if "opus" in piece:
        catalogue = CATALOGUES.get(composer, "Op.")
        if composer == "schubert" and piece["opus"] > 173:
            catalogue = "D."
        text += f" {catalogue} {piece['opus']}"
    # In these catalogues, a number names a whole piece.
    if "piece_number" in piece and not ("opus" in piece and composer in CATALOGUES):
        text += f" No. {piece['piece_number']}"
    key = piece.get("key_signature")
    if key:
        note = key.removesuffix("m")
        note = note[0].upper() + note[1:].replace("b", "-flat").replace("#", "-sharp")
        text += f" in {note} {'minor' if key.endswith('m') else 'major'}"
    return text


def main():
    dataset, output = Path(sys.argv[1]), Path(sys.argv[2])
    if output.exists():
        sys.exit(f"{output} already exists")
    metadata = json.loads((dataset / "metadata.json").read_text())

    # Same composer, form, opus and number: the same piece, whatever the key says.
    pieces = defaultdict(list)
    for number, item in metadata.items():
        piece, scores = item["metadata"], item["audio_scores"]
        # Several segments: the recording is cut, or holds other things.
        is_whole = list(scores) == ["0"] and scores["0"] >= MIN_SCORE
        if is_whole and {"composer", "form"} <= piece.keys() and "opus" in piece:
            composer = COMPOSERS.get(piece["composer"], piece["composer"].title())
            form = FORMS.get(piece["form"], piece["form"])
            identity = composer, form, piece["opus"], piece.get("piece_number")
            pieces[identity].append((int(number), piece))

    folders = defaultdict(list)
    numbered = {identity[:3] for identity in pieces if identity[3] is not None}
    for identity, recordings in pieces.items():
        # "Etude Op. 10" says less than "Etude Op. 10 No. 3".
        is_vague = identity[3] is None and identity[:3] in numbered
        if len(recordings) >= MIN_RECORDINGS and not is_vague:
            folders[identity[0]].append(recordings)

    index = {path.stem: path for path in dataset.glob("data/*/*_0.mid")}
    count = size = 0
    for composer, items in sorted(folders.items()):
        if len(items) < MIN_PIECES:
            continue
        items.sort(key=len, reverse=True)  # the best known first
        folder = output / composer
        folder.mkdir(parents=True)
        for recordings in items[:MAX_PIECES]:
            files = [(index[f"{number:06}_0"], piece) for number, piece in recordings[:50]]
            # Neither an extract nor a whole recital.
            files.sort(key=lambda file: file[0].stat().st_size)
            source, piece = files[len(files) // 2]
            target = folder / f"{title(piece)}.mid"
            if not target.exists():
                shutil.copyfile(source, target)
                count += 1
                size += target.stat().st_size
    shutil.copyfile(dataset / "LICENSE.txt", output / "LICENSE.txt")
    print(f"{count} files, {size / 1e6:.0f} MB, {len(list(output.iterdir())) - 1} composers")


main()
