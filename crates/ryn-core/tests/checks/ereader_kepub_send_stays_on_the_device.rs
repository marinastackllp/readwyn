use crate::support::{Env, START, write_records};
use ryn_api::calls::*;
use ryn_api::{BookId, SyncDirection, Timestamp};
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_store::Event;

const PIRANESI: BookId = BookId(7);
const OUTSIDE: &str = "../../outside/Piranesi.kepub.epub";
const INSIDE: &str = "Books/Susanna Clarke - Piranesi.kepub.epub";

#[test]
fn sec_a_database_that_names_a_file_outside_the_kobo_gives_no_record_and_no_write_there() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let mut piranesi = KoboBook::new(OUTSIDE, "Piranesi", "Susanna Clarke");
    piranesi.read_status = 1;
    piranesi.percent_read = 40;
    write_device(&env.kobo(), &[piranesi]);
    let outside = env.kobo().join(OUTSIDE);
    std::fs::remove_file(&outside).unwrap();

    env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(env.core.book_device_paths(&lib, PIRANESI).unwrap(), []);

    let sent = env.core.send_to_device(&lib, &[PIRANESI]).unwrap();
    assert_eq!(sent.copied, [PIRANESI], "{sent:?}");
    assert!(!outside.exists(), "the send wrote outside the device");
    assert!(env.kobo().join(INSIDE).is_file());
}

#[test]
fn sec_a_recorded_path_outside_the_kobo_gets_no_write_and_no_removal() {
    let mut env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    write_device(&env.kobo(), &[]);
    env.sync(&lib, SyncDirection::FromDevice);
    let device = env.core.detect_device().unwrap().unwrap().key.unwrap();
    let data_folder = env.core.libraries().unwrap().remove(0).data_folder;
    let outside = env.kobo().join(OUTSIDE);
    std::fs::create_dir_all(outside.parent().unwrap()).unwrap();
    std::fs::write(&outside, b"a file of the user").unwrap();
    let recorded = |env: &Env| {
        let paths = env.core.book_device_paths(&lib, PIRANESI).unwrap();
        paths
            .into_iter()
            .map(|(_, path, _)| path)
            .collect::<Vec<_>>()
    };
    let record_outside = |env: &mut Env, after: i64| {
        let record = Event::DevicePathSet {
            book: PIRANESI,
            device: device.clone(),
            path: Some(OUTSIDE.into()),
        };
        env.core.close_all();
        write_records(&data_folder, Timestamp(START + after), &[record]);
        env.restart();
        assert_eq!(recorded(env), [OUTSIDE]);
    };

    record_outside(&mut env, 1_000_000);
    let sent = env.core.send_to_device(&lib, &[PIRANESI]).unwrap();
    assert_eq!(sent.copied, [PIRANESI], "{sent:?}");
    assert_eq!(std::fs::read(&outside).unwrap(), b"a file of the user");
    assert_eq!(recorded(&env), [INSIDE]);

    record_outside(&mut env, 2_000_000);
    env.core
        .remove_from_device(&lib, PIRANESI, &env.kobo())
        .unwrap();
    assert_eq!(std::fs::read(&outside).unwrap(), b"a file of the user");
    assert_eq!(recorded(&env), [""; 0]);
}
