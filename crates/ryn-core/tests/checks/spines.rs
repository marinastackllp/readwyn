use std::path::{Path, PathBuf};

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::fault::Fault;
use ryn_api::{
    BookEdit, BookId, ErrorKind, LibraryId, SPINE_IMAGE_HEIGHT, SPINE_IMAGE_WIDTH, SpineKind,
    SpineOrigin, SpineSource,
};
use ryn_fixtures::books;

fn library_with(env: &Env, files: &[PathBuf]) -> (LibraryId, Vec<BookId>) {
    let lib = env.core.create_library("Spines").unwrap().id;
    let report = env.core.add_books(&lib, files).unwrap();
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert_eq!(report.added.len(), files.len(), "{report:?}");
    (lib, report.added)
}

fn write_book(env: &Env, name: &str, spec: &books::BookSpec) -> PathBuf {
    let path = env.home().join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, books::epub(spec)).unwrap();
    path
}

fn png(width: u32, height: u32, rgb: [u8; 3]) -> Vec<u8> {
    encoded(width, height, rgb, image::ImageFormat::Png)
}

fn encoded(width: u32, height: u32, rgb: [u8; 3], format: image::ImageFormat) -> Vec<u8> {
    let image = image::RgbImage::from_pixel(width, height, image::Rgb(rgb));
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

fn spine_edit(source: Option<SpineSource>) -> BookEdit {
    BookEdit {
        spine: Some(source),
        ..BookEdit::default()
    }
}

fn image_of(bytes: &[u8]) -> (u32, u32, image::ImageFormat) {
    let format = image::guess_format(bytes).unwrap();
    let image = image::load_from_memory(bytes).unwrap();
    (image.width(), image.height(), format)
}

const SPINE_COLOR: [u8; 3] = [30, 60, 90];

fn book_with_a_spine(title: &str) -> books::BookSpec {
    let mut spec = books::BookSpec::new(title, "George Eliot");
    spec.cover = Some(books::cover_jpeg_sized(
        [20, 90, 60],
        [200, 180, 40],
        200,
        300,
    ));
    spec.images = vec![("spine.png".into(), png(60, 480, SPINE_COLOR))];
    spec
}

fn assert_color(jpeg: &[u8], color: [u8; 3]) {
    let image = image::load_from_memory(jpeg).unwrap().into_rgb8();
    let pixel = image.get_pixel(32, 256).0;
    assert!(
        pixel.iter().zip(color).all(|(a, b)| a.abs_diff(b) < 12),
        "{pixel:?} is not {color:?}"
    );
}

#[test]
fn add_books_keeps_the_spine_of_the_book_file() {
    let env = Env::new();
    let printed = write_book(&env, "printed.epub", &book_with_a_spine("Middlemarch"));
    let plain = write_book(&env, "plain.epub", &books::BookSpec::new("Plain", "Nobody"));
    let (lib, ids) = library_with(&env, &[printed, plain]);
    let printed = env.core.book(&lib, ids[0]).unwrap();
    let spine = printed.spine.expect("the spine of the book file");
    assert_eq!(spine.origin, SpineOrigin::BookFile);
    assert_eq!((spine.width, spine.height), (60, 480));
    assert_eq!(
        std::fs::read(&spine.thumb_path).unwrap(),
        png(60, 480, SPINE_COLOR)
    );
    assert!(printed.file_spine);
    let plain = env.core.book(&lib, ids[1]).unwrap();
    assert_eq!(plain.spine, None);
    assert!(!plain.file_spine);
    let shelf = env.core.library_3d_books(&lib).unwrap();
    let ratio = |id| shelf.iter().find(|b| b.id == id).unwrap().spine_ratio;
    assert_eq!(ratio(ids[0]), Some(0.125));
    assert_eq!(ratio(ids[1]), None);
}

#[test]
fn the_calibre_import_keeps_the_spine_of_an_epub() {
    let env = Env::new();
    let root = env.calibre_books(&[BookId(1), BookId(3)]);
    std::fs::write(
        root.join("Frank Herbert/Dune (1)/Dune - Frank Herbert.epub"),
        books::epub(&book_with_a_spine("Dune")),
    )
    .unwrap();
    let lib = env.core.import_calibre(None).unwrap().library.id;
    let dune = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(
        dune.spine.map(|s| (s.origin, s.width, s.height)),
        Some((SpineOrigin::BookFile, 60, 480))
    );
    let emma = env.core.book(&lib, BookId(3)).unwrap();
    assert_eq!(emma.spine, None);
}

#[test]
fn the_spine_comes_from_the_chosen_image_then_the_book_file_then_the_cover() {
    let env = Env::new();
    let book = write_book(&env, "book.epub", &book_with_a_spine("Middlemarch"));
    let bare = write_book(&env, "bare.epub", &books::BookSpec::new("Bare", "Nobody"));
    let (lib, ids) = library_with(&env, &[book, bare]);
    let (book, bare) = (ids[0], ids[1]);
    let spines = |books: &[BookId]| env.core.library_3d_spines(&lib, books).unwrap();
    let got = spines(&[bare, book]);
    assert_eq!(got.len(), 2);
    assert_eq!(got[0], None, "a book without a cover and a spine");
    let printed = got[1].clone().expect("the spine of the book file");
    assert_eq!(printed.kind, SpineKind::Printed);
    assert_eq!((printed.ink, printed.panel), (None, None));
    assert_eq!(
        image_of(&printed.image),
        (
            SPINE_IMAGE_WIDTH,
            SPINE_IMAGE_HEIGHT,
            image::ImageFormat::Jpeg
        )
    );
    assert_color(&printed.image, SPINE_COLOR);
    let report = env
        .core
        .edit_details(
            &lib,
            book,
            &spine_edit(Some(SpineSource::Pasted(png(30, 300, [200, 20, 20])))),
        )
        .unwrap();
    assert_eq!(report.changed_fields, ["spine"]);
    let detail = env.core.book(&lib, book).unwrap();
    let spine = detail.spine.unwrap();
    assert_eq!(
        (spine.origin, spine.width, spine.height),
        (SpineOrigin::Chosen, 30, 300)
    );
    let chosen = spines(&[book])[0].clone().unwrap();
    assert_eq!(chosen.kind, SpineKind::Printed);
    assert_color(&chosen.image, [200, 20, 20]);
    let shelf = env.core.library_3d_books(&lib).unwrap();
    assert_eq!(
        shelf.iter().find(|b| b.id == book).unwrap().spine_ratio,
        Some(0.1)
    );
    env.core
        .edit_details(&lib, book, &spine_edit(None))
        .unwrap();
    assert_eq!(env.core.book(&lib, book).unwrap().spine, None);
    let ground = spines(&[book])[0].clone().expect("the ground of the cover");
    assert_eq!(ground.kind, SpineKind::Ground);
    assert!(ground.ink.is_some());
    assert_eq!(
        image_of(&ground.image),
        (
            SPINE_IMAGE_WIDTH,
            SPINE_IMAGE_HEIGHT,
            image::ImageFormat::Png
        )
    );
    let shelf = env.core.library_3d_books(&lib).unwrap();
    assert_eq!(
        shelf.iter().find(|b| b.id == book).unwrap().spine_ratio,
        None
    );
    env.core
        .edit_details(&lib, book, &spine_edit(Some(SpineSource::BookFile)))
        .unwrap();
    assert_eq!(spines(&[book])[0].clone().unwrap(), printed);
    env.core
        .edit_details(
            &lib,
            book,
            &spine_edit(Some(SpineSource::Pasted(png(30, 300, [200, 20, 20])))),
        )
        .unwrap();
    env.core
        .edit_details(&lib, book, &spine_edit(Some(SpineSource::BookFile)))
        .unwrap();
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.spine.unwrap().origin, SpineOrigin::BookFile);
    let error = env
        .core
        .edit_details(&lib, bare, &spine_edit(Some(SpineSource::BookFile)))
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotFound);
    assert_eq!(spines(&[BookId(999)]), vec![None]);
}

