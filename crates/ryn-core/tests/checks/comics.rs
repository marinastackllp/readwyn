use std::path::{Path, PathBuf};

use crate::support::{Env, START};
use ryn_api::calls::*;
use ryn_api::{
    BookId, BookKind, BookQuery, Bookmark, Filter, Format, LibraryId, ReaderSettings,
    ReadingDirection, ReadingStatus, Timestamp,
};
use ryn_fixtures::BookSpec;
use ryn_fixtures::kobo::write_device;
use ryn_store::StepClock;
use ryn_view::comic::ComicState;

fn comics() -> Option<PathBuf> {
    ryn_test_rules::private::file("corpus/comics")
}

const LANTERN: &str = "the-lantern-keeper-1.cbz";
const NIGHT_TRAIN: &str = "night-train-to-kyoto-1.cb7";
const HARBOUR: &str = "harbour-sketches.cbt";
const BROKEN: &str = "broken-page.cbz";

fn add(env: &Env, lib: &LibraryId, comics: &Path, name: &str) -> BookId {
    let report = env.core.add_books(lib, &[comics.join(name)]).unwrap();
    assert_eq!(report.failed, [], "{name}");
    report.added[0]
}

fn add_small_comic(env: &Env, lib: &LibraryId, title: &str, pages: usize) -> BookId {
    let file = env.file(&format!("{title}.cbz"), &small_pages(pages));
    env.core.add_books(lib, &[file]).unwrap().added[0]
}

fn library(env: &Env) -> LibraryId {
    env.core.create_library("Comics").unwrap().id
}

#[test]
fn a_cbz_adds_with_the_metadata_of_its_comic_info_and_its_first_page_as_the_cover() {
    let Some(comics) = comics() else {
        return;
    };
    let env = Env::new();
    let lib = library(&env);
    let book = add(&env, &lib, &comics, LANTERN);
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.row.title, "The Lantern Keeper");
    assert_eq!(detail.row.authors, ["Mira Okafor", "Tomas Lindqvist"]);
    let series = detail.row.series.clone().unwrap();
    assert_eq!(
        (series.name.as_str(), series.index),
        ("The Lantern Keeper", 1.0)
    );
    assert_eq!(detail.publisher.as_deref(), Some("Harbour Light Press"));
    assert_eq!(detail.pubdate.as_deref(), Some("2024-03-15"));
    assert_eq!(detail.row.languages, ["eng"]);
    assert_eq!(detail.genres, ["Adventure", "Fantasy"]);
    assert_eq!(detail.extra.get("volume").map(String::as_str), Some("1"));
    assert!(detail.description.is_some());
    assert_eq!(detail.page_count, Some(10));
    assert!(!detail.page_count_estimated);
    assert_eq!(detail.word_count, None);
    assert_eq!(detail.row.formats, [Format::Cbz]);
    assert_eq!(detail.files.len(), 1);
    assert!(detail.row.readable);
    assert_eq!(
        std::fs::read(&detail.files[0].path).unwrap(),
        std::fs::read(comics.join(LANTERN)).unwrap()
    );
    let comic = env.core.open_comic(&lib, book).unwrap();
    let first = env.core.comic_page(&lib, book, 0).unwrap();
    env.core.close_reader(&lib, book).unwrap();
    assert_eq!(comic.pages.len(), 10);
    assert_eq!(
        std::fs::read(detail.row.cover_path.unwrap()).unwrap(),
        std::fs::read(first).unwrap()
    );
}

