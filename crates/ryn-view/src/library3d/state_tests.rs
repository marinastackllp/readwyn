use super::*;
use ryn_api::{BookId, Rgb, SeriesRef};
use ryn_library3d::layout::BayName;
use ryn_library3d::order::shelf_order;
use ryn_library3d::search::SearchIndex;

#[test]
fn the_opening_waits_for_the_light_but_not_long() {
    use std::time::Duration;
    let ms = Duration::from_millis;
    assert!(!opening_ends(0, true, None));
    assert!(!opening_ends(1, true, Some(ms(5))));
    assert!(opening_ends(2, true, Some(ms(5))));
    assert!(!opening_ends(30, false, Some(ms(600))));
    assert!(!opening_ends(80, false, Some(OPENING_WAIT - ms(1))));
    assert!(opening_ends(90, false, Some(OPENING_WAIT)));
    // With the layout (0.1 s for 10,000 books) the opening stays under 2 s.
    assert!(OPENING_WAIT <= ms(1500));
}

fn book(id: u64, title: &str, author: &str) -> Library3dBook {
    Library3dBook {
        language: None,
        spine_ratio: None,
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        surname: author.rsplit(' ').next().unwrap().into(),
        series: None,
        year: Some(1989),
        pages: Some(333),
        genre: Genre::LiteraryFiction,
        genre_chosen: false,
        has_cover: true,
        cover_color: Some(Rgb(1, 2, 3)),
        readable: true,
        status: Some(ReadingStatus::ToRead),
        percent_read: None,
    }
}

/// The words of the keys, as the boards give them: the card of the controls
/// (`Library3d.dc.html`) and Settings › 3D library (`Settings3d.dc.html`).
#[test]
fn the_keys_are_worded_as_the_boards_word_them() {
    assert_eq!(
        controls_note(),
        "The arrow keys go from book to book and from shelf to shelf, Page Up and Page Down from room to room, and L says where you are. Shift walks faster, Space jumps, C crouches, V stands on tiptoe, and Esc frees the pointer."
    );
    assert_eq!(
        settings_moving(),
        "W A S D walk, Shift walks faster, and Space jumps. The arrow keys go from book to book and from shelf to shelf, and Page Up and Page Down from room to room. C crouches to the low shelves and V stands on tiptoe for the high ones, until you walk."
    );
}

#[test]
fn the_entry_is_off_without_books() {
    assert!(!can_enter(0));
    assert_eq!(entry_tip(0, "⇧⌘L"), "Add books to fill your library");
    assert!(can_enter(1));
    assert_eq!(
        entry_tip(22, "⇧⌘L"),
        "Enter the 3D library: walk among your shelves · ⇧⌘L"
    );
    assert_eq!(
        entry_tip(22, "Ctrl+Shift+L"),
        "Enter the 3D library: walk among your shelves · Ctrl+Shift+L"
    );
    assert_eq!(enter_name(), "Enter the 3D library");
}

#[test]
fn the_top_bar_names_the_tier_and_counts_the_books() {
    assert_eq!(Tier::Hall.label(), "Grand hall");
    assert_eq!(book_count(10_000), "10,000 books");
    assert_eq!(book_count(1_206), "1,206 books");
    assert_eq!(book_count(1), "1 book");
}

#[test]
fn the_first_visit_shows_the_controls_and_a_change_of_tier_shows_its_card_first() {
    let first = visit(150, &Library3dState::default());
    assert_eq!(first.tier, Tier::Nook);
    assert_eq!(first.change, None);
    assert_eq!(cards(false, first.change, 150), vec![Card::Controls]);
    assert_eq!(cards(true, first.change, 150), vec![]);
    let grown = visit(260, &first.stored);
    assert_eq!(grown.tier, Tier::Home);
    assert_eq!(
        cards(true, grown.change, 260),
        vec![Card::Tier {
            count: "260 books".into(),
            message: "Your library has outgrown the reading nook. Welcome to your home library."
                .into()
        }]
    );
    assert_eq!(
        cards(false, grown.change, 260).last(),
        Some(&Card::Controls)
    );
    assert_eq!(visit(262, &grown.stored).change, None);
    let gallery = visit(1_300, &Library3dState::default());
    assert_eq!(visit(1_150, &gallery.stored).tier, Tier::Gallery);
}

