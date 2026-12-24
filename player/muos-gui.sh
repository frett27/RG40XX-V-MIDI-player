#!/bin/sh
# Run the interface on a console under muOS, for tests. Changes no setting and
# writes only to /tmp and /run, which are emptied at restart.
#
# To stop it and get the muOS menu back: killall player-muos

PLAYER=${PLAYER:-/tmp/player-muos}
SOUNDFONT=${SOUNDFONT:-/opt/muos/share/soundfont/GeneralUser-GS.sf2}
FILES=${FILES:-/tmp/midi}
ACTIVITY=/run/muos/input_activity

# PipeWire is not found otherwise from an SSH session.
export XDG_RUNTIME_DIR=/run PIPEWIRE_RUNTIME_DIR=/run

if pidof player player-muos >/dev/null; then
	echo "The player is already running, maybe for someone else." >&2
	exit 1
fi

# Connect (no option) or disconnect (-d) the sound of the muOS menu.
menu_sound() {
	pw-link -o | grep '^alsa_playback.muxfrontend:' | while read -r output; do
		pw-link "$@" "$output" "$SPEAKER:playback_${output##*_}"
	done
}
SPEAKER=$(pw-link -l | grep -B1 'alsa_playback.muxfrontend:output_FL$' |
	sed -n 's/^\(alsa_output.*\):playback_FL$/\1/p')

# The menu draws on the same screen, so pause it. Its sound must be disconnected
# too: PipeWire would wait for it, and cut the sound of the player.
MENU=$(pidof muxfrontend)
[ -n "$SPEAKER" ] && menu_sound -d
[ -n "$MENU" ] && kill -STOP $MENU

"$PLAYER" gui --soundfont "$SOUNDFONT" --files "$FILES" &
PID=$!

restore() {
	kill "$PID" 2>/dev/null
	[ -n "$MENU" ] && kill -CONT $MENU
	[ -n "$SPEAKER" ] && menu_sound
	rm -f "$ACTIVITY"
}
trap restore EXIT
trap 'exit 1' HUP INT TERM

# muOS does not see the buttons while we hold them. After 2 minutes without
# activity it slows the processor to 288 MHz, too slow for the synth.
COUNT=0
while kill -0 "$PID" 2>/dev/null; do
	COUNT=$((COUNT + 1))
	echo "player$COUNT" >"$ACTIVITY"
	sleep 3
done
wait "$PID"
