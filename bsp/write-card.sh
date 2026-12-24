#!/bin/bash
# Write a console image to a microSD card, then read the card again to check it.
# Everything on the card is erased.
#
#   sudo ./write-card.sh IMAGE DISK        for example: work/card.img /dev/sda
set -euo pipefail

stop() { echo "STOP, nothing written: $1" >&2; exit 1; }

[ $# = 2 ] || stop "usage: sudo $0 IMAGE DISK"
image=$1 disk=$2
[ -f "$image" ] || stop "$image is missing"
[ -b "$disk" ] || stop "$disk is not a disk, or the card is not plugged in"
[ "$(lsblk -dno TYPE "$disk")" = disk ] || stop "$disk is not a whole disk"

# Only a card in a reader: never an internal disk.
name=$(basename "$(readlink -f "$disk")")
case "$(lsblk -dno TRAN "$disk")" in
	usb) [ "$(cat "/sys/block/$name/removable")" = 1 ] || stop "$disk is not a card reader" ;;
	mmc) ;;
	*) stop "$disk is not a card" ;;
esac
if lsblk -no MOUNTPOINTS "$disk" | grep -qxE '/|/boot.*|/home|/usr|/var'; then
	stop "$disk contains the system of this computer"
fi

size=$(stat -Lc %s "$image")
[ "$(($(cat "/sys/block/$name/size") * 512))" -ge "$size" ] || stop "the image does not fit on $disk"
[ "$(id -u)" = 0 ] || stop "run it with sudo"

echo "This card will be erased:"
lsblk -o NAME,SIZE,FSTYPE,LABEL,MODEL,TRAN "$disk"
if lsblk -no PARTLABEL "$disk" | grep -qx boot-resource; then
	echo "WARNING: this looks like the card of the original system. Go on only if it is not the one you use in the console."
fi
read -r -p "Type yes to erase it: " answer
[ "$answer" = yes ] || stop "not confirmed"

for part in $(lsblk -lnpo NAME,TYPE "$disk" | awk '$2 == "part" {print $1}'); do
	if findmnt -n "$part" > /dev/null; then umount "$part"; fi
done

wipefs -q -a "$disk" # also removes the second partition table, at the end
dd if="$image" of="$disk" bs=4M conv=fsync status=progress
echo "Checking the card, by reading it again..."
blockdev --flushbufs "$disk"
cmp -n "$size" "$image" "$disk"
echo "DONE: the card is written and checked. You can take it out."
