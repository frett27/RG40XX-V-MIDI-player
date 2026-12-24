# RG40XX V MIDI player

Listen to and control a USB MIDI device from an Anbernic RG40XX V handheld, with the sound played on its internal speaker.

**Status:** `player` plays incoming MIDI notes and has a GPU-drawn interface, both tested on the laptop. On the console, its command-line part runs under muOS and opens the MIDI adapter; the interface needs the system of `bsp/`, whose first image is being built. There is no MIDI output yet.

## Documentation

| Document | Content |
| --- | --- |
| [functional.md](functional.md) | What the product does, technical choices, milestones, open questions |
| [bsp/README.md](bsp/README.md) | System for the console: base, rules, steps |
| [AGENTS.md](AGENTS.md) | Current state, remaining work, and rules shared by all the chats |
| [datasheet/](datasheet/) | Component datasheets, listed below |

## Folders

| Folder | Content |
| --- | --- |
| `bsp/` | Board support package: bootloader, kernel, system image |
| `player/` | Rust application |
| `datasheet/` | Datasheets and standards |

## Build the application

Requirements: Docker, Rust, and [`cross`](https://github.com/cross-rs/cross) 0.2.5.

```bash
cd player
cross build --release --target aarch64-unknown-linux-gnu
```

Result: `player/target/aarch64-unknown-linux-gnu/release/player`. The first build takes a few minutes, because it prepares the Docker image described in `player/Dockerfile`.

The console needs the packages listed in [bsp/README.md](bsp/README.md#packages-for-player).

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
| Volume | + and - |

`gui` prints the GPU it uses, and shows it on the Devices screen. On the console it must name the Mali-G31 with Panfrost; `llvmpipe` would mean that the processor draws. To measure the frame rate, set `SLINT_DEBUG_PERFORMANCE=refresh_full_speed,console`.

To test on the laptop without a MIDI device, use a virtual port:

```bash
cargo run --release -- listen --port virtual
aplaymidi -l                    # in another terminal: find "Virtual RawMIDI"
aplaymidi -p 128:0 song.mid     # with the port number found above
```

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
