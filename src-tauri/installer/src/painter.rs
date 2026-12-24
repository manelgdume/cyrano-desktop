use crate::canvas::{Area, Canvas, PaintedWindow};
use crate::color::Color;
use crate::control::Control;
use crate::fonts::Font;
use crate::skin::Skin;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::{
    DT_CALCRECT, DT_CENTER, DT_END_ELLIPSIS, DT_HIDEPREFIX, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
    HFONT,
};
use windows_sys::Win32::UI::Controls::{BST_CHECKED, PBM_GETPOS, PBM_GETRANGE};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetFocus, IsWindowEnabled};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowTextLengthW, GetWindowTextW, SendMessageW, BM_GETCHECK, BM_GETSTATE, UISF_HIDEFOCUS, WM_GETFONT,
    WM_QUERYUISTATE,
};

const PRESSED: isize = 4;
/// `rounded-md` and `rounded-sm`.
const RADIUS: f32 = 7.0;
const SMALL_RADIUS: f32 = 5.0;
const CHECK_SIZE: f32 = 14.0;
/// The check of Lucide, in its square of 24.
const CHECK_MARK: [(f32, f32); 3] = [(20.0, 6.0), (9.0, 17.0), (4.0, 12.0)];

/// Paints one control, in the style of `ui/src/components/ui`.
pub(crate) struct Painter {
    window: HWND,
    control: Control,
    scale: f32,
}

impl Painter {
    pub fn new(window: HWND, control: Control) -> Self {
        // SAFETY: it only reads from the window.
        let dpi = unsafe { GetDpiForWindow(window) };
        Self {
            window,
            control,
            scale: dpi as f32 / 96.0,
        }
    }

    pub fn paint(&self) {
        let painted = PaintedWindow::begin(self.window);
        let (canvas, area) = (painted.canvas(), painted.area);
        match self.control {
            Control::PrimaryButton | Control::OutlineButton => self.push_button(&canvas, area),
            Control::Check | Control::Radio => self.check(&canvas, area),
            Control::Progress => self.progress(&canvas, area),
            Control::Line => canvas.fill(area, Color::BORDER),
            Control::Group => return self.group(painted, &canvas),
            _ => canvas.text(
                &self.text(),
                area,
                self.font(),
                Color::FOREGROUND_FAINT,
                DT_LEFT | DT_SINGLELINE,
            ),
        }
        drop(canvas);
        painted.end();
    }

    /// The box around a text field, which its dialog paints because the field has square corners.
    pub fn paint_field(canvas: &Canvas, field: Area, scale: f32, has_focus: bool) {
        let border = if has_focus {
            Color::INPUT_FOCUS
        } else {
            Color::INPUT
        };
        canvas.fill_round(field, RADIUS * scale, Color::MUTED);
        canvas.stroke_round(field, RADIUS * scale, Self::hairline(scale), border);
    }

    fn push_button(&self, canvas: &Canvas, area: Area) {
        let (radius, is_active) = (
            RADIUS * self.scale,
            self.is_enabled() && self.is_pointed_or_pressed(),
        );
        let text = if self.control == Control::PrimaryButton {
            let opacity = if !self.is_enabled() {
                50
            } else if is_active {
                90
            } else {
                100
            };
            canvas.fill_round(area, radius, Color::PRIMARY.faded(opacity));
            Color::PRIMARY_FOREGROUND
        } else {
            if is_active {
                canvas.fill_round(area, radius, Color::ACCENT);
            }
            canvas.stroke_round(area, radius, Self::hairline(self.scale), Color::BORDER_STRONG);
            let color = if is_active {
                Color::FOREGROUND
            } else {
                Color::FOREGROUND_DIM
            };
            color.faded(if self.is_enabled() { 100 } else { 50 })
        };
        let format = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_HIDEPREFIX;
        canvas.text(
            Self::without_arrows(&self.text()),
            area,
            self.font(),
            text,
            format,
        );
        if self.shows_focus() {
            canvas.stroke_round(area, radius, 2.0 * self.scale, Color::RING);
        }
    }

