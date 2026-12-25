use ryn_text::text;
use std::ffi::OsStr;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::thread;

use parking_lot::Mutex;
use ryn_add::import::open_calibre;
use ryn_api::fault::io_error;
use ryn_api::{ApiError, ApiResult, BookId, BookRow};
use ryn_protocol::wire::{Call, MAX_BODY};

use crate::conn::Pool;

const PARALLEL: usize = 8;

/// `<xx>`, `files`, the server, `Remote`, the cache root, and the cache folder of the user
/// (`~/.cache` can be missing in a new home). The home is never made.
const CACHE_LEVELS: usize = 6;

/// A larger image is refused before its body is read: 8 downloads run at once. The largest whole
/// book of `corpus/` has 18 MB.
pub const MAX_IMAGE_BYTES: u64 = 32 << 20;

/// A file of another type gets no extension: macOS must not open it as a type that the server
/// chose, such as a Terminal file.
const IMAGE_EXTENSIONS: [&str; 9] = [
    "jpg", "jpeg", "png", "gif", "webp", "bmp", "tif", "tiff", "avif",
];

fn kept_extension(extension: &str) -> bool {
    let lower = extension.to_ascii_lowercase();
    ryn_api::Format::from_extension(&lower).is_some() || IMAGE_EXTENSIONS.contains(&lower.as_str())
}

/// A server file never changes at its path (its name is a content hash), so a local copy never goes
/// stale.
pub struct FileCache {
    dir: PathBuf,
    busy: Mutex<()>,
}

impl FileCache {
    pub fn new(dir: PathBuf) -> FileCache {
        FileCache {
            dir,
            busy: Mutex::new(()),
        }
    }

    pub fn local(&self, server: &Path) -> PathBuf {
        let hash = ryn_hash::sha256_hex(server.as_os_str().as_encoded_bytes());
        let name = match server.extension().and_then(|e| e.to_str()) {
            Some(ext) if kept_extension(ext) => format!("{}.{ext}", &hash[..40]),
            _ => hash[..40].to_owned(),
        };
        self.dir.join(&hash[..2]).join(name)
    }

    pub fn fetch(&self, pool: &Pool, server: &Path) -> ApiResult<PathBuf> {
        self.fetch_within(pool, server, None)
    }

    fn fetch_within(
        &self,
        pool: &Pool,
        server: &Path,
        max_bytes: Option<u64>,
    ) -> ApiResult<PathBuf> {
        let local = self.local(server);
        if is_kept(&local) {
            return Ok(local);
        }
        let call = Call::GetFile {
            path: server.to_owned(),
        };
        let (_, bytes) = match max_bytes {
            Some(max) => pool.call_raw_within(&call, &[], max)?,
            None => pool.call_raw(&call, &[])?,
        };
        self.store(&local, &bytes)?;
        Ok(local)
    }

    fn store(&self, local: &Path, bytes: &[u8]) -> ApiResult<()> {
        let parent = local.parent().unwrap_or(self.dir.as_path());
        ryn_api::fs_temp::make_folders(parent, CACHE_LEVELS).map_err(|e| io_error(parent, &e))?;
        let name = local
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let temp = self.dir.join(ryn_api::fs_temp::temporary_name(&name));
        let written = write_to_disk(&temp, bytes).and_then(|()| {
            let _guard = self.busy.lock();
            ryn_api::fs_retry::rename(&temp, local)
        });
        if let Err(error) = written {
            let _ = ryn_api::fs_retry::remove_file(&temp);
            return Err(io_error(local, &error));
        }
        Ok(())
    }

