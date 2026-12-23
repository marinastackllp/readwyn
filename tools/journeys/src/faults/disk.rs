//! Fault D: the disk is full.
//!
//! `prepare` puts the folders of the app on a small disk of their own, and `inject` fills
//! that disk, so the next write of the app that needs a new block fails with `ENOSPC`, as
//! on a full disk. `heal` removes the fill file: the disk has room again, and the files of
//! the app stay on it for the recovery and the checks. When the guest process ends, its
//! sentry takes the small disk away. `prepare` already fills the disk up to [`RESERVE`],
//! room that a real write can use, so a large write of the app meets the full disk, and
//! `inject` fills only the rest. On macOS the app is stopped (`SIGSTOP`) while the rest
//! fills ([`super::Pause`]).
//!
//! - Linux: a 256 MB ext4 image (`mkfs.ext4 -m 0`: no blocks only for root), mounted with a
//!   loop device, and its folders `data` and `cache` bound at the app folder and the cache
//!   folder of the app. The fill file is at the root of the image, outside both folders.
//! - macOS: a 256 MB APFS image, attached at the app folder in the container of the
//!   sandboxed app (`hdiutil attach -mountpoint`). The fill file is the hidden file
//!   `.ryn-journeys-fill` in the app folder. The cache folder stays on the system disk.

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::{As, Injected, Injector, MESSAGE_LIMIT, Pause, Sentry, as_root, wait_for_message};
use crate::desktop::{Desktop, Folders};
use crate::journey::Result;
use ryn_api::command_line::shell_word;

/// The image of the small disk and the folder of its mount on Linux.
#[cfg(target_os = "linux")]
const IMAGE: &str = "/var/tmp/ryn-journeys-disk.img";
#[cfg(target_os = "linux")]
const ROOT: &str = "/run/ryn-journeys-disk";
#[cfg(target_os = "linux")]
const MEGABYTES: u32 = 256;

/// The image of the small disk on macOS.
#[cfg(target_os = "macos")]
const IMAGE: &str = "/tmp/ryn-journeys-disk.dmg";
#[cfg(target_os = "macos")]
const MEGABYTES: u32 = 256;

/// The messages of a full disk.
pub const MESSAGES: [&str; 1] = ["fault-disk-full"];

/// The size of the last pieces of the fill: one block of the file system.
const BLOCK: u64 = 4096;

#[derive(Default)]
pub struct Disk {
    /// The fill file, once the small disk is in place.
    fill: Option<PathBuf>,
    /// The device of the small disk.
    disk: u64,
    /// The messages that show the fault.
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
        // A small disk or a cut that an earlier guest left.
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
        // The app waits while the disk fills: on APFS the fill takes seconds, and the app
        // finished the import of a book of 300 chapters before it (macOS, 2026-12-18). On
        // Linux `fallocate` fills the image at once, and the race did not happen.
        let pause = if cfg!(target_os = "macos") {
            let pid = desktop.pid().ok_or("the app does not run")?;
            Some(Pause::new(pid)?)
        } else {
            None
        };
        let started = Instant::now();
        let bytes = fill_disk(&fill)?;
        let took = started.elapsed();
        let pause_note = pause.is_some();
        drop(pause);
        let shown = wait_for_message(desktop, &self.messages, MESSAGE_LIMIT)?;
        Ok(format!(
            "{}filled the disk of the app with {} MB in {:.1} s; {shown}",
            if pause_note {
                "paused the app and "
            } else {
                ""
            },
            bytes >> 20,
            took.as_secs_f64()
        ))
    }

    fn heal(&mut self, _desktop: &mut dyn Desktop) -> Result<()> {
        self.free()
    }
}

impl Drop for Disk {
    /// A run that failed before its recovery gives the disk room again too.
    fn drop(&mut self) {
        let _ = self.free();
    }
}