#[test]
fn a_chosen_tiff_spine_becomes_a_png_and_a_jpeg_keeps_its_bytes() {
    let env = Env::new();
    let book = write_book(&env, "book.epub", &book_with_a_spine("Middlemarch"));
    let (lib, ids) = library_with(&env, &[book]);
    let tiff = encoded(20, 200, [10, 120, 40], image::ImageFormat::Tiff);
    let preview = env
        .core
        .spine_image(&lib, ids[0], &SpineSource::Pasted(tiff.clone()))
        .unwrap();
    assert_eq!(preview.extension, "png");
    assert_eq!((preview.width, preview.height), (20, 200));
    assert_eq!(preview.origin, SpineOrigin::Chosen);
    assert_eq!(image_of(&preview.bytes).2, image::ImageFormat::Png);
    let jpeg = encoded(20, 200, [10, 120, 40], image::ImageFormat::Jpeg);
    let file = env.home().join("spine.jpg");
    std::fs::write(&file, &jpeg).unwrap();
    let preview = env
        .core
        .spine_image(&lib, ids[0], &SpineSource::File(file.clone()))
        .unwrap();
    assert_eq!(
        (preview.bytes.as_slice(), preview.extension.as_str()),
        (jpeg.as_slice(), "jpg")
    );
    env.core
        .edit_details(&lib, ids[0], &spine_edit(Some(SpineSource::File(file))))
        .unwrap();
    let spine = env.core.book(&lib, ids[0]).unwrap().spine.unwrap();
    assert_eq!(std::fs::read(&spine.thumb_path).unwrap(), jpeg);
    let preview = env
        .core
        .spine_image(&lib, ids[0], &SpineSource::BookFile)
        .unwrap();
    assert_eq!(
        (preview.origin, preview.width, preview.height),
        (SpineOrigin::BookFile, 60, 480)
    );
    let error = env
        .core
        .spine_image(&lib, ids[0], &SpineSource::Pasted(b"not an image".to_vec()))
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
}

