//! The only test of its binary: it sets `TZ` of the process, and the time zone of the system is
//! read once.

mod support;

use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_fixtures::books;
use support::Env;

fn write_book(env: &Env, name: &str, title: &str, date: &str) -> PathBuf {
    let mut spec = books::BookSpec::new(title, "Some Author");
    spec.date = Some(date.to_owned());
    let path = env.home().join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, books::epub(&spec)).unwrap();
    path
}

#[test]
fn a_calibre_date_keeps_its_day_east_of_utc() {
    // SAFETY: this is the only test of the binary, and no other thread reads the
    // environment while it changes.
    unsafe { std::env::set_var("TZ", "Asia/Kolkata") };
    let env = Env::new();
    let files = [
        write_book(&env, "a.epub", "New Year Book", "2014-12-31T18:30:00+00:00"),
        write_book(&env, "b.epub", "May Day Book", "2024-04-30T18:30:00+00:00"),
        write_book(
            &env,
            "c.epub",
            "Set By Calibredb",
            "2024-05-01T00:00:00+00:00",
        ),
    ];
    let lib = env.core.create_library("Dates").unwrap().id;
    let report = env.core.add_books(&lib, &files).unwrap();
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert_eq!(report.added.len(), files.len(), "{report:?}");
    let mut dates: Vec<(String, Option<String>)> = report
        .added
        .iter()
        .map(|id| {
            let book = env.core.book(&lib, *id).unwrap();
            (book.row.title, book.pubdate)
        })
        .collect();
    dates.sort();
    let expected = |title: &str, date: &str| (title.to_owned(), Some(date.to_owned()));
    assert_eq!(
        dates,
        [
            expected("May Day Book", "2024-05-01"),
            expected("New Year Book", "2015-01-01"),
            expected("Set By Calibredb", "2024-05-01"),
        ],
        "\"Add books\" must store the local date of the local midnight that calibre \
         wrote, not its UTC date (the day before, and the year before for 1 January)"
    );
}
