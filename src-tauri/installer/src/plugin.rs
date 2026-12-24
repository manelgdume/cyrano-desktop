use crate::fonts::Font;
use crate::skin::Skin;
use std::ffi::c_void;
use windows_sys::Win32::Foundation::{HMODULE, HWND};
use windows_sys::Win32::Graphics::GdiPlus::{GdiplusStartup, GdiplusStartupInput};
use windows_sys::Win32::System::LibraryLoader::{
    GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
};
use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETHIGHCONTRAST};

type Callback = extern "C" fn(message: i32) -> usize;

/// `extra_parameters` of `nsis/api.h`.
#[repr(C)]
pub struct ExtraParameters {
    flags: *mut c_void,
    execute_code_segment: *const c_void,
    validate_filename: *const c_void,
    register_plugin_callback: extern "system" fn(HMODULE, Callback) -> i32,
}

/// `NSPIM_GUIUNLOAD`: the windows are gone.
const WINDOWS_ARE_GONE: i32 = 1;

struct Plugin;

impl Plugin {
    fn start(installer: HWND, extra: &ExtraParameters) {
        if Self::has_high_contrast() {
            return;
        }
        // NSIS unloads a plugin after each call, except one that wants to know when it ends.
        (extra.register_plugin_callback)(Self::module(), Self::on_message);
        let (mut token, input) = (
            0,
            GdiplusStartupInput {
                GdiplusVersion: 1,
                ..Default::default()
            },
        );
        // SAFETY: the plugin stays until the installer ends, and GDI+ with it.
        unsafe { GdiplusStartup(&raw mut token, &input, std::ptr::null_mut()) };
        Font::load();
        Skin::put_on(installer);
    }

    extern "C" fn on_message(message: i32) -> usize {
        if message == WINDOWS_ARE_GONE {
            Skin::take_off();
        }
        0
    }

    fn module() -> HMODULE {
        let mut module = std::ptr::null_mut();
        let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
        // SAFETY: the address is of this plugin.
        unsafe {
            GetModuleHandleExW(
                flags,
                Self::on_message as *const () as *const u16,
                &raw mut module,
            )
        };
        module
    }

    /// Whoever chose the colors of Windows keeps them.
    fn has_high_contrast() -> bool {
        let size = size_of::<HIGHCONTRASTW>() as u32;
        // SAFETY: a `HIGHCONTRASTW` is numbers and a pointer that is only written.
        unsafe {
            let mut contrast = HIGHCONTRASTW {
                cbSize: size,
                ..std::mem::zeroed()
            };
            SystemParametersInfoW(SPI_GETHIGHCONTRAST, size, (&raw mut contrast).cast(), 0);
            contrast.dwFlags & HCF_HIGHCONTRASTON != 0
        }
    }
}

/// `cyrano_installer::style`, called when the window of the installer is made.
///
/// # Safety
/// Only NSIS can call it, with the parameters it gives to every plugin.
#[no_mangle]
pub unsafe extern "C" fn style(
    installer: HWND,
    _string_size: i32,
    _variables: *mut u16,
    _stack: *mut *mut c_void,
    extra: *const ExtraParameters,
) {
    Plugin::start(installer, &*extra);
}
