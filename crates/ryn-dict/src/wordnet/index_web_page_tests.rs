//! A download that the portal of a network answered with its web page: the build says the
//! message of the portal, not that the download has no English entries.

use super::*;

use std::io::Cursor;

const PORTAL: &str = "<!DOCTYPE html><html><head><title>Sign in to the network</title></head>\
<body><h1>Welcome to the free Wi-Fi</h1><form><input name=\"room\"></form></body></html>";

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ryn-dict-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("the temporary folder");
    dir
}

#[test]
fn a_web_page_instead_of_the_file_is_the_message_of_the_portal() {
    let dir = folder("web-page");
    let path = dir.join("wordnet.db");
    let error = build(&mut Cursor::new(PORTAL), &path).expect_err("a web page is no file");
    assert_eq!(error, ryn_api::fault::Fault::NetworkPortal.message());
    assert!(!path.exists());
    assert_eq!(temporary_files(&dir), Vec::<String>::new());
}

#[test]
fn a_file_without_an_english_lexicon_keeps_its_own_message() {
    let path = folder("no-english").join("wordnet.db");
    let french = crate::wordnet::test_files::cat().replace("language=\"en\"", "language=\"fr\"");
    let error = build(&mut Cursor::new(french), &path).expect_err("no English lexicon");
    assert_eq!(error, text!("dict-wordnet-no-english"));
}

/// The temporary files of a build in `dir` ([`ryn_api::fs_temp::temporary_name`]).
fn temporary_files(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .expect("the folder reads")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| ryn_api::fs_temp::temporary_process(name).is_some())
        .collect()
}