    fn check(&self, canvas: &Canvas, area: Area) {
        let size = CHECK_SIZE * self.scale;
        let square = Area {
            left: 0.0,
            top: ((area.height - size) / 2.0).floor(),
            width: size,
            height: size,
        };
        let is_round = self.control == Control::Radio;
        let radius = if is_round {
            size / 2.0
        } else {
            SMALL_RADIUS * self.scale
        };
        // SAFETY: it only asks the control.
        let is_checked = unsafe { SendMessageW(self.window, BM_GETCHECK, 0, 0) } == BST_CHECKED as isize;
        match (is_checked, is_round) {
            (false, _) => {
                canvas.stroke_round(
                    square,
                    radius,
                    Self::hairline(self.scale),
                    Color::FOREGROUND_FAINT,
                );
            }
            (true, true) => {
                canvas.fill_round(square, radius, Color::PRIMARY);
                canvas.fill_round(square.inset(size * 0.3), radius, Color::PRIMARY_FOREGROUND);
            }
            (true, false) => {
                canvas.fill_round(square, radius, Color::PRIMARY);
                self.check_mark(canvas, square);
            }
        }
        if self.shows_focus() {
            canvas.stroke_round(square, radius, 2.0 * self.scale, Color::RING);
        }
        let start = size + 10.0 * self.scale;
        let label = Area {
            left: start,
            width: area.width - start,
            ..area
        };
        let format = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_HIDEPREFIX | DT_END_ELLIPSIS;
        canvas.text(&self.text(), label, self.font(), Color::FOREGROUND, format);
    }

    fn check_mark(&self, canvas: &Canvas, square: Area) {
        let icon = square.inset(self.scale);
        let unit = icon.width / 24.0;
        let points = CHECK_MARK.map(|(x, y)| (icon.left + x * unit, icon.top + y * unit));
        canvas.stroke_lines(&points, 3.0 * unit, Color::PRIMARY_FOREGROUND);
    }

    fn progress(&self, canvas: &Canvas, area: Area) {
        // SAFETY: it only asks the control.
        let (position, low, high) = unsafe {
            (
                SendMessageW(self.window, PBM_GETPOS, 0, 0),
                SendMessageW(self.window, PBM_GETRANGE, 1, 0),
                SendMessageW(self.window, PBM_GETRANGE, 0, 0),
            )
        };
        let height = 6.0 * self.scale;
        let track = Area {
            top: (area.height - height) / 2.0,
            height,
            ..area
        };
        canvas.fill_round(track, height / 2.0, Color::BORDER_STRONG);
        let done = Self::share(position, low, high) * track.width;
        if done > 0.0 {
            canvas.fill_round(
                Area {
                    width: done.max(height),
                    ..track
                },
                height / 2.0,
                Color::PRIMARY,
            );
        }
    }

    /// Only its title is copied to the window: the rest has other controls over it.
    fn group(&self, painted: PaintedWindow, canvas: &Canvas) {
        let (text, font) = (self.text(), self.font());
        let title = Area {
            height: (18.0 * self.scale).min(painted.area.height),
            ..painted.area
        };
        canvas.text(
            &text,
            title,
            font,
            Color::MUTED_FOREGROUND,
            DT_LEFT | DT_SINGLELINE | DT_HIDEPREFIX,
        );
        painted.end_with(title);
    }

    fn share(position: isize, low: isize, high: isize) -> f32 {
        if high <= low {
            return 0.0;
        }
        ((position - low) as f32 / (high - low) as f32).clamp(0.0, 1.0)
    }

    /// NSIS writes "Next >" and "< Back", and the app has no arrows.
    fn without_arrows(text: &str) -> &str {
        text.trim_matches(['<', '>', ' '])
    }

    /// One pixel, or more where the screen is scaled so much that it would not be seen.
    fn hairline(scale: f32) -> f32 {
        scale.floor().max(1.0)
    }

    /// The width of its text in one line.
    pub fn text_width(&self) -> i32 {
        Skin::measure(
            &self.text(),
            self.font(),
            DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
        )
    }

    fn text(&self) -> String {
        // SAFETY: the length is that of the buffer.
        unsafe {
            let mut text = vec![0u16; GetWindowTextLengthW(self.window) as usize + 1];
            let length = GetWindowTextW(self.window, text.as_mut_ptr(), text.len() as i32);
            String::from_utf16_lossy(&text[..length as usize])
        }
    }

    fn font(&self) -> HFONT {
        // SAFETY: it only asks the control.
        let font = unsafe { SendMessageW(self.window, WM_GETFONT, 0, 0) } as HFONT;
        if font.is_null() {
            return Font::Body.handle((self.scale * 96.0) as u32);
        }
        font
    }

    fn is_enabled(&self) -> bool {
        // SAFETY: it only reads from the window.
        unsafe { IsWindowEnabled(self.window) != 0 }
    }

    fn is_pointed_or_pressed(&self) -> bool {
        // SAFETY: it only asks the control.
        Skin::is_pointed(self.window)
            || unsafe { SendMessageW(self.window, BM_GETSTATE, 0, 0) } & PRESSED != 0
    }

    /// Windows hides it until the keyboard is used.
    fn shows_focus(&self) -> bool {
        // SAFETY: it only asks the control.
        unsafe {
            GetFocus() == self.window
                && SendMessageW(self.window, WM_QUERYUISTATE, 0, 0) & UISF_HIDEFOCUS as isize == 0
        }
    }
}

#[cfg(test)]
#[path = "painter_tests.rs"]
mod tests;
