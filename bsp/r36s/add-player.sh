#!/bin/sh
# Copy the R36S base image and put `player`, the SoundFont and the MIDI
# library in its root filesystem. Does not write a card.
#
#   bsp/r36s/add-player.sh [SSH public key]     without a key: none is added
set -eu

HERE=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$HERE/../.." && pwd)
CACHE=${CACHE:-$HOME/.cache/r36s-bsp}
BASE=${BASE:-$CACHE/buildroot-r36s/output/images/sdcard.img}
OUT=${OUT:-$CACHE/r36s-player.img}
KEY=${1:-}
MIDI=${MIDI:-$ROOT/midi}
PLAYER=${PLAYER:-$ROOT/player/target/aarch64-unknown-linux-gnu/release/player}
USBDISK=${USBDISK:-$ROOT/usbdisk/target/aarch64-unknown-linux-gnu/release/usbdisk}
SF2=${SF2:-/usr/share/sounds/sf2/FluidR3_GM.sf2}
SHARED=$ROOT/bsp/shared

[ -f "$BASE" ] || { echo "Missing base image $BASE" >&2; exit 1; }
[ -x "$PLAYER" ] || { echo "Missing $PLAYER: build player first" >&2; exit 1; }
[ -x "$USBDISK" ] || { echo "Missing $USBDISK: build usbdisk first" >&2; exit 1; }
[ -f "$SF2" ] || { echo "Missing SoundFont $SF2" >&2; exit 1; }
[ -d "$MIDI" ] || { echo "Missing MIDI library $MIDI" >&2; exit 1; }
[ -z "$KEY" ] || [ -f "$KEY" ] || { echo "Missing SSH public key $KEY" >&2; exit 1; }
[ -x "$SHARED/compile-menu-held.sh" ] || { echo "Missing $SHARED" >&2; exit 1; }

ROOTFS=$CACHE/r36s-rootfs.ext4
rm -f "$OUT" "$ROOTFS"
cp "$BASE" "$OUT"
dd if="$OUT" of="$ROOTFS" bs=1M skip=520 status=none

dfs() {
	debugfs -w -R "$1" "$ROOTFS"
}

mkdir_p() {
	dfs "mkdir $1" >/dev/null 2>&1 || true
}

put() {
	src=$1 dest=$2 mode=$3
	dfs "rm $dest" >/dev/null 2>&1 || true
	dfs "write $src $dest" >/dev/null
	dfs "sif $dest mode $mode" >/dev/null
	dfs "stat $dest" >/dev/null
}

mkdir_p /usr/local
mkdir_p /usr/local/bin
mkdir_p /usr/local/sbin
mkdir_p /usr/local/share
mkdir_p /usr/local/share/player
mkdir_p /usr/share/sounds
mkdir_p /usr/share/sounds/sf2
mkdir_p /var/lib/player
mkdir_p /var/lib/player/midi
mkdir_p /root/.ssh
mkdir_p /var/log
mkdir_p /etc/default

put "$PLAYER" /usr/local/bin/player 0100755
put "$USBDISK" /usr/local/bin/usbdisk 0100755
put "$SF2" /usr/share/sounds/sf2/FluidR3_GM.sf2 0100644
put "$HERE/overlay/etc/init.d/S00splash" /etc/init.d/S00splash 0100755
put "$SHARED/splash.raw" /usr/local/share/player/splash.raw 0100644
put "$HERE/overlay/etc/init.d/S05r36s-gamepad" /etc/init.d/S05r36s-gamepad 0100755
put "$HERE/overlay/etc/init.d/S39usb-gadget" /etc/init.d/S39usb-gadget 0100755
put "$HERE/overlay/usr/local/sbin/r36s-audio" /usr/local/sbin/r36s-audio 0100755
put "$HERE/overlay/usr/local/sbin/player-boot-extra" /usr/local/sbin/player-boot-extra 0100755
put "$SHARED/usbdisk-gadget" /usr/local/sbin/usbdisk-gadget 0100755
put "$SHARED/player-midi-volume" /usr/local/sbin/player-midi-volume 0100755
put "$SHARED/player-boot" /usr/local/sbin/player-boot 0100755
put "$HERE/overlay/etc/default/usbdisk-gadget" /etc/default/usbdisk-gadget 0100644
[ -z "$KEY" ] || put "$KEY" /root/.ssh/authorized_keys 0100600

MENU=$CACHE/r36s-menu-held
"$SHARED/compile-menu-held.sh" "$MENU"
put "$MENU" /usr/local/sbin/menu-held 0100755
rm -f "$MENU"

MIDIIMG=$CACHE/r36s-midi.img
rm -f "$MIDIIMG"
truncate -s 256M "$MIDIIMG"
mkfs.vfat -n MIDI "$MIDIIMG" >/dev/null
MTOOLS_SKIP_CHECK=1 mcopy -s -i "$MIDIIMG" "$MIDI"/* ::
put "$MIDIIMG" /var/lib/player/midi.img 0100644
rm -f "$MIDIIMG"

USERAPP=$CACHE/r36s-userapp
cat > "$USERAPP" <<'EOF'
# Start the MIDI player, not the game menu of the base image.
APP=/usr/local/sbin/player-boot
APP_ARGS=""
APP_USER=root
APP_LOG=/var/log/player.log
EOF
put "$USERAPP" /etc/default/userapp 0100644
rm -f "$USERAPP"

dd if="$ROOTFS" of="$OUT" bs=1M seek=520 conv=notrunc status=none
rm -f "$ROOTFS"
echo "Image with player: $OUT"
