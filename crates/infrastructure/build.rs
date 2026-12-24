fn main() {
    // Embed a Common Controls v6 manifest in the crate's test binary on Windows (MSVC); without it
    // tests that link Tauri fail to start with STATUS_ENTRYPOINT_NOT_FOUND. The crate has no other
    // linked target, and the app binary embeds its own manifest.
    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("windows-msvc") {
        let manifest =
            std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("windows-test.manifest");
        println!("cargo:rerun-if-changed={}", manifest.display());
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
    }
}
