// Cargo.toml can't hold four numbers, so the version comes from VERSION
fn main() {
    let version = std::fs::read_to_string("VERSION").expect("VERSION file").trim().to_string();
    println!("cargo:rustc-env=APP_VERSION={version}");
    println!("cargo:rerun-if-changed=VERSION");
    let target_windows = std::env::var("CARGO_CFG_TARGET_OS").map(|t| t == "windows").unwrap_or(false);
    // only on windows, there's no resource compiler anywhere else
    #[cfg(windows)]
    if target_windows {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/drzreplaywin.ico");
        res.set("CompanyName", "DRZ");
        res.set("FileDescription", "DrzReplayWIN");
        res.set("ProductName", "DrzReplayWIN");
        res.set("InternalName", "DrzReplayWIN");
        res.set("OriginalFilename", "DrzReplayWIN.exe");
        res.set("FileVersion", &version);
        res.set("ProductVersion", &version);
        res.set("LegalCopyright", "Copyright (c) 2026 DRZ, MIT License");
        if let Err(e) = res.compile() {
            println!("cargo:warning=could not embed the icon: {e}");
        }
    }
    let _ = (target_windows, &version);
    println!("cargo:rerun-if-changed=assets/icons/drzreplaywin.ico");
    println!("cargo:rerun-if-changed=build.rs");
}
