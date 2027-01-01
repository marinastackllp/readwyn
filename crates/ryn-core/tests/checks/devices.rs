use std::sync::{Arc, Mutex};

use crate::support::{Env, START};
use ryn_api::calls::*;
use ryn_api::{
    BookId, DeviceFileFormat, LeftOutKind, LibraryId, OnDeviceConnect, SyncChoices, SyncDirection,
    SyncField, SyncItem, Timestamp,
};
use ryn_core::SecretStore;
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_store::StepClock;

const DUNE: BookId = BookId(1);
const EMMA: BookId = BookId(3);
const DUNE_PATH: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";
const DUNE_ID: &str = "file:///mnt/onboard/Frank Herbert/Dune - Frank Herbert.kepub.epub";

fn dune_on_kobo() -> KoboBook {
    let mut book = KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert");
    book.read_status = 1;
    book.percent_read = 40;
    book.date_last_read = Some("2026-01-01T10:00:00Z".into());
    book
}

fn apply_all(env: &Env, lib: &LibraryId, direction: SyncDirection, merge: bool) {
    env.sync_with(lib, &env.kobo(), direction, merge);
}

fn collections(env: &Env) -> Vec<(String, String)> {
    let device = ryn_kobo::detect(&env.paths.mount_roots[0]).remove(0);
    device
        .read_collections()
        .unwrap()
        .unwrap()
        .into_iter()
        .map(|m| (m.collection, m.content_id))
        .collect()
}

#[test]
fn counts_give_both_directions_without_a_review_and_write_nothing() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.kobo_with_dune(DUNE_PATH, &[dune_on_kobo()]);
    env.only_shelves(&lib, DUNE, &["Favourites"]);
    let database = std::fs::read(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap();
    let counts = env.core.sync_counts(&lib, &env.kobo()).unwrap();
    let of = |count: ryn_api::ChangeCount| (count.changes, count.books);
    // The status and the progress. The shelf stays: a sync that merges removes none.
    assert_eq!(of(counts.from_device), (2, 1), "{counts:?}");
    // The status, the progress, the rating, and the shelf. The time read stays off the Kobo.
    assert_eq!(of(counts.to_device), (4, 1), "{counts:?}");
    assert_eq!(counts.total(), 6);
    assert!(!env.kobo().join(".readwyn/device-id").exists());
    assert_eq!(
        std::fs::read(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap(),
        database
    );
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    let after = env.core.sync_counts(&lib, &env.kobo()).unwrap();
    assert_eq!(after.from_device.changes, 0);
}

#[test]
fn a_smart_shelf_goes_to_no_kobo() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.kobo_with_dune(DUNE_PATH, &[dune_on_kobo()]);
    let rules = ryn_api::SmartRules {
        matching: ryn_api::SmartMatch::All,
        rules: vec![ryn_api::SmartRule {
            field: ryn_api::SmartField::DateAdded,
            condition: ryn_api::SmartCondition::InLastDays,
            value: "36500".into(),
        }],
    };
    let shelf = env
        .core
        .save_smart_shelf(&lib, None, "Everything lately", &rules)
        .unwrap();
    let query = ryn_api::BookQuery {
        filter: ryn_api::Filter {
            smart_shelves: vec![shelf.id],
            ..ryn_api::Filter::default()
        },
        ..ryn_api::BookQuery::default()
    };
    let rows = env.core.list_books(&lib, &query).unwrap();
    assert!(rows.iter().any(|r| r.id == DUNE), "the shelf holds Dune");
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let names: Vec<&str> = preview
        .rows
        .iter()
        .filter_map(|r| match &r.item {
            SyncItem::AddShelf { shelf } | SyncItem::TargetOnlyShelf { shelf } => {
                Some(shelf.as_str())
            }
            _ => None,
        })
        .collect();
    assert!(!names.contains(&"Everything lately"), "{names:?}");
    apply_all(&env, &lib, SyncDirection::ToDevice, true);
    let written = collections(&env);
    assert!(!written.iter().any(|(c, _)| c == "Everything lately"));
}