#[test]
fn the_spine_images_are_kept_and_made_again_after_the_folder_is_deleted() {
    let env = Env::new();
    let files = ["Middlemarch", "Romola"]
        .map(|title| write_book(&env, &format!("{title}.epub"), &book_with_a_spine(title)));
    let (lib, ids) = library_with(&env, &files);
    env.core
        .edit_details(&lib, ids[1], &spine_edit(None))
        .unwrap();
    let first = env.core.library_3d_spines(&lib, &ids).unwrap();
    assert_eq!(first[0].as_ref().unwrap().kind, SpineKind::Printed);
    assert_eq!(first[1].as_ref().unwrap().kind, SpineKind::Ground);
    let folder = env.paths.cache_root.join("spines").join("64x512");
    let names = |folder: &Path| {
        let mut names: Vec<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };
    let kept = names(&folder);
    assert_eq!(kept.len(), 2, "{kept:?}");
    assert!(kept.iter().any(|n| n.ends_with(".jpg")), "{kept:?}");
    assert!(kept.iter().any(|n| n.ends_with(".png")), "{kept:?}");
    assert_eq!(env.core.library_3d_spines(&lib, &ids).unwrap(), first);
    std::fs::remove_dir_all(env.paths.cache_root.join("spines")).unwrap();
    assert_eq!(env.core.library_3d_spines(&lib, &ids).unwrap(), first);
    assert_eq!(names(&folder), kept);
}