#[test]
fn a_cb7_manga_reads_right_to_left() {
    let Some(comics) = comics() else {
        return;
    };
    let env = Env::new();
    let lib = library(&env);
    let manga = add(&env, &lib, &comics, NIGHT_TRAIN);
    let detail = env.core.book(&lib, manga).unwrap();
    assert_eq!(detail.row.title, "Night Train to Kyoto");
    assert_eq!(detail.row.authors, ["Aiko Tanabe"]);
    assert_eq!(detail.row.languages, ["jpn"]);
    assert_eq!(detail.row.formats, [Format::Cb7]);
    assert_eq!(detail.page_count, Some(12));
    assert_eq!(
        ryn_api::comic_direction(&detail),
        Some(ReadingDirection::RightToLeft)
    );
    let comic = env.core.open_comic(&lib, manga).unwrap();
    assert_eq!(comic.direction, ReadingDirection::RightToLeft);
    assert!(comic.pages[4].spread);
    assert_eq!(
        comic.pages.iter().filter(|p| p.spread).count(),
        1,
        "only the wide page is a spread"
    );
    env.core.close_reader(&lib, manga).unwrap();
}

#[test]
fn a_cbt_takes_its_title_from_the_file_name_and_its_pages_in_the_order_of_their_numbers() {
    let Some(comics) = comics() else {
        return;
    };
    let env = Env::new();
    let lib = library(&env);
    let harbour = add(&env, &lib, &comics, HARBOUR);
    let detail = env.core.book(&lib, harbour).unwrap();
    assert_eq!(detail.row.title, "Harbour sketches");
    assert_eq!(detail.row.formats, [Format::Cbt]);
    assert_eq!(
        ryn_api::comic_direction(&detail),
        Some(ReadingDirection::LeftToRight)
    );
    let comic = env.core.open_comic(&lib, harbour).unwrap();
    assert_eq!(comic.direction, ReadingDirection::LeftToRight);
    let names: Vec<&str> = comic.pages.iter().map(|p| p.file_name()).collect();
    let expected: Vec<String> = (1..=12).map(|n| format!("page{n}.jpg")).collect();
    assert_eq!(names, expected);
    env.core.close_reader(&lib, harbour).unwrap();
}

#[test]
fn an_archive_without_a_page_image_does_not_import_and_says_why() {
    let Some(comics) = comics() else {
        return;
    };
    let env = Env::new();
    let lib = library(&env);
    let report = env
        .core
        .add_books(&lib, &[comics.join("no-pages.cbz")])
        .unwrap();
    assert!(report.added.is_empty());
    assert_eq!(report.failed, []);
    assert_eq!(
        report.skipped,
        [(comics.join("no-pages.cbz"), ryn_api::SkipReason::NoPages)]
    );
}

#[test]
fn each_page_extracts_byte_identical_from_every_archive_kind() {
    let Some(comics) = comics() else {
        return;
    };
    let env = Env::new();
    let lib = library(&env);
    for (name, format) in [
        (LANTERN, Format::Cbz),
        (NIGHT_TRAIN, Format::Cb7),
        (HARBOUR, Format::Cbt),
    ] {
        let book = add(&env, &lib, &comics, name);
        let scan = ryn_formats::comic::scan(&comics.join(name), format).unwrap();
        let comic = env.core.open_comic(&lib, book).unwrap();
        assert_eq!(comic.pages, scan.pages, "{name}");
        let copy = env.dir.path().join(format!("{name}.cbz"));
        ryn_formats::comic::write_cbz(&comics.join(name), format, &copy).unwrap();
        let mut pages = ryn_formats::comic::ZipPages::open(&copy).unwrap();
        for (index, page) in comic.pages.iter().enumerate() {
            let file = env.core.comic_page(&lib, book, index as u32).unwrap();
            assert_eq!(
                std::fs::read(&file).unwrap(),
                pages.read(&page.name).unwrap(),
                "{name} page {index}"
            );
        }
        env.core.close_reader(&lib, book).unwrap();
    }
}

