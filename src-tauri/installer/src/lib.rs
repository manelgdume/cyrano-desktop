//! Makes the Windows installer look like the app. NSIS only has the controls of Windows, so this
//! plugin loads the font of the app and paints them itself, on every page.
#![cfg(windows)]

mod canvas;
mod color;
mod control;
mod fonts;
mod painter;
mod plugin;
mod skin;
