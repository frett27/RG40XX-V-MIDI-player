# User manuals

Illustrated manuals for the RG40XX V and the R36S, in French and in English. The pages were drawn in VectorCraft.

| Language | PDF | VectorCraft source |
| --- | --- | --- |
| Français | [fr/MIDI_Player_Manuel_FR.pdf](fr/MIDI_Player_Manuel_FR.pdf) | [fr/MIDI_Player_Manuel_FR.vectorcraft](fr/MIDI_Player_Manuel_FR.vectorcraft) |
| English | [en/MIDI_Player_Manual_EN.pdf](en/MIDI_Player_Manual_EN.pdf) | [en/MIDI_Player_Manual_EN.vectorcraft](en/MIDI_Player_Manual_EN.vectorcraft) |

A one-page A4 landscape sheet, same two languages:

| Language | PDF | VectorCraft source |
| --- | --- | --- |
| Français | [fr/MIDI_Player_Condense_FR.pdf](fr/MIDI_Player_Condense_FR.pdf) | [fr/MIDI_Player_Condense_FR.vectorcraft](fr/MIDI_Player_Condense_FR.vectorcraft) |
| English | [en/MIDI_Player_Quick_EN.pdf](en/MIDI_Player_Quick_EN.pdf) | [en/MIDI_Player_Quick_EN.vectorcraft](en/MIDI_Player_Quick_EN.vectorcraft) |

The page pictures are in `fr/pages/` and `en/pages/`.

What the product does stays in [functional.md](../functional.md). How to install a card stays in [README.md](../README.md#install). How to use the console from a terminal stays in [README.md](../README.md#use-the-console).

## Rebuild

Needs VectorCraft, with `vectorcraft-cli` at `/home/use/vectorcraft/target/release/vectorcraft-cli`.

```bash
python3 manual/build.py        # both languages, booklets and landscape sheets
python3 manual/build.py fr     # French only
python3 manual/build.py en     # English only
python3 manual/sheet.py        # landscape sheets only
```

The script writes the VectorCraft commands, then asks VectorCraft to draw, save the `.vectorcraft` files, and export the PDFs and the page pictures.