#[test]
fn shelves_go_to_kobo_collections_and_come_back() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let mut dune = dune_on_kobo();
    dune.collections = vec!["Sci-fi".into()];
    env.kobo_with_dune(DUNE_PATH, &[dune]);
    env.only_shelves(&lib, DUNE, &["Favourites"]);
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let shelves: Vec<&SyncItem> = preview
        .rows
        .iter()
        .map(|r| &r.item)
        .filter(|i| {
            matches!(
                i,
                SyncItem::AddShelf { .. } | SyncItem::TargetOnlyShelf { .. }
            )
        })
        .collect();
    assert_eq!(
        shelves,
        [
            &SyncItem::AddShelf {
                shelf: "Favourites".into()
            },
            &SyncItem::TargetOnlyShelf {
                shelf: "Sci-fi".into()
            }
        ]
    );
    let report = env
        .core
        .apply_device_sync(
            &lib,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap();
    assert_eq!(report.shelves_added, 1);
    assert!(report.backup.is_some());
    assert_eq!(
        collections(&env),
        [
            ("Favourites".to_owned(), DUNE_ID.to_owned()),
            ("Sci-fi".to_owned(), DUNE_ID.to_owned())
        ]
    );
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    let mut shelves = env.core.book(&lib, DUNE).unwrap().row.shelves;
    shelves.sort();
    assert_eq!(shelves, ["Favourites", "Sci-fi"]);
    env.core.set_shelf(&lib, DUNE, "Sci-fi", false).unwrap();
    apply_all(&env, &lib, SyncDirection::ToDevice, false);
    assert_eq!(
        collections(&env),
        [("Favourites".to_owned(), DUNE_ID.to_owned())]
    );
}

#[test]
fn a_shelf_does_not_go_to_a_kobo_whose_database_has_no_collections() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.kobo_with_dune(DUNE_PATH, &[dune_on_kobo()]);
    env.only_shelves(&lib, DUNE, &["Favourites"]);
    ryn_fixtures::kobo::drop_collections(&env.kobo());
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    assert!(
        !preview
            .rows
            .iter()
            .any(|r| matches!(r.item, SyncItem::AddShelf { .. }))
    );
}

#[test]
fn each_applied_sync_is_recorded_for_recent_syncs() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.kobo_with_dune(DUNE_PATH, &[dune_on_kobo()]);
    assert_eq!(env.core.recent_syncs(&lib, 10).unwrap(), []);
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let changes: Vec<u32> = preview
        .rows
        .iter()
        .filter(|r| r.action(true) != ryn_api::SyncAction::Keep)
        .map(|r| r.id)
        .collect();
    assert!(changes.len() >= 2, "{:?}", preview.rows);
    env.core
        .apply_device_sync(
            &lib,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: vec![changes[0]],
            },
        )
        .unwrap();
    apply_all(&env, &lib, SyncDirection::ToDevice, true);
    let recent = env.core.recent_syncs(&lib, 10).unwrap();
    assert_eq!(recent.len(), 2);
    assert_eq!(recent[0].direction, Some(SyncDirection::ToDevice));
    assert_eq!(recent[1].direction, Some(SyncDirection::FromDevice));
    assert_eq!(recent[1].changes, changes.len() as u32 - 1);
    assert_eq!(recent[1].unticked, 1);
    assert_eq!(recent[1].name, "Kobo Elipsa");
    assert_eq!(recent[1].title(), "Device → Readwyn");
    assert!(recent[0].peer.starts_with("kobo:"));
    assert_eq!(env.core.recent_syncs(&lib, 1).unwrap().len(), 1);
}

#[test]
fn every_device_of_every_library_is_known_until_it_is_forgotten() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let other = env.core.create_library("Second").unwrap().id;
    let red_rising = ryn_fixtures::BookSpec::new("Red Rising", "Pierce Brown");
    env.add_new_book(&other, "red-rising.epub", &red_rising);
    let on_kobo = KoboBook::new("Books/Red Rising.epub", "Red Rising", "Pierce Brown");
    env.kobo_with_dune(DUNE_PATH, &[dune_on_kobo(), on_kobo]);
    assert_eq!(env.core.known_devices().unwrap(), []);
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    let before = env.core.known_devices().unwrap().remove(0);
    assert_eq!(before.books, 1);
    apply_all(&env, &other, SyncDirection::FromDevice, true);
    let devices = env.core.known_devices().unwrap();
    assert_eq!(devices.len(), 1, "one device in two libraries is one entry");
    let kobo = &devices[0];
    assert!(kobo.key.starts_with("kobo:"));
    assert_eq!(kobo.name, "Kobo Elipsa");
    assert_eq!(kobo.art.as_deref(), Some("kobo-387"));
    assert_eq!(kobo.books, 2, "one book in each library");
    assert_eq!(kobo.first_synced, before.first_synced);
    assert!(kobo.last_synced > before.last_synced, "{kobo:?} {before:?}");
    assert_eq!(kobo.connected.as_deref(), Some(env.kobo().as_path()));
    env.core
        .rename_device(&kobo.key, Some("Bedside Kobo"))
        .unwrap();
    let renamed = &env.core.known_devices().unwrap()[0];
    assert_eq!(renamed.name, "Bedside Kobo");
    assert_eq!(renamed.custom_name.as_deref(), Some("Bedside Kobo"));
    assert_eq!(
        env.preview(&other, SyncDirection::FromDevice).device_name,
        "Bedside Kobo"
    );
    env.core.rename_device(&kobo.key, None).unwrap();
    assert_eq!(env.core.known_devices().unwrap()[0].name, "Kobo Elipsa");
    env.core
        .set_device_options_for(
            &kobo.key,
            ryn_api::DeviceOptions {
                merge: false,
                ..Default::default()
            },
        )
        .unwrap();
    env.core.forget_device(&kobo.key).unwrap();
    assert_eq!(env.core.known_devices().unwrap(), []);
    assert!(env.core.device_options_for(&kobo.key).unwrap().merge);
    assert_eq!(
        env.core.book(&lib, DUNE).unwrap().row.percent_read,
        Some(40.0)
    );
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    assert_eq!(env.core.known_devices().unwrap().len(), 1);
}

