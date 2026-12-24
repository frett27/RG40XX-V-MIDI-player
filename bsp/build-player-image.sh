#!/bin/sh
# Build the console image with `player`, its music and an SSH key.
#
#   ./build-player-image.sh [SSH public key]     default: ~/.ssh/id_rsa.pub
#
# It builds `player` first. Select the music before, see ../README.md.
# ARMBIAN is the Armbian checkout, MIDI the folder of the music.
set -eu

KEY=$(realpath "${1:-$HOME/.ssh/id_rsa.pub}")
cd "$(dirname "$0")"
ARMBIAN=${ARMBIAN:-$HOME/.cache/rg40xxv-bsp/armbian-build}
MIDI=${MIDI:-../midi}
PLAYER=../player/target/aarch64-unknown-linux-gnu/release/player
PAYLOAD=userpatches/overlay/payload

(cd ../player && cross build --release --target aarch64-unknown-linux-gnu)
# The build for muOS has the same name, and does not start on this image.
if ! readelf -d "$PLAYER" | grep -q libgbm; then
	echo "$PLAYER is not the build for this image." >&2
	exit 1
fi
if pgrep -f "compile.sh.* build" >/dev/null; then
	echo "An Armbian build is already running." >&2
	exit 1
fi

rm -rf "$PAYLOAD"
mkdir -p "$PAYLOAD"
cp "$PLAYER" "$PAYLOAD/player"
cp -r "$MIDI" "$PAYLOAD/midi"
cp "$KEY" "$PAYLOAD/authorized_keys"

USERPATCHES_PATH=$(realpath userpatches)
export USERPATCHES_PATH
cd "$ARMBIAN"
exec ./compile.sh rg40xxv-player build KERNEL_GIT=shallow
