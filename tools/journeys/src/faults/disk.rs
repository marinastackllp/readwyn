use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::{As, Injected, Injector, MESSAGE_LIMIT, Pause, Sentry, as_root, wait_for_message};
use crate::desktop::{Desktop, Folders};
use crate::journey::Result;
use ryn_api::command_line::shell_word;

#[cfg(target_os = "linux")]
const IMAGE: &str = "/var/tmp/ryn-journeys-disk.img";
#[cfg(target_os = "linux")]
const ROOT: &str = "/run/ryn-journeys-disk";
#[cfg(target_os = "linux")]
const MEGABYTES: u32 = 256;

#[cfg(target_os = "macos")]
const IMAGE: &str = "/tmp/ryn-journeys-disk.dmg";
#[cfg(target_os = "macos")]
const MEGABYTES: u32 = 256;

pub const MESSAGES: [&str; 1] = ["fault-disk-full"];

const BLOCK: u64 = 4096;

#[derive(Default)]
pub struct Disk {
    fill: Option<PathBuf>,
    disk: u64,
    messages: Vec<String>,
}

impl Disk {
    pub fn new(messages: Vec<String>) -> Disk {
        Disk {
            fill: None,
            disk: 0,
            messages,
        }
    }
}

impl Injector for Disk {
    fn prepare(&mut self, desktop: &mut dyn Desktop) -> Result<()> {
        let folders = desktop.folders().clone();
        let teardown = teardown_script(&folders);
        as_root(&super::fault_teardown(&folders))?;
        Sentry::start("disk", As::Root, &teardown)?;
        let fill = mount(&folders)?;
        let folder = fill.parent().ok_or("the fill file has no folder")?;
        self.disk = small_disk(folder, MEGABYTES)?;
        guard_fill(&fill, self.disk, MEGABYTES)?;
        self.fill = Some(fill.clone());
        prefill(&fill, RESERVE)?;
        Ok(())
    }

    fn inject(&mut self, desktop: &mut dyn Desktop, _written: Option<&Path>) -> Injected {
        let fill = self.fill.clone().ok_or("the small disk is not in place")?;
        guard_fill(&fill, self.disk, MEGABYTES)?;
        // On APFS the fill takes seconds, and the app can finish its work before it. On Linux the
        // app met the full disk by itself during the fill.
        let pause = Pause::new(desktop.pid().ok_or("the app does not run")?)?;
        let started = Instant::now();
        let bytes = fill_disk(&fill)?;
        let took = started.elapsed();
        drop(pause);
        let shown = wait_for_message(desktop, &self.messages, MESSAGE_LIMIT)?;
        Ok(format!(
            "paused the app and filled the disk of the app with {} MB in {:.1} s; {shown}",
            bytes >> 20,
            took.as_secs_f64()
        ))
    }

    fn heal(&mut self, _desktop: &mut dyn Desktop) -> Result<()> {
        self.free()
    }
}

impl Drop for Disk {
    fn drop(&mut self) {
        let _ = self.free();
    }
}

impl Disk {
    fn free(&mut self) -> Result<()> {
        let Some(fill) = &self.fill else {
            return Ok(());
        };
        for path in std::iter::once(fill.clone()).chain((1..=EXTRA_FILES).map(|n| extra(fill, n))) {
            if path.exists() {
                std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            }
        }
        Ok(())
    }
}

/// `umount -l`: a process of the app can still have a file open.
#[cfg(target_os = "linux")]
pub fn teardown_script(folders: &Folders) -> String {
    let mut script = String::new();
    for folder in [&folders.cache, &folders.app, Path::new(ROOT)] {
        let folder = shell_word(&folder.display().to_string());
        script.push_str(&format!(
            "if mountpoint -q {folder}; then umount -l {folder}; fi\n"
        ));
    }
    script.push_str(&format!("rm -f {IMAGE}\n"));
    script
}

#[cfg(target_os = "macos")]
pub fn teardown_script(folders: &Folders) -> String {
    let app = shell_word(&folders.app.display().to_string());
    format!(
        "if mount | grep -qF \" on {} (\"; then hdiutil detach -force {app} >/dev/null; fi\nrm -f {IMAGE}\n",
        folders.app.display()
    )
}

