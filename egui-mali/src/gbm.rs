//! The few functions of `libgbm` that a screen needs. The library is loaded,
//! not linked: systems with the driver of ARM do not have it.

use std::ffi::{c_int, c_void};
use std::os::fd::{AsRawFd, BorrowedFd};
use std::rc::Rc;

use libloading::Library;

use crate::{Error, Result};

const LIBRARY: &str = "libgbm.so.1";
/// `GBM_BO_USE_SCANOUT | GBM_BO_USE_RENDERING`
const USE: u32 = 1 | 4;

type Pointer = *mut c_void;

/// The handle of a buffer, a C union of 8 bytes. In a `u64` it is returned the
/// same way on 64-bit systems, and the DRM handle is its first 4 bytes.
type Handle = u64;

struct Functions {
    device_destroy: unsafe extern "C" fn(Pointer),
    surface_destroy: unsafe extern "C" fn(Pointer),
    lock_front_buffer: unsafe extern "C" fn(Pointer) -> Pointer,
    release_buffer: unsafe extern "C" fn(Pointer, Pointer),
    buffer_handle: unsafe extern "C" fn(Pointer) -> Handle,
    buffer_stride: unsafe extern "C" fn(Pointer) -> u32,
    _library: Library,
}

/// Buffers that the GPU can draw and the screen can show.
pub struct Surface {
    functions: Rc<Functions>,
    device: Pointer,
    surface: Pointer,
}

/// A buffer taken from a `Surface`, given back when dropped.
pub struct Buffer {
    functions: Rc<Functions>,
    surface: Pointer,
    buffer: Pointer,
}

impl Surface {
    /// `card` must stay open as long as the result.
    pub fn new(card: BorrowedFd<'_>, [width, height]: [u32; 2], format: u32) -> Result<Self> {
        // Safety: these are the types of the functions in gbm.h.
        unsafe {
            let library = Library::new(LIBRARY).map_err(Error::during("GBM"))?;
            let create_device =
                *function::<unsafe extern "C" fn(c_int) -> Pointer>(&library, "gbm_create_device")?;
            let create_surface = *function::<
                unsafe extern "C" fn(Pointer, u32, u32, u32, u32) -> Pointer,
            >(&library, "gbm_surface_create")?;
            let functions = Functions {
                device_destroy: *function(&library, "gbm_device_destroy")?,
                surface_destroy: *function(&library, "gbm_surface_destroy")?,
                lock_front_buffer: *function(&library, "gbm_surface_lock_front_buffer")?,
                release_buffer: *function(&library, "gbm_surface_release_buffer")?,
                buffer_handle: *function(&library, "gbm_bo_get_handle")?,
                buffer_stride: *function(&library, "gbm_bo_get_stride")?,
                _library: library,
            };
            let device = create_device(card.as_raw_fd());
            if device.is_null() {
                return Err(Error::new("GBM cannot use this graphics card"));
            }
            let surface = create_surface(device, width, height, format, USE);
            if surface.is_null() {
                (functions.device_destroy)(device);
                return Err(Error::new("GBM cannot make buffers for this screen"));
            }
            Ok(Self {
                functions: Rc::new(functions),
                device,
                surface,
            })
        }
    }

    /// For EGL.
    pub fn device_pointer(&self) -> Pointer {
        self.device
    }

    /// For EGL.
    pub fn surface_pointer(&self) -> Pointer {
        self.surface
    }

    /// The last image drawn. Call it once after each `eglSwapBuffers`.
    pub fn front_buffer(&self) -> Result<Buffer> {
        // Safety: the surface is alive, and the caller swapped the buffers.
        let buffer = unsafe { (self.functions.lock_front_buffer)(self.surface) };
        if buffer.is_null() {
            return Err(Error::new("GBM has no image to show"));
        }
        Ok(Buffer {
            functions: self.functions.clone(),
            surface: self.surface,
            buffer,
        })
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // Safety: made in `new`, and not used after this.
        unsafe {
            (self.functions.surface_destroy)(self.surface);
            (self.functions.device_destroy)(self.device);
        }
    }
}

impl Buffer {
    /// Its number for DRM.
    pub fn handle(&self) -> u32 {
        // Safety: the buffer is locked until `self` is dropped.
        let handle = unsafe { (self.functions.buffer_handle)(self.buffer) };
        let bytes = handle.to_ne_bytes();
        u32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
    }

    /// Bytes per line.
    pub fn stride(&self) -> u32 {
        // Safety: as above.
        unsafe { (self.functions.buffer_stride)(self.buffer) }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        // Safety: locked in `front_buffer`, and given back once.
        unsafe { (self.functions.release_buffer)(self.surface, self.buffer) }
    }
}

unsafe fn function<'a, T>(library: &'a Library, name: &str) -> Result<libloading::Symbol<'a, T>> {
    library.get(name.as_bytes()).map_err(Error::during(LIBRARY))
}
