# BSP

System image that starts the console directly into `player`. The base image started on the console on 2026-12-24, and `player` was then added to it over SSH. The image that already contains `player` has not been started yet. The reasons for the choice are in [functional.md](../functional.md#bsp).

**To build the image and write it to a card, follow [install.md](install.md).**

## Base

| Item | Value |
| --- | --- |
| Project | [Armbian build](https://github.com/armbian/build) |
| Board | `anbernic-rg40xxv-ddr3`, changed by our configuration `rg40xxv-lpddr4` |
| Branch | `edge`, kernel fixed at 7.3.9 |
| Starting commit | `c4d8143475949c587e013b4c8638abd6fd657b2c`, the merge of [#11912](https://github.com/armbian/build/pull/11912) |
| Bootloader | U-Boot v2026.10, `anbernic_rg40xxv_lpddr4_defconfig`, added by our patch |
| Device tree | `sun50i-h700-anbernic-rg40xx-v` (panel version 1) |
| Build machine | Docker, 8 GB of RAM, about 50 GB free |

## Our console

Read over SSH from muOS on 2026-12-24.

| Item | Value | Source |
| --- | --- | --- |
| RAM | LPDDR4, 672 MHz | `dram_type` = 8 and `dram_clk` in `/proc/device-tree/dram` |
| Panel | Version 1 | `lcd_type=old` in `/proc/cmdline`, and the screen works with this device tree |

Armbian only has the LPDDR3 board, so `userpatches/` changes two things: the memory settings of the bootloader, taken from U-Boot's `anbernic_rg35xx_h700_defconfig`, and the panel version. If the screen stays dark, set `fdtfile=sun50i-h700-anbernic-rg40xx-v-v2-panel.dtb` in `/boot/armbianEnv.txt`.

## muOS, the test bench

Found on 2026-12-24 with muOS 2606.0, kernel 4.9.170. The steps to run `player` there are in [README.md](../README.md#test-on-the-console-under-muos).

| Subject | Fact | Consequence |
| --- | --- | --- |
| Display | No `/dev/dri`. Mali driver r20p0 (`/dev/mali0`, `libEGL.so.1`), which draws on `/dev/fb0` | Handled in [egui-mali](../egui-mali/README.md) |
| Library | No `libgbm` | `player` loads it only if it is there |
| Buttons | One device, `muOS-Keys`. The D-pad is a joystick hat. A is code 304 and B is 305, the reverse of the Armbian device tree | Handled in `src/buttons.rs` |
| Idle | After 120 s without a button, the processor goes to `powersave`, 288 MHz | Too slow for the synth: 240 dropouts in the 3 s of `demo`, none at the normal setting. The launcher moves the counter `/run/muos/input_activity` to prevent it |
| Sound | PipeWire, 44.1 kHz, 256 frames | A paused program that still has a sound stream blocks everyone: about 660 dropouts per second. The launcher disconnects the menu's stream |

## Build

From a checkout of Armbian at the starting commit, outside this repository:

```bash
USERPATCHES_PATH=<this folder>/userpatches ./compile.sh rg40xxv-lpddr4 build KERNEL_GIT=shallow
```

The image is written to `output/images/` in the Armbian folder.

## Rules

- Never write to the muOS card. Use a separate microSD card.
- Check the target with `lsblk` before writing any image.
- Keep only our changes in this folder, not a copy of Armbian.

## Steps

1. **Identify the console** from muOS over SSH: RAM type and panel version. *Done, see [Our console](#our-console).*
2. **Build the image without `player`** and start it from the separate card. Check screen, Wi-Fi, SSH, sound and buttons. *Done on 2026-12-24: all work, sound and buttons tried by the user.*
3. **Check USB MIDI**: plug in a device through the OTG adapter, and look for `/dev/snd/midiC*`. *Done on 2026-12-24: the DOREMiDi adapter is detected, and MIDI files play to it.*
4. **Add our layer**: see [Image with `player`](#image-with-player). *Same content installed over SSH on the base image: `player` starts alone after a restart. The complete image is not started yet.*
5. **Measure the start-up time** against the target. *Done, see [Start-up time](#start-up-time).*

## Image with `player`

`config-rg40xxv-player.conf` adds our layer to the base image, which stays as it is:

| Part | Content |
| --- | --- |
| `/usr/local/bin/player` | ARM64 build |
| `/usr/local/bin/usbdisk` | USB disk and file manager, see [USB disk](#usb-disk) |
| Packages | Listed in the configuration: ALSA, FluidR3 SoundFont, Mesa for the GPU, `dosfstools`. Checked with `player` in an ARM64 Debian trixie container |
| `/var/lib/player/midi` | Piano library, see [README.md](../README.md#midi-files). It is a FAT image mounted at that path |
| `player.service` | Starts `player` at power-on, or `usbdisk` if Menu is held, before the network, and again 2 s after a crash (SYS-1). No login prompt on the screen |
| `player-first.service` | Makes the other services wait for the first image, 15 s at most. After that, it shows the reason on the screen |
| Start-up picture | Replaces the messages of Linux, see [Start-up picture and logs](#start-up-picture-and-logs) |
| `wifi-recovery.service` | Resets the Wi-Fi chip if it did not start. Seen once in 5 restarts by software on 2026-12-24: `failed to download firmware` in the kernel messages, no `wlan0`. The reset was tested on a working chip only |
| Speaker | `player-mixer` sets its level. It replaces the script of Armbian, which fails because it uses control names that `amixer sset` does not know |
| Processor speed | `schedutil` instead of `ondemand`, see [Processor speed](#processor-speed) |
| Stick light | Off. Armbian shows a rainbow, which takes 17% of a core |
| Power button | Shuts down (SYS-3) instead of the suspend of Armbian |
| SSH | `root`, only with the key put in the image. No question at the first login |

It builds `player` and `usbdisk`, and needs `cross` and the music in `midi/`. With the SSH public key that will open the console:

```bash
bsp/build-player-image.sh ~/.ssh/id_rsa.pub
```

The image is written next to the base one, with `-player` at the end of its name. It does not contain the Wi-Fi password: go on with [install.md, step 3](install.md#3-add-the-wi-fi-network), with this image.

To update `player` later, without writing the card again (SYS-5):

```bash
ssh root@<console> 'cat > /usr/local/bin/player.new && chmod +x /usr/local/bin/player.new && mv /usr/local/bin/player.new /usr/local/bin/player && systemctl restart player' \
    < player/target/aarch64-unknown-linux-gnu/release/player
```

Its messages are in `journalctl -u player`.

The console also has an HDMI output. If the interface goes to the wrong screen, set `PLAYER_OUTPUT` to the name of the output, for example `DPI-1`. The names are in `/sys/class/drm/`, after `card0-`.

## USB disk

Hold Menu from power-on until the screen of `usbdisk` appears. `player-boot` reads the joypad, then starts `usbdisk` or `player`. The MIDI library lives in `/var/lib/player/midi.img`, a FAT image. `player-midi-volume` creates it on the first start, copies the existing library into it, and mounts it on `/var/lib/player/midi`. In USB disk mode the image is unmounted and given to the USB gadget.

The USB-C port is OTG. In this mode the console is a USB device: the computer is the host. The controller name on this kernel is `musb-hdrc.5.auto`. The gadget uses configfs, `libcomposite` and `usb_f_mass_storage`. Tried on 2026-12-24: the computer saw a disk labelled MIDI, and a file written there was kept. The MIDI adapter cannot be plugged in at the same time.

`usbdisk` writes `/run/player-drawn` after its first image, like `player`. Start asks to restart: the next start without Menu runs `player`.

## Start-up picture and logs

The initramfs shows a picture about 1 s after Linux starts, and it stays until the first image of `player` or of `usbdisk`. The picture says to hold Menu to add files by USB. The screen is black before that, for about 7 s after power-on: the bootloader has no driver for it.

![Start-up picture](splash.png)

To change it, run `bsp/make-splash.py`, or `bsp/make-splash.py <picture>` for another one, then build the image. On a console already installed:

```bash
scp bsp/userpatches/overlay/player/usr/local/share/player/splash.raw root@<console>:/usr/local/share/player/
ssh root@<console> update-initramfs -u
```

The picture stays because nothing is written on the text console: `console=serial` in `/boot/armbianEnv.txt`, and no keyboard and font setup. To see the messages of Linux again, put `console=both` there.

The logs are on the card, and at most 30 s are lost in a power cut. Armbian keeps them in memory, and lost them all.

| To see | Command on the console |
| --- | --- |
| Messages of `player` | `journalctl -b -u player` |
| Everything since the start | `journalctl -b` |
| The start before | `journalctl -b -1` |

If the console is not on the network, put its card in a Linux computer: `sudo journalctl -D <card>/var/log/journal`.

## Processor speed

Armbian starts with the `ondemand` setting. It looks at the load every 200 ms and otherwise stays at 480 MHz, too slow for the synth: a chord comes before the processor is fast. `schedutil` goes to full speed as soon as the sound thread, which has real-time priority, has work.

Measured on 2026-12-24 with two of the densest pieces of the library (Chopin Op. 25 No. 10, Beethoven Op. 129), 45 s of each, twice:

| Setting | Dropouts in 3 minutes |
| --- | --- |
| `ondemand` | 915 |
| `performance` | 0 |
| `schedutil` | 0 |

`schedutil` is chosen because it slows down when nothing plays. It is set in `/etc/default/cpufrequtils`, read at each start.

ALSA is not a cause: the sound device takes the format of `player` directly, so `plughw:0` converts nothing. `hw:0`, without this layer, saves 0.1% of a core out of 73%.

## Start-up time

Measured on 2026-12-24, in seconds from the start of Linux. Add 6.4 s for what comes before it: the bootloader, and the reading of the kernel.

| Step | At first | Now |
| --- | --- | --- |
| `player` is launched | 11 | 7 |
| First image, MIDI usable | 24 to 29 | 13 |
| Sound ready | 29 to 30 | 21 |
| SSH | 17 | 28, then the Wi-Fi connects |

The limit is the card, read at 23 MB/s: the libraries of the first image are 84 MB, and the SoundFont is 142 MB.

- `player` loads the SoundFont after the first image.
- Reading the libraries before `player` starts was tried: it does not help, because the system already reads the card at that moment.
- Next gain, not tried: 49 of the 84 MB are LLVM, which the Mesa of Debian needs to load but our GPU driver does not use. A Mesa built without it would save about 2 s.
