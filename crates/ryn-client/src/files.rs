//! The files of the server of another Mac on this Mac: covers, chapter images, and book
//! files that the app draws or opens, and the files that this Mac uploads.
//!
//! A file path from another server is the wire name of a file of that Mac. The client
//! fetches the file with `GetFile` and keeps it in
//! `~/Library/Caches/readwyn/Remote/<server_id>/files/`. The client sends a calibre
//! library or a device copy into one upload folder ([`upload_folder`]), and each book file
//! or cover into an upload folder of its own.

use ryn_text::text;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;

use parking_lot::Mutex;
use ryn_api::fault::io_error;
use ryn_api::{ApiError, ApiResult, BookRow};
use ryn_protocol::wire::Call;

use crate::conn::Pool;

const PARALLEL: usize = 8;

/// The folders of a local copy that the cache can make again: the folder of the copy
/// (`<xx>`), `files`, the folder of the server, `Remote`, the cache root, and the folder of
/// the caches of the user (`~/.cache` on Linux, which a new home may not have yet;
/// `~/Library/Caches` on macOS is always there). A cache makes its missing folders, but
/// the home is never made (`docs/storage.md`, "A folder that is gone").
const CACHE_LEVELS: usize = 6;

/// The largest image that this Mac takes from the server of another Mac for a list, a
/// book screen, or a chapter: a thumbnail, a cover, or an image of a chapter. The largest
/// whole book of `corpus/` is 18 MB, so no image in it comes near. A larger answer is
/// refused from its announced length, before this Mac reads it, so a server cannot make
/// the 8 downloads of a list hold gigabytes (`docs/security.md`).
pub const MAX_IMAGE_BYTES: u64 = 32 << 20;

/// The extensions that a local copy keeps: the formats of the books of a library and the
/// formats of images. A server file of another type gets no extension, so the system
/// handler of macOS never opens it as a type that the server chose, such as a Terminal
/// file (`docs/security.md`).
const IMAGE_EXTENSIONS: [&str; 9] = [
    "jpg", "jpeg", "png", "gif", "webp", "bmp", "tif", "tiff", "avif",
];

fn kept_extension(extension: &str) -> bool {
    let lower = extension.to_ascii_lowercase();
    ryn_api::Format::from_extension(&lower).is_some() || IMAGE_EXTENSIONS.contains(&lower.as_str())
}

/// The local copies of the server's files. A server file never changes at its path: book
/// files and covers are stored by content hash, and so are their thumbnails and the
/// images of a book. A local copy is kept by the hash of the server path.
pub struct FileCache {
    dir: PathBuf,
    /// Serializes the downloads of one path.
    busy: Mutex<()>,
}

impl FileCache {
    pub fn new(dir: PathBuf) -> FileCache {
        FileCache {
            dir,
            busy: Mutex::new(()),
        }
    }

    /// The local copy of `server` (it may not exist yet).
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

