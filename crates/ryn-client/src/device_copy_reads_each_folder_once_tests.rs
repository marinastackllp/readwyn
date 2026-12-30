use std::cell::Cell;

use super::*;

struct Kobo {
    mount: PathBuf,
    stored: Vec<String>,
    asked: Vec<String>,
}

fn kobo(folder: &Path, books: usize) -> Kobo {
    let mount = folder.join("KOBOeReader");
    fs::create_dir_all(mount.join("Books")).unwrap();
    let mut kobo = Kobo {
        mount,
        stored: Vec::new(),
        asked: Vec::new(),
    };
    for i in 0..books {
        let stored = format!("Books/Cafe\u{301} {i:05}.kepub.epub");
        fs::write(kobo.mount.join(&stored), b"x").unwrap();
        kobo.stored.push(stored);
        kobo.asked
            .push(format!("Books/Caf\u{e9} {i:05}.kepub.epub"));
    }
    kobo
}

fn copied(kobo: &Kobo) -> Vec<String> {
    let folder = kobo.mount.with_file_name("copies");
    let backups = kobo.mount.with_file_name("backups");
    let limit = ryn_device::files::MAX_NAME_BYTES;
    let mut copy = DeviceCopy::empty(&kobo.mount, &folder, &backups, false, limit).unwrap();
    copy.copy_books(&kobo.asked).unwrap();
    copy.hashes.keys().cloned().collect()
}

#[test]
fn fix_the_copy_of_many_books_reads_each_folder_once() {
    let base = tempfile::tempdir().unwrap();
    let few = kobo(&base.path().join("few"), 3);
    assert_eq!(
        copied(&few),
        few.stored,
        "each book, by the name on the device"
    );

    // The disk of a computer can need more time for each file than the work itself, so no limit on
    // the clock tells a square from a slow disk.
    let made = Cell::new(0);
    ryn_test_rules::cpu::assert_linear(
        "the copy of books whose files are named in NFD",
        250,
        |books| {
            made.set(made.get() + 1);
            kobo(&base.path().join(made.get().to_string()), books)
        },
        |kobo| copied(&kobo),
    );
}
