use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use ryn_api::calls::*;
use ryn_api::{
    BookEdit, BookId, ErrorKind, Format, LeftOutKind, LeftOutRow, Level, SyncDirection,
    SyncPreview, Timestamp,
};
use ryn_fixtures::BookSpec;
use ryn_fixtures::kindle::{KindleBook, write_kindle};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_calibre_device_files, write_device};
use ryn_protocol::wire::Call;
use ryn_store::StepClock;

use crate::ereader_books::{
    PIRANESI_ON_THE_KOBO, Through, emma, piranesi, piranesi_on_the_kobo,
    write_kindle_with_a_version,
};
use crate::other_computer::highlight_with;
use crate::two_computers::{Computer, NOW};

/// `/dev/shm` keeps two Unicode forms of a name apart, as a FAT volume on Linux does. APFS and the
/// ZFS of some containers find a name also in its other form.
fn on_byte_names() -> Computer {
    let shm = Path::new("/dev/shm");
    let dir = if cfg!(target_os = "linux") && shm.is_dir() {
        tempfile::tempdir_in(shm).unwrap()
    } else {
        tempfile::tempdir().unwrap()
    };
    Computer::in_dir(dir, &StepClock::at(NOW, 1000))
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            files.extend(files_under(&entry.path()));
        } else {
            files.push(entry.path());
        }
    }
    files.sort();
    files
}

impl Through {
    fn paths_of(&self, book: BookId) -> Vec<String> {
        let files = self.b.client.device_files(&self.library, book).unwrap();
        files.into_iter().map(|file| file.path).collect()
    }

    fn rename_piranesi(&self, title: &str) {
        let edit = BookEdit {
            title: Some(title.into()),
            ..BookEdit::default()
        };
        self.a
            .client
            .edit_details(&self.library, self.piranesi, &edit)
            .unwrap();
    }

    fn highlight_the_start(&self, book: BookId) {
        self.a
            .client
            .create_highlight(&self.library, book, &highlight_with(None))
            .unwrap();
    }

    fn send_piranesi(&self) {
        let sent = self
            .b
            .client
            .send_to_device(&self.library, &[self.piranesi])
            .unwrap();
        assert_eq!(sent.copied, [self.piranesi], "{sent:?}");
        assert!(sent.skipped.is_empty(), "{sent:?}");
    }

    fn rows_of_the_kobo(&self) -> Vec<(String, String, i64, bool)> {
        let kobo = ryn_kobo::detect(&self.b.paths().mount_roots[0]).remove(0);
        let books = kobo.list_books().unwrap().into_iter();
        books
            .map(|book| {
                assert!(book.in_database, "a book file without a row: {book:?}");
                (book.path, book.title, book.read_status, book.on_card)
            })
            .collect()
    }
}

#[test]
fn a_kindle_book_keeps_the_time_of_its_last_reading() {
    const READ_AT: u64 = 1_767_225_600_000;
    let t = Through::new();
    let on_the_kindle = KindleBook::new("documents/Emma.mobi", emma(), 0xE33A);
    let middle = on_the_kindle.html().len() as u32 / 2;
    write_kindle_with_a_version(&t.kindle(), &[on_the_kindle]);
    let state = t.kindle().join("documents/Emma.sdr/Emma.mbs");
    std::fs::create_dir_all(state.parent().unwrap()).unwrap();
    let bytes = ryn_fixtures::kindle::krds_reading_state_without_time(middle);
    std::fs::write(&state, bytes).unwrap();
    let file = std::fs::File::options().write(true).open(&state).unwrap();
    let read_at = SystemTime::UNIX_EPOCH + Duration::from_millis(READ_AT);
    file.set_modified(read_at).unwrap();

    t.sync(&t.kindle(), SyncDirection::FromDevice);
    let row = t.a.client.book(&t.library, t.emma).unwrap().row;
    assert_eq!(row.last_read, Some(Timestamp(READ_AT as i64)));
}

fn with_a_highlight(mut book: KoboBook) -> KoboBook {
    let spans = ryn_fixtures::books::kepub_spans(&piranesi().chapters[0]);
    let (span, sentence) = &spans[0][1];
    let text = sentence.trim_end();
    let mut highlight = KoboHighlight::new("kobo-1", "text/chapter1.xhtml", text, None);
    highlight.start = Some((span.clone(), 0));
    highlight.end = Some((span.clone(), text.chars().count() as u32));
    book.highlights = vec![highlight];
    book
}

fn write_card(card: &Path, path: &str, file: &[u8]) {
    write_calibre_device_files(card, "A", &[]);
    let on_card = card.join(path);
    std::fs::create_dir_all(on_card.parent().unwrap()).unwrap();
    std::fs::write(on_card, file).unwrap();
}

