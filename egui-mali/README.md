# egui-mali

Run [egui](https://github.com/emilk/egui) full screen on Linux handhelds, consoles and boards with a Mali GPU. No X11, no Wayland, no desktop.

```rust
fn main() -> egui_mali::Result<()> {
    let display = egui_mali::Display::open(&egui_mali::Options::default())?;
    println!("Drawn by {}", display.gpu());
    display.run(|ui| {
        ui.label("Hello");
    })
}
```

## Two ways to the screen

`Backend::Auto` tries the first, then the second. Nothing is linked: the graphics libraries are loaded at run time, so the same program runs on both kinds of systems.

| Backend | For | Needs on the device |
| --- | --- | --- |
| `Kms` | Recent kernels, with the open source driver (`panfrost`, `lima`) | `/dev/dri`, `libgbm.so.1`, `libEGL.so.1` and OpenGL ES of Mesa |
| `Framebuffer` | Old kernels of the manufacturers, with the closed driver of ARM | `/dev/fb0`, `/dev/mali0`, the `libEGL.so.1` of ARM for `fbdev` |

`Kms` contains nothing specific to Mali: it should work with any GPU that Mesa supports. It also handles boards where the GPU and the screen are two separate cards, as on Allwinner.

## What was tested

| System | Backend | Result |
| --- | --- | --- |
| Anbernic RG40XX V (Allwinner H700, Mali-G31), Armbian, Linux 7.3, Panfrost | `Kms` | Works, 640 × 480 |
| Virtual machine, `virtio-gpu`, drawn by the processor | `Kms` | Works |
| Old manufacturer kernels, Mali framebuffer driver, no `/dev/dri` | `Framebuffer` | Supported by the library; not the system of this product |

## Use

- **Repaint:** as in any egui program, `request_repaint` draws again, from any thread. While nothing changes, nothing is drawn.
- **Quit:** `ViewportCommand::Close` ends `run`. The screen is then given back as it was.
- **Input:** the crate reads no device, because each one has its own buttons. Send egui events with `Display::events()`; [`examples/gamepad.rs`](examples/gamepad.rs) does it for a gamepad.
- **Fonts:** none is included. Turn on the `default_fonts` feature of `egui`, or set yours with `Display::context()`.
- **Which GPU:** `Display::gpu()` gives its name. `llvmpipe` means that the processor draws, because the GPU driver is missing.
- **Several screens:** a built-in one is preferred. `Options::output` chooses another, for example `HDMI-A-1`.
- **Rights:** root, or the `video` and `render` groups. Only one program at a time can hold the screen: with KMS, stop the desktop first.

Not supported: rotation, several windows, the mouse pointer, a screen plugged in or changed while the program runs.

Another project, [`eboard`](https://crates.io/crates/eboard), runs `eframe` on boards. It did not support the Mali framebuffer driver when this crate was written, in December 2026.

## Use it in another project

The crate is on its own: copy the folder, or point to it.

```toml
[dependencies]
egui = { version = "0.38", default-features = false, features = ["default_fonts"] }
egui-mali = { path = "../egui-mali" }
```

The version of `egui` must be the same as here, 0.38. To try the example, from a text console: `cargo run --release --example gamepad`.

## License

[MIT](LICENSE)