pub fn leftovers(folders: &Folders) -> Result<Vec<String>> {
    let table = mount_table()?;
    let mut left: Vec<String> = mount_points(folders)
        .iter()
        .filter(|point| is_mounted(&table, point))
        .map(|point| format!("the small disk is mounted at {}", point.display()))
        .collect();
    if Path::new(IMAGE).exists() {
        left.push(format!("the image {IMAGE} is there"));
    }
    Ok(left)
}

#[cfg(target_os = "linux")]
fn mount_points(folders: &Folders) -> Vec<PathBuf> {
    vec![
        folders.cache.clone(),
        folders.app.clone(),
        PathBuf::from(ROOT),
    ]
}

#[cfg(target_os = "macos")]
fn mount_points(folders: &Folders) -> Vec<PathBuf> {
    vec![folders.app.clone()]
}

#[cfg(target_os = "linux")]
fn mount_table() -> Result<String> {
    std::fs::read_to_string("/proc/self/mounts").map_err(|e| format!("/proc/self/mounts: {e}"))
}

#[cfg(target_os = "macos")]
fn mount_table() -> Result<String> {
    super::output(&mut std::process::Command::new("/sbin/mount"))
}

pub fn is_mounted(table: &str, point: &Path) -> bool {
    let point = point.display().to_string();
    let on = format!(" on {point} (");
    table.lines().any(|line| {
        line.contains(&on)
            || line
                .split(' ')
                .nth(1)
                .is_some_and(|field| field.replace("\\040", " ") == point)
    })
}

#[cfg(target_os = "linux")]
pub fn mount_script(folders: &Folders, uid: u32, gid: u32) -> String {
    let app = shell_word(&folders.app.display().to_string());
    let cache = shell_word(&folders.cache.display().to_string());
    format!(
        "set -e
truncate -s {MEGABYTES}M {IMAGE}
mkfs.ext4 -q -F -m 0 -E root_owner={uid}:{gid} {IMAGE}
mkdir -p {ROOT}
mount -o loop {IMAGE} {ROOT}
install -d -o {uid} -g {gid} {ROOT}/data {ROOT}/cache
mount --bind {ROOT}/data {app}
mount --bind {ROOT}/cache {cache}
"
    )
}

#[cfg(target_os = "linux")]
fn mount(folders: &Folders) -> Result<PathBuf> {
    for folder in [&folders.app, &folders.cache] {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    // SAFETY: getuid and getgid have no preconditions and cannot fail.
    let (uid, gid) = unsafe { (libc::getuid(), libc::getgid()) };
    as_root(&mount_script(folders, uid, gid))?;
    Ok(Path::new(ROOT).join("fill"))
}

#[cfg(target_os = "macos")]
fn mount(folders: &Folders) -> Result<PathBuf> {
    std::fs::create_dir_all(&folders.app).map_err(|e| format!("{}: {e}", folders.app.display()))?;
    let size = format!("{MEGABYTES}m");
    let app = folders.app.display().to_string();
    for args in [
        vec![
            "create", "-size", &size, "-fs", "APFS", "-volname", "Readwyn", "-ov", IMAGE,
        ],
        vec!["attach", "-nobrowse", "-mountpoint", &app, IMAGE],
    ] {
        let mut command = std::process::Command::new("hdiutil");
        command.args(&args);
        match ryn_api::child::run(&mut command, None, super::PROGRAM_LIMIT) {
            Ok(done) if done.status.success() => {}
            Ok(done) => {
                return Err(format!(
                    "hdiutil {}: {}: {}",
                    args.join(" "),
                    done.status,
                    String::from_utf8_lossy(&done.stderr).trim()
                ));
            }
            Err(e) => return Err(format!("hdiutil {}: {e}", args.join(" "))),
        }
    }
    Ok(folders.app.join(".ryn-journeys-fill"))
}

pub fn free_bytes(folder: &Path) -> Result<u64> {
    space(folder).map(|s| s.free)
}

fn space(folder: &Path) -> Result<ryn_api::volume::VolumeSpace> {
    ryn_api::volume::space(folder).map_err(|e| format!("statvfs {}: {e}", folder.display()))
}

fn device(path: &Path) -> Result<u64> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path)
        .map(|m| m.dev())
        .map_err(|e| format!("{}: {e}", path.display()))
}