#[test]
fn a_corrupt_page_has_no_size_and_the_other_pages_still_open() {
    let Some(comics) = comics() else {
        return;
    };
    let env = Env::new();
    let lib = library(&env);
    let book = add(&env, &lib, &comics, BROKEN);
    let comic = env.core.open_comic(&lib, book).unwrap();
    let corrupt: Vec<&str> = comic
        .pages
        .iter()
        .filter(|p| p.is_corrupt())
        .map(|p| p.file_name())
        .collect();
    assert_eq!(corrupt, ["p03.jpg"]);
    for index in [0, 1, 3, 4] {
        assert!(env.core.comic_page(&lib, book, index).is_ok());
    }
    assert!(env.core.comic_page(&lib, book, 99).is_err());
}

#[test]
fn reading_a_comic_stores_the_page_progress_and_the_time_read() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = library(&env);
    let book = add_small_comic(&env, &lib, "Lantern", 10);
    let comic = env.core.open_comic(&lib, book).unwrap();
    assert_eq!(comic.position, None);
    clock.advance(30);
    env.core
        .set_reading_position(&lib, book, &comic.position_of(5))
        .unwrap();
    clock.advance(40);
    env.core.close_reader(&lib, book).unwrap();
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.row.percent_read, Some(50.0));
    assert_eq!(detail.row.status, Some(ReadingStatus::CurrentlyReading));
    assert_eq!(detail.time_spent_seconds, Some(70));
    let again = env.core.open_comic(&lib, book).unwrap();
    assert_eq!(again.page_of(again.position.as_ref()), 5);
    env.core
        .set_reading_position(&lib, book, &again.position_of(9))
        .unwrap();
    env.core.close_reader(&lib, book).unwrap();
    assert_eq!(
        env.core.book(&lib, book).unwrap().row.percent_read,
        Some(100.0)
    );
    let finished = env.core.open_comic(&lib, book).unwrap();
    assert_eq!(finished.position, None);
}

#[test]
fn the_time_left_of_a_comic_counts_pages() {
    let env = Env::new();
    let lib = library(&env);
    let book = add_small_comic(&env, &lib, "Lantern", 10);
    let comic = env.core.open_comic(&lib, book).unwrap();
    let left = env
        .core
        .reading_time_left(&lib, book, &comic.position_of(5))
        .unwrap();
    assert_eq!(left.book_seconds, Some(150));
    assert_eq!(left.chapter_seconds, None);
    env.core
        .set_reading_position(&lib, book, &comic.position_of(5))
        .unwrap();
    env.core.close_reader(&lib, book).unwrap();
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.time_left_seconds, Some(150));
}

#[test]
fn the_last_page_of_a_comic_leaves_no_time() {
    let env = Env::new();
    let lib = library(&env);
    let book = add_small_comic(&env, &lib, "Lantern", 10);
    let comic = env.core.open_comic(&lib, book).unwrap();
    let last = comic.pages.len() - 1;
    let left = env
        .core
        .reading_time_left(&lib, book, &comic.position_of(last))
        .unwrap();
    assert_eq!(left.book_seconds, Some(0));
    let left = env
        .core
        .reading_time_left(&lib, book, &comic.position_of(last - 1))
        .unwrap();
    assert_eq!(left.book_seconds, Some(60));
    env.core.close_reader(&lib, book).unwrap();
}

#[test]
fn comic_page_samples_do_not_change_the_reading_speed_of_words() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = library(&env);
    let book = add_small_comic(&env, &lib, "Lantern", 10);
    let comic = env.core.open_comic(&lib, book).unwrap();
    for page in 1..10 {
        clock.advance(20);
        env.core
            .set_reading_position(&lib, book, &comic.position_of(page))
            .unwrap();
    }
    env.core.close_reader(&lib, book).unwrap();
    let again = env.core.open_comic(&lib, book).unwrap();
    let left = env
        .core
        .reading_time_left(&lib, book, &again.position_of(5))
        .unwrap();
    // The 9 pages in 3 minutes join 10 minutes at the first guess of 2 pages a minute: 29 pages in
    // 13 minutes. The 5 pages that are left take 134.5 seconds.
    assert_eq!(left.book_seconds, Some(135));
    assert_eq!(left.words_per_minute, 250);
    env.core.close_reader(&lib, book).unwrap();
}

