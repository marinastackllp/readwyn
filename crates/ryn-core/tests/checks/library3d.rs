#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookEdit, BookId, CoverImage, Genre, LibraryId, ReadingStatus, Rgb};
use ryn_fixtures::books;
use support::{Env, record_count};

fn library(env: &Env) -> LibraryId {
    ryn_fixtures::calibre::write_standard_library(&env.paths.home.join("Calibre Library"));
    env.core.import_calibre(None).unwrap().library.id
}

fn data_folder(env: &Env, lib: &LibraryId) -> std::path::PathBuf {
    env.core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| &l.id == lib)
        .unwrap()
        .data_folder
}

fn book_titled(env: &Env, lib: &LibraryId, title: &str) -> BookId {
    env.core
        .library_3d_books(lib)
        .unwrap()
        .into_iter()
        .find(|b| b.title == title)
        .unwrap_or_else(|| panic!("no book {title}"))
        .id
}

#[test]
fn the_details_give_the_section_of_the_book() {
    let env = Env::new();
    let lib = library(&env);
    let dune = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(dune.section.automatic, Genre::ScienceFiction);
    assert_eq!(dune.section.chosen, None);
    assert_eq!(dune.section.genre().path(), "Speculative › Science fiction");
    let emma = env.core.book(&lib, BookId(3)).unwrap();
    assert_eq!(emma.section.automatic, Genre::ScienceFiction);
    let left = env.core.book(&lib, BookId(4)).unwrap();
    assert_eq!(left.section.automatic, Genre::Other);
    let edit = BookEdit {
        genres: Some(vec!["Fiction".into(), "Horror".into()]),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, BookId(1), &edit).unwrap();
    assert_eq!(
        env.core.book(&lib, BookId(1)).unwrap().section.automatic,
        Genre::Horror
    );
}

#[test]
fn the_owner_chooses_a_section_in_edit_details_and_automatic_goes_back() {
    let env = Env::new();
    let lib = library(&env);
    let folder = data_folder(&env, &lib);
    let records = record_count(&folder);
    let choose = |section: Option<Genre>| BookEdit {
        section: Some(section),
        ..BookEdit::default()
    };
    let report = env
        .core
        .edit_details(&lib, BookId(1), &choose(Some(Genre::Fantasy)))
        .unwrap();
    assert_eq!(report.changed_fields, ["section"]);
    assert_eq!(record_count(&folder), records + 1);
    let detail = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(detail.section.chosen, Some(Genre::Fantasy));
    assert_eq!(detail.section.automatic, Genre::ScienceFiction);
    assert_eq!(detail.section.genre(), Genre::Fantasy);
    let report = env
        .core
        .edit_details(&lib, BookId(1), &choose(Some(Genre::Fantasy)))
        .unwrap();
    assert!(report.changed_fields.is_empty());
    assert_eq!(record_count(&folder), records + 1);
    let shelf = env.core.library_3d_books(&lib).unwrap();
    let dune = shelf.iter().find(|b| b.id == BookId(1)).unwrap();
    assert_eq!(dune.genre, Genre::Fantasy);
    assert!(dune.genre_chosen);
    let report = env
        .core
        .edit_details(&lib, BookId(1), &choose(None))
        .unwrap();
    assert_eq!(report.changed_fields, ["section"]);
    let detail = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(detail.section.chosen, None);
    assert_eq!(detail.section.genre(), Genre::ScienceFiction);
    env.core
        .edit_details(&lib, BookId(1), &choose(Some(Genre::Poetry)))
        .unwrap();
    let core = Env::core_with(&env.paths, &env.http, &env.secrets);
    assert_eq!(
        core.book(&lib, BookId(1)).unwrap().section.chosen,
        Some(Genre::Poetry)
    );
}

#[test]
fn the_3d_library_gives_every_book_in_one_call() {
    let env = Env::new();
    let lib = library(&env);
    let shelf = env.core.library_3d_books(&lib).unwrap();
    let rows = env
        .core
        .list_books(&lib, &ryn_api::BookQuery::default())
        .unwrap();
    assert_eq!(shelf.len(), rows.len());
    let ids: Vec<u64> = shelf.iter().map(|b| b.id.0).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted);
    let dune = &shelf[0];
    assert_eq!(dune.title, "Dune");
    assert_eq!(dune.authors, ["Frank Herbert"]);
    assert_eq!(dune.surname, "Herbert");
    assert_eq!(dune.series.as_ref().unwrap().name, "Dune");
    assert_eq!(dune.series.as_ref().unwrap().index, 1.0);
    assert_eq!(dune.year, Some(1965));
    assert_eq!(dune.pages, Some(412));
    assert_eq!(dune.genre, Genre::ScienceFiction);
    assert!(!dune.genre_chosen);
    assert!(dune.has_cover);
    assert!(dune.cover_color.is_some());
    assert!(dune.readable);
    assert_eq!(dune.status, Some(ReadingStatus::Read));
    let children = shelf
        .iter()
        .find(|b| b.title == "Children of Dune")
        .unwrap();
    assert_eq!(children.status, Some(ReadingStatus::CurrentlyReading));
    assert_eq!(children.percent_read, Some(45.0));
    assert_eq!(children.series.as_ref().unwrap().index, 3.0);
    let left = shelf
        .iter()
        .find(|b| b.title == "The Left Hand of Darkness")
        .unwrap();
    assert_eq!(left.surname, "Le Guin");
    assert_eq!(left.status, Some(ReadingStatus::DidNotFinish));
    assert_eq!(left.genre, Genre::Other);
    let next = shelf.iter().find(|b| b.title == "Piranesi").unwrap();
    assert_eq!(next.status, Some(ReadingStatus::NextUp));
}

