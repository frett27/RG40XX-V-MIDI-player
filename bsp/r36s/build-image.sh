#!/bin/sh
# Build the R36S base image: Linux, U-Boot, and a small root filesystem.
# The RG40XX V Armbian build is left alone. Cache: ~/.cache/r36s-bsp
set -eu
unset LD_LIBRARY_PATH

CACHE=${CACHE:-$HOME/.cache/r36s-bsp}
BUILDROOT=${BUILDROOT:-$CACHE/buildroot-r36s}
COMMIT=305ae3a57216a097805de90fa9545fab256935ff
HERE=$(CDPATH= cd -- "$(dirname "$0")" && pwd)

if [ ! -d "$BUILDROOT/.git" ]; then
	mkdir -p "$CACHE"
	git clone --branch r36s-2026.08 https://github.com/AndreRenaud/buildroot-r36s.git "$BUILDROOT"
fi
git -C "$BUILDROOT" fetch --depth 1 origin "$COMMIT"
git -C "$BUILDROOT" checkout --detach "$COMMIT"

cd "$BUILDROOT"
make r36s_defconfig
# USB MIDI is required by player. The gadget fragment lets a laptop reach SSH.
MIDI_FRAG=$(realpath "$HERE/linux-midi.fragment")
GADGET_FRAG=$(realpath "$HERE/linux-gadget.fragment")
FRAG="$MIDI_FRAG $GADGET_FRAG"
if grep -q '^BR2_LINUX_KERNEL_CONFIG_FRAGMENT_FILES=' .config; then
	sed -i "s|^BR2_LINUX_KERNEL_CONFIG_FRAGMENT_FILES=.*|BR2_LINUX_KERNEL_CONFIG_FRAGMENT_FILES=\"$FRAG\"|" .config
else
	echo "BR2_LINUX_KERNEL_CONFIG_FRAGMENT_FILES=\"$FRAG\"" >> .config
fi
# The game demo data is not free to redistribute, and player does not need it.
sed -i 's/^BR2_PACKAGE_YQUAKE2_DEMO_DATA=y/# BR2_PACKAGE_YQUAKE2_DEMO_DATA is not set/' .config
make olddefconfig
make -j"$(nproc)"

# The stock device tree leaves the OTG PHY disabled. Patch the DTB that
# U-Boot loads, and the copy on the boot partition.
DTC=$(find output/build -path '*/scripts/dtc/dtc' -type f | head -1)
[ -x "$DTC" ] || { echo "Missing kernel dtc" >&2; exit 1; }
python3 "$HERE/enable-gadget-dtb.py" "$DTC" output/images/rk3326-r36s.dtb
BOOT=$BUILDROOT/gadget-boot.vfat
dd if=output/images/sdcard.img of="$BOOT" bs=512 skip=20480 count=1044480 status=none
mcopy -o -i "$BOOT" output/images/rk3326-r36s.dtb ::rk3326-r36s.dtb
dd if="$BOOT" of=output/images/sdcard.img bs=512 seek=20480 conv=notrunc status=none
rm -f "$BOOT"
echo "Base image: $BUILDROOT/output/images/sdcard.img"
