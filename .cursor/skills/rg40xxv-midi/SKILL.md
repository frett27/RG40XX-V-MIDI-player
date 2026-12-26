---
name: rg40xxv-midi
description: >-
  Explains the RG40XX V MIDI player project, how to compile player and usbdisk,
  and how to build and write the console image. Use when working in this
  repository, compiling the applications, building the Armbian image, writing a
  microSD card, or answering how the project is organised.
---

# RG40XX V MIDI player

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
| Build and use the applications | [README.md](../../../README.md) |
| Who does what, current state, git | [AGENTS.md](../../../AGENTS.md) |

## What the project is

An Anbernic RG40XX V starts into `player`: a MIDI box that talks to an instrument over USB and can play on its own speaker. Hold Menu at power-on to start `usbdisk`, which shows the MIDI library to a computer as a USB disk.

| Folder | Role |
| --- | --- |
| `player/` | MIDI application |
| `usbdisk/` | USB disk and file manager |
| `egui-mali/` | Full-screen display, no desktop |
| `bsp/` | One folder per console, plus `write-card.sh` |
| `midi/` | Piano library, not in git |

The product system is Armbian on a spare card. Never write the card of the original system.

## Git

The project folder stays on `main`. Do not edit, switch branch, stash or reset there.

```bash
git worktree add .worktrees/<task> -b <task> main
```

Edit, build and commit only in that worktree. Details: [AGENTS.md](../../../AGENTS.md#working-with-git).

The repository is public. Never commit a password, a key, a machine address or a Wi-Fi name.

## Compile

Needs Docker, Rust, and `cross` 0.2.5. Laptop builds of `player` also need `libasound2-dev`.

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

## Create the image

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

Never write the card of the original system. Never guess the disk name.

To change the start-up picture: `bsp/rg40xxv/make-splash.py`, then rebuild the image. See [bsp/rg40xxv/README.md](../../../bsp/rg40xxv/README.md#start-up-picture-and-logs).

## Console work

- Only one chat tests the console at a time. Check `pidof player usbdisk python3` first.
- The Disklavier moves its keys. Without agreement, send only all-notes-off or an identity request.
- `player` and `usbdisk` must create `/run/player-drawn` after the first image.
- SSH address, keys and Wi-Fi names stay out of git and out of commit messages.
