# Project guide for every chat

Several chats work on this project at the same time. Read this file before changing anything, and update it when a fact, a decision or a state below changes.

## Where things are written

| Subject | Single source |
| --- | --- |
| What the product does, decisions, milestones | `functional.md` |
| Console facts, choices for the system image | `bsp/README.md`, then the platform folder |
| Building the image and writing the card | the platform `install.md` |
| Building and using the application, datasheets | `README.md` |
| Illustrated user manuals, French and English | `manual/` |
| Packaging front of the R36S | `material/` |
| Who does what, current state | this file |

Do not copy a fact from one document into another: link to it.

## Plan

1. **Armbian on a spare card is the system.**

## Streams

Each chat works on its own branch, in its own folder: see [Working with git](#working-with-git). In this table, change only the row of your stream.

| Stream | Folder | State on 2026-12-24, 16:40 |
| --- | --- | --- |
| System image | `bsp/rg40xxv/` | 19:05: Armbian on the spare card starts `player` alone (installed over SSH), with a start-up picture and the logs on the card. Sound, buttons and adapter confirmed by the user. Complete image with `player` not started yet. USB disk: Menu at boot starts `usbdisk`. On 2026-12-24 the computer saw the gadget disk (`musb-hdrc.5.auto`, label MIDI) and a file written there was kept |
| Application | `player/` | Synth, MIDI input, MIDI output and interface work on the console under Armbian. MIDI files: whole songs played to the Disklavier. Interface on egui, with our own display library `egui-mali/`. `usbdisk/` is the Menu-boot file manager. The header shows the battery level on the RG40XX V and the R36S; the user confirmed 0% on a discharged R36S on 2026-12-27. 2027-01-01: automatic power-off after 5 minutes (SYS-11), and six languages (SYS-12, `lang/`), chosen in the settings. The power-off was tried on the RG40XX V: setting, warning, cancellation, and off after exactly 300 s. The disk was clean at the next start. The languages were tried there too. Both confirmed by the user on the R36S |
| Documents, console tests | root files | MIDI input confirmed by the user |
| R36S | `bsp/r36s/` | 2027-01-01: the image published as v0.4 was written to the spare card and its tests confirmed by the user. Still to start on a console: the v0.4 image of the RG40XX V. MIDI adapter confirmed on the OTG port. Developer mode for SSH is accepted, not built yet: [bsp/r36s/README.md](bsp/r36s/README.md#the-otg-port). Mixer, battery, USB disk, start-up picture |
| Manual | `manual/` | 2027-01-01: French and English A4 manuals drawn in VectorCraft: buttons of both consoles, and how to reach each function. Also a one-page A4 landscape sheet in each language: every screen, with arrows on the explanations. Sources, PDFs and rebuild: [manual/README.md](manual/README.md) |
| Material | `material/` | 2027-01-02: printable front of the R36S packaging, 103 × 163 mm, drawn in VectorCraft. French version in black and white, for a laser printer. Rebuild: [material/README.md](material/README.md) |

## Working with git

The repository is **public**: <https://github.com/frett27/RG40XX-V-MIDI-player>. Never commit a password, a key, the address of a machine or the name of a Wi-Fi network: what was pushed once stays visible. Its history was rewritten on 2026-12-24 before the first push, so older commit numbers no longer exist.

The project folder always stays on `main`: **do not edit files, switch branch, stash or reset there**. Other chats and the image build read it while they run.

Start a task, from the project folder. Use a short name for the task, here `midi-output`:

```bash
git worktree list                                         # tasks in progress
git worktree add .worktrees/midi-output -b midi-output main
```

Then edit, build and commit only in `.worktrees/midi-output`. Make small commits that each do one thing.

Finish the task:

```bash
# In .worktrees/midi-output: take what the others merged, then run the checks again
git merge main

# In the project folder
git merge --no-ff midi-output
git worktree remove .worktrees/midi-output                # also frees its build files, several GB
git branch -d midi-output
```

- If a merge conflicts, solve it in the worktree, never in the project folder. Keep the other chat's intent; if both cannot be kept, ask the user.
- If the project folder has uncommitted changes, they belong to someone else: do not commit or discard them, tell the user.
- Never force: no `git worktree remove --force`, `git branch -D` or `git reset --hard` on work that is not yours.
- Two tasks that change the same files are better done one after the other.

## Left for the first usable version

- [x] Receive real notes through the adapter: confirmed by the user on 2026-12-24
- [x] Processor load with many voices on the console: 71% of one core on a dense piece, no dropout. Still to do: 30 minutes
- [x] MIDI output: notes from the buttons (CTL-1), all notes off to the device (CTL-2), safety sequences (SAF-1 to SAF-3)
- [x] Notes sent to a real instrument: the Yamaha Disklavier, confirmed by the user
- [x] A MIDI file played on the Disklavier: judged fine by the user on 2026-12-24
- [x] First start of the Armbian image: screen, GPU, Wi-Fi, SSH
- [x] Under Armbian, tried by hand: sound, buttons, MIDI files played to the adapter
- [ ] Audio dropouts under Armbian, speaker on: cause found and corrected on 2026-12-24, see [Processor speed](bsp/rg40xxv/README.md#processor-speed). To be confirmed by the user's ear and by the 30-minute test
- [x] Interface on the console under Armbian, drawn by the GPU
- [ ] Image with `player`: automatic start (SYS-1), clean shutdown (SYS-3), update over SSH (SYS-5). Automatic start works on the console, the rest is to be tried

## Rules

- **Never write to the card of the original system.** Show the target disk to the user and wait for a yes before writing any image.
- Only one chat at a time runs tests on the console. Check with `pidof player python3` first.
- A test started over SSH can go on after its command is cancelled on the laptop. Check what is left on the console, and stop only your own programs.
- The instrument plugged in is a real Yamaha Disklavier: notes and songs move its keys. Without the user's agreement, send only "all notes off" or an identity request. To test a song, disconnect the adapter in the Devices screen first, and connect it again after.
- The user may be using the console during a test: a simulated button press acts on whatever they are doing.
- `player` must create `/run/player-drawn` after its first image: the start of the console depends on it (`player-first.service`).
- Before saying the application is done, in `player/`, `usbdisk/`, and in `lang/` and `egui-mali/` if they changed: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, then the `cross` build.