fn piranesi_on_the_card(t: &Through) -> PathBuf {
    let mut book = with_a_highlight(piranesi_on_the_kobo());
    book.on_card = true;
    let card = t.b.mount("KOBO SD");
    write_card(&card, PIRANESI_ON_THE_KOBO, &book.file.take().unwrap());
    write_device(&t.kobo(), &[book]);
    card
}

fn assert_the_highlight_has_its_place(t: &Through) {
    let detail = t.a.client.book(&t.library, t.piranesi).unwrap();
    let highlight = detail
        .into_highlight("kobo-1")
        .expect("the highlight came to the library");
    assert_eq!(highlight.text, crate::ereader_books::QUOTE);
    assert!(
        highlight.anchor.is_some() && highlight.location.is_some() && highlight.context.is_some(),
        "{highlight:?}"
    );
}

#[test]
fn a_highlight_of_a_book_on_the_kobo_card_keeps_its_place() {
    let t = Through::new();
    piranesi_on_the_card(&t);
    t.sync(&t.kobo(), SyncDirection::FromDevice);
    assert_the_highlight_has_its_place(&t);
}

#[test]
fn a_kobo_book_with_a_decomposed_file_name_keeps_the_place_of_its_highlight() {
    let t = Through::of(Computer::new(), on_byte_names(), Level::Reading);
    let mut book = with_a_highlight(piranesi_on_the_kobo());
    book.path = "Susanna Clarke/Piranesi - E\u{301}dition de poche.kepub.epub".into();
    write_device(&t.kobo(), &[book]);
    t.sync(&t.kobo(), SyncDirection::FromDevice);
    assert_the_highlight_has_its_place(&t);
}

#[test]
fn send_to_device_reaches_a_kindle_without_books_also_through_another_mac() {
    let t = Through::new();
    write_kindle(&t.kindle(), &[]);
    t.send_piranesi();
    let sent = "documents/Piranesi - Susanna Clarke.mobi";
    assert!(t.kindle().join(sent).is_file());
}

#[test]
fn a_send_to_a_named_e_reader_never_goes_to_another_one() {
    let t = Through::new();
    let (first, named) = (t.b.mount("A Kindle"), t.kindle());
    let path = "documents/Emma - Jane Austen.mobi";
    write_kindle(&first, &[]);
    write_kindle(&named, &[]);
    let client = &t.b.client;
    assert_eq!(client.detect_devices().unwrap()[0].mount_point, first);
    let send = || client.send_to_mounted_device(&t.library, &[t.emma], &named, false);
    assert_eq!(send().unwrap().copied, [t.emma]);
    assert!(named.join(path).is_file());
    for (mount, books) in [(&first, vec![]), (&named, vec![t.emma])] {
        let contents = client.mounted_device_books(&t.library, mount).unwrap();
        assert_eq!(contents.in_library, books, "{mount:?}");
    }

    std::fs::remove_dir_all(&named).unwrap();
    assert_eq!(send().unwrap_err().kind, ErrorKind::NotConnected);
    assert!(!first.join(path).exists(), "the send went to {first:?}");
}

#[test]
fn settings_restores_a_backup_of_this_mac_also_while_it_shows_another_mac() {
    let (a, b) = (Computer::new(), Computer::new());
    let places = "documents/Dune - Frank Herbert.mbp";
    let mount = b.mount("Kindle");
    write_kindle(&mount, &[]);
    std::fs::write(mount.join(places), b"after the backup").unwrap();
    let backups = |mac: &Computer| mac.paths().app_support.join("kobo-backups");
    let backup = |mac: &Computer, name: &str, text: &[u8]| {
        let folder = backups(mac).join(name);
        std::fs::create_dir_all(folder.join("documents")).unwrap();
        std::fs::write(folder.join(places), text).unwrap();
    };
    let of_b = "2026-09-01T10-00-00Z-kindle";
    backup(&b, of_b, b"the backup of B");
    backup(&a, "2026-09-02T10-00-00Z-kindle", b"the backup of A");

    b.pair_with(&a, Level::Reading);
    let listed = b.client.device_backups().unwrap();
    let names: Vec<&str> = listed.iter().map(|backup| backup.name.as_str()).collect();
    assert_eq!(names, [of_b]);
    let report = b.client.restore_device_backup(&mount, of_b).unwrap();
    let restored = std::fs::read(mount.join(places)).unwrap();
    assert_eq!(restored, b"the backup of B");
    let undo = report.backup.expect("a backup of the replaced file");
    let replaced = std::fs::read(backups(&b).join(undo).join(places)).unwrap();
    assert_eq!(replaced, b"after the backup");
}