#[test]
fn a_chosen_tier_shows_if_it_is_larger_and_settings_word_it() {
    let kids = Library3dState {
        chosen: Some("home".into()),
        ..Library3dState::default()
    };
    assert_eq!(visit(58, &kids).tier, Tier::Home);
    assert_eq!(tier_button(&kids, 58), "Home library");
    assert_eq!(
        tier_line(&kids, 58),
        "58 books · Automatic gives the reading nook"
    );
    let home = Library3dState::default();
    assert_eq!(tier_button(&home, 412), "Automatic · Home library");
    assert_eq!(tier_line(&home, 412), "412 books");
    assert_eq!(
        tier_menu(&home, 412),
        vec![
            (None, "Automatic · Home library".into()),
            (Some(Tier::Gallery), "Gallery library".into()),
            (Some(Tier::Hall), "Grand hall".into()),
        ]
    );
    // A chosen tier that the library outgrew shows as Automatic.
    let small = Library3dState {
        chosen: Some("nook".into()),
        ..Library3dState::default()
    };
    assert_eq!(tier_button(&small, 412), "Automatic · Home library");
}

#[test]
fn the_panel_shows_the_reading_values_only_where_the_mac_saves_them() {
    let mut b = book(1, "What the Thread Knew", "Louise Gupta");
    b.series = Some(SeriesRef {
        name: "The Weaver’s Rooms".into(),
        index: 2.0,
    });
    b.year = Some(1959);
    b.pages = Some(504);
    b.status = Some(ReadingStatus::CurrentlyReading);
    b.percent_read = Some(34.0);
    let admin = panel(&b, Genre::LiteraryFiction, Level::Admin);
    assert_eq!(admin.kicker, "Fiction › Literary fiction");
    assert_eq!(admin.authors.as_deref(), Some("Louise Gupta"));
    assert_eq!(
        admin.rows,
        vec![
            ("Series", "The Weaver’s Rooms · 2".into()),
            ("Year", "1959".into()),
            ("Pages", "504".into()),
            ("Status", "Reading · 34%".into()),
        ]
    );
    assert_eq!(admin.progress, Some(0.34));
    assert_eq!(admin.primary, PrimaryAction::ContinueReading);
    assert_eq!(panel(&b, Genre::LiteraryFiction, Level::Reading), admin);
    // A Guest Mac gets no reading values from the backend, and reads privately.
    let guest_book = b.clone().without_reading();
    let guest = panel(&guest_book, Genre::LiteraryFiction, Level::Guest);
    assert_eq!(guest.rows.len(), 3);
    assert_eq!(guest.progress, None);
    assert_eq!(guest.primary, PrimaryAction::ReadPrivately);
    let to_read = book(2, "A Winter in Ostrava Road", "Ingrid Greer");
    let p = panel(&to_read, Genre::LiteraryFiction, Level::Admin);
    assert_eq!(p.rows.last(), Some(&("Status", "To read".to_owned())));
    assert_eq!(p.primary, PrimaryAction::Read);
    let mut pdf = to_read.clone();
    pdf.readable = false;
    assert_eq!(
        panel(&pdf, Genre::LiteraryFiction, Level::Admin).primary,
        PrimaryAction::Open
    );
}

