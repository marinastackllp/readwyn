#[path = "../support/mod.rs"]
mod support;

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::fault::Fault;
use ryn_api::{
    BookEdit, BookId, ErrorKind, LibraryId, SPINE_IMAGE_HEIGHT, SPINE_IMAGE_WIDTH, SpineKind,
    SpineOrigin, SpineSource,
};
use ryn_fixtures::books;
use support::Env;

fn tom_sawyer() -> Option<PathBuf> {
    ryn_test_rules::private::file("corpus/epub2.0/the-adventures-of-tom-sawyer-pg74wb20090325.epub")
}

fn alice() -> Option<PathBuf> {
    ryn_test_rules::private::file(
        "corpus/source-epubs/alices-adventures-in-wonderland-rackham-pg28885.epub",
    )
}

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

#[test]
fn add_books_keeps_the_spine_of_the_book_file() {
    let Some(tom_sawyer) = tom_sawyer() else {
        return;
    };
    let Some(alice) = alice() else {
        return;
    };
    let env = Env::new();
    let plain = write_book(&env, "plain.epub", &books::showcase("Plain", "Nobody"));
    let (lib, ids) = library_with(&env, &[tom_sawyer, alice, plain]);
    let tom = env.core.book(&lib, ids[0]).unwrap();
    let spine = tom.spine.expect("the spine of Tom Sawyer");
    assert_eq!(spine.origin, SpineOrigin::BookFile);
    assert_eq!((spine.width, spine.height), (95, 480));
    assert!(spine.thumb_path.is_file(), "{spine:?}");
    assert!(tom.file_spine);
    let alice = env.core.book(&lib, ids[1]).unwrap();
    let spine = alice.spine.expect("the spine of Alice");
    assert_eq!((spine.width, spine.height), (65, 500));
    let plain = env.core.book(&lib, ids[2]).unwrap();
    assert_eq!(plain.spine, None);
    assert!(!plain.file_spine);
    let shelf = env.core.library_3d_books(&lib).unwrap();
    let tom = shelf.iter().find(|b| b.id == ids[0]).unwrap();
    assert_eq!(tom.spine_ratio, Some(95.0 / 480.0));
    assert_eq!(tom.language.as_deref(), Some("eng"));
    let plain = shelf.iter().find(|b| b.id == ids[2]).unwrap();
    assert_eq!(plain.spine_ratio, None);
}

#[test]
fn the_review_of_add_books_keeps_the_spine_of_a_new_book() {
    let Some(tom_sawyer) = tom_sawyer() else {
        return;
    };
    let env = Env::new();
    let (lib, _) = library_with(&env, std::slice::from_ref(&tom_sawyer));
    let copy = env.home().join("tom-again.epub");
    let mut source = zip::ZipArchive::new(std::fs::File::open(&tom_sawyer).unwrap()).unwrap();
    let mut out = zip::ZipWriter::new(std::fs::File::create(&copy).unwrap());
    for index in 0..source.len() {
        let mut entry = source.by_index(index).unwrap();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        out.start_file(entry.name(), zip::write::SimpleFileOptions::default())
            .unwrap();
        out.write_all(&bytes).unwrap();
    }
    out.start_file("extra.txt", zip::write::SimpleFileOptions::default())
        .unwrap();
    out.write_all(b"another copy").unwrap();
    out.finish().unwrap();
    let report = env
        .core
        .add_books(&lib, std::slice::from_ref(&copy))
        .unwrap();
    assert_eq!(report.review.len(), 1, "{report:?}");
    let report = env
        .core
        .add_reviewed(
            &lib,
            &[ryn_api::health::AddChoice {
                path: copy,
                action: ryn_api::health::AddAction::NewBook,
            }],
        )
        .unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    let book = env.core.book(&lib, report.added[0]).unwrap();
    assert_eq!(
        book.spine.map(|s| (s.origin, s.width, s.height)),
        Some((SpineOrigin::BookFile, 95, 480))
    );
}

