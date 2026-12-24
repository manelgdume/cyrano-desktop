use crate::color::Color;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateSolidBrush, DeleteDC, DeleteObject,
    DrawTextW, EndPaint, FillRect, SelectObject, SetBkMode, SetTextColor, DRAW_TEXT_FORMAT, HBITMAP, HDC,
    HFONT, HGDIOBJ, PAINTSTRUCT, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::Graphics::GdiPlus::{
    FillModeAlternate, FlushIntentionSync, GdipAddPathArc, GdipClosePathFigure, GdipCreateFromHDC,
    GdipCreatePath, GdipCreatePen1, GdipCreateSolidFill, GdipDeleteBrush, GdipDeleteGraphics, GdipDeletePath,
    GdipDeletePen, GdipDrawLines, GdipDrawPath, GdipFillPath, GdipFlush, GdipSetPenEndCap,
    GdipSetPenLineJoin, GdipSetPenStartCap, GdipSetPixelOffsetMode, GdipSetSmoothingMode, GpGraphics, GpPath,
    GpPen, GpSolidFill, LineCapRound, LineJoinRound, PixelOffsetModeHalf, PointF, SmoothingModeAntiAlias,
    UnitPixel,
};
use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;

/// A rectangle, in pixels of the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Area {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl Area {
    pub fn inset(self, by: f32) -> Self {
        Self {
            left: self.left + by,
            top: self.top + by,
            width: self.width - by * 2.0,
            height: self.height - by * 2.0,
        }
    }

    pub fn to_rect(self) -> RECT {
        RECT {
            left: self.left as i32,
            top: self.top as i32,
            right: (self.left + self.width) as i32,
            bottom: (self.top + self.height) as i32,
        }
    }
}

impl From<RECT> for Area {
    fn from(rect: RECT) -> Self {
        Self {
            left: rect.left as f32,
            top: rect.top as f32,
            width: (rect.right - rect.left) as f32,
            height: (rect.bottom - rect.top) as f32,
        }
    }
}

/// Draws with smooth edges on a device of GDI.
pub(crate) struct Canvas {
    device: HDC,
    graphics: *mut GpGraphics,
}

