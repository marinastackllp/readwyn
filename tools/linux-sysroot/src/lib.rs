//! Fetches the system libraries that the Linux app links against, for x86_64 and arm64.

use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use ryn_http::{Download, HttpClient, Request, UreqClient};

pub type Result<T> = std::result::Result<T, String>;

/// For a later moment, take the hashes of [`indexes`] from the `InRelease` of each suite, after
/// `gpgv` accepts its signature.
pub const SNAPSHOT: &str = "https://snapshot.ubuntu.com/ubuntu/20261201T000000Z";

/// In this order: a later suite replaces the package of an earlier one.
pub const SUITES: [&str; 3] = ["jammy", "jammy-updates", "jammy-security"];

pub const PACKAGES: [&str; 34] = [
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

pub fn arch_name(arch: &str) -> &str {
    match arch {
        "amd64" => "x86_64",
        "arm64" => "aarch64",
        other => other,
    }
}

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
    // After the files, because a write into a folder changes its time.
    for (path, mtime) in directories.iter().rev() {
        let time = UNIX_EPOCH + Duration::from_secs(*mtime);
        open_folder(path)
            .and_then(|f| f.set_modified(time))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// Windows opens a folder only with `FILE_FLAG_BACKUP_SEMANTICS`, and changes its time only with
/// `FILE_WRITE_ATTRIBUTES`.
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

fn remove(folder: &Path) -> Result<()> {
    match std::fs::remove_dir_all(folder) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("{}: {e}", folder.display()))
        }
        _ => Ok(()),
    }
}

pub fn set_aside(target: &Path) -> Result<()> {
    let mut old = target.as_os_str().to_owned();
    old.push(".old");
    remove(Path::new(&old))?;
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

pub fn fetch_with(
    arch: &str,
    (deb_arch, index_sha256): (&str, [&str; 3]),
    root: &Path,
    packages: &[&str],
    mut get: impl FnMut(&str) -> Result<Vec<u8>>,
    finish: impl FnOnce(&Path) -> Result<()>,
) -> Result<PathBuf> {
    let target = root.join(arch);
    let new = root.join(format!("{arch}.new"));
    remove(&new)?;
    std::fs::create_dir_all(&new).map_err(|e| format!("{}: {e}", new.display()))?;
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
        extract(&deb, &new).map_err(|e| format!("{url}: {e}"))?;
    }
    finish(&new)?;
    if target.exists() {
        set_aside(&target)?;
    }
    std::fs::rename(&new, &target).map_err(|e| format!("{}: {e}", target.display()))?;
    Ok(target)
}

/// The version that `ort` 2.0.0-rc.15 takes.
pub const ONNXRUNTIME_VERSION: &str = "1.31.0";
pub const ONNXRUNTIME_X64_SHA256: &str =
    "cc5c72baf5ae5c8238a6841f0897227be2d02826b9cf98eaf02fdefaeeb03a57";
pub const ONNXRUNTIME_AARCH64_SHA256: &str =
    "c5b8b3cca31f3d643a3b313b8f42e2d0f16a4fcefd02cda343d97bd5306afaab";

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

/// The SHA-256 of the unpacked release. It is written last: a folder without it is not whole.
const ONNXRUNTIME_STAMP: &str = "release.sha256";

pub fn renew_onnxruntime(
    arch: &str,
    target: &Path,
    get: impl FnOnce(&str) -> Result<Vec<u8>>,
) -> Result<()> {
    let (url, sha256) =
        onnxruntime_release(arch).ok_or_else(|| format!("no ONNX Runtime for {arch}"))?;
    let stamp = target.join("onnxruntime").join(ONNXRUNTIME_STAMP);
    if std::fs::read_to_string(stamp).is_ok_and(|have| have == sha256) {
        return Ok(());
    }
    let bytes = get(&url)?;
    check_sha256(&url, &bytes, sha256)?;
    onnxruntime_files(&bytes, target)
}

pub fn onnxruntime_files(tgz: &[u8], target: &Path) -> Result<()> {
    let folder = target.join("onnxruntime");
    remove(&folder)?;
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
    if !library {
        return Err(format!(
            "onnxruntime: no libonnxruntime.so.{ONNXRUNTIME_VERSION} in the release"
        ));
    }
    let stamp = folder.join(ONNXRUNTIME_STAMP);
    std::fs::write(&stamp, ryn_hash::sha256_hex(tgz))
        .map_err(|e| format!("{}: {e}", stamp.display()))
}

/// One client for each download: a mirror closes an idle connection after 1 s to 5 s, about as long
/// as the unpacking of an index, and a request that meets this close fails.
pub fn download(client: UreqClient, url: &str) -> Result<Vec<u8>> {
    client
        .download(&Request::get(url))
        .and_then(Download::whole_body)
        .map_err(|e| format!("{url}: {e}"))
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