#[test]
fn the_calibre_import_keeps_the_spine_of_an_epub() {
    let Some(tom_sawyer) = tom_sawyer() else {
        return;
    };
    let env = Env::new();
    let root = env.calibre_library();
    std::fs::copy(
        tom_sawyer,
        root.join("Frank Herbert/Dune (1)/Dune - Frank Herbert.epub"),
    )
    .unwrap();
    let lib = env.core.import_calibre(None).unwrap().library.id;
    let dune = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(
        dune.spine.map(|s| (s.origin, s.width, s.height)),
        Some((SpineOrigin::BookFile, 95, 480))
    );
    let emma = env.core.book(&lib, BookId(3)).unwrap();
    assert_eq!(emma.spine, None);
}

#[test]
fn the_spine_comes_from_the_chosen_image_then_the_book_file_then_the_cover() {
    let Some(tom_sawyer) = tom_sawyer() else {
        return;
    };
    let env = Env::new();
    let mut bare_spec = books::showcase("Bare", "Nobody");
    bare_spec.cover = None;
    let bare = write_book(&env, "bare.epub", &bare_spec);
    let (lib, ids) = library_with(&env, &[tom_sawyer, bare]);
    let (tom, bare) = (ids[0], ids[1]);
    let spines = |books: &[BookId]| env.core.library_3d_spines(&lib, books).unwrap();
    let got = spines(&[bare, tom]);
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
    let report = env
        .core
        .edit_details(
            &lib,
            tom,
            &spine_edit(Some(SpineSource::Pasted(png(30, 300, [200, 20, 20])))),
        )
        .unwrap();
    assert_eq!(report.changed_fields, ["spine"]);
    let detail = env.core.book(&lib, tom).unwrap();
    let spine = detail.spine.unwrap();
    assert_eq!(
        (spine.origin, spine.width, spine.height),
        (SpineOrigin::Chosen, 30, 300)
    );
    let chosen = spines(&[tom])[0].clone().unwrap();
    assert_eq!(chosen.kind, SpineKind::Printed);
    let red = image::load_from_memory(&chosen.image).unwrap().into_rgb8();
    let pixel = red.get_pixel(32, 256).0;
    assert!(pixel[0] > 150 && pixel[1] < 80, "{pixel:?}");
    let shelf = env.core.library_3d_books(&lib).unwrap();
    assert_eq!(
        shelf.iter().find(|b| b.id == tom).unwrap().spine_ratio,
        Some(0.1)
    );
    env.core.edit_details(&lib, tom, &spine_edit(None)).unwrap();
    assert_eq!(env.core.book(&lib, tom).unwrap().spine, None);
    let ground = spines(&[tom])[0].clone().expect("the ground of the cover");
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
        shelf.iter().find(|b| b.id == tom).unwrap().spine_ratio,
        None
    );
    env.core
        .edit_details(&lib, tom, &spine_edit(Some(SpineSource::BookFile)))
        .unwrap();
    assert_eq!(spines(&[tom])[0].clone().unwrap(), printed);
    env.core
        .edit_details(
            &lib,
            tom,
            &spine_edit(Some(SpineSource::Pasted(png(30, 300, [200, 20, 20])))),
        )
        .unwrap();
    env.core
        .edit_details(&lib, tom, &spine_edit(Some(SpineSource::BookFile)))
        .unwrap();
    let detail = env.core.book(&lib, tom).unwrap();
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
    let Some(tom_sawyer) = tom_sawyer() else {
        return;
    };
    let env = Env::new();
    let (lib, ids) = library_with(&env, &[tom_sawyer]);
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
        (SpineOrigin::BookFile, 95, 480)
    );
    let error = env
        .core
        .spine_image(&lib, ids[0], &SpineSource::Pasted(b"not an image".to_vec()))
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
}