impl Canvas {
    pub fn on(device: HDC) -> Self {
        let mut graphics = std::ptr::null_mut();
        // SAFETY: the device lives longer than the canvas. If GDI+ fails, its functions ignore the null.
        unsafe {
            GdipCreateFromHDC(device, &raw mut graphics);
            GdipSetSmoothingMode(graphics, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(graphics, PixelOffsetModeHalf);
        }
        Self { device, graphics }
    }

    pub fn fill(&self, area: Area, color: Color) {
        // SAFETY: the brush is deleted where it is made.
        unsafe {
            let brush = CreateSolidBrush(color.for_gdi());
            FillRect(self.device, &area.to_rect(), brush);
            DeleteObject(brush);
        }
    }

    pub fn fill_round(&self, area: Area, radius: f32, color: Color) {
        let mut brush: *mut GpSolidFill = std::ptr::null_mut();
        // SAFETY: the brush and the path are deleted where they are made.
        unsafe {
            let path = Self::round_path(area, radius);
            GdipCreateSolidFill(color.for_gdi_plus(), &raw mut brush);
            GdipFillPath(self.graphics, brush.cast(), path);
            GdipDeleteBrush(brush.cast());
            GdipDeletePath(path);
        }
    }

    /// The line goes inside the area.
    pub fn stroke_round(&self, area: Area, radius: f32, thickness: f32, color: Color) {
        let mut pen: *mut GpPen = std::ptr::null_mut();
        // SAFETY: the pen and the path are deleted where they are made.
        unsafe {
            let path = Self::round_path(area.inset(thickness / 2.0), radius - thickness / 2.0);
            GdipCreatePen1(color.for_gdi_plus(), thickness, UnitPixel, &raw mut pen);
            GdipDrawPath(self.graphics, pen, path);
            GdipDeletePen(pen);
            GdipDeletePath(path);
        }
    }

    pub fn stroke_lines(&self, points: &[(f32, f32)], thickness: f32, color: Color) {
        let points: Vec<PointF> = points.iter().map(|&(x, y)| PointF { X: x, Y: y }).collect();
        let mut pen: *mut GpPen = std::ptr::null_mut();
        // SAFETY: the count is that of the points, and the pen is deleted where it is made.
        unsafe {
            GdipCreatePen1(color.for_gdi_plus(), thickness, UnitPixel, &raw mut pen);
            GdipSetPenStartCap(pen, LineCapRound);
            GdipSetPenEndCap(pen, LineCapRound);
            GdipSetPenLineJoin(pen, LineJoinRound);
            GdipDrawLines(self.graphics, pen, points.as_ptr(), points.len() as i32);
            GdipDeletePen(pen);
        }
    }

    pub fn text(&self, text: &str, area: Area, font: HFONT, color: Color, format: DRAW_TEXT_FORMAT) {
        let text: Vec<u16> = text.encode_utf16().collect();
        let mut rect = area.to_rect();
        // SAFETY: the length is that of the text, and the font of before is put back.
        unsafe {
            GdipFlush(self.graphics, FlushIntentionSync);
            let before = SelectObject(self.device, font);
            SetBkMode(self.device, TRANSPARENT as i32);
            SetTextColor(self.device, color.for_gdi());
            DrawTextW(
                self.device,
                text.as_ptr(),
                text.len() as i32,
                &raw mut rect,
                format,
            );
            SelectObject(self.device, before);
        }
    }

    unsafe fn round_path(area: Area, radius: f32) -> *mut GpPath {
        let size = (radius * 2.0).min(area.width).min(area.height).max(0.1);
        let (right, bottom) = (area.left + area.width - size, area.top + area.height - size);
        let mut path = std::ptr::null_mut();
        GdipCreatePath(FillModeAlternate, &raw mut path);
        for (x, y, start) in [
            (area.left, area.top, 180.0),
            (right, area.top, 270.0),
            (right, bottom, 0.0),
            (area.left, bottom, 90.0),
        ] {
            GdipAddPathArc(path, x, y, size, size, start, 90.0);
        }
        GdipClosePathFigure(path);
        path
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: it was made in `on` and nobody else has it.
        unsafe { GdipDeleteGraphics(self.graphics) };
    }
}

/// The answer to `WM_PAINT`: it is drawn apart and copied at once, so that it does not flicker.
pub(crate) struct PaintedWindow {
    window: HWND,
    paint: PAINTSTRUCT,
    device: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
    pub area: Area,
}

impl PaintedWindow {
    pub fn begin(window: HWND) -> Self {
        // SAFETY: `end` gives back everything that is taken here.
        unsafe {
            let (mut paint, mut client): (PAINTSTRUCT, RECT) = std::mem::zeroed();
            GetClientRect(window, &raw mut client);
            let screen = BeginPaint(window, &raw mut paint);
            let device = CreateCompatibleDC(screen);
            let bitmap = CreateCompatibleBitmap(screen, client.right.max(1), client.bottom.max(1));
            let before = SelectObject(device, bitmap);
            let painted = Self {
                window,
                paint,
                device,
                bitmap,
                before,
                area: client.into(),
            };
            painted.canvas().fill(painted.area, Color::BACKGROUND);
            painted
        }
    }

    pub fn canvas(&self) -> Canvas {
        Canvas::on(self.device)
    }

    pub fn end(self) {
        let whole = self.area;
        self.end_with(whole);
    }

    /// Copies only this part, for a control that has others over it.
    pub fn end_with(self, part: Area) {
        let part = part.to_rect();
        // SAFETY: everything was taken in `begin`.
        unsafe {
            let (width, height) = (part.right - part.left, part.bottom - part.top);
            BitBlt(
                self.paint.hdc,
                part.left,
                part.top,
                width,
                height,
                self.device,
                part.left,
                part.top,
                SRCCOPY,
            );
            SelectObject(self.device, self.before);
            DeleteObject(self.bitmap);
            DeleteDC(self.device);
            EndPaint(self.window, &self.paint);
        }
    }
}
