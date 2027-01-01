#!/bin/sh
# Build the published images of both consoles, compress them, and write
# SHA256SUMS. Does not create the GitHub release and does not write a card.
# The images are public: no SSH key goes in them.
#
#   bsp/make-release.sh
#
# Needs the piano library in midi/, or MIDI=/path/to/midi.
# Output: ~/.cache/midi-player-release/
set -eu

HERE=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$HERE/.." && pwd)
MIDI=${MIDI:-$ROOT/midi}
OUT=${OUT:-$HOME/.cache/midi-player-release}
RG_IMG=${RG_IMG:-$HOME/.cache/rg40xxv-bsp/armbian-build/output/images}
R36S_IMG=${R36S_IMG:-$HOME/.cache/r36s-bsp/r36s-player.img}

[ $# -eq 0 ] || { echo "No argument: a published image has no SSH key" >&2; exit 1; }
[ -d "$MIDI" ] || { echo "Missing MIDI library $MIDI" >&2; exit 1; }

(cd "$ROOT/player" && cross build --release --target aarch64-unknown-linux-gnu)
(cd "$ROOT/usbdisk" && cross build --release --target aarch64-unknown-linux-gnu)

MIDI="$MIDI" "$HERE/rg40xxv/build-player-image.sh"
"$HERE/r36s/build-image.sh"
MIDI="$MIDI" "$HERE/r36s/add-player.sh"

RG_SRC=$(ls -1 "$RG_IMG"/*-player_minimal.img | tail -n 1)
[ -f "$RG_SRC" ] || { echo "Missing RG40XX V player image in $RG_IMG" >&2; exit 1; }
[ -f "$R36S_IMG" ] || { echo "Missing $R36S_IMG" >&2; exit 1; }

mkdir -p "$OUT"
rm -f "$OUT/rg40xxv-player.img.xz" "$OUT/r36s-player.img.xz" "$OUT/SHA256SUMS"
xz -T0 -3 -k -c "$RG_SRC" > "$OUT/rg40xxv-player.img.xz"
xz -T0 -3 -k -c "$R36S_IMG" > "$OUT/r36s-player.img.xz"
( cd "$OUT" && sha256sum rg40xxv-player.img.xz r36s-player.img.xz > SHA256SUMS )
echo "Release files: $OUT"
ls -lh "$OUT/rg40xxv-player.img.xz" "$OUT/r36s-player.img.xz" "$OUT/SHA256SUMS"
