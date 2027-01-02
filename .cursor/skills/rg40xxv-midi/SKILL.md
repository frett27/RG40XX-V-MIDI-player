---
name: rg40xxv-midi
description: >-
  Explains the MIDI player project for the RG40XX V and the R36S, how to compile
  player and usbdisk, and how to build and write each console image. Use when
  working in this repository, compiling the applications, building an Armbian or
  Buildroot image, writing a microSD card, or answering how the project is
  organised.
---

# MIDI player for the RG40XX V and the R36S

Read [AGENTS.md](../../../AGENTS.md) before changing anything. Several chats share this repository.

## Where the facts live

Do not copy a fact from one document into another. Link to the source.

| Subject | Document |
| --- | --- |
| Product, decisions, milestones | [functional.md](../../../functional.md) |
| Platforms and shared BSP rules | [bsp/README.md](../../../bsp/README.md) |
| RG40XX V system image | [bsp/rg40xxv/README.md](../../../bsp/rg40xxv/README.md) |
| Build the RG40XX V image and write the card | [bsp/rg40xxv/install.md](../../../bsp/rg40xxv/install.md) |
| R36S system image | [bsp/r36s/README.md](../../../bsp/r36s/README.md) |
| Build the R36S image and write the card | [bsp/r36s/install.md](../../../bsp/r36s/install.md) |
| Build and use the applications | [README.md](../../../README.md) |
| Illustrated user manuals | [manual/README.md](../../../manual/README.md) |
| Publish both console images | [bsp/README.md](../../../bsp/README.md#release) |
| Who does what, current state, git | [AGENTS.md](../../../AGENTS.md) |

## What the project is

A handheld starts into `player`: a MIDI box that talks to an instrument over USB and can play on its own speaker. Two consoles are supported. Each has its own system folder. Do not mix their boot files, kernels or services.

| Console | System | Folder |
| --- | --- | --- |
| Anbernic RG40XX V | Armbian | `bsp/rg40xxv/` |
| R36S | Buildroot | `bsp/r36s/` |

On both consoles, hold Menu at power-on to start `usbdisk`, which shows the MIDI library to a computer as a USB disk.

| Folder | Role |
| --- | --- |
| `player/` | MIDI application, same binary on both consoles |
| `usbdisk/` | USB disk and file manager |
| `egui-mali/` | Full-screen display, no desktop |
| `bsp/` | One folder per console, shared scripts in `bsp/shared/`, plus `write-card.sh` |
| `midi/` | Piano library, not in git |

Never write the card of an original system. Never guess the disk name. Keep the caches separate: `~/.cache/rg40xxv-bsp` and `~/.cache/r36s-bsp`.

## Git

The project folder stays on `main`. Do not edit, switch branch, stash or reset there.

```bash
git worktree add .worktrees/<task> -b <task> main
```

Edit, build and commit only in that worktree. Details: [AGENTS.md](../../../AGENTS.md#working-with-git).

The repository is public. Never commit a password, a key, a machine address or a Wi-Fi name.

## Compile

Needs Docker, Rust, and `cross` 0.2.5. Laptop builds of `player` also need `libasound2-dev`. The same ARM64 binaries run on both consoles.

```bash
cd player
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cross build --release --target aarch64-unknown-linux-gnu

cd ../usbdisk
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cross build --release --target aarch64-unknown-linux-gnu
```

Results:

- `player/target/aarch64-unknown-linux-gnu/release/player`
- `usbdisk/target/aarch64-unknown-linux-gnu/release/usbdisk`

Run the same checks in `egui-mali/` if that crate changed. Laptop use of `player` is in [README.md](../../../README.md#use-the-application).

The piano library is generated, not stored in git:

```bash
player/select-aria-midi.py <aria-midi-folder> midi
```

See [README.md](../../../README.md#midi-files).

## Create the RG40XX V image

Follow [bsp/rg40xxv/install.md](../../../bsp/rg40xxv/install.md). Summary:

1. Once: fetch Armbian at the commit named in [bsp/rg40xxv/README.md](../../../bsp/rg40xxv/README.md#base), into `~/.cache/rg40xxv-bsp/armbian-build`.
2. Build the image with `player` and `usbdisk`, from the tree you are working in:

```bash
bsp/rg40xxv/build-player-image.sh ~/.ssh/id_rsa.pub
```

In a worktree, `midi/` may be missing because it is gitignored. Point at the library:

```bash
MIDI=/path/to/midi bsp/rg40xxv/build-player-image.sh ~/.ssh/id_rsa.pub
```

The image is `~/.cache/rg40xxv-bsp/armbian-build/output/images/*-player_minimal.img`. It has no Wi-Fi password.

3. Copy the image and add Wi-Fi:

```bash
bsp/rg40xxv/add-wifi.sh <image>.img ~/.cache/rg40xxv-bsp/card.img <network-name>
```

`card.img` contains the password. Do not share it. Delete it after the console has started.

4. Write a spare card only after showing `lsblk` to the user and waiting for a yes:

```bash
lsblk -o NAME,SIZE,LABEL,MODEL,TRAN
sudo bsp/write-card.sh ~/.cache/rg40xxv-bsp/card.img /dev/<card>
```

Put that card in **slot 1**. The other slot does not boot the system.

To change the start-up picture: `bsp/rg40xxv/make-splash.py`, then rebuild the image. See [bsp/rg40xxv/README.md](../../../bsp/rg40xxv/README.md#start-up-picture-and-logs).

## Create the R36S image

Follow [bsp/r36s/install.md](../../../bsp/r36s/install.md). Summary:

1. Build the base image:

```bash
bsp/r36s/build-image.sh
```

The result is `~/.cache/r36s-bsp/buildroot-r36s/output/images/sdcard.img`.

2. Add `player`, from the tree you are working in:

```bash
(cd player && cross build --release --target aarch64-unknown-linux-gnu)
(cd usbdisk && cross build --release --target aarch64-unknown-linux-gnu)
MIDI=/path/to/midi bsp/r36s/add-player.sh ~/.ssh/id_rsa.pub
```

The image is `~/.cache/r36s-bsp/r36s-player.img`. It contains the SSH public key given to `add-player.sh`; without one, no key is added.

3. Write a spare card only after showing `lsblk` to the user and waiting for a yes:

```bash
lsblk -o NAME,SIZE,LABEL,MODEL,TRAN
sudo bsp/write-card.sh ~/.cache/r36s-bsp/r36s-player.img /dev/<card>
```

Do not change the RG40XX V image, card or cache while doing this. SSH on this unit is the USB cable: see [bsp/r36s/README.md](../../../bsp/r36s/README.md#ssh-over-the-usb-cable).

## Console work

- Only one chat tests a console at a time. Check `pidof player usbdisk python3` first.
- The Disklavier moves its keys. Without agreement, send only all-notes-off or an identity request.
- `player` and `usbdisk` must create `/run/player-drawn` after the first image.
- SSH address, keys and Wi-Fi names stay out of git and out of commit messages.
- Say which console you are working on. A card, an image or a cache of one platform must not be used on the other.
