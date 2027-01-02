# MIDI player for the RG40XX V and the R36S

**Turn a pocket game console into a MIDI box: plug in a piano, choose a piece, and watch the keys play.**

![Three views of the application on the RG40XX V: notes from the buttons, a song playing, the library](images/console.png)

Two handheld consoles run the same player: the Anbernic RG40XX V and the R36S. Each starts directly into the MIDI player, which controls an instrument over USB and plays the sound on its own speaker. No computer, no game menu.

Each console has its own system image. Do not write one console's image to the other. The platform folders are listed in [bsp/README.md](bsp/README.md).

## What it does

- **Plays MIDI files on a real instrument.** Browse by folder, play, pause, and change the tempo from 50 to 150%. Used with a Yamaha Disklavier, a piano that moves its own keys.
- **Becomes a small keyboard.** Eight buttons play notes, with the octave, channel and velocity of your choice.
- **Has its own sound.** A General MIDI synthesizer plays on the speaker or the headphones, even without an instrument.
- **Shows the notes** on an 88-key keyboard, while they play.
- **Listens too.** Notes received from an instrument are listed on the Monitor screen, and played on the speaker if you turn it on with Select.
- **Leaves no note stuck.** One button stops everything. Pausing, stopping or leaving also releases the keys and the pedals.
- **Brings a library.** A script picks 2,897 piano pieces by 86 composers from an open dataset, see [MIDI files](#midi-files).

![The keyboard follows a Chopin study](images/playing.gif)

| Choose the instrument | Choose a composer |
| --- | --- |
| ![Devices screen, with a USB MIDI adapter connected](images/devices.png) | ![Files screen, with the list of composers](images/library.png) |
| **Play a piece** | **Play with the buttons** |
| ![Files screen, with a song playing](images/files.png) | ![Play screen, with three notes held](images/play.png) |

The screens are captures of the application; the console around them is a drawing.

## What you need

- An Anbernic RG40XX V or an R36S, and a spare microSD card for the system. The card of the original system is not changed.
- A USB MIDI interface, to connect an instrument: see [Compatible MIDI adapters](#compatible-midi-adapters). The RG40XX V also needs a USB-C OTG adapter. On the R36S the adapter goes in the port marked **OTG**: see [bsp/r36s/README.md](bsp/r36s/README.md#the-otg-port).

To install from a release, follow [Install](#install). To build an image yourself, follow the install document of that console: [bsp/rg40xxv/install.md](bsp/rg40xxv/install.md) or [bsp/r36s/install.md](bsp/r36s/install.md).

**Status:** in development. On both consoles, the dedicated system starts the application at power-on. On the RG40XX V, sound, buttons, songs sent to the instrument and notes received from it work; the main open point is short sound dropouts when the speaker is on. On the R36S, the MIDI adapter on the OTG port was confirmed on 2026-12-27, and the v0.4 image on 2027-01-01. Details are in [AGENTS.md](AGENTS.md) and in the platform folders.

## Install

Download, write the card, play. No Wi-Fi is needed. Use the image of **your** console. The RG40XX V image does not start on the R36S, and the R36S image does not start on the RG40XX V.

1. Download these files from the [latest release](https://github.com/frett27/RG40XX-V-MIDI-player/releases/latest):
   - `rg40xxv-player.img.xz` for the RG40XX V, or `r36s-player.img.xz` for the R36S
   - `SHA256SUMS`
2. Check the download. The checksums must match:

```bash
sha256sum -c SHA256SUMS
```

3. Write a spare microSD card, **not the card of the original system**. The card is erased. Use [Raspberry Pi Imager](https://www.raspberrypi.com/software/), the tool of the Raspberry Pi Foundation. It runs on Windows, macOS and Linux, and it can write the `.img.xz` file as it is.
   1. Install Imager, then open it.
   2. If it asks for a device, choose **No filtering**, or any Raspberry Pi: this console is not a Raspberry Pi.
   3. In the OS list, choose **Use custom**, then the `.img.xz` of your console.
   4. Choose the spare card. Check its size: a card reader can show several disks.
   5. If Imager asks to customise the image, skip that. Those questions are for Raspberry Pi OS.
   6. Write, and wait until Imager says the card is written and checked.
4. Put the card in slot 1 and turn the console on. The first start takes longer. After the start-up picture, the player appears.

To add or remove pieces, hold Menu at power-on: see [Use the console](#use-the-console). On the R36S that key is marked FN.

To build the images yourself, follow [bsp/rg40xxv/install.md](bsp/rg40xxv/install.md) or [bsp/r36s/install.md](bsp/r36s/install.md). The release files are produced by [bsp/make-release.sh](bsp/make-release.sh).

## Use the console

This is for a console with our system. To install it, see [Install](#install). The illustrated manuals, in French and in English, are in [manual/](manual/README.md).

**Turn on.** On the RG40XX V, the screen stays black for about 7 seconds, then shows a picture. The interface follows about 20 seconds after power-on, and an instrument can be used at once. The speaker is ready about 8 seconds later. The R36S also shows the start-up picture, then `player`.

**Add or remove MIDI files.** Hold Menu from power-on until the USB disk screen appears. On the R36S that key is marked FN. The start-up picture reminds you of this. Details of the disk are in [bsp/rg40xxv/README.md](bsp/rg40xxv/README.md#usb-disk) and [bsp/r36s/README.md](bsp/r36s/README.md#the-otg-port).

![Picture shown while the console starts](bsp/rg40xxv/splash.png)

1. Unplug the MIDI adapter. The USB data port cannot talk to the computer and to the adapter at the same time. On the R36S that port is **OTG**, not **DC**.
2. On the Help screen, read the steps. L1 or R1 opens Files, to browse or delete pieces on the console.
3. Plug a data USB cable from the console to the computer. The Help screen then shows `Computer`.
4. The computer sees a disk named MIDI. Copy `.mid` files into the composer folders, as on the Files screen.
5. Eject the disk on the computer, then unplug the cable.
6. Press Start, confirm, and restart without holding Menu. `player` then lists the new files.

While the computer uses the disk, Files on the console asks you to eject it first. Delete on the console asks for A to confirm.

| Help, no computer | Files, composers |
| --- | --- |
| ![USB disk Help screen](images/usbdisk-help.png) | ![USB disk Files screen](images/usbdisk-files.png) |
| **Files, one composer** | **Delete a piece** |
| ![USB disk folder of Chopin](images/usbdisk-folder.png) | ![USB disk delete confirmation](images/usbdisk-delete.png) |
| **Help, computer connected** | **The disk on the computer** |
| ![USB disk Help screen with a computer](images/usbdisk-computer.png) | ![MIDI disk opened on a desktop](images/usbdisk-desktop.png) |

**Connect an instrument.** Plug in the adapter, before or after the start. The speaker then turns off, because the instrument makes its own sound, and the screen shows `MUTED`. Press Select to hear both. The speaker comes back when the adapter is unplugged.

**Turn off.** On the RG40XX V, press the power button briefly. Holding it cuts the power, without a clean shutdown.

Both consoles also turn themselves off after 5 minutes without a button, a song or a note from the instrument. A warning shows for the last 30 seconds: press any button to stay on. To disable this, open Settings and set **Turn off after 5 minutes without use** to Off. The console remembers it.

**Change the language.** The interface is in English, French, German, Dutch, Spanish or Italian. Open Settings with L1 from the first screen, go down to **Language**, then press left or right. The USB disk screens use the same language.

The buttons of each screen are listed in [functional.md](functional.md#user-interface).

### If something goes wrong

| What you see | What to do |
| --- | --- |
| A note does not stop | Press Menu, or FN on the R36S |
| No sound, and `MUTED` on the screen | Normal with an instrument connected: press Select |
| Text in place of the picture | The application did not start, and the text says why. It tries again every 2 seconds |
| Anything else | Turn the console off, then on again. On the RG40XX V, read [the logs](bsp/rg40xxv/README.md#start-up-picture-and-logs) of the start before. On the R36S, see [bsp/r36s/README.md](bsp/r36s/README.md) |

## Compatible MIDI adapters

The application is not tied to one brand: it lists every MIDI device that Linux detects. **Only the DOREMiDi adapter has been tested** (USB ID `1a86:ccff`); the rest of this table is what to expect.

| Device | Should it work? |
| --- | --- |
| USB MIDI cable or interface sold as "class compliant", "driverless" or "plug and play" | Yes, with the standard driver, included in the system |
| Keyboard or piano with its own USB port ("USB to Host") | Yes, usually without a MIDI adapter. If the instrument has a USB driver setting, choose "Generic" |
| Interface with several MIDI ports | Yes, one port at a time |
| Device that needs its own Windows or Mac driver | Not certain: Linux supports only some of them |
| "USB MIDI Host" box | No: it replaces the computer, which is the role of the console here |

- A device that is alone is connected automatically. Otherwise, choose it on the Devices screen with A.
- The battery of the console powers the adapter: choose one that uses little power.
- To check an adapter first, plug it into a Linux computer and run `amidi -l`. If it is listed, it will very likely work on the console.

> **Warning: very cheap adapters.** Some unbranded USB MIDI cables lose or damage messages when many notes arrive at once, as in dense piano pieces. A lost "note off" leaves a note playing, or a key of a player piano held down. The application cannot detect this: MIDI does not confirm what was received.
>
> - Try a new adapter with a dense piece, and stay near the instrument.
> - If a note stays on, press **Menu**: it stops the song and releases every note and pedal. If that fails, turn the instrument off.
> - Do not leave a player piano, or anything that MIDI sets in motion, unattended with an adapter you have not tested.
>
> This software comes without any warranty, see [License](#license): you use it with your instrument at your own risk.

## Documentation

| Document | Content |
| --- | --- |
| [functional.md](functional.md) | What the product does, technical choices, milestones, open questions |
| [bsp/README.md](bsp/README.md) | Platforms, shared card writer, rules |
| [bsp/rg40xxv/README.md](bsp/rg40xxv/README.md) | System for the RG40XX V: base, rules, steps |
| [bsp/rg40xxv/install.md](bsp/rg40xxv/install.md) | Build the RG40XX V image and write it to a card |
| [bsp/r36s/README.md](bsp/r36s/README.md) | System for the R36S |
| [bsp/r36s/install.md](bsp/r36s/install.md) | Build the R36S image and write it to a spare card |
| [AGENTS.md](AGENTS.md) | Current state, remaining work, and rules shared by all the chats |
| [manual/](manual/README.md) | Illustrated user manuals, French and English, for the RG40XX V and the R36S |
| [material/](material/README.md) | Printable front of the R36S packaging, 103 × 163 mm |
| [datasheet/](datasheet/) | Component datasheets, listed below |

## Folders

| Folder | Content |
| --- | --- |
| `bsp/` | Board support: one folder per console, plus the shared card writer |
| `player/` | Rust application |
| `usbdisk/` | USB disk and file manager, started by holding Menu at power-on |
| `lang/` | Languages of the interface, shared by `player` and `usbdisk`. The texts are in `texts.rs` of each application |
| `egui-mali/` | Display library for egui on Mali consoles, made to be used in other projects too: see its [README](egui-mali/README.md) |
| `datasheet/` | Datasheets and standards |
| `images/` | Pictures of this documentation |
| `manual/` | User manuals drawn in VectorCraft: see [manual/README.md](manual/README.md) |
| `material/` | Printable packaging front of the R36S: see [material/README.md](material/README.md) |
| `midi/` | Piano library, generated and not in git: see [MIDI files](#midi-files) |

## Build the application

Requirements: Docker, Rust, and [`cross`](https://github.com/cross-rs/cross) 0.2.5.

```bash
cd player
cross build --release --target aarch64-unknown-linux-gnu
cd ../usbdisk
cross build --release --target aarch64-unknown-linux-gnu
```

Result: `player/target/aarch64-unknown-linux-gnu/release/player` and `usbdisk/target/aarch64-unknown-linux-gnu/release/usbdisk`. The first build takes a few minutes, because it prepares the Docker image described in `player/Dockerfile`.

The same ARM64 binaries go into both console images: [bsp/rg40xxv/README.md](bsp/rg40xxv/README.md#image-with-player) and [bsp/r36s/README.md](bsp/r36s/README.md#image-with-player).

## Use the application

It also runs on the laptop (needs `libasound2-dev`), with `cargo run --release --` instead of `player`:

```bash
player gui       # start the interface: full screen on the console, a window on the laptop
player list      # list the MIDI ports
player demo      # play a few notes, to check the speaker
player listen    # play the notes received from the first MIDI input
```

`player` alone shows the options.

Without a desktop, the laptop also uses the full screen. In the window, the keyboard replaces the console buttons:

| Console | Keyboard |
| --- | --- |
| D-pad | Arrows |
| X, Y, B, A | I, J, K, L |
| L1, R1 | Q, E |
| L2, R2 | 1, 3 |
| Select, Menu | Tab, Escape |
| Start | Space |
| Volume | + and - |

`gui` prints the GPU it uses, and shows it on the Devices screen. On the console it must name the Mali-G31 with Panfrost; `llvmpipe` would mean that the processor draws.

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

## Datasheets

| File | Component | Source |
| --- | --- | --- |
| `Allwinner_H700_Brief.pdf` | SoC of the RG40XX V, 4-page overview | [whycan.com](http://whycan.com/files/members/8955/H700.pdf) |
| `Allwinner_H616_Datasheet_V1.0.pdf` | Closely related SoC: pins, electrical data | [whycan.com](https://whycan.com/files/members/3907/H616_Datasheet_V1.0.pdf) |
| `Allwinner_H616_User_Manual_V1.0.pdf` | Closely related SoC: registers | [scs.stanford.edu](https://www.scs.stanford.edu/~zyedidia/docs/allwinner/h616.pdf) |
| `X-Powers_AXP717_Datasheet_V1.2.pdf` | Power and battery management | [whycan.com](https://whycan.com/files/members/3946/AXP717_Datasheet_V1.2_en.pdf) |
| `USB_MIDI_Class_1.0.pdf` | USB MIDI standard | [usb.org](https://www.usb.org/sites/default/files/midi10.pdf) |

No full H700 datasheet was found. The Linux kernel supports the H700 as a variant of the H616, so the H616 documents are the reference; check pins against the console's device tree.

Not collected yet: the screen panel, the RTL8821CS Wi-Fi/Bluetooth module, the R36S SoC and power documents, and the manual of the [DOREMiDi MTU-10](https://www.doremidi.cn/h-pd-18.html) MIDI adapter.

These files belong to their manufacturers. Check their terms before publishing this repository.

## License

The source code of this project is under the [MIT license](LICENSE).

The Rust libraries in the compiled `player` have permissive licences (MIT, Apache-2.0, BSD, ISC, Zlib and similar). Whoever distributes the program must keep their copyright notices.

Not covered by our license:

| Files | License |
| --- | --- |
| `player/fonts/`, `usbdisk/fonts/` | DejaVu fonts, [Bitstream Vera licence](player/fonts/LICENSE) |
| `bsp/rg40xxv/userpatches/customize-image.sh`, `bsp/rg40xxv/userpatches/u-boot/` | From Armbian and U-Boot, GPL-2.0 |
| `datasheet/` | Property of the manufacturers |
| Music in `midi/`, not in git | CC BY-NC-SA 4.0, see [MIDI files](#midi-files) |

The RG40XX V image also contains Linux and Debian packages, each under its own licence. The R36S image contains Linux and Buildroot packages, each under its own licence. Either image may also contain the music above, which excludes commercial use.
