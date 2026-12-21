use super::*;

#[test]
fn the_genres_stand_in_five_families_and_other_comes_last() {
    let families: Vec<(Family, Vec<&str>)> = Family::ALL
        .into_iter()
        .map(|f| (f, f.genres().map(Genre::label).collect()))
        .collect();
    assert_eq!(
        families,
        [
            (
                Family::Fiction,
                vec![
                    "Literary fiction",
                    "Historical fiction",
                    "Mystery & thriller",
                    "Romance",
                    "Myth & legend"
                ]
            ),
            (
                Family::Speculative,
                vec!["Science fiction", "Fantasy", "Horror"]
            ),
            (Family::YoungReaders, vec!["Young adult", "Children’s"]),
            (
                Family::PoetryDramaComics,
                vec!["Poetry", "Drama", "Comics & graphic novels", "Manga"]
            ),
            (
                Family::Nonfiction,
                vec![
                    "Biography & memoir",
                    "History",
                    "Science & technology",
                    "Mind & health",
                    "Philosophy & religion",
                    "Society & politics",
                    "Business & money",
                    "Arts & culture",
                    "Travel & places",
                    "Home, food & hobbies",
                    "Reference & learning"
                ]
            ),
            (Family::Other, vec!["Other"]),
        ]
    );
    // `Genre::ALL` is the shelf order: the families do not interleave.
    let order: Vec<Family> = Genre::ALL.into_iter().map(Genre::family).collect();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(order, sorted);
}

#[test]
fn the_path_names_the_family_and_the_genre() {
    assert_eq!(
        Genre::ScienceFiction.path(),
        "Speculative › Science fiction"
    );
    assert_eq!(Genre::MythLegend.path(), "Fiction › Myth & legend");
    assert_eq!(Genre::Other.path(), "Other");
}

#[test]
fn a_genre_is_stored_by_its_id_and_its_serde_form_is_the_id() {
    for genre in Genre::ALL {
        assert_eq!(Genre::from_id(genre.id()), Some(genre));
        assert_eq!(genre.id().parse::<Genre>().unwrap(), genre);
        assert_eq!(
            serde_json::to_string(&genre).unwrap(),
            format!("\"{}\"", genre.id())
        );
    }
    assert_eq!(Genre::from_id("cookery"), None);
    assert!("cookery".parse::<Genre>().is_err());
}

#[test]
fn a_chosen_genre_wins_over_the_automatic_one() {
    let mut section = BookSection {
        automatic: Genre::ScienceFiction,
        chosen: None,
    };
    assert_eq!(section.genre(), Genre::ScienceFiction);
    assert!(!section.is_chosen());
    section.chosen = Some(Genre::Fantasy);
    assert_eq!(section.genre(), Genre::Fantasy);
    assert_eq!(section.family(), Family::Speculative);
    assert!(section.is_chosen());
    assert_eq!(BookSection::default().genre(), Genre::Other);
}

#[test]
fn a_colour_is_one_number() {
    let colour = Rgb(0x12, 0xab, 0xef);
    assert_eq!(colour.to_u32(), 0x12abef);
    assert_eq!(Rgb::from_u32(0x12abef), colour);
    assert_eq!(serde_json::to_string(&colour).unwrap(), "[18,171,239]");
}

#[test]
fn a_guest_gets_no_reading_values() {
    let book = Library3dBook {
        language: None,
        spine_ratio: None,
        id: BookId(1),
        title: "Dune".into(),
        authors: vec!["Frank Herbert".into()],
        surname: "Herbert".into(),
        series: None,
        year: Some(1965),
        pages: Some(412),
        genre: Genre::ScienceFiction,
        genre_chosen: false,
        has_cover: true,
        cover_color: Some(Rgb(1, 2, 3)),
        readable: true,
        status: Some(ReadingStatus::CurrentlyReading),
        percent_read: Some(45.0),
    };
    let guest = book.clone().without_reading();
    assert_eq!(guest.status, None);
    assert_eq!(guest.percent_read, None);
    assert_eq!(guest.title, book.title);
}

#[test]
fn the_settings_of_the_3d_library_load_from_an_empty_file() {
    let empty: Library3dSettings = serde_json::from_str("{}").unwrap();
    assert_eq!(empty, Library3dSettings::default());
    assert_eq!(empty.look_speed, DEFAULT_LOOK_SPEED);
    let mut settings = Library3dSettings {
        look_speed: 0.003,
        controls_shown: true,
        ..Library3dSettings::default()
    };
    let home = crate::LibraryId("home".into());
    assert_eq!(settings.library(&home), Library3dState::default());
    settings.set_library(
        &home,
        Library3dState {
            chosen: Some("hall".into()),
            automatic: Some("home".into()),
            shown: Some("hall".into()),
        },
    );
    let json = serde_json::to_string(&settings).unwrap();
    assert_eq!(
        json,
        r#"{"look_speed":0.003,"controls_shown":true,"libraries":{"home":{"chosen":"hall","automatic":"home","shown":"hall"}}}"#
    );
    let back: Library3dSettings = serde_json::from_str(&json).unwrap();
    assert_eq!(back, settings);
}