    /// The local copy of `server`, as [`FileCache::fetch`]. With `max_bytes`, an answer
    /// whose body is longer fails before this Mac reads the body.
    fn fetch_within(
        &self,
        pool: &Pool,
        server: &Path,
        max_bytes: Option<u64>,
    ) -> ApiResult<PathBuf> {
        let local = self.local(server);
        if local.is_file() {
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

    /// Keeps `bytes` as the local copy `local`. The bytes go to a temporary file of this
    /// process in the cache folder (`ryn_api::fs_temp::temporary_name`), and one rename puts
    /// the file in its place. If a step fails, the temporary file goes, and the error gives
    /// the message of a fault of the computer (`ryn_api::fault::io_error`). If the process
    /// stops, the next start removes the temporary file ([`sweep_caches`]). The cache makes
    /// its missing folders (`docs/storage.md`, "A folder that is gone").
    fn store(&self, local: &Path, bytes: &[u8]) -> ApiResult<()> {
        let _guard = self.busy.lock();
        let parent = local.parent().unwrap_or(self.dir.as_path());
        // The folders of the cache up to the cache root, but never a folder above it (the
        // home of the user, `ryn_api::fs_temp::make_folders`).
        ryn_api::fs_temp::make_folders(parent, CACHE_LEVELS).map_err(|e| io_error(parent, &e))?;
        let name = local
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let temp = self.dir.join(ryn_api::fs_temp::temporary_name(&name));
        let written = fs::write(&temp, bytes).and_then(|()| fs::rename(&temp, local));
        if let Err(error) = written {
            let _ = fs::remove_file(&temp);
            return Err(io_error(local, &error));
        }
        Ok(())
    }

    /// Replaces each server path with its local copy, downloading the missing ones in
    /// parallel. A file that does not download leaves its path empty, so no path of the
    /// server reaches the UI. Each path is an image that the app draws: a body over
    /// [`MAX_IMAGE_BYTES`] does not download.
    pub fn localize(&self, pool: &Pool, paths: Vec<&mut Option<PathBuf>>) {
        let mut missing = Vec::new();
        let mut slots = Vec::new();
        for slot in paths {
            let Some(server) = slot.clone() else { continue };
            let local = self.local(&server);
            if local.is_file() {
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

    /// Replaces each server path with its local copy if this Mac has one, else with
    /// `None`: a path of the server is a path on the other Mac, and the UI must never
    /// read it on this Mac (`docs/security.md`). Nothing downloads. If the thumbnail of a
    /// book also did not download, the book then has no image on this Mac, and the UI
    /// draws it as a book without a cover image (its title on a drawn cover), not as an
    /// empty image.
    pub fn keep_local(&self, paths: Vec<&mut Option<PathBuf>>) {
        for slot in paths {
            if let Some(server) = slot.take() {
                let local = self.local(&server);
                *slot = local.is_file().then_some(local);
            }
        }
    }
}

/// Removes the temporary files that a stopped process left in the file cache of each
/// server under `remote` (`<cache_root>/Remote`): the folder `files` of each server
/// (`ryn_api::fs_temp::sweep`). The start of the client calls it.
pub fn sweep_caches(remote: &Path) {
    for entry in fs::read_dir(remote).into_iter().flatten().flatten() {
        ryn_api::fs_temp::sweep(&entry.path().join("files"));
    }
}

/// The results of one part of [`FileCache::localize`], of `len` paths. A worker that did
/// not start or that panicked gives `None` for each path, so each result stays with its
/// slot and no path of the server stays in a slot.
fn part_results(
    len: usize,
    worker: std::io::Result<thread::ScopedJoinHandle<'_, Vec<Option<PathBuf>>>>,
) -> Vec<Option<PathBuf>> {
    worker
        .ok()
        .and_then(|handle| handle.join().ok())
        .unwrap_or_else(|| vec![None; len])
}

/// Uploads a file to the server and returns its path there.
pub fn upload(pool: &Pool, path: &Path, dir: Option<&str>) -> ApiResult<PathBuf> {
    let bytes = fs::read(path).map_err(|e| io_error(path, &e))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_owned());
    upload_bytes(pool, &name, dir, &bytes)
}

/// Uploads bytes as file `name`, in the upload folder `dir` (a new folder if `None`).
pub fn upload_bytes(
    pool: &Pool,
    name: &str,
    dir: Option<&str>,
    bytes: &[u8],
) -> ApiResult<PathBuf> {
    put(pool, name, dir, bytes, None, false)
}

/// One `PutFile`: the bytes of a file with its modification time, or a folder without
/// files (`folder`).
fn put(
    pool: &Pool,
    name: &str,
    dir: Option<&str>,
    bytes: &[u8],
    modified: Option<i64>,
    folder: bool,
) -> ApiResult<PathBuf> {
    // The answer is the path on the server, without a body (`docs/security.md`).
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

/// The largest file that [`upload_folder`] sends on several connections at once. The
/// small files of a folder (the placeholders of the copy of a Kindle, the covers and the
/// `metadata.opf` files of a calibre library) go [`PARALLEL`] at a time: one call after
/// another for each of 100,000 placeholders took more than 30 s. A larger file goes
/// alone, so the upload holds at most one large file in memory (`docs/security.md`).
const PARALLEL_UPLOAD_BYTES: u64 = 1 << 20;

/// One `PutFile` of [`upload_folder_with_empty`].
struct Upload {
    /// The relative path under the upload folder.
    relative: String,
    /// The file whose bytes go.
    source: PathBuf,
    /// The entry of the walk, for a message.
    path: PathBuf,
    /// True if the file goes without an open: it was empty in the walk, or it is an empty
    /// file of the list.
    empty: bool,
    /// The modification time of the file, in milliseconds since 1970.
    modified: Option<i64>,
    /// True for a folder without files.
    folder: bool,
}

/// Uploads every file of the folder `root`, with its relative path, into one upload
/// folder, and returns that folder's path on the server.
///
/// Each file keeps its modification time on the server, and a folder without files is made
/// there too: a device sync reads the time of a file and looks for folders such as
/// `documents/` of a Kindle.
///
/// Only the regular files of the folder go, and the walk goes only into its real
/// folders. A symbolic link goes as the file that it leads to only if that is a regular
/// file inside `root`; a link that leads out of the folder, a link to a folder, a pipe,
/// and a device do not go. A calibre library from an archive can hold a link to any file
/// of this user (for example a key in `~/.ssh`), and the server of the other Mac could
/// not tell it from a book file of the library; a pipe would make the upload wait for
/// ever, and a link to a folder above would make the walk go round (`docs/security.md`).
/// The files up to [`PARALLEL_UPLOAD_BYTES`] go on [`PARALLEL`] connections at once; the
/// larger files go after them, one at a time. The first error stops the upload.
pub fn upload_folder(pool: &Pool, root: &Path) -> ApiResult<PathBuf> {
    upload_folder_with_empty(pool, root, &[])
}

/// [`upload_folder`] with the empty files `empty` too, by their relative paths: files that
/// the folder names but does not hold on this Mac (`DeviceCopy::empty_files`). A path that
/// is not plain (absolute, or with an empty, `.`, or `..` part) does not go.
pub fn upload_folder_with_empty(pool: &Pool, root: &Path, empty: &[String]) -> ApiResult<PathBuf> {
    let dir = uuid::Uuid::new_v4().simple().to_string();
    let real_root = fs::canonicalize(root).map_err(|e| io_error(root, &e))?;
    let mut stack = vec![root.to_owned()];
    let mut small: Vec<Upload> = Vec::new();
    let mut large: Vec<Upload> = Vec::new();
    while let Some(folder) = stack.pop() {
        let entries = fs::read_dir(&folder).map_err(|e| io_error(&folder, &e))?;
        // The folders and the files of this folder that go.
        let mut sent = 0;
        for entry in entries.flatten() {
            let path = entry.path();
            // The type of the entry itself: a symbolic link is not followed here.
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
            let meta = fs::metadata(&source).ok();
            let length = meta.as_ref().map_or(u64::MAX, fs::Metadata::len);
            let modified = meta
                .and_then(|meta| meta.modified().ok())
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .and_then(|since| i64::try_from(since.as_millis()).ok());
            let files = if length <= PARALLEL_UPLOAD_BYTES {
                &mut small
            } else {
                &mut large
            };
            files.push(Upload {
                relative,
                source,
                path,
                empty: length == 0,
                modified,
                folder: false,
            });
        }
        if sent == 0
            && folder != root
            && let Ok(inside) = folder.strip_prefix(root)
        {
            small.push(Upload {
                relative: ryn_parse::path::slash_path(inside),
                source: PathBuf::new(),
                path: folder.clone(),
                empty: true,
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
            small.push(Upload {
                relative: relative.clone(),
                source: PathBuf::new(),
                path: root.join(relative),
                empty: true,
                modified: None,
                folder: false,
            });
        }
    }
    // An empty file goes without an open: the copy of a Kindle holds an empty placeholder
    // for each of its books.
    let send = |file: &Upload| -> ApiResult<PathBuf> {
        if file.folder {
            return put(pool, &file.relative, Some(&dir), &[], None, true);
        }
        if file.empty {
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
        ApiError::invalid(text!(
            "client-folder-empty",
            folder = root.display().to_string()
        ))
    })?;
    // The stored path ends with the relative path of its file under the upload folder.
    let mut folder = first;
    while folder
        .file_name()
        .is_some_and(|n| n.to_string_lossy() != dir)
    {
        if !folder.pop() {
            break;
        }
    }
    Ok(folder)
}

/// Runs `send` for each of `files` on [`PARALLEL`] threads, and returns one stored path,
/// or `None` for no files. After an error, the threads send no more files, and the first
/// error (in the order of `files`) is the result. A part whose thread does not start
/// goes on this thread.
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

/// The file whose bytes [`upload_folder`] sends for the entry `path` of the type `kind`
/// (the type of the entry itself, not of the file that a link leads to): the entry if it
/// is a regular file; the real path of the file that a symbolic link leads to if that is
/// a regular file inside `real_root` (the real path of the folder); else `None`.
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
