use super::*;

struct Site(#[allow(dead_code)] tempfile::TempDir, PathBuf);

fn site() -> Site {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    std::fs::create_dir_all(root.join("blog/a b")).unwrap();
    std::fs::write(root.join("index.html"), "home").unwrap();
    std::fs::write(root.join("blog/index.html"), "blog").unwrap();
    std::fs::write(root.join("blog/a b/index.html"), "post").unwrap();
    std::fs::write(root.join("app.js"), "x").unwrap();
    Site(temp, root)
}

#[test]
fn a_folder_gives_its_index_and_a_folder_without_the_slash_is_redirected() {
    let dir = site();
    assert_eq!(find(&dir.1, "/"), Answer::File(dir.1.join("index.html")));
    assert_eq!(
        find(&dir.1, "/blog/?x=1"),
        Answer::File(dir.1.join("blog/index.html"))
    );
    assert_eq!(find(&dir.1, "/blog"), Answer::Redirect("/blog/".into()));
    assert_eq!(
        find(&dir.1, "/blog/a%20b/"),
        Answer::File(dir.1.join("blog/a b/index.html"))
    );
    assert_eq!(
        find(&dir.1, "/app.js#top"),
        Answer::File(dir.1.join("app.js"))
    );
    assert_eq!(find(&dir.1, "/missing.js"), Answer::NotFound);
}

#[test]
fn a_path_keeps_a_broken_escape_and_refuses_bytes_that_are_not_utf_8() {
    assert_eq!(decode("").as_deref(), Some(""));
    assert_eq!(decode("a%20b+c").as_deref(), Some("a b+c"));
    assert_eq!(decode("%").as_deref(), Some("%"));
    assert_eq!(decode("%zz%é").as_deref(), Some("%zz%é"));
    assert_eq!(decode("%+4").as_deref(), Some("\u{4}"));
    assert_eq!(decode("%ff"), None);
}

#[test]
fn a_target_never_leaves_the_folder() {
    let dir = site();
    let site = dir.1.join("blog");
    assert_eq!(
        find(&dir.1, "/app.js"),
        Answer::File(dir.1.join("app.js")),
        "the file beside the site"
    );
    for target in [
        "/../app.js",
        "/%2e%2e/app.js",
        "/a%20b/%2e%2e/%2e%2e/app.js",
    ] {
        assert_eq!(find(&site, target), Answer::NotFound, "{target}");
    }
}

#[test]
fn only_text_goes_out_compressed_and_only_with_gzip() {
    let on = Options {
        root: PathBuf::new(),
        gzip: true,
    };
    let off = Options {
        root: PathBuf::new(),
        gzip: false,
    };
    assert!(compress(&on, Path::new("a.html"), "gzip, deflate, br"));
    assert!(!compress(&on, Path::new("a.webp"), "gzip, deflate, br"));
    assert!(!compress(&on, Path::new("a.html"), "br"));
    assert!(!compress(&off, Path::new("a.html"), "gzip"));
    assert_eq!(content_type(Path::new("m.mjs")), "text/javascript");
    assert_eq!(content_type(Path::new("x.WASM")), "application/wasm");
}
