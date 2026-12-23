//! Fetches the system libraries that the Linux app links against, for x86_64 and arm64.
//!
//! The desktop app links the libraries of the Linux desktop that GPUI uses (xkbcommon,
//! xcb, fontconfig, freetype). This Mac cross-compiles it (`tools/readwyn-linux`,
//! `tools/make-linux-packages`), so it needs those libraries of Linux to link: the
//! packages of Ubuntu 22.04 LTS, the oldest system that the packages support. The
//! packages go to `.tools/linux-sysroot/<arch>/` (not in git). Nothing from them runs on
//! this Mac: the linker reads the libraries, pkg-config reads their .pc files.
//!
//! It also fetches the release of ONNX Runtime that the packages bundle for listening
//! ([`onnxruntime_release`]), checks its SHA-256, and keeps the library and its licences
//! in `<arch>/onnxruntime/`.
//!
//! For each suite of `SUITES`, in order, the tool reads the package index of `main` in
//! `SNAPSHOT`. A later suite replaces the file of a package that an earlier suite named.
//! Then it downloads each package of `PACKAGES` and unpacks the data of the .deb (gzip, xz,
//! zstd, or no compression) into the folder of the architecture. A later package replaces a
//! file of an earlier one. An index or a package with another SHA-256 fails. In the
//! unpacking, a member outside the folder fails, and the modes lose the set-ID bits, the
//! sticky bit, and the write bits of the group and the others.

use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

pub type Result<T> = std::result::Result<T, String>;

/// The archive of Ubuntu at one moment, for all architectures. For a later moment, take the
/// hashes of [`indexes`] from the `InRelease` of each suite, after `gpgv` accepts its signature.
pub const SNAPSHOT: &str = "https://snapshot.ubuntu.com/ubuntu/20261201T000000Z";

/// The suites of Ubuntu 22.04, in the order that the index reads them.
pub const SUITES: [&str; 3] = ["jammy", "jammy-updates", "jammy-security"];

/// The libraries and their headers and pkg-config files, with what they link against.
pub const PACKAGES: [&str; 34] = [
    // ALSA: the audio output of listening (`cpal`).
    "libasound2",
    "libasound2-dev",
    "libxkbcommon0",
    "libxkbcommon-dev",
    "libxkbcommon-x11-0",
    "libxkbcommon-x11-dev",
    "libxcb1",
    "libxcb1-dev",
    "libxcb-xkb1",
    "libxcb-xkb-dev",
    "libxau6",
    "libxau-dev",
    "libxdmcp6",
    "libxdmcp-dev",
    "libbsd0",
    "libmd0",
    "libfontconfig1",
    "libfontconfig-dev",
    "libfreetype6",
    "libfreetype-dev",
    "libexpat1",
    "libexpat1-dev",
    "libpng16-16",
    "libpng-dev",
    "zlib1g",
    "zlib1g-dev",
    "libbrotli1",
    "libbrotli-dev",
    "libbz2-1.0",
    "libbz2-dev",
    "uuid-dev",
    "libuuid1",
    "x11proto-dev",
    "xorg-sgml-doctools",
];

/// The architecture name of Rust for a name of Debian: `amd64` is `x86_64`, `arm64` is
/// `aarch64`. Other names stay.
pub fn arch_name(arch: &str) -> &str {
    match arch {
        "amd64" => "x86_64",
        "arm64" => "aarch64",
        other => other,
    }
}

/// The Debian name of `arch` (a Rust name), and the SHA-256 of the `Packages.xz` of each
/// suite of `SUITES` in `SNAPSHOT`.
pub fn indexes(arch: &str) -> Option<(&'static str, [&'static str; 3])> {
    match arch {
        "x86_64" => Some((
            "amd64",
            [
                "37cb57f1554cbfa71c5a29ee9ffee18a9a8c1782bb0568e0874b7ff4ce8f9c11",
                "31077903abd806a233d2782d21dfdec33151e14d1f2898897ebc19e20a915981",
                "ded6f10e7f80eb1eb190799858153eb58fa908fdb3d529edbdba1ff8289a5218",
            ],
        )),
        "aarch64" => Some((
            "arm64",
            [
                "b80d1f097198f4a2d80f84db0252263d902051a695040acbc085f033048bc9bb",
                "f54224656571a0635bcd8178696d6fda6b04089fd5c2bb2cc3c51712c98299ee",
                "f048294d4b8c5088eeabc6044e2060bd8c5f327068f882ac39686269064129d3",
            ],
        )),
        _ => None,
    }
}

#[derive(Debug, PartialEq)]
pub struct PackageFile {
    pub path: String,
    pub sha256: String,
}