#[test]
fn the_spine_images_are_kept_and_made_again_after_the_folder_is_deleted() {
    let Some(tom_sawyer) = tom_sawyer() else {
        return;
    };
    let Some(alice) = alice() else {
        return;
    };
    let env = Env::new();
    let (lib, ids) = library_with(&env, &[tom_sawyer, alice]);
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
    let Some(tom_sawyer) = tom_sawyer() else {
        return;
    };
    let env = Env::new();
    let plain = write_book(&env, "plain.epub", &books::showcase("Plain", "Nobody"));
    let (lib, ids) = library_with(&env, &[plain, tom_sawyer]);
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
            },
        )
        .unwrap();
    assert_eq!(env.core.book(&lib, kept).unwrap().spine, Some(before));
}

fn library_with_a_spine_in_the_book_file(env: &Env) -> (LibraryId, BookId, PathBuf) {
    let mut spec = books::BookSpec::new("Middlemarch", "George Eliot");
    spec.images = vec![("spine.png".into(), png(60, 480, [30, 60, 90]))];
    let file = write_book(env, "middlemarch.epub", &spec);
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
    // Windows renames no folder with an open file in it.
    if cfg!(windows) {
        env.core.close_all();
    }
    std::fs::rename(&folder, &away).unwrap();
    assert_eq!(spine().unwrap_err().message, Fault::FolderGone.message());
    std::fs::rename(&away, &folder).unwrap();

    for file in env.core.book(&lib, book).unwrap().files {
        std::fs::remove_file(file.path).unwrap();
    }
    assert_eq!(spine().unwrap_err().message, Fault::FileGone.message());
}

#[test]
fn a_call_for_too_many_spines_is_refused() {
    let Some(tom_sawyer) = tom_sawyer() else {
        return;
    };
    let env = Env::new();
    let (lib, _) = library_with(&env, &[tom_sawyer]);
    let books: Vec<BookId> = (1..=1_000).map(BookId).collect();
    let error = env.core.library_3d_spines(&lib, &books).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
}

#[test]
fn the_cover_of_a_book_that_the_user_takes_out_is_the_book_screen_thumbnail() {
    let env = Env::new();
    let mut large = books::showcase("Large", "Somebody");
    large.cover = Some(books::cover_jpeg_sized(
        [200, 30, 30],
        [60, 10, 10],
        1400,
        2100,
    ));
    let mut bare = books::showcase("Bare", "Nobody");
    bare.cover = None;
    bare.chapters = vec![books::paragraphs(20, 20, "plain")];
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

#[test]
#[ignore = "on request, a measurement in a release build: it checks nothing"]
fn the_time_to_make_one_spine_image() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("cover.jpg");
    let mut picture = image::RgbImage::new(320, 480);
    for (x, y, pixel) in picture.enumerate_pixels_mut() {
        let v = ((x * 7 + y * 13) % 255) as u8;
        *pixel = image::Rgb([v, 255 - v, (x as u8).wrapping_mul(3)]);
    }
    picture.save(&cover).unwrap();
    let Some(scan) = tom_sawyer() else {
        return;
    };
    let spine = dir.path().join("spine.jpg");
    std::fs::write(
        &spine,
        ryn_formats::read_spine(&scan, ryn_api::Format::Epub)
            .unwrap()
            .unwrap()
            .bytes,
    )
    .unwrap();
    let runs = 50;
    let time = |f: &dyn Fn()| {
        f();
        let started = std::time::Instant::now();
        for _ in 0..runs {
            f();
        }
        started.elapsed() / runs
    };
    let ground = time(&|| {
        ryn_core::spines::ground_image(&cover).unwrap();
    });
    let printed = time(&|| {
        ryn_core::spines::printed_image(&spine).unwrap();
    });
    println!("one ground image (S1, from a grid thumbnail): {ground:?}");
    println!("one image from a stored spine: {printed:?}");
    let (png, _, _) = ryn_core::spines::ground_image(&cover).unwrap();
    let jpeg = ryn_core::spines::printed_image(&spine).unwrap();
    println!(
        "sizes: ground {} bytes, printed {} bytes",
        png.len(),
        jpeg.len()
    );
}
