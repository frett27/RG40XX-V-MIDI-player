//! A screen driven through KMS/DRM, with the buffers of GBM.

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use drm::buffer::DrmFourcc;
use drm::control::connector::{self, Interface};
use drm::control::{crtc, framebuffer, from_u32, Device as _, Event, Mode, PageFlipFlags};

use crate::egl::Egl;
use crate::gbm::{Buffer, Surface};
use crate::{Error, Result, Screen};

const FOLDER: &str = "/dev/dri";
const FORMAT: DrmFourcc = DrmFourcc::Xrgb8888;
/// A screen shows an image in 17 ms. One that is switched off may never say so.
const FLIP_TIMEOUT_MS: i32 = 500;

/// A graphics card, such as `/dev/dri/card0`.
struct Card(File);

impl AsFd for Card {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}
impl drm::Device for Card {}
impl drm::control::Device for Card {}

/// What to show on, and how.
struct Target {
    card: Card,
    connector: connector::Handle,
    crtc: crtc::Handle,
    mode: Mode,
}

pub struct Kms {
    // Dropped in this order: each one uses those after it. EGL destroys the
    // buffers, so they are given back before.
    /// On the screen now, and still used by it.
    shown: Option<Buffer>,
    /// Sent to the screen, which has not taken it yet.
    pending: Option<Buffer>,
    egl: Egl,
    surface: Surface,
    /// One for each buffer of `surface`, which uses the same few in turn.
    framebuffers: HashMap<u32, framebuffer::Handle>,
    before: Option<crtc::Info>,
    target: Rc<Target>,
}

impl Kms {
    pub fn open(output: Option<&str>) -> Result<Self> {
        let target = find_target(output)?;
        let before = target.card.get_crtc(target.crtc).ok();
        let (width, height) = target.mode.size();
        let size = [width.into(), height.into()];
        let surface = Surface::new(target.card.as_fd(), size, FORMAT as u32)?;
        // Safety: Mesa takes a GBM device and surface, kept in `Self` as long
        // as `egl`.
        let egl = unsafe {
            Egl::new(
                surface.device_pointer(),
                surface.surface_pointer(),
                Some(FORMAT as u32),
            )?
        };
        Ok(Self {
            egl,
            shown: None,
            pending: None,
            surface,
            framebuffers: HashMap::new(),
            before,
            target: Rc::new(target),
        })
    }

    fn framebuffer(&mut self, buffer: &Buffer) -> Result<framebuffer::Handle> {
        let handle = buffer.handle();
        if let Some(framebuffer) = self.framebuffers.get(&handle) {
            return Ok(*framebuffer);
        }
        let image = Image {
            size: self.target.mode.size(),
            stride: buffer.stride(),
            handle: from_u32(handle).ok_or_else(|| Error::new("GBM buffer without handle"))?,
        };
        let framebuffer = self
            .target
            .card
            .add_framebuffer(&image, 24, 32)
            .map_err(Error::during("buffer refused by the screen"))?;
        self.framebuffers.insert(handle, framebuffer);
        Ok(framebuffer)
    }

    /// Wait until the screen shows the pending buffer: the one before is then
    /// free to be drawn again.
    fn finish_flip(&mut self) -> Result<()> {
        let Some(pending) = self.pending.take() else {
            return Ok(());
        };
        let card = &self.target.card;
        let mut is_flipped = false;
        while !is_flipped {
            let mut poll = libc::pollfd {
                fd: card.as_fd().as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            // Safety: one valid structure.
            match unsafe { libc::poll(&raw mut poll, 1, FLIP_TIMEOUT_MS) } {
                0 => break,
                -1 => {
                    let error = std::io::Error::last_os_error();
                    if error.kind() != std::io::ErrorKind::Interrupted {
                        return Err(Error::during("waiting for the screen")(error));
                    }
                }
                _ => {
                    is_flipped = card
                        .receive_events()
                        .map_err(Error::during("waiting for the screen"))?
                        .any(|event| matches!(event, Event::PageFlip(_)));
                }
            }
        }
        self.shown = Some(pending);
        Ok(())
    }
}

impl Screen for Kms {
    fn size(&self) -> [u32; 2] {
        let (width, height) = self.target.mode.size();
        [width.into(), height.into()]
    }

    fn egl(&self) -> &Egl {
        &self.egl
    }

