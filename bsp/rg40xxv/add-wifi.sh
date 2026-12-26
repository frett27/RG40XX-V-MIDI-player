#!/bin/bash
# Copy a console image and put a Wi-Fi network in the copy, so that the console
# can be reached over SSH at its first start. No root access needed.
#
#   ./add-wifi.sh IMAGE COPY SSID
#
# The password is the one saved on this computer by NetworkManager; without it,
# the script asks. The copy contains the password: delete it after use.
set -euo pipefail

stop() { echo "STOP: $1" >&2; exit 1; }

[ $# = 3 ] || stop "usage: $0 IMAGE COPY SSID"
image=$1 copy=$2 ssid=$3
[ -f "$image" ] || stop "$image is missing"
[ ! -e "$copy" ] || stop "$copy already exists"

password=$(nmcli -s -g 802-11-wireless-security.psk connection show "$ssid" 2>/dev/null || true)
if [ -z "$password" ]; then
	read -rs -p "Password of $ssid: " password
	echo
fi
[ ${#password} -ge 8 ] || stop "a WPA password has at least 8 characters"

# Everything below is readable by this user only.
umask 077
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
escape() { printf '%s' "$1" | sed 's/\\/\\\\/g'; }
cat > "$work/wifi" <<END
[connection]
id=wifi
uuid=$(cat /proc/sys/kernel/random/uuid)
type=wifi

[wifi]
mode=infrastructure
ssid=$(escape "$ssid")

[wifi-security]
key-mgmt=wpa-psk
psk=$(escape "$password")

[ipv4]
method=auto

[ipv6]
method=auto
END

cp --no-preserve=mode "$image" "$copy"
start=$(partx -rgo START --nr 1 "$copy")
system="$copy?offset=$((start * 512))"
file=/etc/NetworkManager/system-connections/wifi.nmconnection
debugfs -w -f - "$system" > "$work/log" 2>&1 <<END
cd $(dirname "$file")
write $work/wifi $(basename "$file")
set_inode_field $file mode 0100600
set_inode_field $file uid 0
set_inode_field $file gid 0
END

if ! debugfs -R "cat $file" "$system" 2>/dev/null | cmp -s - "$work/wifi"; then
	cat "$work/log" >&2
	rm -f "$copy"
	stop "the network could not be added"
fi
echo "Ready: $copy, with the Wi-Fi network $ssid."