#[test]
fn the_search_lists_the_matches_with_their_section_and_highlight() {
    let mut books = vec![
        book(1, "A Winter in Ostrava Road", "Ingrid Greer"),
        book(2, "The Glass Orchard", "Kasia Ostrowska"),
        book(3, "Night Trains", "Tomas Vik"),
        book(4, "Gardens", "Ann Lee"),
    ];
    books[2].series = Some(SeriesRef {
        name: "The Ostrava Cycle".into(),
        index: 1.0,
    });
    books[1].genre = Genre::Fantasy;
    let order = shelf_order(&books);
    let index = SearchIndex::new(&books, &order);
    let results = index.search(&books, "ostr");
    assert_eq!(matches_text(&results), "3 books");
    let rows = search_rows(&results, &books);
    assert_eq!(rows.len(), 3);
    let winter = rows
        .iter()
        .find(|r| r.title.starts_with("A Winter"))
        .unwrap();
    assert_eq!(winter.sub, "Ingrid Greer");
    assert_eq!(winter.section, "Fiction › Literary fiction");
    assert_eq!(winter.highlight, Some((Line::Title, 12..16)));
    let glass = rows
        .iter()
        .find(|r| r.title == "The Glass Orchard")
        .unwrap();
    assert_eq!(glass.section, "Speculative › Fantasy");
    assert_eq!(glass.highlight, Some((Line::Sub, 6..10)));
    let night = rows.iter().find(|r| r.title == "Night Trains").unwrap();
    assert_eq!(night.sub, "Tomas Vik · The Ostrava Cycle, 1");
    assert_eq!(night.highlight, Some((Line::Sub, 17..21)));
    assert_eq!(&night.sub[17..21], "Ostr");
    let slot = order.iter().position(|s| s.book == 2).unwrap();
    assert_eq!(night.slot, slot);
}

#[test]
fn the_look_speed_slider_is_on_a_log_scale_with_the_default_near_the_middle() {
    let middle = look_speed_share(ryn_api::DEFAULT_LOOK_SPEED);
    assert!((0.45..0.55).contains(&middle), "{middle}");
    for share in [0.0, 0.25, 0.5, 1.0] {
        assert!((look_speed_share(look_speed_at(share)) - share).abs() < 1e-5);
    }
    assert_eq!(look_speed_share(1.0), 1.0);
}

#[test]
fn the_progress_shows_under_the_status_row() {
    let mut b = book(1, "The Quiet Orchard", "Louise Gupta");
    b.status = Some(ReadingStatus::CurrentlyReading);
    b.percent_read = Some(34.0);
    let admin = panel(&b, Genre::LiteraryFiction, Level::Admin);
    assert_eq!(admin.progress_row, Some(2));
    assert_eq!(admin.rows[2].0, "Status");
    let guest_book = b.without_reading();
    let guest = panel(&guest_book, Genre::LiteraryFiction, Level::Guest);
    assert_eq!(guest.progress_row, None);
}

#[test]
fn the_main_button_opens_another_app_or_the_reader() {
    assert_eq!(read_opens(PrimaryAction::Open), ReadOpens::OtherApp);
    assert_eq!(
        read_opens(PrimaryAction::ReadPrivately),
        ReadOpens::Reader { private: true }
    );
    for action in [
        PrimaryAction::Read,
        PrimaryAction::ContinueReading,
        PrimaryAction::ReadAgain,
    ] {
        assert_eq!(read_opens(action), ReadOpens::Reader { private: false });
    }
}

fn location(place: Option<(PlaceKind, usize)>, bay: Option<BayName>, families: bool) -> Location {
    Location {
        section: Genre::ScienceFiction,
        families,
        place,
        bay,
        shelf: 3,
        book: 12,
        of: 40,
    }
}