    fn present(&mut self) -> Result<()> {
        self.egl.swap_buffers()?;
        let buffer = self.surface.front_buffer()?;
        let framebuffer = self.framebuffer(&buffer)?;
        self.finish_flip()?;

        let target = self.target.clone();
        if self.shown.is_none() {
            target
                .card
                .set_crtc(
                    target.crtc,
                    Some(framebuffer),
                    (0, 0),
                    &[target.connector],
                    Some(target.mode),
                )
                .map_err(Error::during("the screen is used by another program"))?;
            self.shown = Some(buffer);
        } else {
            target
                .card
                .page_flip(target.crtc, framebuffer, PageFlipFlags::EVENT, None)
                .map_err(Error::during("page flip"))?;
            self.pending = Some(buffer);
        }
        Ok(())
    }
}

impl Drop for Kms {
    fn drop(&mut self) {
        let _ = self.finish_flip();
        let target = &self.target;
        // Give back the text console, if there was one.
        if let Some(before) = &self.before {
            let _ = target.card.set_crtc(
                target.crtc,
                before.framebuffer(),
                before.position(),
                &[target.connector],
                before.mode(),
            );
        }
        for framebuffer in self.framebuffers.values() {
            let _ = target.card.destroy_framebuffer(*framebuffer);
        }
    }
}

/// A GBM buffer, as the `drm` crate wants it.
struct Image {
    size: (u16, u16),
    stride: u32,
    handle: drm::buffer::Handle,
}

impl drm::buffer::Buffer for Image {
    fn size(&self) -> (u32, u32) {
        (self.size.0.into(), self.size.1.into())
    }

    fn format(&self) -> DrmFourcc {
        FORMAT
    }

    fn pitch(&self) -> u32 {
        self.stride
    }

    fn handle(&self) -> drm::buffer::Handle {
        self.handle
    }
}

/// Look on every card: on many boards the GPU and the screen are two cards, and
/// only the second one has outputs.
fn find_target(output: Option<&str>) -> Result<Target> {
    let mut found = Vec::new();
    let mut best: Option<(u8, Target)> = None;
    let mut refused = None;
    for path in cards()? {
        let card = match OpenOptions::new().read(true).write(true).open(&path) {
            Ok(file) => Card(file),
            Err(error) => {
                refused = Some(format!("{}: {error}", path.display()));
                continue;
            }
        };
        let Ok(resources) = card.resource_handles() else {
            continue; // a GPU without outputs
        };
        let mut choice: Option<(u8, connector::Handle, crtc::Handle, Mode)> = None;
        for handle in resources.connectors() {
            let Ok(connector) = card.get_connector(*handle, true) else {
                continue;
            };
            let name = connector.to_string();
            found.push(name.clone());
            if connector.state() == connector::State::Disconnected
                || output.is_some_and(|output| output != name)
            {
                continue;
            }
            let mode = connector.modes().iter().max_by_key(|mode| {
                mode.mode_type()
                    .contains(drm::control::ModeTypeFlags::PREFERRED)
            });
            let crtc = connector.encoders().iter().find_map(|encoder| {
                let encoder = card.get_encoder(*encoder).ok()?;
                let possible = resources.filter_crtcs(encoder.possible_crtcs());
                // Keep the one in use: the others may not reach this output.
                encoder.crtc().or_else(|| possible.first().copied())
            });
            let (Some(mode), Some(crtc)) = (mode, crtc) else {
                continue;
            };
            let rank = rank(connector.interface(), connector.state());
            if choice.as_ref().is_none_or(|(best, ..)| rank < *best) {
                choice = Some((rank, *handle, crtc, *mode));
            }
        }
        if let Some((rank, connector, crtc, mode)) = choice {
            if best.as_ref().is_none_or(|(best, _)| rank < *best) {
                let target = Target {
                    card,
                    connector,
                    crtc,
                    mode,
                };
                best = Some((rank, target));
            }
        }
    }
    best.map(|(_, target)| target).ok_or_else(|| {
        Error::new(match (refused, found.is_empty()) {
            (Some(refused), _) => refused,
            (None, true) => format!("no screen in {FOLDER}"),
            (None, false) => format!("no connected screen among {}", found.join(", ")),
        })
    })
}

/// The lowest is the best: a built-in screen, then an external one, then one
/// that may not be there.
fn rank(interface: Interface, state: connector::State) -> u8 {
    let is_external = matches!(
        interface,
        Interface::HDMIA
            | Interface::HDMIB
            | Interface::DisplayPort
            | Interface::DVII
            | Interface::DVID
            | Interface::DVIA
            | Interface::VGA
            | Interface::TV
            | Interface::Composite
    );
    match (state, interface) {
        (_, Interface::Writeback) => 3,
        (connector::State::Connected, _) => is_external.into(),
        _ => 2,
    }
}

fn cards() -> Result<Vec<PathBuf>> {
    let folder = Path::new(FOLDER);
    let mut cards: Vec<_> = folder
        .read_dir()
        .map_err(Error::during(FOLDER))?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("card"))
        })
        .collect();
    cards.sort();
    Ok(cards)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_built_in_screen_is_preferred() {
        let connected = connector::State::Connected;
        assert!(rank(Interface::DSI, connected) < rank(Interface::HDMIA, connected));
        assert!(rank(Interface::DPI, connected) < rank(Interface::HDMIA, connected));
        assert!(
            rank(Interface::HDMIA, connected) < rank(Interface::DSI, connector::State::Unknown)
        );
    }
}
