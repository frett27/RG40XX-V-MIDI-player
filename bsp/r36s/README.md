# R36S system image

First system for the R36S: a spare card that starts `player`. Other platforms are listed in [../README.md](../README.md). The RG40XX V facts stay in [../rg40xxv/README.md](../rg40xxv/README.md).

## Our unit

Read from the original card on 2026-12-26, without writing it.

| Item | Value | Source |
| --- | --- | --- |
| Form | Vertical: screen above the controls | the unit |
| SoC | Rockchip RK3326, 4 × Cortex-A35 | device tree of the original card |
| Screen | Panel 4, `elida,kd35t133` | `rk3326-r35s-linux.dtb`, MD5 `4863e7544738df62eaae4a1bec031fd9` |
| Marker | `R36S V5.txt` | boot partition of the original card |
| Firmware of origin | ArkOS-style, Linux 4.4.189 | same card |
| Wi-Fi | none in the device tree | same |
| USB OTG | PHY enabled, dual role | MIDI adapter confirmed by the user on 2026-12-27; laptop cable not seen |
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

The stock kernel of this unit cannot run `player`. This base can: Panfrost, ALSA, evdev, USB host. On 2026-12-27 the user confirmed a MIDI adapter on the OTG port. The same port did not become a gadget for the laptop cable.

The kernel of the base image has no USB audio driver. [linux-midi.fragment](linux-midi.fragment) adds it.

The sound card is `rk817_int`. At power-on, ALSA `Master` is 0 and `Playback Mux` is `HP`, so the speaker stays silent. `r36s-audio` sets `Master` to 200 and follows `Headphones Jack`: `HP` while a plug is in, `SPK` otherwise.

The battery is `rk817-battery` under `/sys/class/power_supply`. On a discharged unit the kernel reports `capacity` 0; the user confirmed that reading on 2026-12-27.

This unit has no Wi-Fi. SSH goes through the USB cable: see [SSH over the USB cable](#ssh-over-the-usb-cable). The OTG port has one role at a time: see [The OTG port](#the-otg-port).

## The OTG port

The R36S has two USB-C ports. **DC** charges the battery. **OTG** is the only USB data port, on one controller (`ff300000.usb`). That controller is either the host or a device. It cannot be both at once.

Normal use keeps the port as the host, so a MIDI adapter works as soon as it is plugged in. A developer mode may take the port for SSH with a laptop. That mode is explicit: a normal start stays host.

| Use | When | Role of the console | What is plugged into OTG |
| --- | --- | --- | --- |
| MIDI adapter | normal use | host | the adapter, through an OTG plug |
| USB disk (`usbdisk`) | Menu held at power-on | device | a data cable to the laptop |
| SSH over the cable | developer mode | device | a data cable to the laptop |

The MIDI adapter and the laptop cable cannot share the port. Unplug one before plugging the other. USB disk mode also takes the port, so SSH is unavailable until the next start without Menu.

On 2026-12-27 the user confirmed the MIDI adapter on this port. The same day, after a reset, the laptop still did not see the console: with the dual-role kernel the port stays host, so a laptop cable is not enumerated. USB disk mode already forces the device role. The developer mode for SSH is accepted, and not built yet.

A serial console on the UART pads does not use the OTG port. It can stay connected while a MIDI adapter is plugged in. That path needs a 3.3 V adapter and has not been tried on this unit.

## SSH over the USB cable

Development access. Normal use of the console does not need this cable: see [The OTG port](#the-otg-port).

The OTG port becomes a network interface. The console address is `10.42.0.1`. The laptop uses `10.42.0.2`.

1. Start the console with our spare card in slot 1.
2. Plug a **data** USB cable from the port marked **OTG** to the laptop. The **DC** port and a charge-only cable do nothing.
3. On the laptop, find the new interface. It appears when the cable is plugged in:

```bash
ip -br link
lsusb
```

The USB device is usually a CDC Ethernet gadget. The interface name is often `usb0` or `enx…`.

4. Give that interface an address, replacing `<iface>` with the name from step 3:

```bash
sudo ip addr add 10.42.0.2/24 dev <iface>
sudo ip link set <iface> up
```

5. Connect:

```bash
ssh -i ~/.ssh/id_rsa root@10.42.0.1
```

The image accepts that SSH key. If the host key changed after a rewrite:

```bash
ssh-keygen -R 10.42.0.1
```

The roles of this port are in [The OTG port](#the-otg-port). Serial at 1 500 000 baud also gives a shell.

## Image with `player`

`add-player.sh` copies the base image and adds `player`, `usbdisk`, FluidR3, the MIDI library, an SSH key, and `r36s-audio`. The game menu of the base image is not started.

Hold Menu from power-on to open `usbdisk`. The MIDI library lives in `/var/lib/player/midi.img`. The OTG port in that mode is described in [The OTG port](#the-otg-port).

The start-up picture is the same as the RG40XX V: [../shared/splash.raw](../shared/splash.raw). `S00splash` draws it as soon as the screen exists. Kernel messages stay on the serial port.

USB disk mode switches the OTG port to peripheral, then shows the MIDI image.

Build and write: [install.md](install.md).
