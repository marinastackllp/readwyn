#[cfg(unix)]
use std::ffi::CString;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
#[cfg(unix)]
use std::path::Path;

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{ApiError, BookId, CoverSource};

const BOOK_NOT_IN_THE_LIBRARY: BookId = BookId(1);

fn no_image() -> ApiError {
    ApiError::invalid(ryn_text::text!("core-image-not-image", what = "cover"))
}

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
    let lib = env.core.create_library("Home").unwrap().id;
    let file = env.file("cover.png", &png());
    let cover = env
        .core
        .cover_image(&lib, BOOK_NOT_IN_THE_LIBRARY, &CoverSource::File(file))
        .unwrap();
    assert_eq!(cover.extension, "png");
    assert_eq!((cover.width, cover.height), (2, 3));
}

#[test]
fn fix_a_cover_file_that_is_a_folder_or_a_device_is_refused() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let mut paths = vec![env.dir.path().to_owned()];
    if cfg!(unix) {
        paths.push("/dev/zero".into());
    }
    for path in paths {
        let source = CoverSource::File(path.clone());
        let error = env
            .core
            .cover_image(&lib, BOOK_NOT_IN_THE_LIBRARY, &source)
            .unwrap_err();
        assert_eq!(error, no_image(), "{path:?}");
    }
}

#[cfg(unix)]
fn make_fifo(path: &Path) {
    let name = CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: `name` is a NUL-terminated path that lives for the call.
    let status = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
    assert_eq!(status, 0, "mkfifo {}", path.display());
}

#[cfg(unix)]
#[test]
fn fix_a_cover_file_that_is_a_pipe_is_refused_without_a_wait() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let fifo = env.dir.path().join("cover.fifo");
    make_fifo(&fifo);
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let result = env.core.cover_image(
                &lib,
                BOOK_NOT_IN_THE_LIBRARY,
                &CoverSource::File(fifo.clone()),
            );
            let _ = done.send(result.map(|_| ()));
        });
        let result = wait.recv_timeout(std::time::Duration::from_secs(10));
        if result.is_err() {
            // Free the waiting open so that the scope can end.
            let _ = std::fs::OpenOptions::new().write(true).open(&fifo);
            panic!("the read of a pipe as a cover waited for a writer");
        }
        let error = result.unwrap().unwrap_err();
        assert_eq!(error, no_image());
    });
}
