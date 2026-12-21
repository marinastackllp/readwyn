//! On Windows a device path with a drive, a stream, or a backslash leaves the device:
//! `Path::join` takes `C:/x` as a whole path, and `\` is a separator.

use super::*;

#[test]
fn a_path_with_a_drive_a_stream_or_a_backslash_stays_inside_only_off_windows() {
    for path in ["C:/Users/a.json", "a.txt:stream", "a\\..\\..\\b"] {
        assert_eq!(has_windows_syntax(path), cfg!(windows), "{path}");
        assert_eq!(stays_inside(path), !cfg!(windows), "{path}");
    }
    assert!(!has_windows_syntax("documents/My Clippings.txt"));
    assert!(stays_inside("documents/My Clippings.txt"));
}
