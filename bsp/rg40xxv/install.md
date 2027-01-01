# Build the image and write it to a card

From nothing to a RG40XX V started on our system. The versions, and the reasons for them, are in [README.md](../../README.md). To download a published image and write it with Raspberry Pi Imager, follow [Install](../../README.md#install). Other platforms: [../README.md](../README.md).

## What you need

**Hardware**

| Item | Detail |
| --- | --- |
| Console | RG40XX V with **LPDDR4** memory. The image does not suit an LPDDR3 unit: see [Check the memory type](#check-the-memory-type) |
| microSD card | 4 GB or more, **not the card of the original system**. It is erased |
| USB card reader | Plugged directly into the computer if possible: behind a USB 3 dock, our first reader could not read the card |
| Wi-Fi | WPA2 network with a password. The console has no keyboard, so its network is put in the image |

**Computer**

| Item | Detail |
| --- | --- |
| System | 64-bit PC with Linux. Done on Ubuntu 26.04 |
| Memory and disk | 8 GB of RAM, 50 GB free |
| Internet | About 2 GB to download the first time |
| Rights | Your user in the `docker` group, and `sudo` to write the card |

```bash
sudo apt install docker.io git e2fsprogs util-linux network-manager
sudo usermod -aG docker "$USER"     # then log out and in again
docker run --rm hello-world         # must work without sudo
```

### Check the memory type

On a console that still has its original system and SSH, then:

```bash
ssh root@<console> 'od -An -tx1 /proc/device-tree/dram/dram_type'
```

`00 00 00 08` is LPDDR4, `00 00 00 07` is LPDDR3.

## 1. Get Armbian

Once, outside this repository:

```bash
mkdir -p ~/.cache/rg40xxv-bsp/armbian-build && cd ~/.cache/rg40xxv-bsp/armbian-build
git init
git remote add origin https://github.com/armbian/build
git fetch --depth 1 origin c4d8143475949c587e013b4c8638abd6fd657b2c
git checkout --detach FETCH_HEAD
```

## 2. Build the image

From the folder of this repository:

```bash
export USERPATCHES_PATH=$PWD/bsp/rg40xxv/userpatches
cd ~/.cache/rg40xxv-bsp/armbian-build
./compile.sh rg40xxv-lpddr4 build KERNEL_GIT=shallow
```

The kernel is compiled, which took about 30 minutes on 8 cores. The image is the `.img` file in `output/images/`. **If there is no such file, the build failed**: the cause is near the end of the messages, marked `💥`.

**This image does not contain the application**: it starts on a login prompt. To start directly into `player`, build the [image with `player`](README.md#image-with-player) instead, and use it in the next steps.

## 3. Add the Wi-Fi network

From the folder of this repository:

```bash
bsp/rg40xxv/add-wifi.sh ~/.cache/rg40xxv-bsp/armbian-build/output/images/<image>.img \
    ~/.cache/rg40xxv-bsp/card.img <network name>
```

The password is taken from the networks saved on the computer, or asked. `card.img` contains it: do not share this file, and delete it once the console has started.

## 4. Write the card

Plug in the card, and find its name, for example `/dev/sda`. Its size must be that of the card, and `TRAN` must be `usb` or `mmc`:

```bash
lsblk -o NAME,SIZE,LABEL,MODEL,TRAN
```

Then:

```bash
sudo bsp/write-card.sh ~/.cache/rg40xxv-bsp/card.img /dev/sda
```

The script shows the card, waits for `yes`, writes it, and reads it again to check it. It refuses the internal disks. It cannot know which card is the original system: **check that yours is not in the reader**. Take the card out only after `DONE`.

## 5. Start the console

1. Turn the console off, and take the original card out of slot 1.
2. Put the new card in slot 1, and turn the console on. The first start takes longer, because the system grows to the size of the card.
3. Find its address in the list of devices of the router, then connect. With the base image, the password is `1234`, and Armbian asks for a new one at the first login. The image with `player` only accepts the SSH key it was built with; the published one has none.

```bash
ssh root@<console>
```

To go back to the original system, turn the console off and put the original card back in slot 1.

## Problems

| What you see | Probable cause | What to do |
| --- | --- | --- |
| Build stops on `ORAS download failed` | The connection dropped during a large download | Check that `KERNEL_GIT=shallow` is in the command, then start it again |
| Build stops on `Failed to apply 1 patches` | The kernel is not the one the patches were made for | Check that the configuration still fixes the kernel version |
| The reader appears in `lsusb`, but the card not in `lsblk` | Dock, reader or card | Put the card in again, plug the reader directly into the computer, try another reader |
| The screen shows a login prompt | This is the base image, without `player` | Use the [image with `player`](README.md#image-with-player) |
| `REMOTE HOST IDENTIFICATION HAS CHANGED` from `ssh` | The console has the same address as before, but another key | `ssh-keygen -R <console>`, then connect again |
| The start-up picture is replaced by text after 15 s | `player` does not start: the text says why | See [the logs](README.md#start-up-picture-and-logs) |
| Dark screen, but the console is on the Wi-Fi | Other panel version | Over SSH, change `fdtfile` as described in [Our console](README.md#our-console), then restart |
| Dark screen and no Wi-Fi after 5 minutes | The bootloader does not start: memory type or settings | Put the original card back and check the memory type |
