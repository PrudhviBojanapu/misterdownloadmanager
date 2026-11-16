// Link the GUI with Windows subsystem version 5.02 (D-008). Windows gives windows of programs
// linked this way the legacy frame metrics — dialogs get IDM's fixed frame (3 px borders,
// 26 px caption, measured: 566×122 outer for a 560×93 client) instead of the padded modern
// frame (8 px, 31 px). Resizable windows keep their 8 px frame, as IDM's main window has.
//
// Also embeds the exe's icon (Explorer, taskbar before the window sets its own) and version
// info.
fn main() {
    languages();
    commit();
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let windows = os == "windows";
    // `cfg(gpu)`: wgpu is built, with this system's own graphics API (renderer.rs, #89, #206):
    // Direct3D 12 on Windows, Vulkan on Linux, Metal on macOS (Cargo.toml). Not in Windows 7's
    // builds (target vendor `win7`): no Direct3D 12 there, OpenGL only (docs/windows-7.md).
    println!("cargo::rustc-check-cfg=cfg(gpu)");
    let win7 = std::env::var("CARGO_CFG_TARGET_VENDOR").as_deref() == Ok("win7");
    if matches!(os.as_str(), "windows" | "linux" | "macos") && !win7 {
        println!("cargo::rustc-cfg=gpu");
    }
    if windows && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/SUBSYSTEM:WINDOWS,5.02");
        // OpenGL's DLL is loaded at its first use, not as the program starts (#476): where there
        // is no graphics card, MDM can load Mesa's software OpenGL (llvmpipe) from its data
        // folder first, and every OpenGL call goes to it (win32.rs `load_mesa`). Loaded at
        // start, Windows' own would be the one in use, whatever MDM loaded after.
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:opengl32.dll");
        println!("cargo:rustc-link-arg-bins=delayimp.lib");
    }
    // The icon and version info (a Windows program's only; the resource compiler runs on Windows
    // only), shared with the helper programs' build scripts.
    #[cfg(windows)]
    mdm_version::winres::embed("assets/icons/app/mdm.ico", "Mister Download Manager");
}

/// Keep the language metadata interface without embedding translation catalogs or flag SVGs.
fn languages() {
    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("languages.rs");
    std::fs::write(out, "&[(\"en\", \"English\", \"English\", &[])]\n").unwrap();
}

/// The commit this is built from (`MDM_COMMIT`, "unknown" outside a git checkout), for Help →
/// About and problem reports.
fn commit() {
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../.git/logs/HEAD");
    let hash = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=MDM_COMMIT={hash}");
}