#[test]
fn the_library_filters_comics_and_ebooks() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(3)]);
    add_small_comic(&env, &lib, "Lantern", 1);
    add_small_comic(&env, &lib, "Harbour", 2);
    let comics = env
        .core
        .list_books(
            &lib,
            &BookQuery {
                filter: Filter {
                    kind: Some(BookKind::Comic),
                    ..Filter::default()
                },
                ..BookQuery::default()
            },
        )
        .unwrap();
    assert_eq!(comics.len(), 2);
    let facets = env.core.facets(&lib).unwrap();
    assert_eq!(facets.kinds, [(BookKind::Comic, 2), (BookKind::Ebook, 1)]);
}

#[test]
fn a_cbz_goes_to_the_kobo_as_it_is_and_a_cb7_goes_as_a_cbz_with_the_same_pages() {
    let Some(comics) = comics() else {
        return;
    };
    let env = Env::new();
    let lib = library(&env);
    write_device(&env.kobo(), &[]);
    let lantern = add(&env, &lib, &comics, LANTERN);
    let manga = add(&env, &lib, &comics, NIGHT_TRAIN);
    let report = env.core.send_to_device(&lib, &[lantern, manga]).unwrap();
    assert_eq!(report.skipped, []);
    assert_eq!(report.copied, [lantern, manga]);
    let cbz = env
        .kobo()
        .join("Books/Mira Okafor - The Lantern Keeper.cbz");
    assert_eq!(
        std::fs::read(&cbz).unwrap(),
        std::fs::read(comics.join(LANTERN)).unwrap()
    );
    let sent = env
        .kobo()
        .join("Books/Aiko Tanabe - Night Train to Kyoto.cbz");
    let device = ryn_formats::comic::scan(&sent, Format::Cbz).unwrap();
    let original = ryn_formats::comic::scan(&comics.join(NIGHT_TRAIN), Format::Cb7).unwrap();
    assert_eq!(device.pages, original.pages);
    let mut copy = ryn_formats::comic::ZipPages::open(&sent).unwrap();
    let reference = env.dir.path().join("reference.cbz");
    ryn_formats::comic::write_cbz(&comics.join(NIGHT_TRAIN), Format::Cb7, &reference).unwrap();
    let mut reference = ryn_formats::comic::ZipPages::open(&reference).unwrap();
    for page in &original.pages {
        assert_eq!(
            copy.read(&page.name).unwrap(),
            reference.read(&page.name).unwrap()
        );
    }
    let files = env.core.device_files(&lib, manga).unwrap();
    assert_eq!(files.len(), 1, "{files:?}");
    let contents = env.core.device_books(&lib).unwrap();
    assert!(contents.in_library.contains(&lantern));
    assert!(contents.in_library.contains(&manga));
    let again = env.core.send_to_device(&lib, &[lantern, manga]).unwrap();
    assert_eq!(again.already_on_device, [lantern, manga]);
}

#[test]
fn back_on_the_cover_the_comic_opens_on_the_cover_again() {
    let env = Env::new();
    let lib = library(&env);
    let book = add_small_comic(&env, &lib, "Lantern", 10);
    let comic = env.core.open_comic(&lib, book).unwrap();
    env.core
        .set_reading_position(&lib, book, &comic.position_of(5))
        .unwrap();
    env.core
        .set_reading_position(&lib, book, &comic.position_of(0))
        .unwrap();
    env.core.close_reader(&lib, book).unwrap();
    assert_eq!(
        env.core.book(&lib, book).unwrap().row.percent_read,
        Some(0.0)
    );
    let again = env.core.open_comic(&lib, book).unwrap();
    assert_eq!(again.page_of(again.position.as_ref()), 0);
    env.core.close_reader(&lib, book).unwrap();
}

