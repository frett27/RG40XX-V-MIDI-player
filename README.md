# RG40XX V MIDI player

Listen to and control a USB MIDI device from an Anbernic RG40XX V handheld, with the sound played on its internal speaker.

**Status:** `player` plays incoming MIDI notes, sends notes from the console buttons, plays MIDI files to the instrument, and has a GPU-drawn interface. It runs on the laptop, and on the console under muOS for tests. The final system is the one of `bsp/`, whose first image is being built.

## Documentation

| Document | Content |
| --- | --- |
| [functional.md](functional.md) | What the product does, technical choices, milestones, open questions |
| [bsp/README.md](bsp/README.md) | System for the console: base, rules, steps |
| [bsp/install.md](bsp/install.md) | Build the system image and write it to a card: what is needed, steps, problems |
| [AGENTS.md](AGENTS.md) | Current state, remaining work, and rules shared by all the chats |
| [datasheet/](datasheet/) | Component datasheets, listed below |

## Folders

| Folder | Content |
| --- | --- |
| `bsp/` | Board support package: bootloader, kernel, system image |
| `player/` | Rust application |
| `datasheet/` | Datasheets and standards |
| `midi/` | Piano library, generated and not in git: see [MIDI files](#midi-files) |

## Build the application

Requirements: Docker, Rust, and [`cross`](https://github.com/cross-rs/cross) 0.2.5.

```bash
cd player
cross build --release --target aarch64-unknown-linux-gnu
```

Result: `player/target/aarch64-unknown-linux-gnu/release/player`. The first build takes a few minutes, because it prepares the Docker image described in `player/Dockerfile`.

The console image that contains it is described in [bsp/README.md](bsp/README.md#image-with-player).

## Use the application

It also runs on the laptop (needs `libasound2-dev` and `libfontconfig1-dev`), with `cargo run --release --` instead of `player`:

```bash
player gui       # start the interface: full screen on the console, a window on the laptop
player list      # list the MIDI ports
player demo      # play a few notes, to check the speaker
player listen    # play the notes received from the first MIDI input
```

`player` alone shows the options.

In the laptop window, the keyboard replaces the console buttons:

| Console | Keyboard |
| --- | --- |
| D-pad | Arrows |
| X, Y, B, A | I, J, K, L |
| L1, R1 | Q, E |
| L2, R2 | 1, 3 |
| Select, Menu | Tab, Escape |
| Start | Space |
| Volume | + and - |

`gui` prints the GPU it uses, and shows it on the Devices screen. On the console it must name the Mali-G31 with Panfrost; `llvmpipe` would mean that the processor draws. To measure the frame rate, set `SLINT_DEBUG_PERFORMANCE=refresh_full_speed,console`.

To test on the laptop without a MIDI device, use a virtual port:

```bash
cargo run --release -- listen --port virtual
aplaymidi -l                    # in another terminal: find "Virtual RawMIDI"
aplaymidi -p 128:0 song.mid     # with the port number found above
```

## MIDI files

The Files screen shows the `.mid` files and the folders of `/var/lib/player/midi`, or of the folder given with `--files`. A song goes to the connected instrument, or to the speaker when there is none. With an instrument connected, Select turns the speaker on.

The piano library comes from the [Aria-MIDI](https://github.com/loubbrad/aria-midi) dataset, "ext" version, which has 933,178 entries. This script takes the best recording of each classical piece found several times, and sorts them by composer, in a few seconds:

```bash
player/select-aria-midi.py ~/Téléchargements/aria-midi-v1-ext midi
```

- Result: 2,897 pieces of 86 composers, 47 MB. The output folder must not exist yet.
- The files are transcriptions of recordings, made by a program, and so are their titles: some are wrong.
- The dataset is under CC BY-NC-SA 4.0: no commercial use, and its licence must stay with the files. This is why `midi/` is not in git.

## Test on the console under muOS

muOS needs its own build of `player`, which draws through its Mali driver. The build for the final system does not start there. Nothing is installed: the files go to the console's `/tmp`, which is emptied at restart.

Turn SSH on in the muOS web services, then, with the address of the console:

```bash
cd player
export CONSOLE=root@CONSOLE_ADDRESS
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS="--cfg muos" \
    cross build --release --target aarch64-unknown-linux-gnu --target-dir target/muos
ssh $CONSOLE 'cat > /tmp/player-muos && chmod +x /tmp/player-muos' < target/muos/aarch64-unknown-linux-gnu/release/player
ssh $CONSOLE 'cat > /tmp/muos-gui.sh && chmod +x /tmp/muos-gui.sh' < muos-gui.sh
tar -C ../midi -cf - . | ssh $CONSOLE 'mkdir -p /tmp/midi && tar -C /tmp/midi -xf -'

ssh $CONSOLE 'setsid /tmp/muos-gui.sh > /tmp/gui.log 2>&1 < /dev/null &'   # start
ssh $CONSOLE killall player-muos                                         # stop, back to the menu
```

- Always start the interface with `muos-gui.sh`: it pauses the muOS menu and its sound, and keeps the console awake. The console does not go to sleep until the interface is stopped.
- For `list`, `demo` and `listen`, run `/tmp/player-muos` directly, with `XDG_RUNTIME_DIR=/run PIPEWIRE_RUNTIME_DIR=/run` and `--soundfont /opt/muos/share/soundfont/GeneralUser-GS.sf2`.
- `/tmp/gui.log` shows the audio dropouts.
- `cat /proc/asound/card3/midi0` counts the MIDI bytes sent (`Tx`) and received (`Rx`). A note is 6 bytes, the safety sequence 240.
- Picture of the screen: `/opt/muos/frontend/mufbset -g /tmp/shot.png`, on the console.

What muOS does differently is explained in [bsp/README.md](bsp/README.md#muos-the-test-bench).

## Datasheets

| File | Component | Source |
| --- | --- | --- |
| `Allwinner_H700_Brief.pdf` | SoC of the console, 4-page overview | [whycan.com](http://whycan.com/files/members/8955/H700.pdf) |
| `Allwinner_H616_Datasheet_V1.0.pdf` | Closely related SoC: pins, electrical data | [whycan.com](https://whycan.com/files/members/3907/H616_Datasheet_V1.0.pdf) |
| `Allwinner_H616_User_Manual_V1.0.pdf` | Closely related SoC: registers | [scs.stanford.edu](https://www.scs.stanford.edu/~zyedidia/docs/allwinner/h616.pdf) |
| `X-Powers_AXP717_Datasheet_V1.2.pdf` | Power and battery management | [whycan.com](https://whycan.com/files/members/3946/AXP717_Datasheet_V1.2_en.pdf) |
| `USB_MIDI_Class_1.0.pdf` | USB MIDI standard | [usb.org](https://www.usb.org/sites/default/files/midi10.pdf) |

No full H700 datasheet was found. The Linux kernel supports the H700 as a variant of the H616, so the H616 documents are the reference; check pins against the console's device tree.

Not collected yet: the screen panel, the RTL8821CS Wi-Fi/Bluetooth module, and the manual of the [DOREMiDi MTU-10](https://www.doremidi.cn/h-pd-18.html) MIDI adapter.

These files belong to their manufacturers. Check their terms before publishing this repository.