pub fn small_disk(folder: &Path, megabytes: u32) -> Result<u64> {
    let parent = folder
        .parent()
        .ok_or_else(|| format!("{} has no parent folder", folder.display()))?;
    let here = device(folder)?;
    if here == device(parent)? {
        return Err(format!(
            "no small disk at {}: it is on the file system of {}",
            folder.display(),
            parent.display()
        ));
    }
    let total = space(folder)?.total;
    if total > u64::from(megabytes) << 20 {
        return Err(format!(
            "no small disk at {}: its file system has {} MB, the image {megabytes} MB",
            folder.display(),
            total >> 20
        ));
    }
    Ok(here)
}

pub fn guard_fill(fill: &Path, disk: u64, megabytes: u32) -> Result<()> {
    let folder = fill.parent().ok_or("the fill file has no folder")?;
    let here = small_disk(folder, megabytes)?;
    if here != disk {
        return Err(format!(
            "no small disk at {}: its device is {here}, the small disk of this run {disk}",
            folder.display()
        ));
    }
    Ok(())
}

/// Room for the steps before the fault, and less than half of the book of its step (the MOBI of
/// `fault-disk` has 20 MB). With 3 MB on APFS, the `book add` of a comic of 25 KB met the full
/// disk.
pub const RESERVE: u64 = 8 << 20;

const ROOM_TRIES: u32 = 8;

/// The free count of `statvfs` is only an estimate on APFS, so a probe file shows if a real write
/// fits.
pub fn prefill(fill: &Path, reserve: u64) -> Result<u64> {
    let mut size = fill_to(fill, reserve)?;
    for _ in 0..ROOM_TRIES {
        if room(fill, reserve)? {
            return Ok(size);
        }
        size = size.saturating_sub(reserve);
        let file = OpenOptions::new()
            .write(true)
            .open(fill)
            .map_err(|e| format!("{}: {e}", fill.display()))?;
        file.set_len(size)
            .and_then(|()| file.sync_all())
            .map_err(|e| format!("{}: {e}", fill.display()))?;
    }
    Err(format!(
        "{}: no room of {} MB for a write after {ROOM_TRIES} tries",
        fill.display(),
        reserve >> 20
    ))
}