#[test]
fn remove_from_device_takes_a_card_book_and_an_rtf_off_the_kobo_through_another_mac() {
    const RTF: &str = "Books/Emma.rtf";
    let t = Through::new();
    let card = t.b.mount("KOBO SD");
    let mut on_the_card = piranesi_on_the_kobo();
    on_the_card.on_card = true;
    write_card(
        &card,
        PIRANESI_ON_THE_KOBO,
        &on_the_card.file.take().unwrap(),
    );
    let mut rtf = KoboBook::new(RTF, "Emma", "Jane Austen");
    rtf.file = Some(br"{\rtf1\ansi Emma Woodhouse, handsome, clever, and rich.}".to_vec());
    write_device(&t.kobo(), &[on_the_card, rtf]);
    t.sync(&t.kobo(), SyncDirection::FromDevice);
    assert_eq!(t.paths_of(t.emma), [RTF], "the book page");

    for (book, file) in [
        (t.piranesi, card.join(PIRANESI_ON_THE_KOBO)),
        (t.emma, t.kobo().join(RTF)),
    ] {
        assert!(file.is_file(), "{file:?}");
        let removal = t.b.client.remove_from_device(&t.library, book, &t.kobo());
        removal.unwrap();
        assert!(!file.exists(), "{file:?}");
    }
    assert!(t.kobo().join(".kobo/KoboReader.sqlite").is_file());
    assert!(card.join("driveinfo.calibre").is_file());
}

fn the_kobo_adds(t: &Through, path: &str, title: &str, on_card: bool) {
    let mut book = KoboBook::new(path, title, "Susanna Clarke");
    book.on_card = on_card;
    book.read_status = 1;
    book.percent_read = 40;
    book.date_last_read = Some("2026-11-20T08:00:00.000".into());
    std::fs::remove_dir_all(t.kobo().join(".kobo")).unwrap();
    write_device(&t.kobo(), &[book]);
}

const SENT: &str = "Books/Susanna Clarke - Piranesi.kepub.epub";
const NEW_TITLE: &str = "Piranesi: A Novel";

fn title_in(file: &Path) -> Option<String> {
    ryn_formats::read_metadata(file, Format::Epub)
        .unwrap()
        .title
}

#[test]
fn a_second_send_through_another_mac_updates_the_row_and_keeps_the_reading_state() {
    let t = Through::new();
    write_device(&t.kobo(), &[]);
    t.send_piranesi();
    assert_eq!(t.paths_of(t.piranesi), [SENT]);
    the_kobo_adds(&t, SENT, "Piranesi", false);

    t.rename_piranesi(NEW_TITLE);
    t.send_piranesi();
    let title = title_in(&t.kobo().join(SENT));
    assert_eq!(title.as_deref(), Some(NEW_TITLE));
    let row = (SENT.to_owned(), NEW_TITLE.to_owned(), 1, false);
    assert_eq!(t.rows_of_the_kobo(), [row]);
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "APFS finds a name in any Unicode form by design"
)]
fn a_second_send_through_another_computer_keeps_the_row_of_a_book_with_a_decomposed_name() {
    const TITLE: &str = "Piranesi (\u{c9}dition fran\u{e7}aise)";
    let t = Through::of(on_byte_names(), on_byte_names(), Level::Reading);
    t.rename_piranesi(TITLE);
    write_device(&t.kobo(), &[]);
    t.send_piranesi();
    let path = t.paths_of(t.piranesi).remove(0);
    let decomposed = path
        .replace('\u{c9}', "E\u{301}")
        .replace('\u{e7}', "c\u{327}");
    assert_ne!(decomposed, path, "the library records the composed name");
    the_kobo_adds(&t, &path, TITLE, false);
    let (path_on_kobo, on_kobo) = (t.kobo().join(&path), t.kobo().join(&decomposed));
    std::fs::rename(&path_on_kobo, &on_kobo).unwrap();
    assert!(!path_on_kobo.exists(), "the file system compares bytes");

    let new_title = format!("{TITLE}: A Novel");
    t.rename_piranesi(&new_title);
    t.send_piranesi();

    let uploads = t.a.paths().cache_root.join("Server").join("uploads");
    let copies: Vec<u64> = files_under(&uploads)
        .iter()
        .filter(|file| file.ends_with(&decomposed))
        .map(|file| std::fs::metadata(file).unwrap().len())
        .collect();
    assert!(
        !copies.is_empty() && copies.iter().all(|len| *len > 0),
        "the copy of the send holds the file of the book in full: {copies:?}"
    );
    assert_eq!(title_in(&on_kobo).as_ref(), Some(&new_title));
    assert!(!path_on_kobo.exists(), "a second file beside the first");
    assert_eq!(t.rows_of_the_kobo(), [(path, new_title, 1, false)]);
}