#[test]
fn the_page_count_falls_back_to_the_estimate_from_the_word_count() {
    let env = Env::new();
    let lib = library(&env);
    let edit = BookEdit {
        page_count: Some(None),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, BookId(1), &edit).unwrap();
    let dune = env.core.library_3d_books(&lib).unwrap().remove(0);
    assert_eq!(dune.pages, Some(ryn_formats::estimate_pages(186_000)));
}

#[test]
fn the_spine_colour_is_sampled_from_the_cover_once_and_kept() {
    let env = Env::new();
    let lib = library(&env);
    let book = book_titled(&env, &lib, "Emma");
    let navy = books::cover_jpeg_sized([20, 30, 80], [20, 30, 80], 400, 600);
    let edit = BookEdit {
        cover: Some(Some(CoverImage {
            bytes: navy,
            extension: "jpg".into(),
            width: 400,
            height: 600,
            origin: ryn_api::CoverOrigin::Chosen,
            replaces: None,
        })),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, book, &edit).unwrap();
    let shelf = env.core.library_3d_books(&lib).unwrap();
    let emma = shelf.iter().find(|b| b.id == book).unwrap();
    let Some(Rgb(r, g, b)) = emma.cover_color else {
        panic!("no colour: {emma:?}")
    };
    let near = |a: u8, b: u8| a.abs_diff(b) <= 3;
    assert!(near(r, 20) && near(g, 30) && near(b, 80), "{r} {g} {b}");
    let cover = env.core.book(&lib, book).unwrap().row.cover_path.unwrap();
    std::fs::rename(&cover, cover.with_extension("moved")).unwrap();
    let thumbs = env.paths.cache_root.join(&lib.0).join("covers");
    let _ = std::fs::remove_dir_all(&thumbs);
    let again = env.core.library_3d_books(&lib).unwrap();
    assert_eq!(
        again.iter().find(|b| b.id == book).unwrap().cover_color,
        Some(Rgb(r, g, b))
    );
    std::fs::rename(cover.with_extension("moved"), &cover).unwrap();
    let edit = BookEdit {
        cover: Some(None),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, book, &edit).unwrap();
    let shelf = env.core.library_3d_books(&lib).unwrap();
    let emma = shelf.iter().find(|b| b.id == book).unwrap();
    assert!(!emma.has_cover);
    assert_eq!(emma.cover_color, None);
}

#[test]
fn a_cover_that_was_away_gives_its_spine_colour_when_it_is_back() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let mut spec = books::BookSpec::new("Middlemarch", "George Eliot");
    // A cover of this size is its own grid thumbnail: the cache holds no copy of it.
    spec.cover = Some(books::cover_jpeg_sized(
        [20, 30, 80],
        [20, 30, 80],
        300,
        450,
    ));
    let file = env.file("middlemarch.epub", &books::epub(&spec));
    env.core.add_books(&lib, &[file]).unwrap();
    let colour = || env.core.library_3d_books(&lib).unwrap()[0].cover_color;

    let folder = data_folder(&env, &lib).join("blobs");
    let away = folder.with_extension("away");
    std::fs::rename(&folder, &away).unwrap();
    assert_eq!(colour(), None);
    std::fs::rename(&away, &folder).unwrap();
    let Some(Rgb(r, g, b)) = colour() else {
        panic!("no colour after the folder came back")
    };
    let near = |a: u8, b: u8| a.abs_diff(b) <= 3;
    assert!(near(r, 20) && near(g, 30) && near(b, 80), "{r} {g} {b}");
}

#[test]
fn the_settings_of_the_3d_library_are_kept_across_a_restart() {
    let mut env = Env::new();
    assert_eq!(
        env.core.library_3d_settings().unwrap(),
        ryn_api::Library3dSettings::default()
    );
    let appearance = ryn_api::Appearance {
        accent: ryn_api::Accent::Mint,
        ..ryn_api::Appearance::default()
    };
    env.core.set_appearance(appearance).unwrap();
    let mut settings = ryn_api::Library3dSettings {
        look_speed: 0.004,
        controls_shown: true,
        ..Default::default()
    };
    settings.set_library(
        &ryn_api::LibraryId("home".into()),
        ryn_api::Library3dState {
            chosen: None,
            automatic: Some("home".into()),
            shown: Some("home".into()),
        },
    );
    env.core.set_library_3d_settings(&settings).unwrap();
    env.restart();
    assert_eq!(env.core.library_3d_settings().unwrap(), settings);
    assert_eq!(env.core.appearance().unwrap(), appearance);
}