/// Adds the file of each package of a package index (`Packages`) to `found`. A stanza
/// without a `Package`, a `Filename`, or a `SHA256` field adds nothing. A continuation line
/// (it starts with a space) is not a field.
pub fn index_text(text: &str, found: &mut HashMap<String, PackageFile>) {
    for stanza in text.split("\n\n") {
        let mut package = None;
        let mut filename = None;
        let mut sha256 = None;
        for line in stanza.lines() {
            if line.starts_with(' ') {
                continue;
            }
            if let Some((key, value)) = line.split_once(": ") {
                match key {
                    "Package" => package = Some(value),
                    "Filename" => filename = Some(value),
                    "SHA256" => sha256 = Some(value),
                    _ => {}
                }
            }
        }
        if let (Some(package), Some(path), Some(sha256)) = (package, filename, sha256) {
            let file = PackageFile {
                path: path.to_string(),
                sha256: sha256.to_string(),
            };
            found.insert(package.to_string(), file);
        }
    }
}

/// The members of an ar archive (a .deb), in order: the name without the final "/", and
/// the body.
pub fn ar_members(deb: &[u8]) -> Result<Vec<(String, &[u8])>> {
    let Some(mut rest) = deb.strip_prefix(b"!<arch>\n") else {
        return Err("not a .deb: no ar header".into());
    };
    let mut members = Vec::new();
    while rest.len() >= 60 {
        let (header, after) = rest.split_at(60);
        let name = String::from_utf8_lossy(&header[..16])
            .trim()
            .trim_end_matches('/')
            .to_string();
        let size: usize = String::from_utf8_lossy(&header[48..58])
            .trim()
            .parse()
            .map_err(|_| format!("bad size of the ar member {name}"))?;
        if after.len() < size {
            return Err(format!("the ar member {name} is cut off"));
        }
        let (body, after) = after.split_at(size);
        members.push((name, body));
        rest = if size % 2 == 1 && !after.is_empty() {
            &after[1..]
        } else {
            after
        };
    }
    Ok(members)
}

/// The tar archive in a member `data.tar*`, by the magic of its compression.
fn decompress(body: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let result = if body.starts_with(&[0x1f, 0x8b]) {
        flate2::read::MultiGzDecoder::new(body).read_to_end(&mut out)
    } else if body.starts_with(&[0xfd, b'7', b'z', b'X', b'Z', 0]) {
        lzma_rust2::XzReader::new(body, true).read_to_end(&mut out)
    } else if body.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
        ruzstd::decoding::StreamingDecoder::new(body)
            .map_err(|e| std::io::Error::other(e.to_string()))
            .and_then(|mut decoder| decoder.read_to_end(&mut out))
    } else if body.starts_with(b"BZh") {
        return Err("data.tar.bz2 is not supported".into());
    } else {
        return Ok(body.to_vec());
    };
    result.map_err(|e| format!("cannot decompress data.tar: {e}"))?;
    Ok(out)
}

fn unpack(tar: &[u8], target: &Path) -> Result<()> {
    let mut archive = tar::Archive::new(Cursor::new(tar));
    // No set-ID or sticky bit, no write for the group and the others. (Without
    // preserve_permissions the crate keeps only the bits 0o777.)
    archive.set_mask(0o022);
    archive.set_preserve_mtime(true);
    archive.set_overwrite(true);
    let mut directories = Vec::new();
    for entry in archive.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        let name = entry.path().map_err(|e| e.to_string())?.into_owned();
        if name.components().any(|c| c == Component::ParentDir) {
            return Err(format!("{} is outside the target", name.display()));
        }
        if !entry
            .unpack_in(target)
            .map_err(|e| format!("{}: {e}", name.display()))?
        {
            return Err(format!("{} is outside the target", name.display()));
        }
        if entry.header().entry_type().is_dir() {
            let mtime = entry.header().mtime().unwrap_or(0);
            directories.push((target.join(&name), mtime));
        }
    }
    // A folder gets its time after its files, because a write into a folder changes its
    // time.
    for (path, mtime) in directories.iter().rev() {
        let time = UNIX_EPOCH + Duration::from_secs(*mtime);
        open_folder(path)
            .and_then(|f| f.set_modified(time))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// Opens a folder to change its time. Windows opens a folder only with
/// `FILE_FLAG_BACKUP_SEMANTICS`, and changes its time only with `FILE_WRITE_ATTRIBUTES`.
fn open_folder(path: &Path) -> std::io::Result<std::fs::File> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_WRITE_ATTRIBUTES: u32 = 0x0100;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        std::fs::OpenOptions::new()
            .access_mode(FILE_WRITE_ATTRIBUTES)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
    }
    #[cfg(not(windows))]
    std::fs::File::open(path)
}

pub fn extract(deb: &[u8], target: &Path) -> Result<()> {
    for (name, body) in ar_members(deb)? {
        if name.starts_with("data.tar") {
            unpack(&decompress(body)?, target)?;
        }
    }
    Ok(())
}

/// Moves an old folder aside to `<folder>.old`. If `<folder>.old` is a folder already, the
/// old folder goes into it.
pub fn set_aside(target: &Path) -> Result<()> {
    let mut old = target.as_os_str().to_owned();
    old.push(".old");
    let mut old = PathBuf::from(old);
    if old.is_dir() {
        old = old.join(target.file_name().ok_or("the target has no name")?);
        if old.exists() {
            return Err(format!("{} exists already", old.display()));
        }
    }
    std::fs::rename(target, &old).map_err(|e| format!("{}: {e}", target.display()))
}