/// The caption of the shelf navigation (`Library3dKeyboard.dc.html`) and the words that a
/// screen reader speaks.
#[test]
fn the_place_line_names_the_room_the_bay_the_shelf_and_the_book() {
    let b = book(1, "The Letter’s Garden", "Ulrich Kestrel");
    let bay = |index| {
        Some(BayName {
            index,
            upper: false,
        })
    };
    let hall = location(Some((PlaceKind::Room, 3)), bay(2), false);
    let line = place_line(&hall, &b);
    assert_eq!(
        line.place,
        "Room 3 · Science fiction · bay C · shelf 3 · book 12 of 40"
    );
    assert_eq!(line.title, "The Letter’s Garden");
    assert_eq!(line.by.as_deref(), Some(", by Ulrich Kestrel"));
    assert_eq!(
        spoken_place(&hall, &b, None),
        "Room 3, Science fiction, bay C, shelf 3, book 12 of 40: The Letter’s Garden, by Ulrich Kestrel"
    );
    let run = location(Some((PlaceKind::Run, 4)), bay(1), false);
    assert_eq!(
        place_line(&run, &b).place,
        "Run 4 · Science fiction · bay B · shelf 3 · book 12 of 40"
    );
    let home = location(None, bay(0), true);
    assert_eq!(
        place_line(&home, &b).place,
        "Speculative · bay A · shelf 3 · book 12 of 40"
    );
    let upper = location(
        None,
        Some(BayName {
            index: 5,
            upper: true,
        }),
        true,
    );
    assert_eq!(
        place_line(&upper, &b).place,
        "Speculative · upper bay F · shelf 3 · book 12 of 40"
    );
    let nook = location(None, None, true);
    assert_eq!(
        place_line(&nook, &b).place,
        "Speculative · shelf 3 · book 12 of 40"
    );
    let mut anonymous = b.clone();
    anonymous.authors.clear();
    assert_eq!(place_line(&nook, &anonymous).by, None);
    assert_eq!(
        spoken_place(&nook, &anonymous, None),
        "Speculative, shelf 3, book 12 of 40: The Letter’s Garden"
    );
}

#[test]
fn an_edge_is_said_before_the_place() {
    let b = book(1, "Dune", "Frank Herbert");
    let hall = location(
        Some((PlaceKind::Room, 3)),
        Some(BayName {
            index: 0,
            upper: false,
        }),
        false,
    );
    assert_eq!(edge_note(Edge::Crossed, &hall), None);
    assert_eq!(edge_note(Edge::Door, &hall), None);
    assert_eq!(edge_note(Edge::Top, &hall), Some("Top shelf."));
    assert_eq!(edge_note(Edge::Bottom, &hall), Some("Bottom shelf."));
    assert_eq!(edge_note(Edge::RowEnd, &hall), Some("End of the room."));
    assert_eq!(edge_note(Edge::FirstPlace, &hall), Some("First room."));
    assert_eq!(edge_note(Edge::LastPlace, &hall), Some("Last room."));
    let run = location(Some((PlaceKind::Run, 1)), None, false);
    assert_eq!(edge_note(Edge::RowEnd, &run), Some("End of the run."));
    assert_eq!(edge_note(Edge::LastPlace, &run), Some("Last run."));
    let nook = location(None, None, true);
    assert_eq!(edge_note(Edge::RowEnd, &nook), Some("End of the shelf."));
    assert_eq!(
        edge_note(Edge::OneRoom, &nook),
        Some("This library has one room.")
    );
    assert_eq!(
        spoken_place(&hall, &b, edge_note(Edge::Top, &hall)),
        "Top shelf. Room 3, Science fiction, bay A, shelf 3, book 12 of 40: Dune, by Frank Herbert"
    );
}

#[test]
fn an_arrival_at_a_place_names_it_and_its_genres() {
    assert_eq!(
        place_arrival(PlaceKind::Room, 3, &[Genre::ScienceFiction, Genre::Fantasy]),
        "Room 3: Science fiction, Fantasy"
    );
    assert_eq!(
        place_arrival(PlaceKind::Run, 2, &[Genre::History]),
        "Run 2: History"
    );
    assert_eq!(
        place_arrival(PlaceKind::ReadingRoom, 12, &[]),
        "Room 12: Reading room"
    );
}

