use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::SystemServices::{SS_ETCHEDFRAME, SS_ETCHEDHORZ, SS_ETCHEDVERT, SS_TYPEMASK};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetDlgCtrlID, GetWindowLongW, BS_AUTO3STATE, BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON,
    BS_CHECKBOX, BS_GROUPBOX, BS_RADIOBUTTON, BS_TYPEMASK, GWL_STYLE, WS_DISABLED,
};

/// Next, Install and Finish are the same button, with this number.
const NEXT: i32 = 1;

/// The name at the bottom is written twice, one over the other.
pub(crate) const BRANDINGS: [i32; 2] = [1028, 1256];

/// What a window of the installer is, for how it looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Control {
    Dialog,
    PrimaryButton,
    OutlineButton,
    Check,
    Radio,
    /// The title of a group. Its frame is not painted.
    Group,
    Field,
    Progress,
    List,
    Line,
    /// The name at the bottom, and the text that Windows would paint in relief.
    FaintText,
    Text,
}

impl Control {
    pub fn of(window: HWND) -> Self {
        let mut class = [0u16; 32];
        // SAFETY: the length is that of the buffer, and a window that is gone gives zeros.
        let (length, style, id) = unsafe {
            (
                GetClassNameW(window, class.as_mut_ptr(), class.len() as i32),
                GetWindowLongW(window, GWL_STYLE) as u32,
                GetDlgCtrlID(window),
            )
        };
        Self::from_parts(&String::from_utf16_lossy(&class[..length as usize]), style, id)
    }

    fn from_parts(class: &str, style: u32, id: i32) -> Self {
        match class.to_ascii_lowercase().as_str() {
            "#32770" => Self::Dialog,
            "button" => Self::from_button(style, id),
            "edit" => Self::Field,
            "msctls_progress32" => Self::Progress,
            "syslistview32" => Self::List,
            "static" => Self::from_static(style, id),
            _ => Self::Text,
        }
    }

    fn from_button(style: u32, id: i32) -> Self {
        match (style & BS_TYPEMASK as u32) as i32 {
            BS_CHECKBOX | BS_AUTOCHECKBOX | BS_AUTO3STATE => Self::Check,
            BS_RADIOBUTTON | BS_AUTORADIOBUTTON => Self::Radio,
            BS_GROUPBOX => Self::Group,
            _ if id == NEXT => Self::PrimaryButton,
            _ => Self::OutlineButton,
        }
    }

    fn from_static(style: u32, id: i32) -> Self {
        match style & SS_TYPEMASK {
            SS_ETCHEDHORZ | SS_ETCHEDVERT | SS_ETCHEDFRAME => Self::Line,
            _ if style & WS_DISABLED != 0 || BRANDINGS.contains(&id) => Self::FaintText,
            _ => Self::Text,
        }
    }

    /// Whether the plugin paints it whole, instead of only giving its colors.
    pub fn is_painted(self) -> bool {
        !matches!(self, Self::Dialog | Self::Field | Self::List | Self::Text)
    }

    pub fn is_push_button(self) -> bool {
        matches!(self, Self::PrimaryButton | Self::OutlineButton)
    }
}

#[cfg(test)]
#[path = "control_tests.rs"]
mod tests;
