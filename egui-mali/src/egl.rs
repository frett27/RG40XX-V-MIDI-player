//! EGL and OpenGL ES, the same way for both kinds of screen.

use std::ffi::{c_void, CStr};

use khronos_egl as egl;

use crate::{Error, Result};

/// Mesa has only EGL in this library. The driver of ARM also has OpenGL ES.
const DRIVER: &str = "libEGL.so.1";

type Instance = egl::DynamicInstance<egl::EGL1_4>;

/// A window surface with its context, current in the thread that made it.
pub struct Egl {
    egl: Instance,
    display: egl::Display,
    surface: egl::Surface,
    context: egl::Context,
    driver: libloading::Library,
}

impl Egl {
    /// `format` is the pixel format that the screen needs, if it is not free.
    ///
    /// # Safety
    ///
    /// `native_display` and `native_window` must be what the driver of the
    /// system expects, and live longer than the result.
    pub unsafe fn new(
        native_display: *mut c_void,
        native_window: *mut c_void,
        format: Option<u32>,
    ) -> Result<Self> {
        let driver = libloading::Library::new(DRIVER).map_err(Error::during("EGL"))?;
        let egl = Instance::load_required_from_filename(DRIVER)
            .map_err(|error| Error::new(format!("{DRIVER}: {error:?}")))?;
        let display = egl
            .get_display(native_display)
            .ok_or_else(|| Error::new("no EGL display"))?;
        egl.initialize(display)
            .map_err(Error::during("eglInitialize"))?;
        egl.bind_api(egl::OPENGL_ES_API)
            .map_err(Error::during("eglBindAPI"))?;

        let config = choose_config(&egl, display, format)?;
        let surface = egl
            .create_window_surface(display, config, native_window, None)
            .map_err(Error::during("eglCreateWindowSurface"))?;
        let version = [egl::CONTEXT_CLIENT_VERSION, 2, egl::NONE];
        let context = egl
            .create_context(display, config, None, &version)
            .map_err(Error::during("eglCreateContext"))?;
        egl.make_current(display, Some(surface), Some(surface), Some(context))
            .map_err(Error::during("eglMakeCurrent"))?;
        Ok(Self {
            egl,
            display,
            surface,
            context,
            driver,
        })
    }

    pub fn swap_buffers(&self) -> Result<()> {
        self.egl
            .swap_buffers(self.display, self.surface)
            .map_err(Error::during("eglSwapBuffers"))
    }

    /// Address of an OpenGL function, null if there is none.
    pub fn function(&self, name: &CStr) -> *const c_void {
        // EGL 1.4 only promises the extensions, so look in the library first.
        // Safety: the address is not used here.
        let symbol = unsafe {
            self.driver
                .get::<*const c_void>(name.to_bytes_with_nul())
                .map(|symbol| symbol.try_as_raw_ptr())
        };
        match symbol {
            Ok(Some(address)) => address.cast_const(),
            _ => name
                .to_str()
                .ok()
                .and_then(|name| self.egl.get_proc_address(name))
                .map_or(std::ptr::null(), |function| function as *const c_void),
        }
    }
}

impl Drop for Egl {
    fn drop(&mut self) {
        let _ = self.egl.make_current(self.display, None, None, None);
        let _ = self.egl.destroy_context(self.display, self.context);
        let _ = self.egl.destroy_surface(self.display, self.surface);
        let _ = self.egl.terminate(self.display);
    }
}

fn choose_config(
    egl: &Instance,
    display: egl::Display,
    format: Option<u32>,
) -> Result<egl::Config> {
    let attributes = [
        egl::SURFACE_TYPE,
        egl::WINDOW_BIT,
        egl::RENDERABLE_TYPE,
        egl::OPENGL_ES2_BIT,
        egl::RED_SIZE,
        8,
        egl::GREEN_SIZE,
        8,
        egl::BLUE_SIZE,
        8,
        egl::NONE,
    ];
    let count = egl
        .matching_config_count(display, &attributes)
        .map_err(Error::during("eglChooseConfig"))?;
    let mut configs = Vec::with_capacity(count);
    egl.choose_config(display, &attributes, &mut configs)
        .map_err(Error::during("eglChooseConfig"))?;
    configs
        .into_iter()
        .find(|config| {
            format.is_none_or(|format| {
                egl.get_config_attrib(display, *config, egl::NATIVE_VISUAL_ID)
                    .is_ok_and(|id| id as u32 == format)
            })
        })
        .ok_or_else(|| Error::new("no suitable EGL configuration"))
}
