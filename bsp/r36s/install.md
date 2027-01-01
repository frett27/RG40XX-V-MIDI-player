# Build the R36S image and write it to a card

The versions are in [README.md](README.md). To download a published image, follow [Install](../../README.md#install). The RG40XX V card and image stay as they are: [../rg40xxv/install.md](../rg40xxv/install.md).

## What you need

| Item | Detail |
| --- | --- |
| Console | R36S with Panel 4, as identified from the original card |
| microSD card | spare card, **not** the original card |
| Card reader | the original card and the spare card must not be confused |
| Laptop link | Data USB cable from the OTG port to the laptop, or 3.3 V serial at 1 500 000 baud |

## 1. Build the base image

```bash
bsp/r36s/build-image.sh
```

The first build downloads Buildroot, the kernel and U-Boot. The result is `~/.cache/r36s-bsp/buildroot-r36s/output/images/sdcard.img`.

## 2. Add `player`

From the tree you are working in. In a worktree, point at the music library:

```bash
(cd player && cross build --release --target aarch64-unknown-linux-gnu)
(cd usbdisk && cross build --release --target aarch64-unknown-linux-gnu)
MIDI=/path/to/midi bsp/r36s/add-player.sh ~/.ssh/id_rsa.pub
```

The image is `~/.cache/r36s-bsp/r36s-player.img`. It contains the SSH public key given to `add-player.sh`; without one, no key is added.

## 3. Write the spare card

Take the original card out of the reader. Show the disks, then wait:

```bash
lsblk -o NAME,SIZE,LABEL,MODEL,TRAN
```

Write only after a yes, and only to the spare card:

```bash
sudo bsp/write-card.sh ~/.cache/r36s-bsp/r36s-player.img /dev/<card>
```

Never write the original card. Never guess the disk name.

## 4. First start

1. Put the spare card in slot 1.
2. The screen must show the start of Linux, then `player`. A black screen means the panel tree is wrong: put the original card back.
3. For a shell, follow [SSH over the USB cable](README.md#ssh-over-the-usb-cable).

## Problems

| What you see | What to do |
| --- | --- |
| Black screen, console otherwise on | Panel tree. Restore the original card |
| No SSH | See [The OTG port](README.md#the-otg-port) and [SSH over the USB cable](README.md#ssh-over-the-usb-cable) |
| `player` starts, no USB MIDI | Check that the spare-card kernel has `snd-usb-audio` |
| `player` starts, no sound | See the mixer in [README.md](README.md) |
