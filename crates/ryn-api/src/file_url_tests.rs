use super::*;

#[cfg(unix)]
#[test]
fn a_url_of_the_system_gives_its_path() {
    assert_eq!(
        file_url_path("file:///Users/me/Books/Moby%20Dick.epub"),
        Some(PathBuf::from("/Users/me/Books/Moby Dick.epub"))
    );
    assert_eq!(
        file_url_path("file://localhost/tmp/a.epub"),
        Some(PathBuf::from("/tmp/a.epub"))
    );
    assert_eq!(
        file_url_path("file:///tmp/%C3%A9t%C3%A9.epub"),
        Some(PathBuf::from("/tmp/été.epub"))
    );
}

#[cfg(unix)]
#[test]
fn other_urls_name_no_file_of_this_computer() {
    assert_eq!(file_url_path("readwyn://server"), None);
    assert_eq!(file_url_path("file://other-host/tmp/a.epub"), None);
    assert_eq!(file_url_path("file:///tmp/a%00.epub"), None);
}

#[cfg(unix)]
#[test]
fn a_broken_escape_stays_as_it_is() {
    assert_eq!(
        file_url_path("file:///tmp/100%.epub"),
        Some(PathBuf::from("/tmp/100%.epub"))
    );
}

#[cfg(unix)]
#[test]
fn a_path_goes_there_and_back() {
    for path in ["/tmp/a b.epub", "/tmp/été #1?.epub", "/tmp/100%.cbz"] {
        let url = file_url(Path::new(path));
        assert!(url.starts_with("file:///"), "{url}");
        assert_eq!(file_url_path(&url), Some(PathBuf::from(path)));
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn a_windows_drive_path_has_its_letter_after_three_slashes() {
    assert_eq!(
        windows_file_url(&wide(r"C:\Users\me\Moby Dick.epub")),
        "file:///C:/Users/me/Moby%20Dick.epub"
    );
    assert_eq!(
        windows_url_path("file:///C:/Users/me/Moby%20Dick.epub"),
        Some(wide(r"C:\Users\me\Moby Dick.epub"))
    );
    assert_eq!(
        windows_url_path("file://localhost/D:/a.epub"),
        Some(wide(r"D:\a.epub"))
    );
    assert_eq!(windows_url_path("file:///E:"), Some(wide(r"E:\")));
}

#[test]
fn a_unc_path_is_a_url_of_its_host() {
    assert_eq!(
        windows_file_url(&wide(r"\\nas\books\a.epub")),
        "file://nas/books/a.epub"
    );
    assert_eq!(
        windows_url_path("file://nas/books/a.epub"),
        Some(wide(r"\\nas\books\a.epub"))
    );
    assert_eq!(
        windows_file_url(&wide(r"\\?\UNC\nas\books\a.epub")),
        "file://nas/books/a.epub"
    );
    assert_eq!(
        windows_file_url(&wide(r"\\?\C:\a.epub")),
        "file:///C:/a.epub"
    );
}

#[test]
fn a_share_of_a_host_that_starts_with_localhost_goes_there_and_back() {
    for path in [
        r"\\localhost\books\a.epub",
        r"\\localhost2\books\a.epub",
        r"\\localhost.lan\c\a.epub",
    ] {
        let url = windows_file_url(&wide(path));
        assert_eq!(windows_url_path(&url), Some(wide(path)), "{url}");
    }
}

#[test]
fn a_windows_path_with_any_name_goes_there_and_back() {
    let mut odd = wide(r"C:\tmp\x");
    odd.push(0xD800);
    odd.extend(wide(".epub"));
    for path in [
        wide(r"C:\tmp\été #1?.epub"),
        wide(r"C:\100%.cbz"),
        wide("C:\\😀.pdf"),
        odd,
    ] {
        let url = windows_file_url(&path);
        assert!(url.is_ascii(), "{url}");
        assert_eq!(windows_url_path(&url), Some(path));
    }
}

#[test]
fn a_windows_url_that_names_no_file_gives_none() {
    assert_eq!(windows_url_path("readwyn://server"), None);
    assert_eq!(windows_url_path("file:///tmp/a.epub"), None);
    assert_eq!(windows_url_path("file:///C:/a%00.epub"), None);
    assert_eq!(windows_url_path("file:///C:/a%FF.epub"), None);
    assert_eq!(windows_url_path("file:///Cx/a.epub"), None);
    assert_eq!(windows_url_path("file://"), None);
}
