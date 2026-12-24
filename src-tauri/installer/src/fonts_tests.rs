use super::*;
use windows_sys::Win32::Foundation::{RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DrawTextW, GetTextExtentPoint32W, GetTextFaceW, SelectObject, DT_CALCRECT,
    DT_SINGLELINE,
};

#[test]
fn the_bold_texts_are_titles_and_the_rest_keep_the_size_of_the_app() {
    for (control, weight, height, expected) in [
        (Control::Text, 700, 16, Font::Title),
        (Control::Text, 700, 11, Font::Heading),
        (Control::Text, 400, 11, Font::Body),
        (Control::FaintText, 400, 11, Font::Small),
        (Control::PrimaryButton, 400, 11, Font::Button),
        (Control::OutlineButton, 400, 11, Font::Body),
    ] {
        assert_eq!(
            Font::for_text(control, weight, height),
            expected,
            "{control:?} {weight}"
        );
    }
}

#[test]
fn windows_draws_with_the_font_of_the_app() {
    Font::load();

    for font in [Font::Small, Font::Body, Font::Button, Font::Heading, Font::Title] {
        let (face, measured, drawn) = face_and_widths(font.handle(960), "Añade la clave de un proveedor");

        assert_eq!(face, font.face_and_pixels().0, "{font:?}");
        assert_eq!(measured, drawn, "{font:?} is drawn with another font");
    }
}

/// The width that the font has and the one of what Windows draws, which can take the letters of another.
fn face_and_widths(font: HFONT, text: &str) -> (String, i32, i32) {
    let text: Vec<u16> = text.encode_utf16().collect();
    let (mut face, mut size) = ([0u16; 64], SIZE { cx: 0, cy: 0 });
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: the lengths are those of the buffers, and the device is deleted.
    unsafe {
        let device = CreateCompatibleDC(std::ptr::null_mut());
        let before = SelectObject(device, font);
        let length = GetTextFaceW(device, face.len() as i32, face.as_mut_ptr());
        GetTextExtentPoint32W(device, text.as_ptr(), text.len() as i32, &raw mut size);
        DrawTextW(
            device,
            text.as_ptr(),
            text.len() as i32,
            &raw mut rect,
            DT_CALCRECT | DT_SINGLELINE,
        );
        SelectObject(device, before);
        DeleteDC(device);
        (
            String::from_utf16_lossy(&face[..length as usize - 1]),
            size.cx,
            rect.right,
        )
    }
}