#[test]
fn a_forget_and_a_rename_change_no_library_while_the_folder_of_one_is_away() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let away = env.core.create_library("On a disk").unwrap();
    env.kobo_with_dune(DUNE_PATH, &[dune_on_kobo()]);
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    apply_all(&env, &away.id, SyncDirection::FromDevice, true);
    let key = env.core.known_devices().unwrap()[0].key.clone();
    let options = ryn_api::DeviceOptions {
        merge: false,
        ..Default::default()
    };
    env.core.set_device_options_for(&key, options).unwrap();
    let state = || {
        (
            env.core.known_devices().unwrap(),
            env.core.recent_syncs(&lib, 10).unwrap(),
            env.core.device_books(&lib).unwrap(),
            env.core.device_options_for(&key).unwrap(),
        )
    };
    let disk = away.data_folder.with_extension("another-disk");
    env.move_folder(&away.data_folder, &disk);
    let before = state();
    assert_eq!(before.1.len(), 1);
    let renamed = env.core.rename_device(&key, Some("Bedside Kobo"));
    let forgotten = env.core.forget_device(&key);
    let after = state();
    std::fs::rename(&disk, &away.data_folder).unwrap();
    assert_eq!(after, before);
    let gone = ryn_text::text!("fault-folder-gone");
    for (error, step) in [
        (renamed.unwrap_err(), "The e-reader was not renamed"),
        (forgotten.unwrap_err(), "The e-reader was not forgotten"),
    ] {
        assert_eq!(
            error.message,
            format!("{step}, because the library “On a disk” can’t take the change. {gone}")
        );
        assert_eq!(error.kind, ryn_api::ErrorKind::Io);
    }

    env.core.forget_device(&key).unwrap();
    assert_eq!(env.core.known_devices().unwrap(), []);
}

#[test]
fn the_e_readers_show_while_the_folder_of_another_library_is_away() {
    let mut env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let away = env.core.create_library("On a disk").unwrap();
    let newer = env.core.create_library("Of a newer version").unwrap();
    env.kobo_with_dune(DUNE_PATH, &[dune_on_kobo()]);
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    let before = env.core.known_devices().unwrap();
    assert_eq!(before.len(), 1);
    env.core.close_all();
    std::fs::rename(
        &away.data_folder,
        away.data_folder.with_extension("another-disk"),
    )
    .unwrap();
    std::fs::write(newer.data_folder.join("library.json"), r#"{"format":9999}"#).unwrap();
    env.restart();
    assert_eq!(env.core.known_devices().unwrap(), before);
}

#[test]
fn the_e_readers_are_no_empty_list_while_another_process_holds_the_libraries() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.kobo_with_dune(DUNE_PATH, &[dune_on_kobo()]);
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    env.core.release_libraries();
    assert_eq!(
        env.core.known_devices().unwrap_err().mark,
        Some(ryn_api::ErrorMark::LibrariesClosed)
    );
}

#[test]
fn a_connected_device_tells_its_key_space_books_and_writes() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.kobo_with_dune(
        DUNE_PATH,
        &[
            dune_on_kobo(),
            KoboBook::new("Books/Other.epub", "Other", "X"),
        ],
    );
    let device = env.core.detect_device().unwrap().unwrap();
    assert_eq!(device.key, None);
    assert_eq!(device.book_count, Some(2));
    assert!(device.free_bytes.is_some() && device.capacity_bytes.is_some());
    assert_eq!(device.connection.label(), "USB");
    assert!(!device.writing);
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    let device = env.core.detect_device().unwrap().unwrap();
    assert_eq!(
        device.key,
        device.id.as_ref().map(|id| format!("kobo:{id}"))
    );
    let _write = ryn_device::facts::begin_write(&env.kobo());
    assert!(env.core.detect_device().unwrap().unwrap().writing);
}

