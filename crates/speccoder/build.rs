//! The desktop window's build: Tauri's context from `tauri.conf.json`, and
//! `cfg(window)` where the window is built — always on macOS and Windows
//! (the system's WebView), on Linux with `--features app` (WebKitGTK).

use std::{env, error::Error, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rustc-check-cfg=cfg(window)");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let window =
        std::env::var_os("CARGO_FEATURE_APP").is_some() || os == "macos" || os == "windows";
    if window {
        println!("cargo::rustc-cfg=window");
        // Tauri writes editor schemas in its working directory. Cargo requires
        // a packaged crate's sources to stay read-only during verification.
        let package = env::current_dir()?;
        let output = PathBuf::from(env::var("OUT_DIR")?).join("tauri");
        // The loopback window has no frontend IPC capabilities.
        fs::create_dir_all(output.join("capabilities"))?;
        println!("cargo::rerun-if-changed=Cargo.toml");
        let manifest = cargo_toml::Manifest::from_path(package.join("Cargo.toml"))?;
        fs::write(output.join("Cargo.toml"), toml::to_string(&manifest)?)?;
        env::set_current_dir(output)?;
        tauri_build::try_build(
            tauri_build::Attributes::new().config_path(package.join("tauri.conf.json")),
        )?;
    }
    Ok(())
}