/// APFS frees the blocks of a removed file later.
fn room(fill: &Path, reserve: u64) -> Result<bool> {
    use std::io::Write;
    let folder = fill.parent().ok_or("the fill file has no folder")?;
    let probe = folder.join(".ryn-journeys-probe");
    let before = free_bytes(folder)?;
    let written = (|| {
        let mut file = File::create(&probe)?;
        let chunk = vec![0x5a_u8; 1 << 20];
        let mut left = reserve;
        while left > 0 {
            let part = left.min(chunk.len() as u64) as usize;
            file.write_all(&chunk[..part])?;
            left -= part as u64;
        }
        file.sync_all()
    })();
    let _ = std::fs::remove_file(&probe);
    let started = Instant::now();
    while free_bytes(folder)? < before && started.elapsed() < ROOM_LIMIT {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    match written {
        Ok(()) => Ok(true),
        Err(e) if e.raw_os_error() == Some(libc::ENOSPC) => Ok(false),
        Err(e) => Err(format!("{}: {e}", probe.display())),
    }
}

const ROOM_LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

fn fill_to(fill: &Path, reserve: u64) -> Result<u64> {
    let folder = fill.parent().ok_or("the fill file has no folder")?;
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(fill)
        .map_err(|e| format!("{}: {e}", fill.display()))?;
    let mut size = 0;
    let mut piece = free_bytes(folder)?.saturating_sub(reserve);
    while piece >= BLOCK {
        match grow(&file, size, piece) {
            Ok(()) => {
                size += piece;
                piece = piece.min(free_bytes(folder)?.saturating_sub(reserve));
            }
            Err(e) if e.raw_os_error() == Some(libc::ENOSPC) => piece /= 2,
            Err(e) => return Err(format!("{}: {e}", fill.display())),
        }
    }
    file.sync_all()
        .map_err(|e| format!("{}: {e}", fill.display()))?;
    Ok(size)
}

pub fn fill_disk(fill: &Path) -> Result<u64> {
    let folder = fill.parent().ok_or("the fill file has no folder")?;
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(fill)
        .map_err(|e| format!("{}: {e}", fill.display()))?;
    let mut size = file
        .metadata()
        .map_err(|e| format!("{}: {e}", fill.display()))?
        .len();
    let start = size;
    let mut piece = free_bytes(folder)?.max(BLOCK);
    while piece >= BLOCK {
        match grow(&file, size, piece) {
            Ok(()) => size += piece,
            Err(e) if e.raw_os_error() == Some(libc::ENOSPC) => piece /= 2,
            Err(e) => return Err(format!("{}: {e}", fill.display())),
        }
    }
    file.sync_all()
        .map_err(|e| format!("{}: {e}", fill.display()))?;
    // ext4 can keep a block that the fill file cannot take (its next extent needs a block of its
    // own), and APFS counts free bytes that no file can take. The disk is full only when a write of
    // one block fails.
    let mut full = false;
    let mut piece = (free_bytes(folder)? / BLOCK * BLOCK).max(BLOCK);
    for n in 1..=EXTRA_FILES {
        let path = extra(fill, n);
        match write_zeros(&path, piece) {
            Ok(()) => size += piece,
            Err(e) if e.raw_os_error() == Some(libc::ENOSPC) && piece > BLOCK => {
                let _ = std::fs::remove_file(&path);
                piece = (piece / 2 / BLOCK * BLOCK).max(BLOCK);
            }
            Err(e) if e.raw_os_error() == Some(libc::ENOSPC) => {
                full = true;
                break;
            }
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    if !full {
        return Err(format!(
            "the disk takes more blocks after the fill: {} bytes free on {}",
            free_bytes(folder)?,
            folder.display()
        ));
    }
    Ok(size - start)
}

const EXTRA_FILES: u32 = 64;

fn write_zeros(path: &Path, bytes: u64) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)?;
    let zeros = [0u8; 64 * 1024];
    let mut left = bytes;
    while left > 0 {
        let n = left.min(zeros.len() as u64) as usize;
        file.write_all(&zeros[..n])?;
        left -= n as u64;
    }
    file.sync_all()
}

pub fn extra(fill: &Path, n: u32) -> PathBuf {
    let mut name = fill.as_os_str().to_owned();
    name.push(format!(".{n}"));
    PathBuf::from(name)
}

#[cfg(target_os = "linux")]
fn grow(file: &File, size: u64, piece: u64) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;
    let (Ok(offset), Ok(length)) = (i64::try_from(size), i64::try_from(piece)) else {
        return Err(std::io::Error::from_raw_os_error(libc::EFBIG));
    };
    // SAFETY: the descriptor is open for writing, and the range is not negative.
    if unsafe { libc::fallocate(file.as_raw_fd(), 0, offset, length) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn grow(file: &File, size: u64, piece: u64) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;
    let (Ok(length), Ok(end)) = (i64::try_from(piece), i64::try_from(size + piece)) else {
        return Err(std::io::Error::from_raw_os_error(libc::EFBIG));
    };
    let mut store = libc::fstore_t {
        fst_flags: libc::F_ALLOCATEALL,
        fst_posmode: libc::F_PEOFPOSMODE,
        fst_offset: 0,
        fst_length: length,
        fst_bytesalloc: 0,
    };
    // SAFETY: the descriptor is open for writing, and `store` is a valid fstore_t.
    if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_PREALLOCATE, &mut store) } == -1 {
        return Err(std::io::Error::last_os_error());
    }
    file.set_len(u64::try_from(end).unwrap_or(u64::MAX))
}

#[cfg(test)]
#[path = "disk_tests.rs"]
mod tests;