#[test]
fn a_merge_keeps_the_spine_of_a_merged_book() {
    let env = Env::new();
    let plain = write_book(&env, "plain.epub", &books::BookSpec::new("Plain", "Nobody"));
    let other = write_book(&env, "other.epub", &book_with_a_spine("Middlemarch"));
    let (lib, ids) = library_with(&env, &[plain, other]);
    let (kept, other) = (ids[0], ids[1]);
    env.core
        .edit_details(
            &lib,
            other,
            &spine_edit(Some(SpineSource::Pasted(png(30, 300, [10, 10, 200])))),
        )
        .unwrap();
    let before = env.core.book(&lib, other).unwrap().spine.unwrap();
    env.core
        .merge_duplicates(
            &lib,
            &ryn_api::health::BookMerge {
                keep: kept,
                others: vec![other],
                files: Vec::new(),
                progress: None,
            },
        )
        .unwrap();
    assert_eq!(env.core.book(&lib, kept).unwrap().spine, Some(before));
}

fn library_with_a_spine_in_the_book_file(env: &Env) -> (LibraryId, BookId, PathBuf) {
    let file = write_book(env, "book.epub", &book_with_a_spine("Middlemarch"));
    let (lib, ids) = library_with(env, &[file]);
    let folder = env.core.libraries().unwrap()[0].data_folder.clone();
    (lib, ids[0], folder)
}

#[test]
fn a_book_file_that_was_away_still_offers_its_spine_when_it_is_back() {
    let env = Env::new();
    let (lib, book, folder) = library_with_a_spine_in_the_book_file(&env);
    let offered = || env.core.book(&lib, book).unwrap().file_spine;
    let folder = folder.join("blobs");
    let away = folder.with_extension("away");
    std::fs::rename(&folder, &away).unwrap();
    assert!(!offered());
    std::fs::rename(&away, &folder).unwrap();
    assert!(offered());
}

#[test]
fn a_book_file_that_does_not_read_gives_the_fault_and_not_a_missing_spine() {
    let env = Env::new();
    let (lib, book, folder) = library_with_a_spine_in_the_book_file(&env);
    let spine = || env.core.spine_image(&lib, book, &SpineSource::BookFile);
    assert_eq!(spine().unwrap().origin, SpineOrigin::BookFile);

    let away = folder.with_extension("away");
    env.move_folder(&folder, &away);
    assert_eq!(spine().unwrap_err().message, Fault::FolderGone.message());
    std::fs::rename(&away, &folder).unwrap();

    for file in env.core.book(&lib, book).unwrap().files {
        std::fs::remove_file(file.path).unwrap();
    }
    assert_eq!(spine().unwrap_err().message, Fault::FileGone.message());
}

#[test]
fn a_call_for_too_many_spines_is_refused() {
    let env = Env::new();
    let lib = env.core.create_library("Spines").unwrap().id;
    let books: Vec<BookId> = (1..=1_000).map(BookId).collect();
    let error = env.core.library_3d_spines(&lib, &books).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
}

#[test]
fn the_cover_of_a_book_that_the_user_takes_out_is_the_book_screen_thumbnail() {
    let env = Env::new();
    let mut large = books::BookSpec::new("Large", "Somebody");
    large.cover = Some(books::cover_jpeg_sized(
        [200, 30, 30],
        [60, 10, 10],
        880,
        1320,
    ));
    let bare = books::BookSpec::new("Bare", "Nobody");
    let files = [
        write_book(&env, "large.epub", &large),
        write_book(&env, "bare.epub", &bare),
    ];
    let (lib, ids) = library_with(&env, &files);
    let bytes = env
        .core
        .library_3d_cover(&lib, ids[0])
        .unwrap()
        .expect("a cover");
    assert_eq!(image_of(&bytes), (580, 870, image::ImageFormat::Jpeg));
    let thumb = env.core.book(&lib, ids[0]).unwrap().row.thumb_path.unwrap();
    assert_eq!(std::fs::read(thumb).unwrap(), bytes);
    std::fs::remove_dir_all(env.paths.cache_root.join(&lib.0).join("covers")).unwrap();
    assert_eq!(
        env.core.library_3d_cover(&lib, ids[0]).unwrap(),
        Some(bytes)
    );
    assert_eq!(env.core.library_3d_cover(&lib, ids[1]).unwrap(), None);
}
