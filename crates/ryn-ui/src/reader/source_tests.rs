use std::path::PathBuf;

use super::*;

fn target(name: &str, books: u32, current: bool) -> AddTarget {
    AddTarget {
        library: LibraryId(name.to_lowercase()),
        name: name.to_owned(),
        books,
        current,
    }
}

#[core::prelude::v1::test]
fn the_toast_names_the_library_once() {
    assert_eq!(
        opened_from("Classics"),
        "Opened from your Classics library."
    );
    assert_eq!(
        opened_from("Home library"),
        "Opened from your Home library."
    );
    assert_eq!(opened_from("My library"), "Opened from My library.");
}

#[core::prelude::v1::test]
fn the_button_adds_to_the_current_library() {
    let file = OutsideFile::new(
        FileId(1),
        PathBuf::from("/c/book.epub"),
        vec![
            target("Classics", 96, false),
            target("Home library", 412, true),
        ],
    );
    assert_eq!(file.button_text().unwrap(), "Add to Home library");
    assert_eq!(
        file.footer(),
        "Your place is not saved until you add this book"
    );
}

#[core::prelude::v1::test]
fn without_a_library_that_can_take_the_book_there_is_no_button() {
    let file = OutsideFile::new(FileId(1), PathBuf::from("/c/book.epub"), Vec::new());
    assert_eq!(file.button_text(), None);
    assert_eq!(file.footer(), "Your place is not saved");
}

#[core::prelude::v1::test]
fn the_other_files_of_a_double_click_are_counted() {
    assert_eq!(other_files(0), None);
    assert!(other_files(1).unwrap().contains("other file"));
    assert!(other_files(3).unwrap().contains("other 3 files"));
}

#[core::prelude::v1::test]
fn a_file_has_no_library_for_a_change_of_reading_data() {
    assert_eq!(Source::File(FileId(1)).library(), None);
    let library = LibraryId("l".to_owned());
    assert_eq!(Source::Library(library.clone()).library(), Some(&library));
}

/// The width of the window controls at the end of the bar: macOS, Linux, Windows.
const CONTROLS: [f32; 3] = [0.0, 96.0, 138.0];

fn home_file() -> OutsideFile {
    OutsideFile::new(
        FileId(1),
        PathBuf::from("/c/book.epub"),
        vec![target("Home library", 412, true)],
    )
}

#[core::prelude::v1::test]
fn the_title_of_a_file_leaves_room_for_the_buttons() {
    let file = home_file();
    // "Frankenstein" and the chip of the board fit at 1280 px on macOS.
    let room = center_room(1280.0, READER_BUTTONS.0, 0.0, &file);
    assert!(room >= 180.0, "{room}");
    assert!(room < 1280.0 * 0.44);
    // The narrowest window has icon buttons, and the chip fits.
    assert!(center_room(960.0, READER_BUTTONS.1, 0.0, &file) >= CHIP);
    assert_eq!(center_room(100.0, READER_BUTTONS.0, 0.0, &file), 0.0);
    // The window controls at the end of the bar take their room on both sides.
    assert!(center_room(1280.0, READER_BUTTONS_DRAWN.1, 138.0, &file) < room);
    assert_eq!(reader_buttons(0.0), READER_BUTTONS);
    assert_eq!(reader_buttons(138.0), READER_BUTTONS_DRAWN);
}

/// "Frankenstein" at 12.5 px.
const FRANKENSTEIN: f32 = 75.0;

#[core::prelude::v1::test]
fn the_chip_of_a_file_goes_before_its_title() {
    let file = home_file();
    let both = |room| title_fits(room) && chip_fits(room, CHIP, FRANKENSTEIN);
    assert!(both(center_room(1280.0, READER_BUTTONS.0, 0.0, &file)));
    assert!(both(center_room(1280.0, COMIC_BUTTONS.0, 0.0, &file)));
    assert!(both(center_room(960.0, READER_BUTTONS.1, 0.0, &file)));
    // Without the room of both, the title stays alone.
    let room = center_room(1100.0, READER_BUTTONS.0, 0.0, &file);
    assert!(title_fits(room) && !chip_fits(room, CHIP, FRANKENSTEIN));
    let room = center_room(960.0, COMIC_BUTTONS.1, 0.0, &file);
    assert!(title_fits(room) && !chip_fits(room, CHIP, FRANKENSTEIN));
    // Without a title, the chip needs only its own room.
    assert!(chip_fits(CHIP, CHIP, 0.0));
    assert!(!chip_fits(CHIP - 1.0, CHIP, 0.0));
    // A wider chip (a translation) needs its own room, and goes before the title.
    assert!(!chip_fits(
        CHIP + 8.0 + FRANKENSTEIN,
        CHIP + 40.0,
        FRANKENSTEIN
    ));
    assert!(chip_fits(
        CHIP + 48.0 + FRANKENSTEIN,
        CHIP + 40.0,
        FRANKENSTEIN
    ));
    // A long title keeps `TITLE_KEPT` beside the chip, and is cut after it.
    assert!(chip_fits(CHIP + 8.0 + TITLE_KEPT, CHIP, 400.0));
    assert!(!title_fits(30.0));
}

