#!/bin/sh
# Build the console image with `player` and its music.
#
#   ./build-player-image.sh [SSH public key]     without a key: no SSH access
#
# It builds `player` and `usbdisk` first. Select the music before, see ../../README.md.
# ARMBIAN is the Armbian checkout, MIDI the folder of the music.
set -eu

KEY=
[ $# -eq 0 ] || KEY=$(realpath -e "$1")
cd "$(dirname "$0")"
ARMBIAN=${ARMBIAN:-$HOME/.cache/rg40xxv-bsp/armbian-build}
MIDI=${MIDI:-../../midi}
PLAYER=../../player/target/aarch64-unknown-linux-gnu/release/player
USBDISK=../../usbdisk/target/aarch64-unknown-linux-gnu/release/usbdisk
PAYLOAD=userpatches/overlay/payload
SHARED=../shared

(cd ../../player && cross build --release --target aarch64-unknown-linux-gnu)
(cd ../../usbdisk && cross build --release --target aarch64-unknown-linux-gnu)
if pgrep -f "compile.sh.* build" >/dev/null; then
	echo "An Armbian build is already running." >&2
	exit 1
fi

rm -rf "$PAYLOAD"
mkdir -p "$PAYLOAD"
cp "$PLAYER" "$PAYLOAD/player"
cp "$USBDISK" "$PAYLOAD/usbdisk"
cp "$SHARED/player-boot" "$PAYLOAD/player-boot"
cp "$SHARED/player-midi-volume" "$PAYLOAD/player-midi-volume"
cp "$SHARED/usbdisk-gadget" "$PAYLOAD/usbdisk-gadget"
"$SHARED/compile-menu-held.sh" "$PAYLOAD/menu-held"
cp -r "$MIDI" "$PAYLOAD/midi"
[ -z "$KEY" ] || cp "$KEY" "$PAYLOAD/authorized_keys"

USERPATCHES_PATH=$(realpath userpatches)
export USERPATCHES_PATH
cd "$ARMBIAN"
exec ./compile.sh rg40xxv-player build KERNEL_GIT=shallow