#[test]
fn a_second_send_through_another_computer_keeps_the_row_of_a_card_book_in_another_case() {
    const STORED: &str = "books/Susanna Clarke - Piranesi.kepub.epub";
    let t = Through::of(on_byte_names(), on_byte_names(), Level::Reading);
    write_device(&t.kobo(), &[]);
    t.send_piranesi();
    let sent = t.kobo().join(SENT);
    let card = t.b.mount("KOBO SD");
    write_card(&card, SENT, &std::fs::read(&sent).unwrap());
    std::fs::remove_file(&sent).unwrap();
    the_kobo_adds(&t, SENT, "Piranesi", true);
    t.sync(&t.kobo(), SyncDirection::FromDevice);
    assert_eq!(t.paths_of(t.piranesi), [format!("card:{SENT}")]);

    std::fs::rename(card.join("Books"), card.join("books")).unwrap();
    the_kobo_adds(&t, STORED, "Piranesi", true);
    assert_eq!(t.paths_of(t.piranesi).len(), 1, "in another letter case");
    t.rename_piranesi(NEW_TITLE);
    t.send_piranesi();

    let title = title_in(&card.join(STORED));
    assert_eq!(title.as_deref(), Some(NEW_TITLE));
    let is_epub = |file: &PathBuf| file.extension().is_some_and(|e| e == "epub");
    let mut books = files_under(&card);
    books.retain(is_epub);
    assert_eq!(books, [card.join(STORED)]);
    assert!(!sent.exists(), "the send wrote to the main storage");
    let row = (STORED.to_owned(), NEW_TITLE.to_owned(), 1, true);
    assert_eq!(t.rows_of_the_kobo(), [row]);
}

/// A test folder holds no name over 255 bytes, so a name over this lower limit stands for a long
/// name of a FAT volume (255 UTF-16 units).
const COPY_NAME_LIMIT: usize = 64;

fn long(name: &str) -> String {
    assert!(name.len() * 4 > COPY_NAME_LIMIT);
    name.repeat(4)
}

fn long_name_on_the_kobo() -> String {
    format!("Books/{}.kepub.epub", long("吾輩は猫である"))
}

fn long_name_on_the_kindle() -> String {
    format!("documents/{}.mobi", long("吾輩は猫である"))
}

fn through_a_copy_with_short_names() -> Through {
    let t = Through::new();
    t.b.client.set_copy_name_limit(COPY_NAME_LIMIT);
    t
}

fn emma_with_a_long_name() -> KoboBook {
    let mut book = KoboBook::new(&long_name_on_the_kobo(), "Emma", "Jane Austen");
    book.read_status = 1;
    book.percent_read = 30;
    book.date_last_read = Some("2026-11-21T08:00:00.000".into());
    book.file = Some(ryn_fixtures::books::kepub(&emma(), "OEBPS"));
    book
}

fn too_long() -> String {
    ryn_text::text!("client-device-name-too-long").to_owned()
}

fn named_once_as_too_long(preview: &SyncPreview, book: BookId) {
    let of_emma = |row: &&LeftOutRow| row.book == Some(book) || row.book_title == "Emma";
    let rows: Vec<_> = preview
        .left_out_rows
        .iter()
        .filter(of_emma)
        .map(|row| (row.kind, row.book, row.reason.clone()))
        .collect();
    assert_eq!(rows, [(LeftOutKind::Book, Some(book), too_long())]);
}

#[test]
fn a_kobo_book_whose_file_name_the_copy_cannot_hold_keeps_its_file_and_the_sync_goes_on() {
    let t = through_a_copy_with_short_names();
    let mut other = piranesi_on_the_kobo();
    other.percent_read = 40;
    other.date_last_read = Some("2026-11-20T08:00:00.000".into());
    let with_a_long_name = emma_with_a_long_name();
    write_device(&t.kobo(), &[other, with_a_long_name.clone()]);

    let preview = t.sync(&t.kobo(), SyncDirection::FromDevice);
    let percent = |book| {
        let detail = t.a.client.book(&t.library, book).unwrap();
        detail.row.percent_read
    };
    assert_eq!(percent(t.piranesi), Some(40.0), "the other book");
    assert_eq!(percent(t.emma), Some(30.0), "the row of the Kobo has it");
    let file = std::fs::read(t.kobo().join(long_name_on_the_kobo())).unwrap();
    assert_eq!(Some(file), with_a_long_name.file);
    let is_named = |row: &LeftOutRow| row.book_title == "Emma" && row.reason == too_long();
    let rows = &preview.left_out_rows;
    assert!(rows.iter().any(is_named), "{rows:?}");
}

#[test]
fn send_through_another_computer_leaves_out_only_a_book_whose_file_name_the_copy_cannot_hold() {
    let t = through_a_copy_with_short_names();
    let with_a_long_name = emma_with_a_long_name();
    write_device(&t.kobo(), std::slice::from_ref(&with_a_long_name));
    t.sync(&t.kobo(), SyncDirection::FromDevice);
    assert_eq!(t.paths_of(t.emma), [long_name_on_the_kobo()]);
    let (long_file, sent) = (t.kobo().join(long_name_on_the_kobo()), t.kobo().join(SENT));
    let send_both = || {
        let books = [t.emma, t.piranesi];
        let report = t.b.client.send_to_device(&t.library, &books).unwrap();
        assert_eq!(report.copied, [t.piranesi], "{report:?}");
        assert_eq!(report.skipped, [(t.emma, too_long())]);
        files_under(&t.kobo().join("Books"))
    };
    assert_eq!(send_both(), [sent.clone(), long_file.clone()]);
    let file = std::fs::read(&long_file).unwrap();
    assert_eq!(Some(file), with_a_long_name.file);

    std::fs::remove_dir_all(t.kobo().join("Books")).unwrap();
    std::fs::remove_dir_all(t.kobo().join(".kobo")).unwrap();
    write_device(&t.kobo(), &[]);
    assert_eq!(send_both(), [sent]);
}

