# BSP

System image that starts the console directly into `player`. **Not started on the console yet**: the first image is being built. The reasons for the choice are in [functional.md](../functional.md#bsp).

## Base

| Item | Value |
| --- | --- |
| Project | [Armbian build](https://github.com/armbian/build) |
| Board | `anbernic-rg40xxv-ddr3`, changed by our configuration `rg40xxv-lpddr4` |
| Branch | `edge` (kernel 7.3) |
| Starting commit | `c4d8143475949c587e013b4c8638abd6fd657b2c`, the merge of [#11912](https://github.com/armbian/build/pull/11912) |
| Bootloader | U-Boot v2026.10, `anbernic_rg40xxv_lpddr4_defconfig`, added by our patch |
| Device tree | `sun50i-h700-anbernic-rg40xx-v` (panel version 1, to confirm) |
| Build machine | Docker, 8 GB of RAM, about 50 GB free |

## Our console

Read over SSH from muOS on 2026-12-24.

| Item | Value | Source |
| --- | --- | --- |
| RAM | LPDDR4, 672 MHz | `dram_type` = 8 and `dram_clk` in `/proc/device-tree/dram` |
| Panel | Probably version 1 | `lcd_type=old` in `/proc/cmdline` |

Armbian only has the LPDDR3 board, so `userpatches/` changes two things: the memory settings of the bootloader, taken from U-Boot's `anbernic_rg35xx_h700_defconfig`, and the panel version. If the screen stays dark, set `fdtfile=sun50i-h700-anbernic-rg40xx-v-v2-panel.dtb` in `/boot/armbianEnv.txt`.

## Build

From a checkout of Armbian at the starting commit, outside this repository:

```bash
USERPATCHES_PATH=<this folder>/userpatches ./compile.sh rg40xxv-lpddr4 build
```

The image is written to `output/images/` in the Armbian folder.

## Rules

- Never write to the muOS card. Use a separate microSD card.
- Check the target with `lsblk` before writing any image.
- Keep only our changes in this folder, not a copy of Armbian.

## Steps

1. **Identify the console** from muOS over SSH: RAM type and panel version. *Done, see [Our console](#our-console).*
2. **Build the image without `player`** and start it from the separate card. Check screen, Wi-Fi, SSH, sound and buttons.
3. **Check USB MIDI**: plug in a device through the OTG adapter, and look for `/dev/snd/midiC*`.
4. **Add our layer**: `player`, its start-up service, and the packages below. Remove what is not needed.
5. **Measure the start-up time** against the target.

## Packages for `player`

Names from Debian/Ubuntu, to be checked on the image:

| Package | Use |
| --- | --- |
| `libasound2` (`libasound2t64` on recent versions) | MIDI and audio |
| `fluid-soundfont-gm` | Instrument sounds |
| `libgbm1`, `libegl1`, `libgles2` | Display through the GPU |
| `libgl1-mesa-dri` | Mesa driver for the Mali-G31 (`panfrost`) |
| `libfontconfig1` | Needed by the interface library |

The start-up service must run as root, or as a user in the groups `video`, `render`, `input` and `audio`. No desktop may run at the same time: `player gui` takes the whole screen.

The console also has an HDMI output. If the interface goes to the wrong screen, `SLINT_DRM_OUTPUT=list player gui` shows the names, and `SLINT_DRM_OUTPUT=<name>` chooses one.