    /// A failed download leaves `None`: the UI must never read a path of the server on this Mac.
    pub fn localize(&self, pool: &Pool, paths: Vec<&mut Option<PathBuf>>) {
        let mut missing = Vec::new();
        let mut slots = Vec::new();
        for slot in paths {
            let Some(server) = slot.clone() else { continue };
            let local = self.local(&server);
            if is_kept(&local) {
                *slot = Some(local);
            } else {
                missing.push(server);
                slots.push(slot);
            }
        }
        if missing.is_empty() {
            return;
        }
        let results: Vec<Option<PathBuf>> = thread::scope(|scope| {
            let chunk = missing.len().div_ceil(PARALLEL).max(1);
            let handles: Vec<_> = missing
                .chunks(chunk)
                .map(|part| {
                    let worker = thread::Builder::new().spawn_scoped(scope, move || {
                        part.iter()
                            .map(|server| {
                                self.fetch_within(pool, server, Some(MAX_IMAGE_BYTES)).ok()
                            })
                            .collect::<Vec<_>>()
                    });
                    (part.len(), worker)
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|(len, worker)| part_results(len, worker))
                .collect()
        });
        for (slot, local) in slots.into_iter().zip(results) {
            *slot = local;
        }
    }

    pub fn localize_rows(&self, pool: &Pool, rows: &mut [BookRow]) {
        let mut slots = Vec::new();
        for row in ryn_api::book_rows_mut(rows) {
            slots.push(&mut row.thumb_path);
            slots.push(&mut row.cover_path);
        }
        // The grid draws the thumbnail; the cover downloads when the book opens.
        let (thumbs, covers): (Vec<_>, Vec<_>) =
            slots.into_iter().enumerate().partition(|(i, _)| i % 2 == 0);
        self.localize(pool, thumbs.into_iter().map(|(_, s)| s).collect());
        self.keep_local(covers.into_iter().map(|(_, s)| s).collect());
    }

    pub fn keep_local(&self, paths: Vec<&mut Option<PathBuf>>) {
        for slot in paths {
            if let Some(server) = slot.take() {
                let local = self.local(&server);
                *slot = is_kept(&local).then_some(local);
            }
        }
    }
}

fn is_kept(local: &Path) -> bool {
    fs::metadata(local).is_ok_and(|meta| meta.is_file() && meta.len() > 0)
}

fn write_to_disk(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;
    // Without this sync, a power loss can leave a file of 0 bytes under the final name.
    file.sync_all()
}

pub fn sweep_caches(remote: &Path) {
    for entry in fs::read_dir(remote).into_iter().flatten().flatten() {
        ryn_api::fs_temp::sweep(&entry.path().join("files"));
    }
}

fn part_results(
    len: usize,
    worker: std::io::Result<thread::ScopedJoinHandle<'_, Vec<Option<PathBuf>>>>,
) -> Vec<Option<PathBuf>> {
    worker
        .ok()
        .and_then(|handle| handle.join().ok())
        .unwrap_or_else(|| vec![None; len])
}

fn check_length(file: &Path, length: u64) -> ApiResult<()> {
    if length <= MAX_BODY {
        return Ok(());
    }
    Err(ApiError::invalid(text!(
        "client-file-too-large",
        name = shown_name(file),
        size = MAX_BODY >> 30
    )))
}

fn shown_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

pub fn upload(pool: &Pool, path: &Path, dir: Option<&str>) -> ApiResult<PathBuf> {
    let failed = |error| io_error(path, &error);
    check_length(path, fs::metadata(path).map_err(failed)?.len())?;
    let bytes = fs::read(path).map_err(failed)?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_owned());
    upload_bytes(pool, &name, dir, &bytes)
}

pub fn upload_bytes(
    pool: &Pool,
    name: &str,
    dir: Option<&str>,
    bytes: &[u8],
) -> ApiResult<PathBuf> {
    put(pool, name, dir, bytes, None, false)
}

fn put(
    pool: &Pool,
    name: &str,
    dir: Option<&str>,
    bytes: &[u8],
    modified: Option<i64>,
    folder: bool,
) -> ApiResult<PathBuf> {
    let (value, _) = pool.call_raw_within(
        &Call::PutFile {
            name: name.to_owned(),
            dir: dir.map(str::to_owned),
            modified,
            folder,
        },
        bytes,
        0,
    )?;
    pool.read_answer(value.get())
}

/// A larger file goes alone, so at most one is in memory. The 100,000 placeholders of a Kindle took
/// more than 30 s one after another.
const PARALLEL_UPLOAD_BYTES: u64 = 1 << 20;

