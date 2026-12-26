# BSP

One folder per console. Shared tools stay here. Platform facts stay in the platform folder.

| Platform | Folder | Image |
| --- | --- | --- |
| Anbernic RG40XX V | [rg40xxv/](rg40xxv/README.md) | Armbian, see [rg40xxv/install.md](rg40xxv/install.md) |
| R36S | [r36s/](r36s/README.md) | Buildroot, see [r36s/install.md](r36s/install.md) |

A new console gets its own folder, with its own `README.md` and `install.md`. Do not put its boot files, kernel patches or services in another platform's folder.

## Shared

| File | Role |
| --- | --- |
| [write-card.sh](write-card.sh) | Write an image to a spare card, after `lsblk` and a yes |

## Rules

- Never write the card of an original system.
- Never guess the disk name.
- Keep each platform's cache separate: `~/.cache/rg40xxv-bsp` and `~/.cache/r36s-bsp`.