#[test]
fn the_book_screen_names_the_page_where_the_reader_opens() {
    let Some(comics) = comics() else {
        return;
    };
    let env = Env::new();
    let lib = library(&env);
    let book = add(&env, &lib, &comics, NIGHT_TRAIN);
    let detail = env.core.book(&lib, book).unwrap();
    let facts = detail.comic.expect("a comic has its facts");
    assert_eq!((facts.pages, facts.page), (12, 1));
    assert_eq!(facts.direction, ReadingDirection::RightToLeft);
    let comic = env.core.open_comic(&lib, book).unwrap();
    // Page 9 of 12 is 66 %, which gives page 8 if the page came from the percent.
    env.core
        .set_reading_position(&lib, book, &comic.position_of(8))
        .unwrap();
    env.core.close_reader(&lib, book).unwrap();
    let facts = env.core.book(&lib, book).unwrap().comic.unwrap();
    assert_eq!(facts.page, 9);
    let again = env.core.open_comic(&lib, book).unwrap();
    assert_eq!(
        again.page_of(again.position.as_ref()) + 1,
        facts.page as usize
    );
    env.core.close_reader(&lib, book).unwrap();
    let ebook = env.add_new_book(&lib, "emma.epub", &BookSpec::new("Emma", "Jane Austen"));
    assert!(env.core.book(&lib, ebook).unwrap().comic.is_none());
}

#[test]
fn two_open_comics_keep_their_page_files() {
    let Some(comics) = comics() else {
        return;
    };
    let env = Env::new();
    let lib = library(&env);
    let lantern = add(&env, &lib, &comics, LANTERN);
    let manga = add(&env, &lib, &comics, NIGHT_TRAIN);
    env.core.open_comic(&lib, lantern).unwrap();
    let page = env.core.comic_page(&lib, lantern, 1).unwrap();
    env.core.open_comic(&lib, manga).unwrap();
    env.core.comic_page(&lib, manga, 1).unwrap();
    assert!(page.is_file(), "the page of the first comic stays");
    assert_eq!(env.core.comic_page(&lib, lantern, 1).unwrap(), page);
}

#[test]
fn a_removed_comic_takes_its_cache_files_with_it() {
    let Some(comics) = comics() else {
        return;
    };
    let env = Env::new();
    let lib = library(&env);
    let manga = add(&env, &lib, &comics, NIGHT_TRAIN);
    env.core.open_comic(&lib, manga).unwrap();
    let page = env.core.comic_page(&lib, manga, 0).unwrap();
    env.core.close_reader(&lib, manga).unwrap();
    let folder = env.paths.cache_root.join(&lib.0).join("comics");
    let cached = |ext: &str| {
        std::fs::read_dir(&folder)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|x| x == ext))
            .count()
    };
    assert_eq!((cached("cbz"), cached("json")), (1, 1));
    env.core.remove_book(&lib, manga).unwrap();
    assert_eq!((cached("cbz"), cached("json")), (0, 0));
    assert!(!page.exists());
}

fn png_header(width: u32, height: u32) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend(width.to_be_bytes());
    png.extend(height.to_be_bytes());
    png.extend([8, 6, 0, 0, 0, 0, 0, 0, 0]);
    png
}

#[test]
fn a_page_with_too_many_pixels_is_not_given_to_the_reader() {
    let env = Env::new();
    let lib = library(&env);
    let path = env.dir.path().join("huge.cbz");
    {
        use std::io::Write;
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        zip.start_file("p1.png", options).unwrap();
        zip.write_all(&png_header(1000, 1500)).unwrap();
        zip.start_file("p2.png", options).unwrap();
        zip.write_all(&png_header(30_000, 30_000)).unwrap();
        zip.finish().unwrap();
    }
    let book = env.core.add_books(&lib, &[path]).unwrap().added[0];
    env.core.open_comic(&lib, book).unwrap();
    assert!(env.core.comic_page(&lib, book, 0).is_ok());
    let error = env.core.comic_page(&lib, book, 1).unwrap_err();
    assert!(error.message.contains("too large"), "{}", error.message);
}