#[test]
fn each_device_has_its_options_and_the_mac_has_a_connect_action() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.kobo_with_dune(DUNE_PATH, &[dune_on_kobo()]);
    let defaults = env.core.device_options().unwrap();
    assert!(defaults.merge && defaults.convert_to_kepub);
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    let key = env.core.detect_device().unwrap().unwrap().key.unwrap();
    assert_eq!(env.core.device_options_for(&key).unwrap(), defaults);
    let own = ryn_api::DeviceOptions {
        skip_finished_when_reopened: true,
        convert_to_kepub: false,
        merge: false,
        kindle_content_type: ryn_api::KindleContentType::Ebok,
    };
    env.core.set_device_options_for(&key, own).unwrap();
    assert_eq!(env.core.device_options_for(&key).unwrap(), own);
    assert_eq!(env.core.device_options().unwrap(), defaults);
    assert_eq!(env.core.device_options_for("kobo:other").unwrap(), defaults);
    env.core
        .set_status(&lib, DUNE, Some(ryn_api::ReadingStatus::Read))
        .unwrap();
    env.core.record_progress(&lib, DUNE, 100.0).unwrap();
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    assert!(!preview.rows.iter().any(|r| matches!(
        r.item,
        SyncItem::Field {
            field: SyncField::Progress,
            ..
        }
    )));
    let preview = env
        .core
        .preview_device_sync_with(
            &lib,
            &env.kobo(),
            SyncDirection::FromDevice,
            &ryn_api::DeviceOptions {
                skip_finished_when_reopened: false,
                ..own
            },
        )
        .unwrap();
    assert!(preview.rows.iter().any(|r| matches!(
        r.item,
        SyncItem::Field {
            field: SyncField::Progress,
            ..
        }
    )));
    assert_eq!(
        env.core.on_device_connect().unwrap(),
        OnDeviceConnect::ShowSync
    );
    env.core
        .set_on_device_connect(OnDeviceConnect::Stay)
        .unwrap();
    let mut env = env;
    env.restart();
    assert_eq!(env.core.on_device_connect().unwrap(), OnDeviceConnect::Stay);
    assert_eq!(env.core.device_options_for(&key).unwrap(), own);
}

#[test]
fn a_read_book_without_progress_that_is_opened_again_on_the_device_stays_finished() {
    let env = Env::new();
    let piranesi = BookId(7);
    let lib = env.imported_books(&[piranesi]);
    env.core.set_status(&lib, piranesi, None).unwrap();
    let export = "Book Id,Title,Author,Additional Authors,ISBN,ISBN13,My Rating,Date Read,\
                  Bookshelves,Exclusive Shelf,My Review,Spoiler\n\
                  50202953,Piranesi,Susanna Clarke,,,,5.0,,,read,,\n";
    let changes = env
        .core
        .preview_goodreads_import(&lib, export)
        .unwrap()
        .changes;
    env.core.import_goodreads(&lib, export, &changes).unwrap();
    let mut book = KoboBook::new(
        "Books/Susanna Clarke - Piranesi.epub",
        "Piranesi",
        "Susanna Clarke",
    );
    book.read_status = 1;
    book.percent_read = 5;
    book.date_last_read = Some("2026-01-01T10:00:00Z".into());
    write_device(&env.kobo(), &[book]);
    let reading_rows = |skip_finished_when_reopened| {
        let options = ryn_api::DeviceOptions {
            skip_finished_when_reopened,
            ..env.core.device_options().unwrap()
        };
        env.core
            .preview_device_sync_with(&lib, &env.kobo(), SyncDirection::FromDevice, &options)
            .unwrap()
            .rows
            .iter()
            .filter(|r| {
                r.book == piranesi
                    && matches!(
                        r.item,
                        SyncItem::Field {
                            field: SyncField::Status | SyncField::Progress,
                            ..
                        }
                    )
            })
            .map(ryn_api::SyncRow::ticked_by_default)
            .collect::<Vec<_>>()
    };
    assert_eq!(reading_rows(false), [true, true]);
    assert_eq!(reading_rows(true), Vec::<bool>::new());
}