#[test]
fn send_through_another_computer_sends_a_book_without_a_recorded_path_beside_a_left_out_file() {
    let t = through_a_copy_with_short_names();
    let with_a_long_name = emma_with_a_long_name();
    write_device(&t.kobo(), std::slice::from_ref(&with_a_long_name));

    let report = t.b.client.send_to_device(&t.library, &[t.emma]).unwrap();
    assert_eq!(report.copied, [t.emma], "{report:?}");
    assert!(report.skipped.is_empty(), "{report:?}");
    let file = std::fs::read(t.kobo().join(long_name_on_the_kobo())).unwrap();
    assert_eq!(Some(file), with_a_long_name.file);
    let sent = t.kobo().join("Books/Jane Austen - Emma.kepub.epub");
    assert!(sent.is_file());
}

#[test]
fn the_review_names_a_left_out_book_once_and_without_a_lookup_of_each_book() {
    let t = through_a_copy_with_short_names();
    let books = [piranesi_on_the_kobo(), emma_with_a_long_name()];
    write_device(&t.kobo(), &books);
    t.sync(&t.kobo(), SyncDirection::FromDevice);
    for book in [t.emma, t.piranesi] {
        t.highlight_the_start(book);
    }

    let lookups = Arc::new(AtomicUsize::new(0));
    let seen = lookups.clone();
    t.a.server.watch_calls(move |call| {
        if matches!(call, Call::BookDevicePaths { .. } | Call::ListBooks { .. }) {
            seen.fetch_add(1, Ordering::SeqCst);
        }
    });
    let preview = t.preview(&t.kobo(), SyncDirection::ToDevice);
    named_once_as_too_long(&preview, t.emma);
    assert_eq!(lookups.load(Ordering::SeqCst), 0);
}

#[test]
fn the_review_names_a_left_out_file_only_for_its_own_book_when_two_books_share_its_title() {
    let t = through_a_copy_with_short_names();
    let mut namesake = piranesi();
    namesake.title = "Emma".into();
    namesake.authors = vec!["Frank Herbert".into()];
    let namesake_book = t.a.add(&t.library, &namesake);
    let mut on_kobo = KoboBook::new("Emma - Frank Herbert.epub", "Emma", "Frank Herbert");
    on_kobo.file = Some(ryn_fixtures::books::kepub(&emma(), "OEBPS"));
    write_device(&t.kobo(), &[on_kobo, emma_with_a_long_name()]);
    for book in [t.emma, namesake_book] {
        t.highlight_the_start(book);
    }

    let preview = t.preview(&t.kobo(), SyncDirection::ToDevice);
    let reasons_of = |book| -> Vec<&str> {
        let rows = preview.left_out_rows.iter();
        let rows = rows.filter(|row| row.book == Some(book));
        rows.map(|row| row.reason.as_str()).collect()
    };
    assert_eq!(reasons_of(t.emma), [too_long()]);
    let of_the_namesake = reasons_of(namesake_book);
    assert!(
        !of_the_namesake.is_empty() && !of_the_namesake.contains(&too_long().as_str()),
        "the rows of the server stay: {:?}",
        preview.left_out_rows
    );
}

#[test]
fn the_review_names_a_kindle_book_whose_file_name_the_copy_cannot_hold_once() {
    let t = Through::new();
    let path = long_name_on_the_kindle();
    let on_the_kindle = KindleBook::new(&path, emma(), 0xE33A);
    write_kindle_with_a_version(&t.kindle(), &[on_the_kindle]);
    t.sync(&t.kindle(), SyncDirection::FromDevice);
    assert_eq!(t.paths_of(t.emma), [path]);

    t.b.client.set_copy_name_limit(COPY_NAME_LIMIT);
    let preview = t.preview(&t.kindle(), SyncDirection::ToDevice);
    named_once_as_too_long(&preview, t.emma);
}

#[test]
fn your_devices_through_another_computer_lists_a_kindle_book_whose_file_name_the_copy_cannot_hold()
{
    let t = through_a_copy_with_short_names();
    let path = format!("documents/{}.mobi", long("坊っちゃんの本"));
    let other = BookSpec::new("坊っちゃん", "夏目漱石");
    let books = [
        KindleBook::new(&long_name_on_the_kindle(), emma(), 0xE33A),
        KindleBook::new(&path, other, 0xCA7),
    ];
    write_kindle_with_a_version(&t.kindle(), &books);

    let contents = t.b.client.device_books(&t.library).unwrap();
    assert_eq!(contents.in_library, [t.emma], "{contents:?}");
    let [listed] = &contents.not_in_library[..] else {
        panic!("{contents:?}");
    };
    let size = std::fs::metadata(t.kindle().join(&path)).unwrap().len();
    assert_eq!(
        (&*listed.title, &*listed.path, listed.size),
        ("坊っちゃん", &*path, Some(size))
    );
}

