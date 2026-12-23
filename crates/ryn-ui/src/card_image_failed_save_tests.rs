use std::path::{Path, PathBuf};

use super::*;

const SAVE_PATH: &str = "RYN_UI_FAILED_SAVE_PATH";
const SAVE_LIMIT: &str = "RYN_UI_FAILED_SAVE_LIMIT";

/// The pixels do not compress, so the PNG is larger than each buffer of the write.
fn picture() -> image::RgbaImage {
    let mut state = 1u32;
    image::RgbaImage::from_fn(128, 128, |_, _| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        image::Rgba(state.to_le_bytes())
    })
}

fn folder(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("ryn-ui-failed-save-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn failure_is_told(path: &Path, limit: usize) -> bool {
    std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "card_image::failed_save_tests::save_in_a_child",
            "--nocapture",
        ])
        .env(SAVE_PATH, path)
        .env(SAVE_LIMIT, limit.to_string())
        .status()
        .unwrap()
        .success()
}

#[test]
fn save_in_a_child() {
    let (Some(path), Ok(limit)) = (std::env::var_os(SAVE_PATH), std::env::var(SAVE_LIMIT)) else {
        return;
    };
    let bytes = limit.parse().unwrap();
    let limit = libc::rlimit {
        rlim_cur: bytes,
        rlim_max: bytes,
    };
    // SAFETY: the calls change only this process: a write over the limit gives an error, as
    // a write to a full disk does, and not a signal that ends the process.
    unsafe {
        assert_ne!(libc::signal(libc::SIGXFSZ, libc::SIG_IGN), libc::SIG_ERR);
        assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &limit), 0);
    }
    let saved = save(&picture(), Path::new(&path));
    assert!(saved.is_err(), "the save of a part of the picture is Ok");
}

fn names(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn a_save_that_fails_keeps_the_file_that_it_replaces() {
    let dir = folder("keeps");
    let path = dir.join("card.png");
    std::fs::write(&path, b"the old picture").unwrap();
    assert!(failure_is_told(&path, 4096), "the save told no failure");
    let left = std::fs::read(&path).unwrap();
    assert!(
        left == b"the old picture",
        "the old picture is gone: {} bytes of another file are at its name",
        left.len()
    );
    assert_eq!(names(&dir), ["card.png"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_save_whose_last_bytes_do_not_fit_tells_the_failure() {
    let dir = folder("last-bytes");
    let path = dir.join("card.png");
    let size = png(&picture()).unwrap().len();
    assert!(failure_is_told(&path, size - 8), "the save told no failure");
    assert_eq!(names(&dir), [""; 0]);
    std::fs::remove_dir_all(&dir).unwrap();
}