#[test]
fn a_calibre_import_makes_the_reading_copy_of_a_cb7() {
    let Some(comics) = comics() else {
        return;
    };
    let env = Env::new();
    let root = env.home().join("Calibre Library");
    let mut book = ryn_fixtures::calibre::standard_books().remove(0);
    book.formats.clear();
    ryn_fixtures::calibre::write_library(
        &root,
        &ryn_fixtures::calibre::standard_columns(),
        &[book.clone()],
    );
    let folder = root.join(&book.path);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::copy(
        comics.join(NIGHT_TRAIN),
        folder.join(format!("{}.cb7", book.file_stem)),
    )
    .unwrap();
    let size = std::fs::metadata(comics.join(NIGHT_TRAIN)).unwrap().len() as i64;
    rusqlite::Connection::open(root.join("metadata.db"))
        .unwrap()
        .execute(
            "INSERT INTO data (book, format, uncompressed_size, name) VALUES (?1, 'CB7', ?2, ?3)",
            rusqlite::params![book.id, size, book.file_stem],
        )
        .unwrap();
    let lib = env.core.import_calibre(None).unwrap().library.id;
    let id = env.core.list_books(&lib, &BookQuery::default()).unwrap()[0].id;
    let detail = env.core.book(&lib, id).unwrap();
    assert_eq!(detail.row.formats, [Format::Cb7]);
    let hash = &detail.files[0].content_hash;
    let copy = env
        .paths
        .cache_root
        .join(&lib.0)
        .join("comics")
        .join(format!("{hash}.cbz"));
    assert!(copy.is_file(), "the import made the reading copy");
}

fn small_pages(pages: usize) -> Vec<u8> {
    use std::io::{Cursor, Write};
    let mut page = Cursor::new(Vec::new());
    image::RgbImage::new(4, 6)
        .write_to(&mut page, image::ImageFormat::Png)
        .unwrap();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..pages {
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(format!("{index:03}.png"), options).unwrap();
        zip.write_all(page.get_ref()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn load_spread(env: &Env, state: &mut ComicState) {
    let spread = state.lay_out((600., 800.)).unwrap();
    for index in state.pages_around(spread) {
        load_page(env, state, index);
    }
}

fn load_page(env: &Env, state: &mut ComicState, index: usize) {
    if let Some(request) = state.begin_load_page(index) {
        let page = ryn_view::comic::actions::load_page(&env.core, &request);
        state.apply_page(index, page);
    }
}

fn page_is_there(state: &ComicState, index: usize) -> bool {
    matches!(state.files.get(&index), Some(Ok(path)) if path.is_file())
}

#[test]
fn a_bookmarked_page_shows_again_after_more_pages_than_the_cache_keeps() {
    let env = Env::new();
    let lib = library(&env);
    let path = env.file("night-tram.cbz", &small_pages(80));
    let book = env.core.add_books(&lib, &[path]).unwrap().added[0];
    let mut comic = env.core.open_comic(&lib, book).unwrap();
    let marked = 2;
    comic.set_bookmarks(vec![Bookmark {
        id: "m".into(),
        position: comic.position_of(marked),
        title: None,
        text: String::new(),
        created: Timestamp(0),
    }]);
    let mut state = ComicState::for_library(lib, comic, ReaderSettings::default(), false);
    for page in 0..80 {
        state.go_to(page);
        load_spread(&env, &mut state);
        assert!(page_is_there(&state, page), "page {page}");
    }

    state.open_bookmarks();
    load_page(&env, &mut state, marked);
    assert!(page_is_there(&state, marked), "the row of the bookmark");

    state.go_to(state.bookmark_target("m").unwrap());
    load_spread(&env, &mut state);
    assert!(page_is_there(&state, marked), "the page of the bookmark");
}
