//! Package the tested Windows binary and its supporting files without rebuilding it.

#[path = "../src/platform.rs"]
mod platform;
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    process::Command,
};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn add(zip: &mut ZipWriter<File>, name: &str, source: &Path) -> Result<()> {
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mode = if matches!(name, "revl" | "xmas") { 0o755 } else { 0o644 };
    zip.start_file(name, options.unix_permissions(mode))?;
    io::copy(&mut File::open(source).with_context(|| format!("opening {}", source.display()))?, zip)?;
    Ok(())
}

fn notices(zip: &mut ZipWriter<File>) -> Result<()> {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--locked", "--offline", "--filter-platform", platform::target().0])
        .output()?;
    ensure!(output.status.success(), "cargo metadata failed: {}", String::from_utf8_lossy(&output.stderr));
    let metadata: Value = serde_json::from_slice(&output.stdout)?;
    let mut index = format!("Crates used to build and test revl for {}\n\n", platform::target().0);
    for package in metadata["packages"].as_array().context("missing Cargo package list")? {
        if package["source"].is_null() {
            continue;
        }
        let name = package["name"].as_str().context("missing name")?;
        let version = package["version"].as_str().context("missing version")?;
        let dir = Path::new(package["manifest_path"].as_str().context("missing manifest")?).parent().context("missing crate directory")?;
        let mut files = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let file = entry.file_name().into_string().map_err(|_| anyhow::anyhow!("invalid file name in {name}"))?;
            let upper = file.to_ascii_uppercase();
            if entry.file_type()?.is_file() && ["LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT"].iter().any(|p| upper.starts_with(p))
            {
                files.push(file);
            }
        }
        // The objc2 crates refer to ../../LICENSE.md outside their Cargo packages.
        // All four pinned upstream revisions have identical workspace notices.
        let shared = package["repository"] == "https://github.com/madsmtm/objc2"
            && matches!((name, version), ("block2", "0.6.2") | ("objc2", "0.6.5") | ("dispatch2", "0.3.1") | ("objc2-encode", "4.1.0"));
        if files.is_empty() && shared {
            add(zip, &format!("licences/{name}-{version}/LICENSE.md"), Path::new("docs/licences/objc2-LICENSE.md"))?;
            add(zip, &format!("licences/{name}-{version}/MIT.txt"), Path::new("docs/licences/MIT.txt"))?;
            index.push_str(&format!("Authors: {}\n", package["authors"]));
        }
        ensure!(shared || !files.is_empty(), "Review missing licence for {name} {version}");
        files.sort();
        for file in files {
            add(zip, &format!("licences/{name}-{version}/{file}"), &dir.join(&file))?;
        }
        let license = package["license"].as_str().unwrap_or("See bundled licence");
        index.push_str(&format!("{name} {version}  {license}  https://crates.io/crates/{name}/{version}\n"));
    }
    zip.start_file("THIRD-PARTY.txt", SimpleFileOptions::default())?;
    zip.write_all(index.as_bytes())?;
    Ok(())
}

fn main() -> Result<()> {
    let (_, asset) = platform::target();
    ensure!(!asset.is_empty(), "unsupported release platform");
    let binary = if cfg!(windows) { "revl.exe" } else { "revl" };
    let exe = Path::new("target/release").join(binary);
    let version = Command::new(&exe).arg("--revl-version").env("REVL_NO_UPDATE_CHECK", "1").output()?;
    ensure!(
        version.status.success() && String::from_utf8_lossy(&version.stdout).lines().next() == Some(&format!("revl {VERSION}")),
        "Build the matching release binary first"
    );

    fs::create_dir_all("target/packages")?;
    let name = if cfg!(windows) { format!("revl-v{VERSION}-windows-x64.zip") } else { asset.to_owned() };
    package(&name, binary, &exe)?;
    // Installed copies of xmas look for the old archive and executable names.
    package(&platform::legacy_archive(VERSION), &binary.replace("revl", "xmas"), &exe)
}

fn package(name: &str, binary: &str, exe: &Path) -> Result<()> {
    let dir = Path::new("target/packages");
    let path = dir.join(name);
    let mut zip = ZipWriter::new(File::create(&path)?);
    add(&mut zip, binary, exe)?;
    for file in [
        "README.md",
        "LICENSE",
        "COMMERCIAL-LICENSE.md",
        "CHANGELOG.md",
        "SECURITY.md",
        "CONTRIBUTING.md",
        "docs/GUIDE.md",
        "docs/ARCHITECTURE.md",
        "docs/RELEASE.md",
        "docs/images/phoenixxlabs.png",
        "docs/images/claude.png",
        "docs/images/codex.png",
        "docs/images/new-year.png",
        "docs/images/holi.png",
        "docs/images/eid.png",
        "docs/images/easter.png",
        "docs/images/halloween.png",
        "docs/images/diwali.png",
        "docs/images/codex-new-year.png",
        "docs/images/codex-holi.png",
        "docs/images/codex-eid.png",
        "docs/images/codex-easter.png",
        "docs/images/codex-halloween.png",
        "docs/images/codex-diwali.png",
        "docs/images/grok-new-year.png",
        "docs/images/grok-holi.png",
        "docs/images/grok-eid.png",
        "docs/images/grok-easter.png",
        "docs/images/grok-halloween.png",
        "docs/images/grok-diwali.png",
    ] {
        add(&mut zip, file, Path::new(file))?;
    }
    notices(&mut zip)?;
    zip.finish()?.sync_all()?;
    let mut digest = Sha256::new();
    let mut file = File::open(&path)?;
    let mut buf = [0; 16384];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        digest.update(&buf[..n]);
    }
    let mut checksum = String::with_capacity(64);
    for byte in digest.finalize() {
        use std::fmt::Write;
        write!(checksum, "{byte:02x}")?;
    }
    checksum.push_str(&format!("  {name}\n"));
    fs::write(dir.join(format!("{name}.sha256")), &checksum)?;
    print!("{checksum}");
    Ok(())
}