struct Upload {
    relative: String,
    source: PathBuf,
    path: PathBuf,
    /// [`MAX_BODY`] if the system does not tell it: the file goes alone.
    length: u64,
    /// In milliseconds since 1970.
    modified: Option<i64>,
    folder: bool,
}

impl Upload {
    fn of_file(relative: String, source: PathBuf, path: PathBuf) -> Upload {
        let meta = fs::metadata(&source).ok();
        let modified = meta
            .as_ref()
            .and_then(|meta| meta.modified().ok())
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|since| i64::try_from(since.as_millis()).ok());
        Upload {
            relative,
            source,
            path,
            length: meta.map_or(MAX_BODY, |meta| meta.len()),
            modified,
            folder: false,
        }
    }
}

/// A link out of `root` does not go: it can lead to a private file (`~/.ssh`).
/// A device sync needs the file times and the empty folders, such as `documents/` of a Kindle.
pub fn upload_folder_with_empty(pool: &Pool, root: &Path, empty: &[String]) -> ApiResult<PathBuf> {
    let real_root = fs::canonicalize(root).map_err(|e| io_error(root, &e))?;
    let mut stack = vec![root.to_owned()];
    let mut files: Vec<Upload> = Vec::new();
    while let Some(folder) = stack.pop() {
        let entries = fs::read_dir(&folder).map_err(|e| io_error(&folder, &e))?;
        let mut sent = 0;
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                stack.push(path);
                sent += 1;
                continue;
            }
            let Some(source) = uploaded_file(&real_root, &path, kind) else {
                continue;
            };
            sent += 1;
            let relative = ryn_parse::path::slash_path(
                path.strip_prefix(root)
                    .expect("the walk stays in the folder"),
            );
            files.push(Upload::of_file(relative, source, path));
        }
        if sent == 0
            && folder != root
            && let Ok(inside) = folder.strip_prefix(root)
        {
            files.push(Upload {
                relative: ryn_parse::path::slash_path(inside),
                source: PathBuf::new(),
                path: folder.clone(),
                length: 0,
                modified: None,
                folder: true,
            });
        }
    }
    for relative in empty {
        let plain = !relative.is_empty()
            && !relative.starts_with('/')
            && relative
                .split('/')
                .all(|part| !part.is_empty() && part != "." && part != "..");
        if plain {
            files.push(Upload {
                relative: relative.clone(),
                source: PathBuf::new(),
                path: root.join(relative),
                length: 0,
                modified: None,
                folder: false,
            });
        }
    }
    send_folder(pool, root, files)
}

/// Not the other files of the folder: calibre keeps a search index of many GB there, and the root
/// of a drive has folders that the user cannot read.
pub fn upload_calibre(pool: &Pool, root: &Path, skip: &[BookId]) -> ApiResult<PathBuf> {
    let files = open_calibre(root)?
        .files(skip)?
        .into_iter()
        .map(|(relative, source)| {
            let path = root.join(&relative);
            Upload::of_file(ryn_parse::path::slash_path(&relative), source, path)
        })
        .collect();
    send_folder(pool, root, files)
}

fn send_folder(pool: &Pool, root: &Path, files: Vec<Upload>) -> ApiResult<PathBuf> {
    files
        .iter()
        .try_for_each(|file| check_length(&file.path, file.length))?;
    let dir = uuid::Uuid::new_v4().simple().to_string();
    let (small, large): (Vec<_>, Vec<_>) = files
        .into_iter()
        .partition(|file| file.length <= PARALLEL_UPLOAD_BYTES);
    let send = |file: &Upload| -> ApiResult<PathBuf> {
        if file.folder {
            return put(pool, &file.relative, Some(&dir), &[], None, true);
        }
        if file.length == 0 {
            return put(pool, &file.relative, Some(&dir), &[], file.modified, false);
        }
        let bytes = fs::read(&file.source).map_err(|e| io_error(&file.path, &e))?;
        put(
            pool,
            &file.relative,
            Some(&dir),
            &bytes,
            file.modified,
            false,
        )
    };
    let mut first = upload_in_parallel(&small, &send)?;
    for file in &large {
        let stored = send(file)?;
        first.get_or_insert(stored);
    }
    let first = first.ok_or_else(|| {
        ApiError::invalid(text!("client-folder-empty", folder = shown_name(root)))
    })?;
    folder_on_server(&first, &dir).ok_or_else(|| {
        // Not UI text: a detail for the log.
        pool.bad_answer(&"the path of an upload does not name its folder")
    })
}