#[test]
fn your_devices_through_another_computer_lists_a_new_kobo_book_under_its_name_on_the_device() {
    let t = through_a_copy_with_short_names();
    write_device(&t.kobo(), &[]);
    let (long_name, short_name) = (long_name_on_the_kobo(), "Books/Notes of the reader.epub");
    std::fs::create_dir_all(t.kobo().join("Books")).unwrap();
    std::fs::write(t.kobo().join(&long_name), b"a new book").unwrap();
    std::fs::write(t.kobo().join(short_name), b"notes").unwrap();

    let contents = t.b.client.device_books(&t.library).unwrap();
    let mut listed: Vec<_> = contents
        .not_in_library
        .iter()
        .map(|book| {
            (
                &*book.path,
                &*book.title,
                book.size,
                book.in_device_database,
            )
        })
        .collect();
    listed.sort_unstable();
    let long_title = long("吾輩は猫である");
    let title_of_the_notes = "Notes of the reader";
    assert_eq!(
        listed,
        [
            (short_name, title_of_the_notes, Some(5), false),
            (&*long_name, &*long_title, Some(10), false),
        ]
    );
}

#[test]
fn a_folder_fault_of_another_e_reader_does_not_stop_a_send_through_another_mac() {
    let t = Through::new();
    write_kindle(&t.kindle(), &[]);
    t.send_piranesi();
    let documents = t.kindle().join("documents");
    // The recorded name is gone, so a search of the file reads the folder.
    std::fs::rename(
        documents.join("Piranesi - Susanna Clarke.mobi"),
        documents.join("piranesi - susanna clarke.mobi"),
    )
    .unwrap();

    write_device(&t.kobo(), &[]);
    let _fault = ryn_device::files::test_faults::fail_reads_of(&documents);
    t.send_piranesi();
    assert!(t.kobo().join(SENT).is_file());
}

#[test]
fn a_removal_through_another_mac_takes_off_a_long_name_and_drops_its_record() {
    let t = through_a_copy_with_short_names();
    let long_file = t.kobo().join(long_name_on_the_kobo());
    let recorded = || {
        let core = t.a.server.core();
        core.book_device_paths(&t.library, t.emma).unwrap().len()
    };
    for is_on_the_kobo in [true, false] {
        write_device(&t.kobo(), &[emma_with_a_long_name()]);
        t.sync(&t.kobo(), SyncDirection::FromDevice);
        assert_eq!(recorded(), 1);
        if !is_on_the_kobo {
            std::fs::remove_file(&long_file).unwrap();
        }
        t.b.client
            .remove_from_device(&t.library, t.emma, &t.kobo())
            .unwrap();
        assert!(!long_file.exists());
        assert_eq!(recorded(), 0, "{is_on_the_kobo}");
        std::fs::remove_dir_all(t.kobo()).unwrap();
    }
}

#[test]
fn a_sync_through_another_mac_rolls_back_a_stopped_write_of_the_kobo_database() {
    let t = Through::new();
    let state = || {
        let kobo = ryn_kobo::detect(&t.b.paths().mount_roots[0]).remove(0);
        let highlights = kobo.read_annotations().unwrap().len();
        (highlights, kobo.list_books().unwrap()[0].read_status)
    };
    write_device(&t.kobo(), &[with_a_highlight(piranesi_on_the_kobo())]);
    let database = t.kobo().join(".kobo/KoboReader.sqlite");
    ryn_fixtures::sqlite::write_hot_journal(&database, "DELETE FROM Bookmark;");
    assert_eq!(state(), (1, 1), "the committed rows");

    t.a.client
        .set_status(&t.library, t.piranesi, Some(ryn_api::ReadingStatus::ToRead))
        .unwrap();
    t.sync(&t.kobo(), SyncDirection::ToDevice);
    let journal = t.kobo().join(".kobo/KoboReader.sqlite-journal");
    assert!(!journal.exists(), "an old journal beside the new database");
    assert_eq!(state(), (1, 0));
}

