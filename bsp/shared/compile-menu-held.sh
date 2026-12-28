#!/bin/sh
# Build the Menu helper for ARM64. The same binary runs on both consoles.
#   compile-menu-held.sh OUTPUT
set -eu

HERE=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
OUT=${1:-}

[ -n "$OUT" ] || {
	echo "Usage: $0 OUTPUT" >&2
	exit 1
}

for cc in aarch64-linux-gnu-gcc aarch64-linux-gcc \
	"$HOME/.cache/r36s-bsp/buildroot-r36s/output/host/bin/aarch64-linux-gcc"; do
	if command -v "$cc" >/dev/null 2>&1 || [ -x "$cc" ]; then
		"$cc" -O2 -o "$OUT" "$HERE/menu-held.c"
		exit 0
	fi
done

echo "No ARM64 C compiler for menu-held" >&2
exit 1