/// The buttons of the bar keep their labels beside a file only while the chip fits
/// between them; the chip never goes under the add button.
#[core::prelude::v1::test]
fn the_buttons_drop_their_labels_before_the_chip_goes_under_them() {
    let file = home_file();
    // A window of 1280 px and wider holds the chip of "Add to Home library" on every system
    // (the layout test `with_the_caption_buttons_of_windows_the_chip_stays_clear_of_the_add_button`
    // checks the window of a test VM, 1216 px).
    for controls in CONTROLS {
        for width in [1280.0, 1600.0] {
            let (wide, narrow) = reader_buttons(controls);
            let buttons = if labels_fit(width, (wide, narrow), controls, &file, CHIP) {
                wide
            } else {
                narrow
            };
            let room = center_room(width, buttons, controls, &file);
            assert!(room >= CHIP, "{controls} {width}: {room}");
        }
    }
    // With the caption buttons of Windows, the window of the test VM drops the labels.
    assert!(labels_fit(1280.0, reader_buttons(0.0), 0.0, &file, CHIP));
    assert!(!labels_fit(
        1216.0,
        reader_buttons(138.0),
        138.0,
        &file,
        CHIP
    ));
}

/// The title and the chip of a file stay in the middle of the window while that room holds
/// them. A wider chip (a translation) takes the room that the back button leaves, and the
/// whole title fits beside it.
#[core::prelude::v1::test]
fn a_wider_chip_takes_the_room_that_the_back_button_leaves() {
    let file = home_file();
    let (_, narrow) = reader_buttons(96.0);
    let centred = center_room(1280.0, narrow, 96.0, &file);
    let english = FileMiddle {
        chip: CHIP,
        title: 75.0,
        back: 80.0,
    };
    assert_eq!(
        file_room(1280.0, narrow, 96.0, &file, english),
        FileRoom {
            middle: centred,
            right: None
        }
    );
    let wider = FileMiddle {
        chip: 210.0,
        ..english
    };
    let room = file_room(1280.0, narrow, 96.0, &file, wider);
    assert!(room.middle > centred, "{room:?} {centred}");
    assert!(room.middle >= wider.chip + 8.0 + wider.title, "{room:?}");
    assert!(room.right.is_some_and(|right| right > narrow), "{room:?}");
}

/// A longer add button (a translation: "Voeg toe aan Home library" in Dutch, 25 letters)
/// and its arrow leave the centred middle no room for the chip and the title, also with a
/// chip of the English width: the middle moves left, and the title stays whole beside the
/// chip (`reader-opened-libraries` on Linux).
#[core::prelude::v1::test]
fn a_longer_add_button_moves_the_title_and_the_chip_left() {
    let file = OutsideFile::new(
        FileId(1),
        PathBuf::from("/c/book.epub"),
        vec![
            target("The Home library", 412, true),
            target("Classics", 96, false),
            target("Work", 38, false),
        ],
    );
    let (_, narrow) = reader_buttons(96.0);
    let middle = FileMiddle {
        chip: CHIP,
        title: FRANKENSTEIN,
        back: 80.0,
    };
    let centred = center_room(1280.0, narrow, 96.0, &file);
    assert!(!chip_fits(centred, CHIP, FRANKENSTEIN), "{centred}");
    let room = file_room(1280.0, narrow, 96.0, &file, middle);
    assert!(room.middle >= CHIP + 8.0 + FRANKENSTEIN, "{room:?}");
    assert!(title_fits(room.middle) && chip_fits(room.middle, CHIP, FRANKENSTEIN));
}
