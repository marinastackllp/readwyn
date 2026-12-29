use std::time::Duration;

use ryn_test_rules::cpu::within;

use super::*;

const ON_DEVICE: usize = 1_000;

const LONG: &str = "Books/吾輩は猫である吾輩は猫である吾輩は猫である吾輩は猫である.kepub.epub";

fn composed(i: usize) -> String {
    format!("Books/Caf\u{e9} {i:05}.kepub.epub")
}

fn decomposed(i: usize) -> String {
    format!("Books/Cafe\u{301} {i:05}.kepub.epub")
}

fn empty_copy(base: &Path, name_limit: usize) -> DeviceCopy {
    let mount = base.join("KOBOeReader");
    fs::create_dir_all(mount.join("Books")).unwrap();
    DeviceCopy::empty(
        &mount,
        &base.join("copies"),
        &base.join("backups"),
        false,
        name_limit,
    )
    .unwrap()
}

#[test]
fn fix_the_check_of_the_books_of_a_send_reads_no_folder() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = empty_copy(base.path(), 64);
    for i in 0..ON_DEVICE {
        fs::write(copy.mount.join(decomposed(i)), b"x").unwrap();
    }
    assert!(copy.leaves_out(LONG));
    let mut sent: Vec<(usize, Vec<String>)> =
        (0..ON_DEVICE).map(|i| (i, vec![composed(i)])).collect();
    sent.push((ON_DEVICE, vec![LONG.to_owned()]));
    let (left_out, go) = within(
        Duration::from_secs(1),
        "the check of the books of a send",
        move || copy.split_left_out(&sent),
    );
    assert_eq!(left_out, [ON_DEVICE], "the long-named book stays out");
    assert_eq!(go, (0..ON_DEVICE).collect::<Vec<_>>(), "the other books go");
}

fn listed(path: String, title: String) -> ryn_device::DeviceBook {
    ryn_device::DeviceBook {
        path,
        on_card: false,
        title,
        attribution: None,
        read_status: 0,
        percent_read: None,
        last_read: None,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: String::new(),
    }
}

#[test]
fn fix_the_titles_of_many_left_out_books_come_from_one_pass_over_the_book_list() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = empty_copy(base.path(), 16);
    let books: Vec<ryn_device::DeviceBook> = (0..ON_DEVICE)
        .map(|i| listed(composed(i), format!("Book {i}")))
        .collect();
    for i in 0..ON_DEVICE {
        assert!(copy.leaves_out(&decomposed(i)));
    }
    let (left_out, stand_ins) = within(
        Duration::from_secs(1),
        "the titles of the left-out books",
        move || {
            copy.settle_left_out(Some(&books)).unwrap();
            (copy.left_out_books(), copy.left.stand_ins.len())
        },
    );
    let expected: Vec<(String, String)> = (0..ON_DEVICE)
        .map(|i| (decomposed(i), format!("Book {i}")))
        .collect();
    assert_eq!(left_out, expected, "each book has the title of its row");
    assert_eq!(stand_ins, 0, "the Kobo has added every book");
}