#[test]
fn the_book_file_on_the_device_can_be_removed() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.kobo_with_dune(DUNE_PATH, &[]);
    assert_eq!(env.core.device_files(&lib, DUNE).unwrap(), []);
    env.core.send_to_device(&lib, &[DUNE]).unwrap();
    let files = env.core.device_files(&lib, DUNE).unwrap();
    assert_eq!(files.len(), 1);
    let file = &files[0];
    assert_eq!(file.format, DeviceFileFormat::Kepub);
    assert_eq!(file.mount, env.kobo());
    assert_eq!(file.device_name, "Kobo Elipsa");
    assert!(file.size > 0);
    assert!(file.sent.is_some());
    let on_device = env.kobo().join(&file.path);
    assert!(on_device.is_file());
    env.core
        .remove_from_device(&lib, DUNE, &env.kobo())
        .unwrap();
    assert!(!on_device.exists());
    assert_eq!(env.core.device_files(&lib, DUNE).unwrap(), []);
    assert_eq!(env.core.book(&lib, DUNE).unwrap().row.title, "Dune");
    assert!(
        env.core
            .remove_from_device(&lib, DUNE, &env.kobo())
            .is_err()
    );
}

fn time_row(preview: &ryn_api::SyncPreview) -> Option<&ryn_api::SyncRow> {
    preview.rows.iter().find(|r| {
        matches!(
            r.item,
            SyncItem::Field {
                field: SyncField::TimeSpent,
                ..
            }
        )
    })
}

fn emma_on_kobo(seconds: i64) -> KoboBook {
    let mut emma = KoboBook::new("Books/Jane Austen - Emma.epub", "Emma", "Jane Austen");
    emma.read_status = 1;
    emma.percent_read = 40;
    emma.date_last_read = Some("2026-01-01T10:00:00Z".into());
    emma.time_spent_reading = seconds;
    emma
}

fn read_in_the_reader(env: &Env, clock: &StepClock, lib: &LibraryId, book: BookId) {
    let reader = env.core.open_reader(lib, book).unwrap();
    clock.advance(60);
    let position = ryn_api::ReadingPosition::new(reader.chapters[0].clone(), 40);
    env.core.set_reading_position(lib, book, &position).unwrap();
    clock.advance(120);
    env.core.close_reader(lib, book).unwrap();
}

#[test]
fn the_time_read_adds_the_time_of_the_kobo_to_the_time_of_the_reader() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported_books(&[EMMA]);
    let time = || env.core.book(&lib, EMMA).unwrap().time_spent_seconds;
    read_in_the_reader(&env, &clock, &lib, EMMA);
    assert_eq!(time(), Some(180));
    write_device(&env.kobo(), &[emma_on_kobo(7200)]);
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let SyncItem::Field { from, to, .. } = &time_row(&preview).unwrap().item else {
        unreachable!()
    };
    assert_eq!((from.as_deref(), to.as_str()), (Some("3 min"), "2 h 3 min"));
    for _ in 0..2 {
        env.sync(&lib, SyncDirection::FromDevice);
        assert_eq!(time(), Some(7380));
        env.sync(&lib, SyncDirection::ToDevice);
        assert_eq!(time(), Some(7380));
    }
    let on_kobo: i64 = env
        .kobo_db()
        .query_row(
            "SELECT CAST(TimeSpentReading AS INTEGER) FROM content WHERE ContentType = 6",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(on_kobo, 7200);

    read_in_the_reader(&env, &clock, &lib, EMMA);
    for direction in [SyncDirection::FromDevice, SyncDirection::ToDevice] {
        assert_eq!(time_row(&env.preview(&lib, direction)), None);
    }
    env.kobo_db()
        .execute(
            "UPDATE content SET TimeSpentReading = 10800, DateLastRead = '2026-01-02T10:00:00Z'
             WHERE ContentType = 6",
            [],
        )
        .unwrap();
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    assert!(time_row(&preview).unwrap().ticked_by_default());
    env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(time(), Some(10800 + 360));
}

#[test]
fn the_time_of_the_kobo_that_calibre_kept_counts_once() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let time = || env.core.book(&lib, DUNE).unwrap().time_spent_seconds;
    let imported = time().expect("calibre kept the time of the Kobo");
    let mut dune = dune_on_kobo();
    dune.time_spent_reading = imported as i64;
    env.kobo_with_dune(DUNE_PATH, std::slice::from_ref(&dune));
    assert_eq!(
        time_row(&env.preview(&lib, SyncDirection::FromDevice)),
        None
    );
    env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(time(), Some(imported));

    std::fs::remove_dir_all(env.kobo()).unwrap();
    dune.time_spent_reading = 600;
    env.kobo_with_dune(DUNE_PATH, &[dune]);
    env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(
        time(),
        Some(imported + 600),
        "a second Kobo adds its own time"
    );
}

