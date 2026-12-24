use windows_sys::Win32::Foundation::COLORREF;

/// `0xRRGGBB`, as in the styles of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Color(u32);

/// The dark theme of `ui/src/styles.css`, with its names.
impl Color {
    pub const BACKGROUND: Self = Self(0x070707);
    pub const FOREGROUND: Self = Self(0xeeeeee);
    pub const FOREGROUND_DIM: Self = Self(0xcdcdcd);
    pub const FOREGROUND_FAINT: Self = Self(0x717171);
    pub const MUTED: Self = Self(0x090909);
    pub const MUTED_FOREGROUND: Self = Self(0x909090);
    pub const PRIMARY: Self = Self(0xededed);
    pub const PRIMARY_FOREGROUND: Self = Self(0x060606);
    pub const ACCENT: Self = Self(0x161616);
    pub const BORDER: Self = Self(0x191919);
    pub const BORDER_STRONG: Self = Self(0x252525);
    pub const INPUT: Self = Self(0x202020);
    pub const INPUT_FOCUS: Self = Self(0x3c3c3c);
    pub const RING: Self = Self(0x5e6ad2);

    /// What is seen with this opacity over the background of the window.
    pub fn faded(self, percent: u32) -> Self {
        let channel = |shift: u32| {
            let (over, under) = ((self.0 >> shift) & 0xff, (Self::BACKGROUND.0 >> shift) & 0xff);
            ((over * percent + under * (100 - percent)) / 100) << shift
        };
        Self(channel(16) | channel(8) | channel(0))
    }

    /// For GDI, which has the blue first.
    pub fn for_gdi(self) -> COLORREF {
        (self.0 & 0xff) << 16 | (self.0 & 0xff00) | self.0 >> 16
    }

    /// For GDI+, opaque.
    pub fn for_gdi_plus(self) -> u32 {
        0xff00_0000 | self.0
    }
}

#[cfg(test)]
#[path = "color_tests.rs"]
mod tests;