impl Disk {
    /// Removes the fill file and the extra fill files: the disk has room again.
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

/// The script of root that takes the small disk away: the mounts, then the image. A
/// process of the app that still has a file open keeps the disk until it ends (`umount
/// -l`, `hdiutil detach -force`).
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

/// What a run of D can leave in the VM: a mount of the small disk, and its image.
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

/// The folders where D mounts the small disk.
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

/// The table of the mounts of the system.
#[cfg(target_os = "linux")]
fn mount_table() -> Result<String> {
    std::fs::read_to_string("/proc/self/mounts").map_err(|e| format!("/proc/self/mounts: {e}"))
}

#[cfg(target_os = "macos")]
fn mount_table() -> Result<String> {
    super::output(&mut std::process::Command::new("/sbin/mount"))
}

/// True if the table of the mounts `table` has a mount at `point`: a line of
/// `/proc/self/mounts` of Linux (`device point type options 0 0`, a space in the point is
/// `\040`), or a line of `mount` of macOS (`device on point (type, options)`).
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

/// The script of root that makes the small disk and binds its folders at the folders of
/// the app of the user `uid`.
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

/// Makes the small disk, and gives the path of its fill file.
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

/// The bytes that a user can still write on the file system of `folder`.
pub fn free_bytes(folder: &Path) -> Result<u64> {
    space(folder).map(|s| s.free)
}

/// The space of the file system of `folder`.
fn space(folder: &Path) -> Result<ryn_api::volume::VolumeSpace> {
    ryn_api::volume::space(folder).map_err(|e| format!("statvfs {}: {e}", folder.display()))
}

/// The device of the file system of `path`.
fn device(path: &Path) -> Result<u64> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path)
        .map(|m| m.dev())
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// The device of the small disk at `folder`, the folder of the fill: an error if `folder`
/// is on the file system of its parent folder (no small disk is there), or if its file
/// system is larger than the image of `megabytes`.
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

/// An error if the folder of `fill` is not on the small disk `disk` of this run: a fill of
/// another file system would take the free space of the system of the VM.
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

/// The free bytes that `prepare` leaves on the small disk: room for the steps before the
/// fault (a book of a few pages, the files of a start), and less than half of a book of
/// the step of the fault (the MOBI of `fault-disk` has 20 MB). So the write of a large
/// book meets the full disk whatever the speed of the app, and `inject` fills only this
/// rest. With 3 MB on APFS, the first `book add` of a comic of 25 KB met the full disk
/// (macOS, 2026-12-18).
pub const RESERVE: u64 = 8 << 20;

/// The tries of `prefill` to leave room that a real write can use.
const ROOM_TRIES: u32 = 8;

/// Fills the file system of `fill` with the file `fill` until `reserve` bytes stay free
/// for a real write: the free count of `statvfs` is only an estimate on APFS. After the
/// fill, a probe file of `reserve` bytes is written and removed; if it meets the full disk,
/// the fill gives back `reserve` bytes, and the probe runs again. Gives the bytes of the
/// fill.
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

/// Whether a real write of `reserve` bytes fits beside `fill`. The probe file goes away
/// again, and the free count must come back (APFS frees the blocks of a removed file
/// later).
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

/// The longest wait for the blocks of the probe of `room` to come back.
const ROOM_LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

/// Fills the file system of `fill` with the file `fill` until about `reserve` bytes stay
/// free by the count of `statvfs`. Gives the bytes of the fill.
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

/// Fills the file system of `fill` with the file `fill` until no block is free: first in
/// large pieces that the file system allocates at once, then a block at a time. Gives the
/// bytes of the fill.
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
    // ext4 can keep a block that the fill file cannot take (its next extent needs a block
    // of its own), and APFS counts free bytes that no file can take. The disk is full when
    // a write of one block fails, as the next write of the app does: small files of one
    // block each take what stays, until one fails.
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

/// The most extra files that take the last free blocks, each half the size of the one
/// before at a refusal. A disk that takes more after them is not full.
const EXTRA_FILES: u32 = 64;

/// Writes `bytes` zeros into the new file `path`, to the disk.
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

/// The extra fill file `n` beside the fill file.
pub fn extra(fill: &Path, n: u32) -> PathBuf {
    let mut name = fill.as_os_str().to_owned();
    name.push(format!(".{n}"));
    PathBuf::from(name)
}

/// Gives `file` of `size` bytes `piece` more bytes, on the disk.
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

/// Gives `file` of `size` bytes `piece` more bytes, on the disk: the bytes that APFS
/// allocates at the end of the file (`F_PREALLOCATE`), then the length of the file.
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