#[test]
fn the_review_names_what_it_leaves_out_and_what_starts_unticked() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let mut dune = dune_on_kobo();
    dune.percent_read = 60;
    let mut stranger = KoboBook::new("Books/Stranger.epub", "A Stranger", "Nobody");
    stranger.read_status = 1;
    stranger.percent_read = 10;
    env.kobo_with_dune(DUNE_PATH, &[dune, stranger]);
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let left: Vec<_> = preview
        .left_out_rows
        .iter()
        .filter(|r| r.kind == LeftOutKind::Book)
        .collect();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].book_title, "A Stranger");
    assert_eq!(left[0].reason, "Not in this library.");
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    env.core.record_progress(&lib, DUNE, 20.0).unwrap();
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let progress = preview
        .rows
        .iter()
        .find(|r| {
            matches!(
                r.item,
                SyncItem::Field {
                    field: SyncField::Progress,
                    ..
                }
            )
        })
        .unwrap();
    assert!(progress.moves_back);
    assert!(progress.device_ahead);
    assert!(!progress.ticked_by_default());
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let forward = preview
        .rows
        .iter()
        .find(|r| {
            matches!(
                r.item,
                SyncItem::Field {
                    field: SyncField::Progress,
                    ..
                }
            )
        })
        .unwrap();
    assert!(forward.device_ahead && !forward.moves_back);
    std::fs::remove_dir_all(env.kobo().join(".kobo")).unwrap();
    std::fs::remove_file(env.kobo().join(DUNE_PATH)).unwrap();
    std::fs::remove_file(env.kobo().join("metadata.calibre")).unwrap();
    write_device(
        &env.kobo(),
        &[KoboBook::new("Books/Other.epub", "Other", "X")],
    );
    assert!(env.core.detect_device().unwrap().unwrap().id.is_some());
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let gone: Vec<_> = preview
        .left_out_rows
        .iter()
        .filter(|r| r.kind == LeftOutKind::Book)
        .collect();
    assert_eq!(gone.len(), 1, "{:?}", preview.left_out_rows);
    assert_eq!(gone[0].book, Some(DUNE));
    assert_eq!(
        gone[0].reason,
        "Not on the device. Send it from its book page first."
    );
}

#[test]
fn a_newer_rating_on_the_target_has_its_date() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let mut dune = dune_on_kobo();
    dune.rating = Some((3, "2026-01-01T10:00:00Z".into()));
    env.kobo_with_dune(DUNE_PATH, &[dune]);
    env.core.set_rating(&lib, DUNE, Some(8)).unwrap();
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let rating = preview
        .rows
        .iter()
        .find(|r| {
            matches!(
                r.item,
                SyncItem::Field {
                    field: SyncField::Rating,
                    ..
                }
            )
        })
        .unwrap();
    assert!(rating.target_newer);
    assert!(rating.target_modified.is_some());
    assert!(!rating.ticked_by_default());
}

#[test]
fn eject_takes_only_the_mount_of_a_connected_e_reader() {
    let env = Env::new();
    write_device(&env.kobo(), &[]);
    let ejected = Arc::new(Mutex::new(Vec::new()));
    let seen = ejected.clone();
    env.core.set_ejector(Box::new(move |mount, _| {
        seen.lock().unwrap().push(mount.to_owned());
        Ok(())
    }));
    env.core.eject_device(&env.kobo()).unwrap();
    let nothing = env.paths.mount_roots[0].join("Nothing");
    let error = env.core.eject_device(&nothing).unwrap_err();
    assert_eq!(error.kind, ryn_api::ErrorKind::NotConnected);
    assert_eq!(*ejected.lock().unwrap(), [env.kobo()]);
}

#[test]
fn the_folder_of_the_backups_is_there_before_the_first_backup() {
    let env = Env::new();
    let folder = env.core.device_backups_folder().unwrap();
    assert_eq!(folder, env.paths.app_support.join("kobo-backups"));
    assert!(folder.is_dir());
}

#[test]
fn a_disconnected_service_has_no_credentials() {
    let env = Env::new();
    env.secrets
        .set(
            "goodreads.credentials",
            "{\"token\":\"t\",\"secret\":\"s\",\"user_id\":\"1\"}",
        )
        .unwrap();
    assert!(env.core.services().unwrap()[0].connected);
    env.core.disconnect_service("goodreads").unwrap();
    assert_eq!(env.secrets.get("goodreads.credentials").unwrap(), None);
    let services = env.core.services().unwrap();
    assert!(!services[0].connected);
    assert_eq!(services[0].last_synced, None::<Timestamp>);
}

