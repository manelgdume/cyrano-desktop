fn main() {
    // Tauri does not watch the icons, so the app would keep the old one after a change.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
