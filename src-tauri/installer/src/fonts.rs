use crate::control::Control;
use std::collections::HashMap;
use std::sync::Mutex;
use windows_sys::Win32::Graphics::Gdi::{
    AddFontMemResourceEx, CreateFontW, GetObjectW, CLEARTYPE_QUALITY, DEFAULT_CHARSET, HFONT, LOGFONTW,
};

/// Outfit, as in the app, but without its table of ligatures (`GSUB`): with it, Windows measures the
/// words with this font and draws them with another.
static REGULAR: &[u8] = include_bytes!("../fonts/Outfit-Regular.ttf");
static MEDIUM: &[u8] = include_bytes!("../fonts/Outfit-Medium.ttf");

/// The sizes of the text of the app, in pixels at 96 dots per inch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Font {
    Small,
    Body,
    Button,
    Heading,
    Title,
}

impl Font {
    /// Only for this process, so nothing is left installed.
    pub fn load() {
        for font in [REGULAR, MEDIUM] {
            let mut added = 0;
            // SAFETY: the bytes are part of the plugin and Windows copies them. It writes how many there are.
            unsafe {
                AddFontMemResourceEx(
                    font.as_ptr().cast(),
                    font.len() as u32,
                    std::ptr::null(),
                    &raw mut added,
                )
            };
        }
    }

    /// The one to use instead of the one NSIS asked for: the bold ones are titles.
    pub fn instead_of(asked: HFONT, control: Control, dpi: u32) -> Self {
        // SAFETY: a `LOGFONTW` is only numbers, and the size is its own.
        let font = unsafe {
            let mut font: LOGFONTW = std::mem::zeroed();
            GetObjectW(asked, size_of::<LOGFONTW>() as i32, (&raw mut font).cast());
            font
        };
        Self::for_text(control, font.lfWeight, font.lfHeight.unsigned_abs() * 96 / dpi)
    }

    fn for_text(control: Control, weight: i32, height: u32) -> Self {
        match control {
            Control::PrimaryButton => Self::Button,
            Control::FaintText => Self::Small,
            Control::Text if weight >= 600 && height > 13 => Self::Title,
            Control::Text if weight >= 600 => Self::Heading,
            _ => Self::Body,
        }
    }

    fn face_and_pixels(self) -> (&'static str, u32) {
        match self {
            Self::Small => ("Outfit", 12),
            Self::Body => ("Outfit", 13),
            Self::Button => ("Outfit Medium", 13),
            Self::Heading => ("Outfit Medium", 14),
            Self::Title => ("Outfit Medium", 22),
        }
    }

    /// Made once for each size of screen. They go with the process.
    pub fn handle(self, dpi: u32) -> HFONT {
        static MADE: Mutex<Option<HashMap<(Font, u32), usize>>> = Mutex::new(None);
        let mut made = MADE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let handle = *made
            .get_or_insert_default()
            .entry((self, dpi))
            .or_insert_with(|| self.create(dpi) as usize);
        handle as HFONT
    }

    fn create(self, dpi: u32) -> HFONT {
        let (face, pixels) = self.face_and_pixels();
        let face: Vec<u16> = face.encode_utf16().chain([0]).collect();
        let height = -((pixels * dpi / 96) as i32);
        // SAFETY: the name ends in zero and lives until the call is over.
        unsafe {
            CreateFontW(
                height,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                CLEARTYPE_QUALITY as u32,
                0,
                face.as_ptr(),
            )
        }
    }
}

#[cfg(test)]
#[path = "fonts_tests.rs"]
mod tests;
