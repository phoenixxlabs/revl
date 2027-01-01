//! Stable release filenames and Cargo targets for native builds.

/// The same build under its old name. Copies of xmas up to 0.4.4 only accept this archive.
#[allow(dead_code)] // Used by the packaging tool, which shares this file.
pub fn legacy_archive(version: &str) -> String {
    let asset = target().1;
    if asset.ends_with(".exe") { format!("xmas-cli-v{version}-windows-x64.zip") } else { asset.replacen("revl-", "xmas-", 1) }
}

pub fn target() -> (&'static str, &'static str) {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => ("x86_64-pc-windows-msvc", "revl-setup.exe"),
        ("linux", "x86_64") => ("x86_64-unknown-linux-gnu", "revl-linux-x64.zip"),
        ("linux", "aarch64") => ("aarch64-unknown-linux-gnu", "revl-linux-arm64.zip"),
        ("macos", "x86_64") => ("x86_64-apple-darwin", "revl-macos-x64.zip"),
        ("macos", "aarch64") => ("aarch64-apple-darwin", "revl-macos-arm64.zip"),
        _ => ("", ""),
    }
}
