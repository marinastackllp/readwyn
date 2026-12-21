//! A cover image file is read only if it is a regular file of a bounded size
//! (`docs/security.md`). A device such as `/dev/zero`, a pipe, or a folder gives an error
//! at once.

#[path = "../support/mod.rs"]
mod support;

#[cfg(unix)]
use std::ffi::CString;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
#[cfg(unix)]
use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::{BookId, CoverSource, ErrorKind};
use support::Env;

const DUNE: BookId = BookId(1);

fn png() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(2, 3)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

#[test]
fn fix_a_cover_file_that_is_an_image_still_reads() {
    let env = Env::new();
    let lib = env.imported();
    let file = env.file("cover.png", &png());
    let cover = env
        .core
        .cover_image(&lib, DUNE, &CoverSource::File(file))
        .unwrap();
    assert_eq!(cover.extension, "png");
    assert_eq!((cover.width, cover.height), (2, 3));
}

#[cfg(unix)]
#[test]
fn fix_a_cover_file_that_is_a_device_is_refused() {
    let env = Env::new();
    let lib = env.imported();
    let error = env
        .core
        .cover_image(&lib, DUNE, &CoverSource::File(PathBuf::from("/dev/zero")))
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
}

#[test]
fn fix_a_cover_file_that_is_a_folder_is_refused() {
    let env = Env::new();
    let lib = env.imported();
    let error = env
        .core
        .cover_image(&lib, DUNE, &CoverSource::File(env.dir.path().to_owned()))
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
}

#[cfg(unix)]
fn make_fifo(path: &Path) {
    let name = CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: `name` is a NUL-terminated path that lives for the call.
    let status = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
    assert_eq!(status, 0, "mkfifo {}", path.display());
}

/// The open of a pipe without a writer waits for one; the read must not.
#[cfg(unix)]
#[test]
fn fix_a_cover_file_that_is_a_pipe_is_refused_without_a_wait() {
    let env = Env::new();
    let lib = env.imported();
    let fifo = env.dir.path().join("cover.fifo");
    make_fifo(&fifo);
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let result = env
                .core
                .cover_image(&lib, DUNE, &CoverSource::File(fifo.clone()));
            let _ = done.send(result.map(|_| ()));
        });
        let result = wait.recv_timeout(std::time::Duration::from_secs(10));
        if result.is_err() {
            // Free the waiting open so that the scope can end, then fail.
            let _ = std::fs::OpenOptions::new().write(true).open(&fifo);
            panic!("the read of a pipe as a cover waited for a writer");
        }
        let error = result.unwrap().unwrap_err();
        assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
    });
}