fn ratings(env: &Env, lib: &LibraryId) -> (Option<u8>, Vec<Option<u8>>) {
    let book = env.core.book(lib, DUNE).unwrap();
    (
        book.row.rating,
        book.reads.iter().map(|r| r.rating).collect(),
    )
}

#[test]
fn a_rating_from_the_kobo_reaches_the_finished_read() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.core.set_rating(&lib, DUNE, None).unwrap();
    let mut dune = dune_on_kobo();
    dune.read_status = 2;
    dune.percent_read = 100;
    dune.rating = Some((2, "2026-01-01T10:00:00Z".into()));
    env.kobo_with_dune(DUNE_PATH, &[dune]);
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    let (book, reads) = ratings(&env, &lib);
    assert_eq!(book, Some(8));
    assert_eq!(reads.last(), Some(&Some(8)));
    let earlier = reads.len();
    let db = env.kobo_db();
    db.execute(
        "UPDATE ratings SET Rating = 5, DateModified = '2026-02-01T10:00:00Z'",
        [],
    )
    .unwrap();
    drop(db);
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    let (book, reads) = ratings(&env, &lib);
    assert_eq!(book, Some(20));
    assert_eq!(reads.len(), earlier);
    assert_eq!(reads.last(), Some(&Some(20)));
}

#[test]
fn a_rating_that_is_the_same_in_whole_stars_keeps_its_quarter_stars() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let mut dune = dune_on_kobo();
    dune.rating = Some((4, "2030-01-01T10:00:00Z".into()));
    env.kobo_with_dune(DUNE_PATH, &[dune]);
    let has_rating_row = |direction| {
        env.preview(&lib, direction).rows.iter().any(|row| {
            matches!(
                row.item,
                SyncItem::Field {
                    field: SyncField::Rating,
                    ..
                }
            )
        })
    };
    let both = [SyncDirection::FromDevice, SyncDirection::ToDevice];
    for (quarters, differs) in [(12, true), (15, false), (16, false), (17, true)] {
        env.core.set_rating(&lib, DUNE, Some(quarters)).unwrap();
        let rows = both.map(has_rating_row);
        assert_eq!(rows, [differs; 2], "{quarters} quarter stars");
    }
    env.core.set_rating(&lib, DUNE, Some(15)).unwrap();
    env.sync_replacing(&lib);
    assert_eq!(env.core.book(&lib, DUNE).unwrap().row.rating, Some(15));
}

#[test]
fn an_older_time_of_the_same_kobo_has_the_date_of_the_newer_one() {
    let env = Env::new();
    let lib = env.imported_books(&[EMMA]);
    write_device(&env.kobo(), &[emma_on_kobo(7200)]);
    env.sync(&lib, SyncDirection::FromDevice);
    env.kobo_db()
        .execute(
            "UPDATE content SET TimeSpentReading = 60, DateLastRead = '2025-06-01T10:00:00Z'
             WHERE ContentType = 6",
            [],
        )
        .unwrap();
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let row = time_row(&preview).unwrap();
    assert!(!row.ticked_by_default());
    assert_eq!(
        row.target_modified,
        Timestamp::parse_rfc3339("2026-01-01T10:00:00Z")
    );
}

#[test]
fn books_whose_paths_look_the_same_get_their_own_files() {
    let env = Env::new();
    let lib = env.core.create_library("Names").unwrap().id;
    let mut files = Vec::new();
    // The titles must differ only after the cut of a device name, at 200 characters.
    let long = "a long name of many words ".repeat(10);
    let titles = [
        "The River".to_owned(),
        "The river".to_owned(),
        "Caf\u{e9}".to_owned(),
        "Cafe\u{301}".to_owned(),
        format!("{long}one"),
        format!("{long}two"),
    ];
    for (n, title) in titles.iter().enumerate() {
        let spec = ryn_fixtures::books::BookSpec::new(title, "Ann Lee");
        files.push(env.file(&format!("book-{n}.epub"), &ryn_fixtures::books::epub(&spec)));
    }
    let report = env.core.add_books(&lib, &files).unwrap();
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    env.kobo_with_dune(DUNE_PATH, &[]);
    let books: Vec<BookId> = env
        .core
        .list_books(&lib, &ryn_api::BookQuery::default())
        .unwrap()
        .into_iter()
        .map(|row| row.id)
        .collect();
    assert!(books.len() >= 2, "{books:?}");
    env.core.send_to_device(&lib, &books).unwrap();
    let mut keys = std::collections::BTreeSet::new();
    for book in &books {
        let files = env.core.device_files(&lib, *book).unwrap();
        assert_eq!(files.len(), 1, "{book:?}");
        assert!(env.kobo().join(&files[0].path).is_file());
        keys.insert(ryn_device::files::path_key(&files[0].path));
    }
    assert_eq!(keys.len(), books.len(), "{keys:?}");
}

