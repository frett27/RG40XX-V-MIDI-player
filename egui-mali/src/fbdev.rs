//! The framebuffer, through the closed driver of ARM: it draws straight to
//! `/dev/fb0`, for a "window" that is only a size.

use std::ffi::c_void;
use std::fs::File;
use std::os::fd::AsRawFd;

use crate::egl::Egl;
use crate::{Error, Result, Screen};

const DEVICE: &str = "/dev/fb0";
const FBIOGET_VSCREENINFO: libc::Ioctl = 0x4600;

/// `fb_var_screeninfo` of Linux: 40 numbers, of which only the visible size
/// matters here.
#[repr(C)]
struct ScreenInfo {
    width: u32,
    height: u32,
    others: [u32; 38],
}

/// `fbdev_window` of the driver.
#[repr(C)]
struct NativeWindow {
    width: u16,
    height: u16,
}

pub struct Framebuffer {
    // Dropped before the window it points to.
    egl: Egl,
    _window: Box<NativeWindow>,
    size: [u32; 2],
}

impl Framebuffer {
    pub fn open() -> Result<Self> {
        let size = screen_size()?;
        let too_large = Error::during("screen size");
        let mut window = match (size[0].try_into(), size[1].try_into()) {
            (Ok(width), Ok(height)) => Box::new(NativeWindow { width, height }),
            (Err(error), _) | (_, Err(error)) => return Err(too_large(error)),
        };
        let native = std::ptr::from_mut(&mut *window).cast::<c_void>();
        // Safety: the driver wants its default display and this structure,
        // which `Self` keeps as long as `egl`.
        let egl = unsafe { Egl::new(khronos_egl::DEFAULT_DISPLAY, native, None)? };
        Ok(Self {
            egl,
            _window: window,
            size,
        })
    }
}

impl Screen for Framebuffer {
    fn size(&self) -> [u32; 2] {
        self.size
    }

    fn egl(&self) -> &Egl {
        &self.egl
    }

    fn present(&mut self) -> Result<()> {
        self.egl.swap_buffers()
    }
}

fn screen_size() -> Result<[u32; 2]> {
    let device = File::open(DEVICE).map_err(Error::during(DEVICE))?;
    let mut info = ScreenInfo {
        width: 0,
        height: 0,
        others: [0; 38],
    };
    // Safety: the kernel fills a structure of exactly this size.
    let result = unsafe { libc::ioctl(device.as_raw_fd(), FBIOGET_VSCREENINFO, &raw mut info) };
    if result != 0 {
        return Err(Error::during(DEVICE)(std::io::Error::last_os_error()));
    }
    Ok([info.width, info.height])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_structure_has_the_size_linux_writes() {
        assert_eq!(size_of::<ScreenInfo>(), 160);
    }
}
