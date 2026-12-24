use crate::canvas::{Area, Canvas};
use crate::color::Color;
use crate::control::{Control, BRANDINGS};
use crate::fonts::Font;
use crate::painter::Painter;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows_sys::core::{w, BOOL};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
};
use windows_sys::Win32::Graphics::Gdi::{
    CreateSolidBrush, DrawTextW, GetDC, InvalidateRect, MapWindowPoints, ReleaseDC, SelectObject, SetBkColor,
    SetTextColor, DRAW_TEXT_FORMAT, HBRUSH, HDC, HFONT,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Controls::{
    SetWindowTheme, PBM_DELTAPOS, PBM_SETPOS, PBM_SETRANGE32, WM_MOUSELEAVE,
};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, EnumChildWindows, GetClientRect, GetDlgCtrlID, GetDlgItem, GetParent, GetPropW,
    GetWindowLongW, GetWindowRect, IsChild, IsWindow, RemovePropW, SendMessageW, SetPropW, SetWindowLongW,
    SetWindowPos, SetWindowsHookExW, UnhookWindowsHookEx, BM_SETCHECK, BM_SETSTATE, BM_SETSTYLE,
    CWPRETSTRUCT, GWL_EXSTYLE, GWL_STYLE, HHOOK, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOZORDER,
    WH_CALLWNDPROCRET, WM_CREATE, WM_CTLCOLORBTN, WM_CTLCOLORDLG, WM_CTLCOLOREDIT, WM_CTLCOLORLISTBOX,
    WM_CTLCOLORSTATIC, WM_ENABLE, WM_ERASEBKGND, WM_GETFONT, WM_KILLFOCUS, WM_MOUSEMOVE, WM_NCDESTROY,
    WM_PAINT, WM_SETFOCUS, WM_SETFONT, WM_SETREDRAW, WM_SETTEXT, WM_UPDATEUISTATE, WS_BORDER,
    WS_EX_CLIENTEDGE, WS_EX_STATICEDGE, WS_VISIBLE, WS_VSCROLL,
};

static INSTALLER: AtomicIsize = AtomicIsize::new(0);
static HOOK: AtomicIsize = AtomicIsize::new(0);

/// The numbers NSIS gives to what every page has.
const NEXT: i32 = 1;
const CANCEL: i32 = 2;
const BACK: i32 = 3;
const HEADER_TITLE: i32 = 1037;
const HEADER_SUBTITLE: i32 = 1038;

/// Sizes of the app, in pixels at 96 dots per inch: `h-7.5`, `h-8` and `px-2.5`.
const BUTTON_HEIGHT: i32 = 30;
const BUTTON_WIDTH: i32 = 92;
const BUTTON_GAP: i32 = 8;
const FIELD_HEIGHT: i32 = 32;
const FIELD_PADDING: i32 = 10;
const FIELD_LINE: i32 = 18;
const CHECK_HEIGHT: i32 = 22;
/// What a line of the font needs, and a title.
const TEXT_HEIGHT: i32 = 17;
const HEADING_HEIGHT: i32 = 19;
const LIST_PADDING: i32 = 8;

/// The page of the folder has its field and its button inside a frame that is not painted, so they go
/// out to where it was.
const FOLDER: i32 = 1019;
const BROWSE: i32 = 1001;
const FRAME_LEFT: i32 = 15;
const FRAME_RIGHT: i32 = 18;

/// Follows every window of the installer, those there are and those that each page makes.
pub(crate) struct Skin;

impl Skin {
    pub fn put_on(installer: HWND) {
        INSTALLER.store(installer as isize, Ordering::Relaxed);
        // SAFETY: NSIS calls the plugin from the thread of its window, which is the one that is followed.
        unsafe {
            let hook = SetWindowsHookExW(
                WH_CALLWNDPROCRET,
                Some(Self::after_message),
                std::ptr::null_mut(),
                GetCurrentThreadId(),
            );
            HOOK.store(hook as isize, Ordering::Relaxed);
            Self::darken_title_bar(installer);
            Self::follow(installer);
            EnumChildWindows(installer, Some(Self::follow_existing), 0);
            Self::arrange(installer);
            InvalidateRect(installer, std::ptr::null(), 1);
        }
    }

    pub fn take_off() {
        let hook = HOOK.swap(0, Ordering::Relaxed);
        if hook != 0 {
            // SAFETY: it is the hook of `put_on`, once.
            unsafe { UnhookWindowsHookEx(hook as HHOOK) };
        }
    }

    pub fn is_pointed(window: HWND) -> bool {
        // SAFETY: it only reads from the window.
        unsafe { !GetPropW(window, w!("CyranoPointed")).is_null() }
    }