#[test]
fn the_books_of_an_e_reader_come_into_the_library_of_another_mac() {
    let t = Through::of(Computer::new(), Computer::new(), Level::Admin);
    let on_kobo = |spec: BookSpec| {
        let path = format!("{}.epub", spec.title);
        let mut book = KoboBook::new(&path, &spec.title, &spec.authors[0]);
        book.file = Some(ryn_fixtures::books::epub(&spec));
        book
    };
    let new = BookSpec::new("Provenance", "Ann Leckie");
    write_device(&t.kobo(), &[on_kobo(piranesi()), on_kobo(new)]);

    let client = &t.b.client;
    let found = client.device_import_books(&t.library, &t.kobo()).unwrap();
    assert_eq!(found.in_library, 1);
    let keys: Vec<String> = found.books.iter().map(|book| book.key.clone()).collect();
    assert_eq!(keys, ["Provenance.epub"]);
    let looks = client.device_import_looks(&t.kobo(), &keys).unwrap();
    assert_eq!((looks.len(), looks[0].cannot.clone()), (1, None));

    let done = client
        .import_device_books(&t.library, &t.kobo(), &keys)
        .unwrap();
    assert_eq!((done.report.added.len(), done.fault), (1, None));
    let added = t.a.client.book(&t.library, done.report.added[0]).unwrap();
    assert_eq!(added.row.title, "Provenance");
    let is_here = |job: &ryn_api::Job| job.device.as_ref().is_some_and(|device| device.here);
    let mut jobs = client.jobs().unwrap();
    jobs.retain(is_here);
    assert_eq!(jobs.len(), 1, "{jobs:?}");
    assert_eq!(client.app_jobs().unwrap(), jobs);
}

#[test]
fn an_android_tolino_works_through_another_mac() {
    use ryn_fixtures::mtp::{Band, TOLINO_BOOK, TOLINO_HIGHLIGHT};
    let t = Through::new();
    let client = &t.b.client;
    let mount = t.b.mount("tolino");
    ryn_fixtures::mtp::write_device(Band::TolinoA4, &mount).unwrap();
    let files_of_the_user =
        || ["notes.txt", TOLINO_BOOK].map(|path| std::fs::read(mount.join(path)).unwrap());
    let before = files_of_the_user();

    let listed = client.device_books(&t.library).unwrap();
    assert_eq!(listed.in_library, [t.emma], "{listed:?}");
    t.sync(&mount, SyncDirection::FromDevice);
    let notes = t.a.client.book(&t.library, t.emma).unwrap().annotations;
    let notes: Vec<_> = notes.iter().map(|h| (&*h.source, &*h.text)).collect();
    assert!(notes.contains(&("tolino", TOLINO_HIGHLIGHT)), "{notes:?}");
    client.sync_counts(&t.library, &mount).unwrap();
    t.preview(&mount, SyncDirection::ToDevice);

    t.send_piranesi();
    let sent = mount.join(t.paths_of(t.piranesi).remove(0));
    assert_eq!(title_in(&sent).as_deref(), Some("Piranesi"));
    let again = client.send_to_device(&t.library, &[t.piranesi]).unwrap();
    assert_eq!(again.already_on_device, [t.piranesi], "{again:?}");
    client
        .remove_from_device(&t.library, t.piranesi, &mount)
        .unwrap();
    assert!(!sent.exists());
    assert!(files_of_the_user() == before);
}

#[test]
fn your_devices_through_another_computer_lists_a_tolino_book_whose_file_name_the_copy_cannot_hold()
{
    let t = through_a_copy_with_short_names();
    let mount = t.b.mount("tolino");
    std::fs::create_dir_all(mount.join(".tolino")).unwrap();
    std::fs::create_dir_all(mount.join("Books")).unwrap();
    let path = |name: &str| format!("Books/{}.epub", long(name));
    let other = BookSpec::new("Provenance", "Ann Leckie");
    for (name, spec) in [("吾輩は猫である", emma()), ("坊っちゃんの本", other)] {
        let epub = ryn_fixtures::books::epub(&spec);
        std::fs::write(mount.join(path(name)), epub).unwrap();
    }

    let contents = t.b.client.device_books(&t.library).unwrap();
    assert_eq!(contents.in_library, [t.emma], "{contents:?}");
    let [listed] = &contents.not_in_library[..] else {
        panic!("{contents:?}");
    };
    assert_eq!(listed.path, path("坊っちゃんの本"));
    assert_eq!(listed.title, "Provenance");
    assert_eq!(listed.author.as_deref(), Some("Ann Leckie"));
    assert!(listed.in_device_database);

    let preview = t.preview(&mount, SyncDirection::FromDevice);
    let rows = preview.left_out_rows.iter();
    let mut titles: Vec<&str> = rows.map(|row| row.book_title.as_str()).collect();
    titles.sort_unstable();
    assert_eq!(titles, ["Emma", "Provenance"]);
}

const FOLDER_OF_EMMA: &str = "documents/Jane Austen";

fn kindle_with_files_beside_emma(mount: &Path) {
    let path = format!("{FOLDER_OF_EMMA}/Emma.mobi");
    write_kindle(mount, &[KindleBook::new(&path, emma(), 0xE33A)]);
    let folder = mount.join(FOLDER_OF_EMMA);
    std::fs::write(folder.join("Emma.mbp"), b"the place of Emma").unwrap();
    std::fs::create_dir_all(folder.join("Emma.sdr")).unwrap();
    std::fs::write(folder.join("Emma.sdr/Emma.azw3f"), b"the state of Emma").unwrap();
}

