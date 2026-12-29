use super::*;
use ryn_api::fault::Fault;
use ryn_fixtures::comics::{Packing, cb7};

const PAGE: [u8; 21] = [
    0xFF, 0xD8, 0xFF, 0xC0, 0, 0x11, 8, 0, 60, 0, 40, 3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1,
];

fn archive_in(dir: &Path) -> PathBuf {
    let archive = dir.join("book.cb7");
    let entries: [(&str, Option<&[u8]>); 2] = [("01.jpg", Some(&PAGE)), ("02.jpg", Some(&PAGE))];
    std::fs::write(&archive, cb7(&entries, Packing::Copy, None)).unwrap();
    archive
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn stopped_temporary(name: &str) -> String {
    format!(".{name}.999999999-1.tmp")
}

#[test]
fn a_reading_copy_in_a_cache_that_went_away_makes_no_folder() {
    let dir = tempfile::tempdir().unwrap();
    let archive = archive_in(dir.path());
    let comics = dir.path().join("library").join("comics");
    let error = reading_copy_in(&comics, "abc", &archive, Format::Cb7).unwrap_err();
    assert_eq!(error.message, Fault::FolderGone.message());
    assert_eq!(names(dir.path()), ["book.cb7"]);
}

#[test]
fn a_reading_copy_of_a_missing_archive_says_that_the_file_is_gone_and_leaves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let comics = dir.path().join("comics");
    let error =
        reading_copy_in(&comics, "abc", &dir.path().join("gone.cbt"), Format::Cbt).unwrap_err();
    assert_eq!(error.message, Fault::FileGone.message());
    assert!(names(&comics).is_empty());
}

#[test]
fn a_reading_copy_leaves_only_the_copy_and_sweeps_a_copy_that_a_stopped_process_left() {
    let dir = tempfile::tempdir().unwrap();
    let archive = archive_in(dir.path());
    let comics = dir.path().join("comics");
    std::fs::create_dir(&comics).unwrap();
    std::fs::write(comics.join(stopped_temporary("abc.cbz")), b"half").unwrap();
    let copy = reading_copy_in(&comics, "abc", &archive, Format::Cb7).unwrap();
    assert_eq!(copy, comics.join("abc.cbz"));
    assert_eq!(names(&comics), ["abc.cbz"]);
}

#[test]
fn the_sweep_of_a_library_removes_the_temporary_files_of_a_stopped_process_only() {
    let dir = tempfile::tempdir().unwrap();
    let library = LibraryId("lib".into());
    let comics = comics_folder(dir.path(), &library);
    let pages = comics.join("pages").join("abc");
    std::fs::create_dir_all(&pages).unwrap();
    let running = ryn_api::fs_temp::temporary_name("abc.cbz");
    for (folder, name) in [
        (&comics, stopped_temporary("abc.cbz")),
        (&comics, running.clone()),
        (&comics, "abc.json".to_owned()),
        (&pages, stopped_temporary("0.jpg")),
        (&pages, "1.jpg".to_owned()),
    ] {
        std::fs::write(folder.join(name), b"x").unwrap();
    }
    sweep(dir.path(), &library);
    assert_eq!(names(&comics), {
        let mut kept = vec![running, "abc.json".to_owned(), "pages".to_owned()];
        kept.sort();
        kept
    });
    assert_eq!(names(&pages), ["1.jpg"]);
}

#[test]
fn a_page_list_of_an_earlier_version_goes_with_its_reading_copy() {
    let dir = tempfile::tempdir().unwrap();
    let comics = dir.path().join("comics");
    std::fs::create_dir(&comics).unwrap();
    let archive = archive_in(dir.path());
    let scan = ryn_formats::comic::scan(&archive, Format::Cb7).unwrap();
    let table = comics.join("abc.json");
    let copy = comics.join("abc.cbz");
    let earlier = ComicTable {
        version: 2,
        ..ComicTable::of(&scan)
    };
    std::fs::write(&table, serde_json::to_vec(&earlier).unwrap()).unwrap();
    std::fs::write(&copy, b"the copy of the earlier version").unwrap();
    assert_eq!(kept_table(&table), None);

    keep_comic_in(&comics, "abc", &archive, &scan).unwrap();
    assert_eq!(kept_table(&table), Some(ComicTable::of(&scan)));
    let mut pages = ZipPages::open(&copy).unwrap();
    assert_eq!(pages.read("02.jpg").unwrap(), PAGE);

    let before = std::fs::metadata(&copy).unwrap().modified().unwrap();
    keep_comic_in(&comics, "abc", &archive, &scan).unwrap();
    let after = std::fs::metadata(&copy).unwrap().modified().unwrap();
    assert_eq!(after, before);
}