/// The key that takes out a book is "Return" on a Mac and "Enter" on Windows and Linux, as
/// the keyboard and the window "Keyboard shortcuts" name it.
#[test]
fn the_caption_shows_the_keys_of_the_board() {
    let take_out = if ryn_api::system::MAC {
        "Return"
    } else {
        "Enter"
    };
    assert_eq!(
        walk_keys(),
        [
            (vec!["←", "→"], "book"),
            (vec!["↑", "↓"], "shelf"),
            (vec![take_out], "take out"),
            (vec!["L"], "where am I"),
            (vec!["Esc"], "library"),
        ]
    );
    assert_eq!(
        entered(Tier::Hall, 10_000),
        "3D library, Grand hall, 10,000 books. The arrow keys go from book to book and from shelf to shelf. L says where you are. Escape goes back to the library."
    );
}

/// A screen reader hears the card, so that the first Escape does not close a card that
/// nothing said. The entry button says what it opens, so that it does not read as a step
/// that the reader already took (`docs/ui/accessibility.md`, "The robots").
#[test]
fn a_screen_reader_hears_the_card_and_what_the_entry_button_opens() {
    assert_eq!(
        entered_with_card(Tier::Nook, 43),
        "3D library, Reading nook, 43 books. A card shows over the library: Return or Escape closes it. Then the arrow keys go from book to book and from shelf to shelf, and Escape goes back to the library."
    );
    assert_eq!(
        card_closed(),
        "The card is closed. Escape goes back to the library."
    );
    assert!(enter_description().contains("3D library"));
}

fn pose(x: f64, yaw: f64) -> ryn_library3d::movement::Pose {
    ryn_library3d::movement::Pose {
        eye: ryn_library3d::movement::Vec3::new(x, 1.6, 2.0),
        yaw,
        pitch: 0.0,
    }
}

#[test]
fn a_scene_where_nothing_moves_draws_no_new_frame() {
    assert!(!Motion::default().draws_next_frame());
}

#[test]
fn each_motion_draws_the_next_frame() {
    let each = [
        Motion {
            opening: true,
            ..Motion::default()
        },
        Motion {
            renderer: true,
            ..Motion::default()
        },
        Motion {
            animation: true,
            ..Motion::default()
        },
        Motion {
            keys: true,
            ..Motion::default()
        },
        Motion {
            camera: true,
            ..Motion::default()
        },
        Motion {
            run: true,
            ..Motion::default()
        },
    ];
    for motion in each {
        assert!(motion.draws_next_frame(), "{motion:?}");
    }
}

#[test]
fn a_camera_at_rest_does_not_move() {
    let still = pose(1.0, 0.5);
    assert!(!camera_moved(&still, &still));
    assert!(!camera_moved(&still, &pose(1.0 + 1e-7, 0.5 + 1e-7)));
    assert!(camera_moved(&still, &pose(1.001, 0.5)));
    assert!(camera_moved(&still, &pose(1.0, 0.501)));
    let looked_down = ryn_library3d::movement::Pose {
        pitch: -0.01,
        ..still
    };
    assert!(camera_moved(&still, &looked_down));
}

#[test]
fn one_frame_that_fails_does_not_end_the_visit() {
    let mut errors = FrameErrors::default();
    assert!(!errors.retries());
    assert!(!errors.failed(), "one failed frame is skipped");
    assert!(errors.retries(), "the next frame tries again");
    errors.drawn();
    assert!(!errors.retries());
    for _ in 1..FAILED_FRAMES {
        assert!(!errors.failed());
    }
    assert!(
        errors.failed(),
        "{FAILED_FRAMES} failed frames in a row end the visit"
    );
}

#[test]
fn a_frame_that_encodes_starts_the_count_again() {
    let mut errors = FrameErrors::default();
    for _ in 0..3 {
        for _ in 1..FAILED_FRAMES {
            assert!(!errors.failed());
        }
        errors.drawn();
    }
}