/// The server can run on another system, so `Path` does not find the parts of its paths.
fn folder_on_server(stored: &Path, dir: &str) -> Option<PathBuf> {
    let stored = stored.to_str()?;
    let end = stored.find(dir)? + dir.len();
    Some(PathBuf::from(&stored[..end]))
}

/// Each system reads `/`. `Path::join` on Windows writes `\`, which a server on Linux or macOS
/// reads as a part of a name.
pub(crate) fn path_on_server(folder: &Path, relative: impl AsRef<OsStr>) -> PathBuf {
    let mut path = folder.as_os_str().to_owned();
    path.push("/");
    path.push(relative);
    path.into()
}

fn upload_in_parallel<F, S>(files: &[F], send: &S) -> ApiResult<Option<PathBuf>>
where
    F: Sync,
    S: Fn(&F) -> ApiResult<PathBuf> + Sync,
{
    use std::sync::atomic::{AtomicBool, Ordering};
    let failed = AtomicBool::new(false);
    let part = |part: &[F]| -> ApiResult<Option<PathBuf>> {
        let mut first = None;
        for file in part {
            if failed.load(Ordering::Relaxed) {
                break;
            }
            match send(file) {
                Ok(stored) => {
                    first.get_or_insert(stored);
                }
                Err(error) => {
                    failed.store(true, Ordering::Relaxed);
                    return Err(error);
                }
            }
        }
        Ok(first)
    };
    let results: Vec<ApiResult<Option<PathBuf>>> = thread::scope(|scope| {
        let chunk = files.len().div_ceil(PARALLEL).max(1);
        let handles: Vec<_> = files
            .chunks(chunk)
            .map(|files| {
                let worker = thread::Builder::new().spawn_scoped(scope, || part(files));
                (files, worker)
            })
            .collect();
        handles
            .into_iter()
            .map(|(files, worker)| match worker {
                Ok(worker) => worker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
                Err(_) => part(files),
            })
            .collect()
    });
    let mut first = None;
    for result in results {
        if let Some(stored) = result? {
            first.get_or_insert(stored);
        }
    }
    Ok(first)
}

fn uploaded_file(real_root: &Path, path: &Path, kind: fs::FileType) -> Option<PathBuf> {
    if kind.is_file() {
        return Some(path.to_owned());
    }
    if !kind.is_symlink() {
        return None;
    }
    let target = fs::canonicalize(path).ok()?;
    let regular = fs::metadata(&target).is_ok_and(|m| m.is_file());
    (regular && target.starts_with(real_root)).then_some(target)
}

#[cfg(test)]
#[path = "files_upload_sends_only_regular_files_tests.rs"]
mod files_upload_sends_only_regular_files_tests;

#[cfg(test)]
#[path = "files_failed_worker_keeps_its_slots_tests.rs"]
mod files_failed_worker_keeps_its_slots_tests;

#[cfg(test)]
#[path = "files_cache_keeps_no_temporary_file_tests.rs"]
mod files_cache_keeps_no_temporary_file_tests;

#[cfg(test)]
#[path = "files_cache_makes_no_folder_above_its_root_tests.rs"]
mod files_cache_makes_no_folder_above_its_root_tests;

#[cfg(test)]
#[path = "files_upload_folder_in_parallel_tests.rs"]
mod files_upload_folder_in_parallel_tests;

#[cfg(test)]
#[path = "files_empty_folder_by_name_tests.rs"]
mod files_empty_folder_by_name_tests;
