# R36S system image

First system for the R36S: a spare card that starts `player`. Other platforms are listed in [../README.md](../README.md). The RG40XX V facts stay in [../rg40xxv/README.md](../rg40xxv/README.md).

## Our unit

Read from the original card on 2026-12-26, without writing it.

| Item | Value | Source |
| --- | --- | --- |
| SoC | Rockchip RK3326, 4 × Cortex-A35 | device tree of the original card |
| Screen | Panel 4, `elida,kd35t133` | `rk3326-r35s-linux.dtb`, MD5 `4863e7544738df62eaae4a1bec031fd9` |
| Marker | `R36S V5.txt` | boot partition of the original card |
| Firmware of origin | ArkOS-style, Linux 4.4.189 | same card |
| Wi-Fi | none in the device tree | same |
| Board revision | not on the card | marking under the battery, still to read |

The original card has read errors on `EASYROMS`. Keep it as the original system. Do not reuse it for this image.

## Base

| Item | Value |
| --- | --- |
| Project | [buildroot-r36s](https://github.com/AndreRenaud/buildroot-r36s), branch `r36s-2026.08` |
| Commit | `305ae3a57216a097805de90fa9545fab256935ff` |
| Kernel | [linux-r36s](https://github.com/AndreRenaud/linux-r36s), Linux 7.3, device tree `rk3326-r36s` |
| Panel in that tree | NV3051D, the controller of Panel 4 |
| Cache | `~/.cache/r36s-bsp`, separate from the RG40XX V cache |

The stock kernel of this unit cannot run `player`. This base can: Panfrost, ALSA, evdev, USB host.

The kernel of the base image has no USB audio driver. [linux-midi.fragment](linux-midi.fragment) adds it.

Laptop access: USB Ethernet adapter on the OTG port, or the serial pads. This unit has no Wi-Fi. A cable from the laptop to the OTG port does nothing until gadget mode is enabled; that is left for later.

## Image with `player`

`add-player.sh` copies the base image and adds `player`, FluidR3, the MIDI library, and an SSH key. The game menu of the base image is not started. FN at power-on does not open the USB disk in this first version.

Build and write: [install.md](install.md).
