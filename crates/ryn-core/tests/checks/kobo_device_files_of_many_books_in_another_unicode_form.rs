use std::fs;
use std::time::Duration;

use crate::support::Env;

const ON_DEVICE: usize = 4_000;

const LOOKED_UP: usize = 1_000;

#[test]
fn the_files_of_many_books_named_in_nfd_are_found_in_time() {
    let env = Env::new();
    ryn_fixtures::kobo::write_device(&env.kobo(), &[]);
    let books = env.kobo().join("Books");
    fs::create_dir_all(&books).unwrap();
    for i in 0..ON_DEVICE {
        fs::write(books.join(format!("Cafe\u{301} {i:05}.epub")), b"x").unwrap();
    }
    let id = "00000000-0000-4000-8000-000000000001";
    let kobo = ryn_kobo::detect(&env.paths.mount_roots[0]).remove(0);
    kobo.write_device_id(id).unwrap();
    let key = ryn_kobo::identity::device_key(id);
    let wanted: Vec<String> = (0..LOOKED_UP)
        .map(|i| format!("Books/Caf\u{e9} {i:05}.epub"))
        .collect();
    let paths: Vec<(String, String, String)> = wanted
        .iter()
        .map(|path| (key.clone(), path.clone(), "Kobo".to_owned()))
        .collect();
    let found = ryn_test_rules::cpu::within(
        Duration::from_secs(1),
        "the files of 1,000 paths, with one read of their folder",
        move || env.core.device_files_of(ryn_api::BookId(1), &paths),
    );
    let found: Vec<String> = found.into_iter().map(|f| f.path).collect();
    assert_eq!(found, wanted);
}