pub fn check_sha256(url: &str, bytes: &[u8], sha256: &str) -> Result<()> {
    let got = ryn_hash::sha256_hex(bytes);
    if got == sha256 {
        Ok(())
    } else {
        Err(format!("{url}: SHA-256 {got}, not {sha256}"))
    }
}

/// Fetches the sysroot of `arch` (`x86_64` or `aarch64`) into `root/<arch>` with `get`,
/// which returns the bytes of a URL. Returns the folder.
pub fn fetch_with(
    arch: &str,
    (deb_arch, index_sha256): (&str, [&str; 3]),
    root: &Path,
    packages: &[&str],
    mut get: impl FnMut(&str) -> Result<Vec<u8>>,
) -> Result<PathBuf> {
    let target = root.join(arch);
    if target.exists() {
        set_aside(&target)?;
    }
    std::fs::create_dir_all(&target).map_err(|e| format!("{}: {e}", target.display()))?;
    let mut files = HashMap::new();
    for (suite, sha256) in SUITES.into_iter().zip(index_sha256) {
        let url = format!("{SNAPSHOT}/dists/{suite}/main/binary-{deb_arch}/Packages.xz");
        let xz = get(&url)?;
        check_sha256(&url, &xz, sha256)?;
        let mut text = String::new();
        lzma_rust2::XzReader::new(&xz[..], true)
            .read_to_string(&mut text)
            .map_err(|e| format!("{url}: {e}"))?;
        index_text(&text, &mut files);
    }
    for package in packages {
        let file = files
            .get(*package)
            .ok_or_else(|| format!("no package {package} for {deb_arch}"))?;
        let url = format!("{SNAPSHOT}/{}", file.path);
        eprintln!("{url}");
        let deb = get(&url)?;
        check_sha256(&url, &deb, &file.sha256)?;
        extract(&deb, &target).map_err(|e| format!("{url}: {e}"))?;
    }
    Ok(target)
}

/// The release of ONNX Runtime that the Linux packages bundle for listening: the version
/// that `ort` 2.0.0-rc.15 takes.
pub const ONNXRUNTIME_VERSION: &str = "1.31.0";
pub const ONNXRUNTIME_X64_SHA256: &str =
    "cc5c72baf5ae5c8238a6841f0897227be2d02826b9cf98eaf02fdefaeeb03a57";
pub const ONNXRUNTIME_AARCH64_SHA256: &str =
    "c5b8b3cca31f3d643a3b313b8f42e2d0f16a4fcefd02cda343d97bd5306afaab";

/// The address and the SHA-256 of the release of ONNX Runtime of `arch` (a Rust name).
pub fn onnxruntime_release(arch: &str) -> Option<(String, &'static str)> {
    let (name, sha256) = match arch {
        "x86_64" => ("x64", ONNXRUNTIME_X64_SHA256),
        "aarch64" => ("aarch64", ONNXRUNTIME_AARCH64_SHA256),
        _ => return None,
    };
    let v = ONNXRUNTIME_VERSION;
    Some((
        format!(
            "https://github.com/microsoft/onnxruntime/releases/download/v{v}/onnxruntime-linux-{name}-{v}.tgz"
        ),
        sha256,
    ))
}

/// Writes the library of a release of ONNX Runtime (a .tgz) to
/// `<target>/onnxruntime/libonnxruntime.so`, with `LICENSE` and `ThirdPartyNotices.txt`.
pub fn onnxruntime_files(tgz: &[u8], target: &Path) -> Result<()> {
    let folder = target.join("onnxruntime");
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(tgz));
    let mut library = false;
    let entries = archive.entries().map_err(|e| format!("onnxruntime: {e}"))?;
    for entry in entries {
        let mut entry = entry.map_err(|e| format!("onnxruntime: {e}"))?;
        let path = entry
            .path()
            .map_err(|e| format!("onnxruntime: {e}"))?
            .into_owned();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        let out = if name == format!("libonnxruntime.so.{ONNXRUNTIME_VERSION}") {
            library = true;
            "libonnxruntime.so"
        } else if path.components().count() == 2
            && (name == "LICENSE" || name == "ThirdPartyNotices.txt")
        {
            name.as_str()
        } else {
            continue;
        };
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|e| format!("onnxruntime: {e}"))?;
        let file = folder.join(out);
        std::fs::write(&file, bytes).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    if library {
        Ok(())
    } else {
        Err(format!(
            "onnxruntime: no libonnxruntime.so.{ONNXRUNTIME_VERSION} in the release"
        ))
    }
}

/// The agent of the downloads. Each download has its own connection: a mirror closes an idle
/// connection after 1 s to 5 s, and the unpacking of an index takes about as long. A request
/// that meets this close gets no answer ("Peer disconnected").
pub fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .max_idle_connections(0)
        .build()
        .into()
}

pub fn download(agent: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    agent
        .get(url)
        .call()
        .map_err(|e| format!("{url}: {e}"))?
        .body_mut()
        .as_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{url}: {e}"))?;
    Ok(bytes)
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