    pub fn measure(text: &str, font: HFONT, format: DRAW_TEXT_FORMAT) -> i32 {
        let text: Vec<u16> = text.encode_utf16().collect();
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        // SAFETY: the length is that of the text, and the device is given back as it was.
        unsafe {
            let device = GetDC(std::ptr::null_mut());
            let before = SelectObject(device, font);
            DrawTextW(device, text.as_ptr(), text.len() as i32, &raw mut rect, format);
            SelectObject(device, before);
            ReleaseDC(std::ptr::null_mut(), device);
        }
        rect.right
    }

    unsafe fn darken_title_bar(installer: HWND) {
        let (dark, color): (BOOL, u32) = (1, Color::BACKGROUND.for_gdi());
        // An older Windows does not know them, and keeps its own title bar.
        DwmSetWindowAttribute(
            installer,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&raw const dark).cast(),
            4,
        );
        DwmSetWindowAttribute(
            installer,
            DWMWA_CAPTION_COLOR as u32,
            (&raw const color).cast(),
            4,
        );
    }

    unsafe extern "system" fn after_message(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        let message = &*(lparam as *const CWPRETSTRUCT);
        let installer = INSTALLER.load(Ordering::Relaxed) as HWND;
        // Not the message boxes nor the window to choose a folder: those are of Windows.
        if code >= 0 && message.message == WM_CREATE && IsChild(installer, message.hwnd) != 0 {
            Self::follow(message.hwnd);
        }
        CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
    }

    unsafe extern "system" fn follow_existing(window: HWND, _: LPARAM) -> BOOL {
        Self::follow(window);
        SendMessageW(
            window,
            WM_SETFONT,
            SendMessageW(window, WM_GETFONT, 0, 0) as WPARAM,
            1,
        );
        1
    }

    unsafe fn follow(window: HWND) {
        let control = Control::of(window);
        match control {
            Control::List => {
                SetWindowTheme(window, w!("DarkMode_Explorer"), std::ptr::null());
                Self::remove_frame(window);
                Self::shrink(window, LIST_PADDING);
            }
            Control::Line => Self::remove_frame(window),
            Control::Text if GetDlgCtrlID(window) == HEADER_TITLE => Self::set_height(window, HEADING_HEIGHT),
            Control::Text | Control::FaintText => Self::set_height(window, TEXT_HEIGHT),
            Control::OutlineButton if GetDlgCtrlID(window) == BROWSE => {
                Self::set_height(window, BUTTON_HEIGHT);
                Self::widen(window, 0, FRAME_RIGHT);
            }
            Control::Field => Self::fit_field(window),
            Control::Check | Control::Radio => Self::set_height(window, CHECK_HEIGHT),
            Control::OutlineButton => Self::set_height(window, BUTTON_HEIGHT),
            _ => {}
        }
        if control.is_painted() {
            // Without a theme, Windows does not animate over what is painted here.
            SetWindowTheme(window, w!(" "), w!(" "));
        }
        SetWindowSubclass(window, Some(Self::procedure), 1, 0);
    }

    unsafe extern "system" fn procedure(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _: usize,
        _: usize,
    ) -> LRESULT {
        let control = Control::of(window);
        match message {
            WM_NCDESTROY => {
                RemovePropW(window, w!("CyranoPointed"));
                RemoveWindowSubclass(window, Some(Self::procedure), 1);
            }
            WM_SETFONT => {
                let dpi = GetDpiForWindow(window);
                let font = Font::instead_of(wparam as HFONT, control, dpi).handle(dpi);
                return DefSubclassProc(window, message, font as WPARAM, lparam);
            }
            _ => {}
        }
        match control {
            Control::Dialog => Self::dialog_message(window, message, wparam, lparam),
            Control::Field => Self::field_message(window, message, wparam, lparam),
            _ if control.is_painted() => Self::painted_message(window, control, message, wparam, lparam),
            _ => DefSubclassProc(window, message, wparam, lparam),
        }
    }

    unsafe fn dialog_message(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match message {
            WM_ERASEBKGND => {
                Self::paint_dialog(window, wparam as HDC);
                1
            }
            WM_CTLCOLORDLG | WM_CTLCOLORSTATIC | WM_CTLCOLORBTN | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                Self::color_control(wparam as HDC, lparam as HWND) as LRESULT
            }
            _ => DefSubclassProc(window, message, wparam, lparam),
        }
    }

    unsafe fn color_control(device: HDC, window: HWND) -> HBRUSH {
        static BACKGROUND: AtomicIsize = AtomicIsize::new(0);
        static FIELD: AtomicIsize = AtomicIsize::new(0);
        let (brush, background) = match Control::of(window) {
            Control::Field | Control::List => (&FIELD, Color::MUTED),
            _ => (&BACKGROUND, Color::BACKGROUND),
        };
        if brush.load(Ordering::Relaxed) == 0 {
            brush.store(CreateSolidBrush(background.for_gdi()) as isize, Ordering::Relaxed);
        }
        let text = match GetDlgCtrlID(window) {
            HEADER_SUBTITLE => Color::MUTED_FOREGROUND,
            _ => Color::FOREGROUND,
        };
        SetTextColor(device, text.for_gdi());
        SetBkColor(device, background.for_gdi());
        brush.load(Ordering::Relaxed) as HBRUSH
    }

    unsafe fn paint_dialog(window: HWND, device: HDC) {
        let mut client: RECT = std::mem::zeroed();
        GetClientRect(window, &raw mut client);
        let canvas = Canvas::on(device);
        canvas.fill(client.into(), Color::BACKGROUND);
        let mut target = (window, &raw const canvas);
        EnumChildWindows(window, Some(Self::paint_field_of), (&raw mut target) as LPARAM);
    }

    unsafe extern "system" fn paint_field_of(child: HWND, target: LPARAM) -> BOOL {
        let (dialog, canvas) = *(target as *const (HWND, *const Canvas));
        let is_visible = GetWindowLongW(child, GWL_STYLE) as u32 & WS_VISIBLE != 0;
        if GetParent(child) == dialog && is_visible {
            let scale = GetDpiForWindow(child) as f32 / 96.0;
            match Control::of(child) {
                Control::Field => {
                    let field = Self::box_of(child, dialog);
                    Painter::paint_field(&*canvas, field.into(), scale, GetFocus() == child);
                }
                Control::List => {
                    let list = Area::from(Self::rect_in(child, dialog)).inset(-LIST_PADDING as f32 * scale);
                    Painter::paint_field(&*canvas, list, scale, false);
                }
                _ => {}
            }
        }
        1
    }

    unsafe fn field_message(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        let result = DefSubclassProc(window, message, wparam, lparam);
        if matches!(message, WM_SETFOCUS | WM_KILLFOCUS) {
            let dialog = GetParent(window);
            InvalidateRect(dialog, &Self::box_of(window, dialog), 1);
        }
        result
    }

    unsafe fn painted_message(
        window: HWND,
        control: Control,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match message {
            WM_PAINT => {
                Painter::new(window, control).paint();
                0
            }
            WM_ERASEBKGND => 1,
            // With these, a control paints itself at once, without waiting for `WM_PAINT`.
            BM_SETSTATE | BM_SETCHECK | BM_SETSTYLE | WM_ENABLE | WM_SETTEXT | PBM_SETPOS | PBM_DELTAPOS
            | PBM_SETRANGE32 => Self::without_painting(window, message, wparam, lparam),
            WM_SETFOCUS | WM_KILLFOCUS | WM_UPDATEUISTATE => {
                let result = DefSubclassProc(window, message, wparam, lparam);
                InvalidateRect(window, std::ptr::null(), 0);
                result
            }
            WM_MOUSEMOVE if control.is_push_button() && !Self::is_pointed(window) => {
                Self::set_pointed(window);
                DefSubclassProc(window, message, wparam, lparam)
            }
            WM_MOUSELEAVE => {
                RemovePropW(window, w!("CyranoPointed"));
                InvalidateRect(window, std::ptr::null(), 0);
                DefSubclassProc(window, message, wparam, lparam)
            }
            _ => DefSubclassProc(window, message, wparam, lparam),
        }
    }

    unsafe fn without_painting(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        // To allow it again also shows the window, so a hidden one is left alone.
        if GetWindowLongW(window, GWL_STYLE) as u32 & WS_VISIBLE == 0 {
            return DefSubclassProc(window, message, wparam, lparam);
        }
        DefSubclassProc(window, WM_SETREDRAW, 0, 0);
        let result = DefSubclassProc(window, message, wparam, lparam);
        if IsWindow(window) != 0 {
            DefSubclassProc(window, WM_SETREDRAW, 1, 0);
            InvalidateRect(window, std::ptr::null(), 0);
        }
        result
    }

    unsafe fn set_pointed(window: HWND) {
        SetPropW(window, w!("CyranoPointed"), 1 as _);
        TrackMouseEvent(&mut TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: window,
            dwHoverTime: 0,
        });
        InvalidateRect(window, std::ptr::null(), 0);
    }

    /// The buttons of every page, with the size of those of the app, and the name at the other side.
    unsafe fn arrange(installer: HWND) {
        let dpi = GetDpiForWindow(installer) as i32;
        let (width, height, gap) = (
            BUTTON_WIDTH * dpi / 96,
            BUTTON_HEIGHT * dpi / 96,
            BUTTON_GAP * dpi / 96,
        );
        let mut right = Self::rect_in(GetDlgItem(installer, CANCEL), installer).right;
        for id in [CANCEL, NEXT, BACK] {
            let button = GetDlgItem(installer, id);
            let middle = Self::middle_of(&Self::rect_in(button, installer));
            Self::place(
                button,
                RECT {
                    left: right - width,
                    top: middle - height / 2,
                    right,
                    bottom: middle - height / 2 + height,
                },
            );
            right -= width + gap;
        }
        // The title starts where its subtitle does, which is also where the pages start.
        let mut title = Self::rect_in(GetDlgItem(installer, HEADER_TITLE), installer);
        title.left = Self::rect_in(GetDlgItem(installer, HEADER_SUBTITLE), installer).left;
        Self::place(GetDlgItem(installer, HEADER_TITLE), title);
        for branding in BRANDINGS
            .map(|id| GetDlgItem(installer, id))
            .into_iter()
            .filter(|it| !it.is_null())
        {
            let mut rect = Self::rect_in(branding, installer);
            rect.right = rect.left + Painter::new(branding, Control::FaintText).text_width() + 6 * dpi / 96;
            Self::place(branding, rect);
        }
    }

    /// Takes its frame away and leaves it inside the box that its dialog paints.
    unsafe fn fit_field(window: HWND) {
        let dpi = GetDpiForWindow(window) as i32;
        Self::remove_frame(window);
        if GetDlgCtrlID(window) == FOLDER {
            Self::widen(window, FRAME_LEFT, 0);
        }
        let mut rect = Self::rect_in(window, GetParent(window));
        let (middle, line) = (Self::middle_of(&rect), FIELD_LINE * dpi / 96);
        rect.left += FIELD_PADDING * dpi / 96;
        rect.right -= FIELD_PADDING * dpi / 96;
        rect.top = middle - line / 2;
        rect.bottom = rect.top + line;
        Self::place(window, rect);
    }

    /// Its scroll bar too: a list shows it when it needs it.
    unsafe fn remove_frame(window: HWND) {
        let style = GetWindowLongW(window, GWL_STYLE) as u32 & !(WS_BORDER | WS_VSCROLL);
        let extended = GetWindowLongW(window, GWL_EXSTYLE) as u32 & !(WS_EX_CLIENTEDGE | WS_EX_STATICEDGE);
        SetWindowLongW(window, GWL_STYLE, style as i32);
        SetWindowLongW(window, GWL_EXSTYLE, extended as i32);
        Self::place(window, Self::rect_in(window, GetParent(window)));
    }

    unsafe fn shrink(window: HWND, by: i32) {
        let by = by * GetDpiForWindow(window) as i32 / 96;
        let rect = Self::rect_in(window, GetParent(window));
        Self::place(
            window,
            RECT {
                left: rect.left + by,
                top: rect.top + by,
                right: rect.right - by,
                bottom: rect.bottom - by,
            },
        );
    }

    unsafe fn widen(window: HWND, left: i32, right: i32) {
        let dpi = GetDpiForWindow(window) as i32;
        let mut rect = Self::rect_in(window, GetParent(window));
        rect.left -= left * dpi / 96;
        rect.right += right * dpi / 96;
        Self::place(window, rect);
    }

    unsafe fn box_of(field: HWND, dialog: HWND) -> RECT {
        let dpi = GetDpiForWindow(field) as i32;
        let rect = Self::rect_in(field, dialog);
        let (middle, height, padding) = (
            Self::middle_of(&rect),
            FIELD_HEIGHT * dpi / 96,
            FIELD_PADDING * dpi / 96,
        );
        RECT {
            left: rect.left - padding,
            top: middle - height / 2,
            right: rect.right + padding,
            bottom: middle - height / 2 + height,
        }
    }

    unsafe fn set_height(window: HWND, height: i32) {
        let height = height * GetDpiForWindow(window) as i32 / 96;
        let mut rect = Self::rect_in(window, GetParent(window));
        if rect.bottom - rect.top < height {
            rect.top = Self::middle_of(&rect) - height / 2;
            rect.bottom = rect.top + height;
            Self::place(window, rect);
        }
    }

    fn middle_of(rect: &RECT) -> i32 {
        (rect.top + rect.bottom) / 2
    }

    unsafe fn rect_in(window: HWND, parent: HWND) -> RECT {
        let mut rect: RECT = std::mem::zeroed();
        GetWindowRect(window, &raw mut rect);
        MapWindowPoints(std::ptr::null_mut(), parent, (&raw mut rect).cast::<POINT>(), 2);
        rect
    }

    unsafe fn place(window: HWND, rect: RECT) {
        let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED;
        let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
        SetWindowPos(
            window,
            std::ptr::null_mut(),
            rect.left,
            rect.top,
            width,
            height,
            flags,
        );
    }
}
