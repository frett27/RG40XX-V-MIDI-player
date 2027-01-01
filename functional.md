# Functional specification

Status: draft, 2026-12-24. The current state and the remaining work are in [AGENTS.md](AGENTS.md).
Points marked **(to confirm)** are assumptions; they are collected in [Open questions](#open-questions).

## Purpose

Turn a handheld into a standalone MIDI box. The first console is the Anbernic RG40XX V. The R36S is a second console. Each console has its own BSP folder: see [bsp/README.md](bsp/README.md). A USB MIDI device is plugged into the console, which can:

- **listen**: receive what the device sends, show it, and play it as sound on the internal speaker;
- **control**: send notes and commands to the device, from the buttons or from a MIDI file.

The console starts directly into the application, without a game menu. Holding Menu at power-on starts the USB disk instead, to exchange MIDI files with a computer.

## System overview

```text
 DOREMiDi USB to            RG40XX V
 MIDI adapter, then  USB-C  +--------------------------------------+
 the instrument   <-------> | bsp/     Linux, drivers, auto-start  |
                     OTG    | player/  Rust application            |
                    adapter |   MIDI in/out - synth - screen - keys|
                            +------------------+-------------------+
                                               | speaker, headphones
```

## Hardware

The table below is the RG40XX V. The R36S unit is described in [bsp/r36s/README.md](bsp/r36s/README.md). On the R36S, normal use keeps the OTG port as the host for the MIDI adapter. A developer mode may take that port for SSH with a laptop: [bsp/r36s/README.md](bsp/r36s/README.md#the-otg-port).

| Item | Value | Effect on the project |
| --- | --- | --- |
| SoC | Allwinner H700, 4 × Cortex-A53, up to 1.5 GHz | Target `aarch64-unknown-linux-gnu` |
| RAM | 1 GB, **LPDDR4** on our unit (`dram_type` 8, read on the console) | The bootloader must match the RAM type |
| Screen | 4", 640 × 480, two panel versions. Our unit reports `lcd_type=old`, probably version 1 | The device tree must match the panel version |
| USB | One USB-C port, USB 2.0, host or device, also used to charge | See below |
| Audio | One internal speaker (mono) and a 3.5 mm jack | Synth output, see [Sound](#sound) |
| Storage | 2 microSD slots, no internal storage used | The system lives entirely on a card |
| Controls | D-pad, A B X Y, L1 L2 R1 R2, one stick, Select, Start, Menu, volume, power | User interface |
| Network | Wi-Fi, Bluetooth (RTL8821CS) | Development access |

### Consequences of the single USB-C port

- With a MIDI device plugged in, the console is the USB **host**: it needs a USB-C OTG adapter, and it powers the device from its 3200 mAh battery.
- The laptop and the MIDI device cannot be plugged in at the same time. Development therefore goes through **SSH over Wi-Fi**.
- Holding Menu at power-on makes the console a USB disk for the computer, see SYS-9 and SYS-10. The MIDI adapter stays unplugged in that mode.
- Charging while a MIDI device is connected is not assumed to work.

## Supported MIDI devices

**First device: a DOREMiDi USB to MIDI adapter**, model MTU-10 **(to confirm)**. It gives the console one DIN MIDI input and one DIN MIDI output, 16 channels each.

```text
RG40XX V (USB-C) -- OTG adapter -- (USB-A) MTU-10 -- MIDI OUT --> MIDI IN  of the instrument
                                                  -- MIDI IN  <-- MIDI OUT of the instrument
```

- Checked on the laptop (Linux 7.0) on 2026-12-24:

  | Item | Value |
  | --- | --- |
  | USB ID and name | `1a86:ccff`, `DOREMiDi-FFCC` |
  | USB class | Audio / MIDI Streaming 1.0, full speed, bulk endpoints of 8 bytes |
  | Linux driver | `snd-usb-audio`, no special handling |
  | ALSA ports | 1 input and 1 output, on the same raw MIDI device |
  | Power | From USB, 100 mA maximum declared |
  | Tested | Detection, opening the ports, sending 54 bytes |
  | Not tested on the laptop | Reception, and the signal on the DIN plugs: no reply from the DIN side. Both confirmed later on the console by the user |

- Checked on the console on 2026-12-24, through the USB-C port: the port switches to host mode and powers the adapter, and `player` lists the input and the output.

- MIDI output checked on the console on 2026-12-24, with the byte counter of the kernel: connection, notes, chord, Menu with a note held, and exit with a note held each send exactly the expected bytes. What reaches the instrument is not checked yet: it did not answer an identity request.

- The ALSA card number (`hw:2` on the laptop, `hw:3` on the console) changes with the machine and the plugging order. To find the adapter again (CON-4), use its USB ID or its card name `DOREMiDiFFCC`.
- The MTU-10 is sold as class compliant and powered by USB.
- It must be a USB MIDI **interface**. The DOREMiDi "USB MIDI Host" boxes (UMH-10, UMH-21, DUH-10) are meant for USB instruments. They replace the computer, so they are not a substitute for the MTU-10.

Consequences of the DIN link:

- The console sees the adapter, not the instrument: the name shown is the adapter's, and an instrument that is off or unplugged from the DIN side cannot be detected.
- DIN MIDI carries 31,250 bits/s: a 3-byte message takes about 1 ms. A 10-note chord is therefore spread over about 10 ms, and the full safety sequence (CC 123 and CC 120 on 16 channels) takes about 31 ms.

Other class-compliant USB MIDI 1.0 devices (see `datasheet/USB_MIDI_Class_1.0.pdf`) should work the same way, without a vendor driver.

The instrument behind the adapter is not chosen yet. The 16-channel coil board in `2026-12-23_coil_controller_for_midi` would fit: DIN MIDI, channel 1, notes 36 to 51 at address 0.

## Functional requirements

Priority: **1** first usable version, **2** next, **3** later.

### Connection

| ID | Requirement | Priority |
| --- | --- | --- |
| CON-1 | List the MIDI inputs and outputs, with their names. | 1 |
| CON-2 | Detect plugging and unplugging without a restart. | 1 |
| CON-3 | Select a device automatically when it is the only one. | 1 |
| CON-4 | Reconnect to the last device used when it comes back. | 2 |

### Listen

| ID | Requirement | Priority |
| --- | --- | --- |
| LIS-1 | Decode Note On/Off, Control Change, Program Change, Pitch Bend, Aftertouch, SysEx and real-time messages. | 1 |
| LIS-2 | Show the messages live: channel, type, values. | 1 |
| LIS-3 | Show the active notes on a keyboard view. | 2 |
| LIS-4 | Record the received events to a `.mid` file. | 3 |

### Sound

The console makes the sound itself, with a built-in synth. MIDI carries notes, not audio.

| ID | Requirement | Priority |
| --- | --- | --- |
| SND-1 | Play the notes received from the device on the internal speaker. | 1 |
| SND-2 | Also play the notes sent by the console, from the buttons or a `.mid` file. | 1 |
| SND-3 | Set the volume with the volume keys, and mute the synth without stopping MIDI. A muted synth uses no processor time. | 1 |
| SND-4 | Follow Program Change: each channel plays its own instrument (General MIDI). | 1 |
| SND-5 | Play in the headphones when they are plugged in, with the speaker off. | 1 |
| SND-6 | Work without any MIDI device plugged in: the buttons play the synth. | 1 |
| SND-7 | "All notes off" (CTL-2) also silences the synth. | 1 |
| SND-8 | Choose another SoundFont (`.sf2`) from the card. | 2 |
| SND-9 | Mute the synth when a device with a MIDI output is connected, and turn it on again when the device goes away. Select changes this until the next start. | 1 |

- The speaker is small, so low notes will be weak. The notes 36 to 51 of the coil board are 65 to 156 Hz; a transpose setting for the synth only may be needed after listening tests.
- SND-9 is a decision of the user: the instrument makes its own sound, and the processor is kept for MIDI. SND-1 and SND-2 therefore need Select when a device is connected.

### Control

| ID | Requirement | Priority |
| --- | --- | --- |
| CTL-1 | Send notes from the console buttons, with a selectable channel, octave and velocity. | 1 |
| CTL-2 | Send "all notes off" on every channel with one button, from any screen. | 1 |
| CTL-3 | Send Control Change and Program Change. | 2 |
| CTL-4 | Play a `.mid` file from the card to the device: play, pause, stop, tempo (50 to 150%). | 2 |
| CTL-5 | Send Pitch Bend or a Control Change from the stick. | 3 |

### System

| ID | Requirement | Priority |
| --- | --- | --- |
| SYS-1 | Start the application at power-on, and restart it if it crashes. | 1 |
| SYS-2 | Show the battery level. | 2 |
| SYS-3 | Shut down cleanly with the power button. | 1 |
| SYS-4 | Keep the settings after power-off. *Written for the automatic power-off and the language.* | 2 |
| SYS-5 | Allow an update of the application over SSH, without writing the card again. | 1 |
| SYS-6 | Show a picture while the console starts, not the messages of Linux. | 1 |
| SYS-7 | If the application does not start, show the reason on the screen. | 1 |
| SYS-8 | Keep the logs of the previous starts, also after a power cut. | 1 |
| SYS-9 | Hold Menu at power-on to open the USB disk instead of the player. A start without Menu runs the player. | 2 |
| SYS-10 | Show the MIDI folder to a computer as a USB disk, and allow browsing and deleting those files on the console. | 2 |
| SYS-11 | Turn the console off after 5 minutes without use, to save the battery. A button, a song being played or a note from the instrument counts as use; a paused song, the MIDI clock and active sensing do not. A warning takes the screen for the last 30 seconds, and any button cancels it. The settings can disable this, and the choice is kept after power-off. | 2 |
| SYS-12 | Show the interface in English, French, German, Dutch, Spanish or Italian, chosen in the settings and kept after power-off. The USB disk screens follow the same choice. The start-up picture, the MIDI names of the monitor and the technical errors of Linux stay in English. | 2 |

### Safety of the controlled device

A lost Note Off can leave a note playing, or a coil powered.

| ID | Requirement | Priority |
| --- | --- | --- |
| SAF-1 | On stop, pause, device change, exit and shutdown: send Note Off for each active note, then, on each channel, release the three pedals (CC 64, 66, 67) and send CC 123 and CC 120. | 1 |
| SAF-2 | After a crash, send the same sequence at restart, before anything else. | 1 |
| SAF-3 | After a reconnection, send the same sequence before any new note. | 1 |

The console cannot send anything once the cable is unplugged or the battery is empty. A device that drives power loads needs its own time limit.

## User interface

Proposed screens, on 640 × 480 **(to confirm)**:

1. **Devices**: list of ports, connection state. *Written.*
2. **Monitor**: live messages, active notes. *Written.*
3. **Play**: notes from the buttons. *Written, for the synth and the device.*
4. **Files**: `.mid` list and transport. *Written.*
5. **Settings**: channel, velocity, automatic power-off (SYS-11), language (SYS-12), SoundFont. *Written, without the SoundFont.* The octave and the volume have their own buttons.

| Control | Action |
| --- | --- |
| L1 / R1 | Previous / next screen |
| Select | Mute / unmute the synth |
| D-pad | Move, change a value |
| A / B | Confirm / back |
| Start | Play / pause the song, from any screen |
| Menu | Stop the song and all notes off (CTL-2) |
| Volume | Synth volume |
| Power | Shut down |

In the **Play** screen, the D-pad and A B X Y send notes instead, and L2 / R2 change the octave.

In the **Files** screen, A opens a folder or plays a file, B goes back, left and right move by a page, and L2 / R2 change the tempo.

Hold Menu at power-on to open `usbdisk` instead. L1 / R1 switch Help and Files. A opens a folder, B goes back, X asks to delete, Start asks to restart into `player`.

| Devices | Play |
| --- | --- |
| ![Devices screen](images/devices.png) | ![Play screen](images/play.png) |
| **Files, folders** | **Files, song playing** |
| ![List of composers](images/library.png) | ![Song playing](images/files.png) |
| **Settings** | **USB disk, Help** |
| ![Settings screen](images/settings.png) | ![USB disk Help screen](images/usbdisk-help.png) |
| **USB disk, Files** | **USB disk on the computer** |
| ![USB disk Files screen](images/usbdisk-files.png) | ![MIDI disk opened on a desktop](images/usbdisk-desktop.png) |

## Performance targets

To be measured on the console.

| Item | Target |
| --- | --- |
| MIDI input to synth sound | 20 ms or less |
| Button press to MIDI output, software part | 10 ms or less |
| `.mid` playback jitter, at the console output (before the DIN link) | 2 ms or less |
| Power-on to application ready, including loading the 142 MB SoundFont from the card | 20 s or less |
| Audio | No audible dropout in 30 minutes with 28 voices, the limit of the synth |

## Technical choices

### `player/`

- Rust, built with `cross` in Docker for `aarch64-unknown-linux-gnu`.
- MIDI through ALSA **raw MIDI**. The kernel configuration of the chosen BSP does not list the ALSA sequencer, which common Rust MIDI crates such as `midir` need on Linux.
- MIDI in and out, audio, and display run in separate threads, so that the display never delays MIDI.
- Synth: [`fluidsynth-rs`](https://github.com/frett27/fluidsynth-rs) 0.1.0, pure Rust, MIT licence, no C library to cross-compile. `player/Cargo.toml` replaces it with a faster version that gives exactly the same sound, from the branch `faster-voice-loop`, not merged in the library: [changes and measurements](https://github.com/frett27/fluidsynth-rs/blob/faster-voice-loop/docs/SIMD.md#phase-1-exact-part-measured).
- Sounds: **FluidR3 GM** (Frank Wen, MIT licence), a General MIDI SoundFont of 142 MB, from the Debian/Ubuntu package `fluid-soundfont-gm`.
- Memory with this SoundFont, measured on the laptop: about 155 MB while playing, 294 MB at peak while loading. The console has 1 GB.
- At most 28 voices at once: the synth uses one core, and on the console a voice takes about 2.3% of it, measured on 2026-12-24 (28 voices: 66%, 32: 75%). This needs the compiler settings of `player/.cargo/config.toml`; without them, 32 voices take 99%. With 64 voices, piano pieces with the pedal made thousands of dropouts. When the limit is reached, the synth drops a voice; the instrument still gets every note. These figures are from before the faster version of the synth, which takes about a quarter to a third less time on the console; the limit has not been raised.
- The sound and MIDI threads run with real-time priority, which needs root.
- Audio output through ALSA, with the same library as MIDI.
- Display: [egui](https://github.com/emilk/egui) 0.38, drawn by the GPU (Mali-G31) with OpenGL ES, on the whole screen, without X11 or Wayland. Our own library [egui-mali](egui-mali/README.md) connects it to the screen through KMS/DRM with `panfrost` and Mesa.
- egui replaced Slint on 2026-12-24. Slint put the compiled program under GPLv3; egui has a permissive licence. On the console, the load of the display and the memory are about the same.
- The interface names the GPU in use, because Mesa can fall back to the processor silently.
- Buttons: Linux input devices (`evdev`), with the codes of the console's device tree. They do not go through the display thread, which can wait up to 16 ms for the screen.

### `bsp/`

The product runs on a dedicated system. Each console has its own folder under `bsp/`, see [bsp/README.md](bsp/README.md). The RG40XX V base is **Armbian**, kernel 7.3, from the board `anbernic-rg40xxv-ddr3` with our own LPDDR4 bootloader settings (see [bsp/rg40xxv/README.md](bsp/rg40xxv/README.md)). This board was added in December 2026 and its author reports tests on a real RG40XX V for USB host, display, audio, joypad and Wi-Fi.

| Option | For | Against | Decision |
| --- | --- | --- | --- |
| Armbian | Recent kernel, USB MIDI driver enabled, this console model | Very recent; the main branch only has the LPDDR3 board, so our LPDDR4 settings are untested | **Chosen**, on a spare card |
| Buildroot | Smallest, fastest start | Every console patch has to be carried here | Later, if start-up is too slow |

**The card of the original system is never overwritten.** The BSP goes on a separate microSD card; putting the original card back restores the console.

## Milestones

| # | Content | Done when |
| --- | --- | --- |
| 0 | Documentation, datasheets, build chain | `player` builds for ARM64 with `cross` (**done**) |
| 1 | Identify the RAM (**done**) and the panel, start the BSP from a separate card | SSH works over Wi-Fi, the speaker plays a test sound, and `player` lists the DOREMiDi adapter |
| 2 | First usable version, with sound: all priority 1 requirements | A device is monitored and controlled from the console, and its notes are heard on the internal speaker |
| 3 | `.mid` playback and the rest of priority 2 | Performance targets measured |
| 4 | Recording, stick, faster start-up: priority 3 | — |

## Out of scope

- Games and emulators.
- Bluetooth MIDI and network MIDI.
- MIDI 2.0.
- The console seen as a MIDI device by a computer. The hardware allows it, so it can be added later.

## Open questions

| # | Question | Assumption used here |
| --- | --- | --- |
| 1 | Should the speaker play the notes sent by the console as well as those received? | Decided: only without a device, or after Select (SND-9) |
| 2 | Is the DOREMiDi adapter an MTU-10? The instrument behind it is a **Yamaha Disklavier**, a piano whose keys and pedals move | MTU-10 |
| 3 | Is the panel version 1? (the RAM is LPDDR4) | Version 1, from `lcd_type=old` |
| 4 | Is a second microSD card available for the BSP? | Yes, confirmed |
| 5 | How much current can the console supply on USB-C? | Low-power devices only until measured |
| 6 | Are the proposed screens and buttons right? | Yes; seen on the console |

## Sources

- Armbian support for this console: [#11889](https://github.com/armbian/build/pull/11889), [#11912](https://github.com/armbian/build/pull/11912), and the [board file](https://github.com/armbian/build/blob/main/config/boards/anbernic-rg40xxv-ddr3.csc)
- Console characteristics: [Handhelds Wiki](https://handhelds.wiki/Anbernic_RG40XX_V)
- MIDI adapter: [DOREMiDi MTU-10](https://www.doremidi.cn/h-pd-18.html), [USB MIDI Host boxes](https://www.doremidi.club/questions/6)
- USB MIDI modules for the 4.9.170 kernel: [m8c-rg35xx-knulli](https://github.com/jamesMcMeex/m8c-rg35xx-knulli)
- Datasheets: see [README.md](README.md#datasheets)