#[test]
fn a_send_through_another_mac_removes_the_highlights_of_another_program_only_after_a_warning() {
    let t = Through::new();
    let mount = t.kindle();
    kindle_with_files_beside_emma(&mount);
    t.sync(&mount, SyncDirection::FromDevice);
    let files = t.b.client.device_files(&t.library, t.emma).unwrap();
    assert!(files[0].other_program, "{files:?}");
    let contents = || files_under(&mount.join(FOLDER_OF_EMMA));
    let file = mount.join(FOLDER_OF_EMMA).join("Emma.mobi");
    let (all, old) = (contents(), std::fs::read(&file).unwrap());

    for (was_warned, left) in [(true, std::slice::from_ref(&file)), (false, &all)] {
        let sent =
            t.b.client
                .send_to_mounted_device(&t.library, &[t.emma], &mount, was_warned)
                .unwrap();
        assert_eq!(sent.copied, [t.emma], "{sent:?}");
        assert_eq!(contents(), left, "warned: {was_warned}");
        let is_replaced = std::fs::read(&file).unwrap() != old;
        assert_eq!(is_replaced, was_warned);
        std::fs::remove_dir_all(&mount).unwrap();
        kindle_with_files_beside_emma(&mount);
    }
}

#[test]
fn a_failed_removal_through_another_mac_keeps_the_record_of_the_file() {
    let t = Through::new();
    let mount = t.kobo();
    write_device(&mount, &[piranesi_on_the_kobo()]);
    t.sync(&mount, SyncDirection::FromDevice);
    let file = mount.join(PIRANESI_ON_THE_KOBO);
    assert_eq!(t.paths_of(t.piranesi).len(), 1);
    let remove = || {
        t.b.client
            .remove_from_device(&t.library, t.piranesi, &mount)
    };

    let (plugged, unplugged) = (mount.clone(), t.b.paths().home.join("unplugged"));
    let away = unplugged.clone();
    t.a.server.watch_calls(move |call| {
        if matches!(call, Call::BookDevicePaths { .. }) {
            std::fs::rename(&plugged, &away).unwrap();
        }
    });
    let failed = remove();
    t.a.server.watch_calls(|_| {});
    std::fs::rename(&unplugged, &mount).unwrap();
    assert!(failed.is_err(), "the Kobo was not connected");
    assert!(file.is_file());
    assert_eq!(t.paths_of(t.piranesi).len(), 1, "the book page lost it");

    remove().unwrap();
    assert!(!file.exists());
    assert!(t.paths_of(t.piranesi).is_empty());
}

#[test]
fn a_second_removal_from_a_kindle_finishes_the_one_that_stopped() {
    let mac = Computer::new();
    let (library, book) = mac.library_with(&emma());
    a_second_removal_finishes_the_first(&mac, &library, book);
}

#[test]
fn a_second_removal_from_a_kindle_through_another_mac_finishes_the_one_that_stopped() {
    let t = Through::new();
    a_second_removal_finishes_the_first(&t.b, &t.library, t.emma);
}

fn a_second_removal_finishes_the_first(mac: &Computer, library: &ryn_api::LibraryId, book: BookId) {
    let mount = mac.mount("Kindle");
    kindle_with_files_beside_emma(&mount);
    let preview = mac
        .client
        .preview_device_sync(library, &mount, SyncDirection::FromDevice)
        .unwrap();
    let choices = crate::ereader_books::every_change();
    mac.client
        .apply_device_sync(library, preview.id, &choices)
        .unwrap();
    let files = || mac.client.device_files(library, book).unwrap().len();
    assert_eq!(files(), 1);

    let backups = mac.paths().app_support.join("kobo-backups");
    let beside = |name: &str| format!("{FOLDER_OF_EMMA}/{name}");
    let stopped = ryn_device::journal::Removal {
        book: beside("Emma.mobi"),
        beside: vec![beside("Emma.mbp"), beside("Emma.sdr")],
        folders: vec![FOLDER_OF_EMMA.into()],
    };
    ryn_device::journal::begin_removal(&mount, &backups, &stopped).unwrap();
    std::fs::remove_file(mount.join(&stopped.book)).unwrap();
    let stopped_removals = || {
        let folders = std::fs::read_dir(&backups).unwrap().flatten();
        let is_removal =
            |entry: &std::fs::DirEntry| entry.file_name().to_string_lossy().starts_with("removal-");
        folders.filter(is_removal).count()
    };
    assert_eq!(stopped_removals(), 1);

    mac.client
        .remove_from_device(library, book, &mount)
        .unwrap();
    assert!(!mount.join(FOLDER_OF_EMMA).exists());
    assert_eq!(stopped_removals(), 0);
    assert_eq!(files(), 0);
}