#[test]
fn a_removal_that_stopped_after_the_file_went_finishes() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.kobo_with_dune(DUNE_PATH, &[]);
    env.core.send_to_device(&lib, &[DUNE]).unwrap();
    let files = env.core.device_files(&lib, DUNE).unwrap();
    let path = env.kobo().join(&files[0].path);
    std::fs::remove_file(&path).unwrap();
    env.core
        .remove_from_device(&lib, DUNE, &env.kobo())
        .unwrap();
    assert_eq!(env.core.device_files(&lib, DUNE).unwrap(), []);
}

fn android_tolino(env: &Env) -> std::path::PathBuf {
    let mount = env.paths.mount_roots[0].join("tolino");
    std::fs::create_dir_all(mount.join(".tolino/cover_images")).unwrap();
    std::fs::create_dir_all(mount.join(".adobe-digital-editions")).unwrap();
    std::fs::write(
        mount.join(".adobe-digital-editions/device.xml"),
        "<?xml version=\"1.0\"?>\n<adept:deviceInfo xmlns:adept=\"http://ns.adobe.com/adept\">\
         <adept:deviceClass>tolino</adept:deviceClass><adept:deviceName>tolino</adept:deviceName>\
         <adept:version name=\"tolino\" value=\"16.2.2\"/></adept:deviceInfo>\n",
    )
    .unwrap();
    std::fs::create_dir_all(mount.join("Books")).unwrap();
    std::fs::write(mount.join("Books/Dune.epub"), b"PK\x03\x04 not a real book").unwrap();
    std::fs::write(mount.join("notes.txt"), "Dune (Frank Herbert)\n").unwrap();
    mount
}

#[test]
fn a_folder_with_the_signs_of_a_kindle_and_an_android_tolino_is_a_tolino() {
    let env = Env::new();
    let mount = android_tolino(&env);
    std::fs::create_dir_all(mount.join("documents")).unwrap();
    std::fs::create_dir_all(mount.join("system")).unwrap();
    std::fs::write(mount.join("system/version.txt"), "Kindle 3.4.2").unwrap();
    let devices = env.core.detect_devices().unwrap();
    assert_eq!(
        devices.iter().map(|d| d.kind).collect::<Vec<_>>(),
        [ryn_api::DeviceKind::AndroidTolino]
    );
}

#[test]
fn a_kobo_beside_an_android_tolino_still_syncs() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    env.kobo_with_dune(DUNE_PATH, &[dune_on_kobo()]);
    android_tolino(&env);
    let kinds: Vec<_> = env
        .core
        .detect_devices()
        .unwrap()
        .iter()
        .map(|d| d.kind)
        .collect();
    assert_eq!(
        kinds,
        [
            ryn_api::DeviceKind::Kobo,
            ryn_api::DeviceKind::AndroidTolino
        ]
    );
    assert_eq!(
        env.core.detect_device().unwrap().map(|d| d.kind),
        Some(ryn_api::DeviceKind::Kobo)
    );
    let contents = env.core.device_books(&lib).unwrap();
    assert_eq!(contents.in_library, [DUNE], "the books of the Kobo");
    env.sync(&lib, SyncDirection::FromDevice);
    let row = env.core.book(&lib, DUNE).unwrap().row;
    assert_eq!(row.percent_read, Some(40.0));
}

#[test]
fn a_refused_rename_says_once_what_was_not_done() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let away = env.core.create_library("On a disk").unwrap();
    env.kobo_with_dune(DUNE_PATH, &[dune_on_kobo()]);
    apply_all(&env, &lib, SyncDirection::FromDevice, true);
    apply_all(&env, &away.id, SyncDirection::FromDevice, true);
    let key = env.core.known_devices().unwrap()[0].key.clone();
    let folder = &away.data_folder;
    env.move_folder(folder, &folder.with_extension("another-disk"));
    let request = ryn_view::sync::state::DeviceRename {
        key,
        name: "Bedside Kobo".into(),
        old_name: "Kobo".into(),
        old_custom_name: None,
    };
    let stores = ryn_view::open_stores::OpenStores::default();
    let store = ryn_view::sync::actions::begin_rename_device(&stores, request);
    let message = store.run(&env.core).expect("runs").unwrap_err().message;
    let own =
        "The e-reader was not renamed, because the library “On a disk” can’t take the change.";
    assert!(message.starts_with(own), "{message}");
    assert_eq!(message.matches(" not ").count(), 1, "{message}");
}
