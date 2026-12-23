//! A Kobo or a Kindle on Mac B, which shows the libraries of Mac A: the sync, "Send to
//! device", and "Remove from device" work on the copy of the device that Mac B uploads
//! (`DeviceCopy`, `crates/ryn-client/src/device.rs`), and give the result of the same
//! call on the Mac of the library.
//!
//! Two Macs in one process, as in `tests/two_macs.rs`: each Mac has its own library, and
//! Mac B pairs with Mac A over TCP on 127.0.0.1.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use ryn_api::calls::*;
use ryn_api::{
    BookEdit, BookId, BookQuery, Format, HighlightColor, LeftOutKind, LeftOutRow, Level, LibraryId,
    LinkState, NewHighlight, SyncChoices, SyncDirection, SyncItem, SyncPreview, Timestamp,
};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::kindle::{KindleBook, write_kindle};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_calibre_device_files, write_device};
use ryn_protocol::wire::Call;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

const PIRANESI: BookId = BookId(7);

struct Mac {
    _dir: tempfile::TempDir,
    paths: Paths,
    server: Arc<Server>,
    client: Client,
}

impl Mac {
    fn new(name: &str) -> Mac {
        Mac::in_dir(name, tempfile::tempdir().unwrap())
    }

    /// A Mac whose folders are on a file system that compares names byte for byte, as
    /// ext4, NTFS, and FAT on Linux do: `/dev/shm` on Linux. APFS and the ZFS of some
    /// containers find a name also in another Unicode form.
    fn on_byte_names(name: &str) -> Mac {
        let shm = Path::new("/dev/shm");
        let dir = if cfg!(target_os = "linux") && shm.is_dir() {
            tempfile::tempdir_in(shm).unwrap()
        } else {
            tempfile::tempdir().unwrap()
        };
        Mac::in_dir(name, dir)
    }

    fn in_dir(name: &str, dir: tempfile::TempDir) -> Mac {
        let mut paths = Paths::for_home(&dir.path().join("home"));
        paths.mount_roots = vec![dir.path().join("Volumes")];
        std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
        ServerConfig {
            enabled: true,
            port: 0,
            ..ServerConfig::default()
        }
        .save(&paths.app_support)
        .unwrap();
        let http = Arc::new(ryn_http::FakeHttp::new());
        let core = Arc::new(
            Core::new(
                paths.clone(),
                Services {
                    clock: StepClock::at(1_800_000_000_000, 1000),
                    secrets: Arc::new(MemorySecrets::default()),
                    http: http.clone(),
                    metadata_sources: Vec::new(),
                    sync_services: ryn_core::default_sync_services(
                        http,
                        ryn_sync::DeveloperKey {
                            key: "k".into(),
                            secret: "s".into(),
                        },
                    ),
                    dictionaries: ryn_dict::Dictionaries::default(),
                    speaker: Arc::new(ryn_speech::Silent),
                },
            )
            .unwrap(),
        );
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(
            core.clone(),
            StepClock::at(1_800_000_000_000, 1000),
            lock,
            name.to_owned(),
        )
        .unwrap();
        server.start().unwrap();
        let client = Client::new(
            core.clone(),
            Host::InProcess(server.clone()),
            Identity {
                mac_id: core.device_id().to_owned(),
                mac_name: name.to_owned(),
            },
            Arc::new(MemorySecrets::default()),
            Arc::new(NoAgent),
        );
        Mac {
            _dir: dir,
            paths,
            server,
            client,
        }
    }

    fn address(&self) -> String {
        self.server.tcp_address().unwrap().to_string()
    }

    fn library_with_books(&self) -> LibraryId {
        let root = self.paths.home.join("Calibre Library");
        ryn_fixtures::calibre::write_standard_library(&root);
        self.client.import_calibre(None).unwrap().library.id
    }

    fn pair_with(&self, other: &Mac, level: Level) {
        let code = other.client.new_pairing_code(level).unwrap();
        let connection = self.client.connect_to(&other.address()).unwrap();
        assert!(
            matches!(
                connection.state,
                LinkState::NeedsPairing | LinkState::Removed
            ),
            "{connection:?}"
        );
        let connection = self.client.pair_with_code(&code.code).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    }

    fn kobo(&self) -> PathBuf {
        self.paths.mount_roots[0].join("KOBOeReader")
    }

    fn kindle(&self) -> PathBuf {
        self.paths.mount_roots[0].join("Kindle")
    }

    fn book_titled(&self, library: &LibraryId, title: &str) -> BookId {
        self.client
            .list_books(library, &BookQuery::default())
            .unwrap()
            .into_iter()
            .find(|b| b.title == title)
            .unwrap()
            .id
    }

    fn preview(&self, library: &LibraryId, device: &Path, direction: SyncDirection) -> SyncPreview {
        self.client
            .preview_device_sync(library, device, direction)
            .unwrap()
    }

    /// A sync of the device at `device` with `library`, with every change.
    fn sync(&self, library: &LibraryId, device: &Path, direction: SyncDirection) -> SyncPreview {
        let preview = self.preview(library, device, direction);
        self.client
            .apply_device_sync(
                library,
                preview.id,
                &SyncChoices {
                    merge: true,
                    unchecked: Vec::new(),
                },
            )
            .unwrap();
        preview
    }
}

fn spec_of(id: i64) -> ryn_fixtures::books::BookSpec {
    ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.id == id)
        .unwrap()
        .spec
}

// The KRDS form of `docs/clean-room/kindle-krds.md`: the signature, a long, the count of
// the entries, and each entry as a named object.
fn krds_string(text: &str) -> Vec<u8> {
    let mut out = vec![0x03, 0x00];
    out.extend((text.len() as u16).to_be_bytes());
    out.extend(text.as_bytes());
    out
}

fn krds_object(name: &str, values: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0xFE, 0x00];
    out.extend((name.len() as u16).to_be_bytes());
    out.extend(name.as_bytes());
    for value in values {
        out.extend(value);
    }
    out.push(0xFF);
    out
}

fn krds_file(entries: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0, 0, 0, 0, 0, 0x1A, 0xB1, 0x26];
    out.push(0x02);
    out.extend(1i64.to_be_bytes());
    out.push(0x01);
    out.extend((entries.len() as i32).to_be_bytes());
    for entry in entries {
        out.extend(entry);
    }
    out
}

/// 2026-01-01T00:00:00Z: the last time that the user read Emma on the Kindle.
const READ_ON_THE_KINDLE: i64 = 1_767_225_600_000;

/// A Kindle of firmware 5 with Emma, read to the middle on 1 January. The first KRDS
/// file holds `lpr` in its old form, without a time.
fn kindle_with_emma(mount: &Path) {
    let emma = KindleBook::new("documents/Emma - Jane Austen.mobi", spec_of(3), 0xE33A);
    let middle = emma.html().len() / 2;
    write_kindle(mount, &[emma]);
    std::fs::write(
        mount.join("system/version.txt"),
        "Kindle 5.16.2.1.1 (1234)\n",
    )
    .unwrap();
    let sdr = mount.join("documents/Emma - Jane Austen.sdr");
    std::fs::create_dir_all(&sdr).unwrap();
    let first = sdr.join("Emma - Jane Austen.mbs");
    std::fs::write(
        &first,
        krds_file(&[krds_object("lpr", &[krds_string(&middle.to_string())])]),
    )
    .unwrap();
    std::fs::File::options()
        .write(true)
        .open(&first)
        .unwrap()
        .set_modified(SystemTime::UNIX_EPOCH + Duration::from_millis(READ_ON_THE_KINDLE as u64))
        .unwrap();
}

#[test]
fn a_kindle_book_keeps_the_time_of_its_last_reading() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library_a = a.library_with_books();
    let library_b = b.library_with_books();
    kindle_with_emma(&b.kindle());
    let last_read = |mac: &Mac, library: &LibraryId| {
        mac.client
            .list_books(library, &BookQuery::default())
            .unwrap()
            .into_iter()
            .find(|b| b.title == "Emma")
            .unwrap()
            .last_read
    };

    // Mac B syncs its Kindle with its own library: Emma was last read on 1 January.
    let preview = b.sync(&library_b, &b.kindle(), SyncDirection::FromDevice);
    assert!(!preview.rows.is_empty(), "{preview:?}");
    assert_eq!(
        last_read(&b, &library_b),
        Some(Timestamp(READ_ON_THE_KINDLE)),
        "control: the local sync takes the time of the Kindle's file"
    );

    // The same Kindle on Mac B, which now shows the libraries of Mac A.
    b.pair_with(&a, Level::Reading);
    b.sync(&library_a, &b.kindle(), SyncDirection::FromDevice);
    assert_eq!(
        last_read(&a, &library_a),
        Some(Timestamp(READ_ON_THE_KINDLE)),
        "through another Mac, the progress of Emma is recorded as read at the time of the \
         device copy, not at the time that the Kindle's file gives"
    );
}

/// Piranesi on a Kobo at `mount`, as the KEPUB of the standard book, opened, with no Kobo
/// highlight.
fn piranesi_on_kobo(mount: &Path) {
    piranesi_with_highlights(mount, Vec::new());
}

/// [`piranesi_on_kobo`] with the Kobo highlights `highlights`.
fn piranesi_with_highlights(mount: &Path, highlights: Vec<KoboHighlight>) {
    let mut book = KoboBook::new(
        "Susanna Clarke/Piranesi - Susanna Clarke.kepub.epub",
        "Piranesi",
        "Susanna Clarke",
    );
    book.read_status = 1;
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(&spec_of(7), "OEBPS"));
    book.chapters = vec![
        ("text/chapter1.xhtml".into(), Some("The First Hall".into())),
        (
            "text/chapter2.xhtml".into(),
            Some("The Drowned Halls".into()),
        ),
    ];
    book.highlights = highlights;
    write_device(mount, std::slice::from_ref(&book));
}

#[test]
fn a_library_highlight_goes_to_a_kobo_book_without_kobo_highlights() {
    const QUOTE: &str = "I keep a list of the statues that I like best, and why.";
    let adds_the_quote = |preview: &SyncPreview| {
        preview
            .rows
            .iter()
            .any(|r| matches!(&r.item, SyncItem::AddHighlight { text, .. } if text == QUOTE))
    };
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);

    // A highlight of the library, made on Mac A.
    let epub = a.server.core().book_file(&library, PIRANESI).unwrap();
    let text = ryn_formats::BookText::open(&epub)
        .unwrap()
        .chapter("OEBPS/text/chapter1.xhtml")
        .unwrap()
        .text();
    let at = text.find(QUOTE).unwrap();
    let start = text[..at].chars().count() as u32;
    let end = start + QUOTE.chars().count() as u32;
    a.client
        .create_highlight(
            &library,
            PIRANESI,
            &NewHighlight {
                chapter: 0,
                start,
                end,
                color: HighlightColor::Green,
                note: None,
            },
        )
        .unwrap();

    // The same Kobo state on Mac A: Readwyn → Device places the highlight.
    piranesi_on_kobo(&a.kobo());
    let direct = a.preview(&library, &a.kobo(), SyncDirection::ToDevice);
    assert!(
        adds_the_quote(&direct),
        "control: on the Mac of the library the highlight goes to the Kobo: {:?} {:?}",
        direct.notes,
        direct.left_out_rows
    );

    // The Kobo on Mac B, which shows the library of Mac A.
    piranesi_on_kobo(&b.kobo());
    let through = b.preview(&library, &b.kobo(), SyncDirection::ToDevice);
    assert!(
        adds_the_quote(&through),
        "Readwyn → Device through another Mac must place the library highlight in the book \
         on the Kobo, as on the Mac of the library; it left it out because the uploaded copy \
         holds an empty placeholder for the book file: notes {:?}, left out {:?}",
        through.notes,
        through.left_out_rows
    );
}

/// A Kobo under `mount_root` whose SD card holds Piranesi as a KEPUB, with one Kobo
/// highlight (`kobo-1`) of the second sentence of the first chapter. Returns its text.
fn piranesi_on_the_card(mount_root: &Path) -> String {
    const BOOK_PATH: &str = "Susanna Clarke/Piranesi - Susanna Clarke.kepub.epub";
    let spec = spec_of(7);
    let mut book = KoboBook::new(BOOK_PATH, "Piranesi", "Susanna Clarke");
    book.on_card = true;
    book.read_status = 1;
    book.opf_folder = Some("OEBPS".into());
    book.chapters = vec![
        ("text/chapter1.xhtml".into(), Some("The First Hall".into())),
        (
            "text/chapter2.xhtml".into(),
            Some("The Drowned Halls".into()),
        ),
    ];
    let spans = ryn_fixtures::books::kepub_spans(&spec.chapters[0]);
    let (span, sentence) = spans[0][1].clone();
    let text = sentence.trim_end().to_owned();
    let mut highlight = KoboHighlight::new("kobo-1", "text/chapter1.xhtml", &text, None);
    highlight.start = Some((span.clone(), 0));
    highlight.end = Some((span, text.chars().count() as u32));
    book.highlights = vec![highlight];
    write_device(&mount_root.join("KOBOeReader"), std::slice::from_ref(&book));
    // The card: calibre marks it with the location code `A`, and the book file is
    // on it.
    let card = mount_root.join("KOBO SD");
    write_calibre_device_files(&card, "A", &[]);
    let file = card.join(BOOK_PATH);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, ryn_fixtures::books::kepub(&spec, "OEBPS")).unwrap();
    text
}

#[test]
fn a_highlight_of_a_book_on_the_kobo_card_keeps_its_place() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let text = piranesi_on_the_card(&b.paths.mount_roots[0]);

    // Control: on Mac B itself, the Kobo has its card, and the highlight is at its place
    // in the KEPUB on the card, with an anchor in the library's EPUB.
    let kobo = ryn_kobo::detect(&b.paths.mount_roots[0]).remove(0);
    assert!(kobo.card.is_some(), "the card belongs to the Kobo");
    let found = kobo.read_annotations().unwrap();
    let on_card = found.iter().find(|a| a.id == "kobo-1").unwrap();
    assert!(on_card.on_card);
    let epub = a.server.core().book_file(&library, PIRANESI).unwrap();
    let captures = kobo.capture(&[on_card], Some((&epub, "any")));
    assert!(
        captures.get("kobo-1").is_some_and(|c| c.anchor.is_some()),
        "control: the highlight has its place in the book on the card: {captures:?}"
    );

    // Device → Readwyn on Mac B, through the server of Mac A.
    b.sync(&library, &b.kobo(), SyncDirection::FromDevice);
    let highlight = a
        .client
        .book(&library, PIRANESI)
        .unwrap()
        .annotations
        .into_iter()
        .find(|h| h.id == "kobo-1")
        .expect("the Kobo highlight came to the library");
    assert_eq!(highlight.text, text);
    assert!(
        highlight.anchor.is_some() && highlight.location.is_some() && highlight.context.is_some(),
        "a highlight of a book on the Kobo's card must come with its anchor, its page, and its \
         context also through another Mac: {highlight:?}"
    );
}

/// The library's own Dune as a KEPUB on the Kobo, under a file name in decomposed form
/// (`E` + U+0301 for `É`), with one highlight in paragraph 3 of chapter 2.
fn dune_with_a_decomposed_name() -> KoboBook {
    let mut book = KoboBook::new(
        "Frank Herbert/Dune - E\u{301}dition de poche.kepub.epub",
        "Dune",
        "Frank Herbert",
    );
    book.read_status = 1;
    book.percent_read = 50;
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(&spec_of(1), "OEBPS"));
    book.chapters = vec![
        ("text/chapter1.xhtml".into(), Some("Book One".into())),
        ("text/chapter2.xhtml".into(), Some("Book Two".into())),
    ];
    let mut sand = KoboHighlight::new("sand", "text/chapter2.xhtml", "sand sand", None);
    sand.start = Some(("kobo.3.1".into(), 0));
    sand.end = Some(("kobo.3.1".into(), 9));
    book.highlights = vec![sand];
    book
}

#[test]
fn a_kobo_book_with_a_decomposed_file_name_keeps_the_place_of_its_highlight() {
    let a = Mac::new("Mac A");
    let b = Mac::on_byte_names("Mac B");
    let library_a = a.library_with_books();
    let library_b = b.library_with_books();
    write_device(&b.kobo(), &[dune_with_a_decomposed_name()]);
    let adds_sand = |preview: &SyncPreview| {
        assert!(
            preview.rows.iter().any(
                |r| matches!(&r.item, SyncItem::AddHighlight { text, .. } if text == "sand sand")
            ),
            "{:?}",
            preview.rows
        );
    };

    // Mac B syncs its Kobo with its own library: the highlight gets its place.
    adds_sand(&b.sync(&library_b, &b.kobo(), SyncDirection::FromDevice));
    let dune_b = b.book_titled(&library_b, "Dune");
    let here = b.client.book(&library_b, dune_b).unwrap();
    let here = here.annotations.iter().find(|h| h.id == "sand").unwrap();
    assert!(
        here.anchor.is_some(),
        "control: the local sync places the highlight: {here:?}"
    );

    // The same Kobo on Mac B, which now shows the libraries of Mac A.
    b.pair_with(&a, Level::Reading);
    adds_sand(&b.sync(&library_a, &b.kobo(), SyncDirection::FromDevice));
    let dune_a = a.book_titled(&library_a, "Dune");
    let there = a.client.book(&library_a, dune_a).unwrap();
    let there = there.annotations.iter().find(|h| h.id == "sand").unwrap();
    assert!(
        there.anchor.is_some() && there.location.is_some(),
        "through another Mac, the Kobo highlight of a book whose file name is in decomposed \
         form comes in without its place: the device copy read the book at the composed \
         path and uploaded an empty placeholder: {there:?}"
    );
}

#[test]
fn remove_from_device_takes_a_kobo_rtf_off_also_through_another_mac() {
    /// The RTF of Emma that the reader copied to the Kobo (a Kobo reads RTF).
    const RTF: &[u8] = b"{\\rtf1\\ansi Emma Woodhouse, handsome, clever, and rich.}";
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library_a = a.library_with_books();
    let library_b = b.library_with_books();

    // A Kobo on Mac B that holds Emma as an RTF file, with its row in the database.
    let mount = b.kobo();
    let mut on_kobo = KoboBook::new("Books/Emma.rtf", "Emma", "Jane Austen");
    on_kobo.file = Some(RTF.to_vec());
    write_device(&mount, &[on_kobo]);
    let rtf = mount.join("Books/Emma.rtf");
    assert!(rtf.is_file());

    // Control: Mac B syncs the Kobo with its own library, and "Remove from device"
    // deletes the RTF.
    b.sync(&library_b, &mount, SyncDirection::FromDevice);
    let emma_b = b.book_titled(&library_b, "Emma");
    let files = b.client.device_files(&library_b, emma_b).unwrap();
    assert_eq!(
        files.len(),
        1,
        "control: the book screen shows the RTF: {files:?}"
    );
    b.client
        .remove_from_device(&library_b, emma_b, &mount)
        .unwrap();
    assert!(!rtf.exists(), "control: the local removal deletes the RTF");

    // The reader copies the RTF to the Kobo again. The same Kobo on Mac B, which now
    // shows the libraries of Mac A.
    std::fs::write(&rtf, RTF).unwrap();
    b.pair_with(&a, Level::Reading);
    b.sync(&library_a, &mount, SyncDirection::FromDevice);
    let emma_a = b.book_titled(&library_a, "Emma");
    let files = b.client.device_files(&library_a, emma_a).unwrap();
    assert_eq!(files.len(), 1, "the book screen shows the RTF: {files:?}");
    let removed = b.client.remove_from_device(&library_a, emma_a, &mount);
    assert!(
        removed.is_ok() && !rtf.exists(),
        "through another Mac, \"Remove from device\" of a book that the Kobo keeps as an RTF \
         fails, because the device copy has no file for it: {removed:?}, the file is still \
         there: {}",
        rtf.exists()
    );
}

#[test]
fn send_to_device_reaches_a_kindle_without_books_also_through_another_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library_a = a.library_with_books();
    let library_b = b.library_with_books();
    let dune_a = a.book_titled(&library_a, "Dune");
    let dune_b = b.book_titled(&library_b, "Dune");

    // A classic Kindle on Mac B with no book in `documents/`.
    let mount = b.kindle();
    write_kindle(&mount, &[]);
    let sent = mount.join("documents/Dune - Frank Herbert.mobi");

    // Control: Mac B sends Dune from its own library, then removes it again with
    // "Remove from device". The Kindle has an empty `documents/` again.
    let report = b.client.send_to_device(&library_b, &[dune_b]).unwrap();
    assert_eq!(report.copied, [dune_b], "{report:?}");
    assert!(sent.is_file(), "control: the local send writes the book");
    b.client
        .remove_from_device(&library_b, dune_b, &mount)
        .unwrap();
    assert!(!sent.exists());
    assert!(
        mount.join("documents").is_dir(),
        "control: the removal keeps `documents/`"
    );

    // The same Kindle on Mac B, which now shows the libraries of Mac A.
    b.pair_with(&a, Level::Reading);
    let report = b.client.send_to_device(&library_a, &[dune_a]);
    assert!(
        matches!(&report, Ok(r) if r.copied == [dune_a]) && sent.is_file(),
        "through another Mac, \"Send to device\" to a Kindle whose `documents/` holds no book \
         fails, because the empty folder never reaches the server: {report:?}"
    );
}

/// A send and a list of books that name their e-reader use that e-reader, not the first one,
/// with the library of this Mac and through another Mac. If that e-reader left, nothing goes
/// to the other one.
#[test]
fn a_send_to_a_named_e_reader_never_goes_to_another_one() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library_a = a.library_with_books();
    let library_b = b.library_with_books();
    let first = b.kindle().with_file_name("A Kindle");
    let named = b.kindle();
    let path = "documents/Dune - Frank Herbert.mobi";
    write_kindle(&first, &[]);
    let send = |library: &LibraryId| {
        let dune = b.book_titled(library, "Dune");
        write_kindle(&named, &[]);
        assert_eq!(b.client.detect_devices().unwrap()[0].mount_point, first);
        let report = b.client.send_to_mounted_device(library, &[dune], &named);
        assert_eq!(report.unwrap().copied, [dune]);
        assert!(named.join(path).is_file());
        for (mount, books) in [(&first, vec![]), (&named, vec![dune])] {
            let contents = b.client.mounted_device_books(library, mount).unwrap();
            assert_eq!(contents.in_library, books, "{mount:?}");
        }

        std::fs::remove_dir_all(&named).unwrap();
        let gone = b.client.send_to_mounted_device(library, &[dune], &named);
        assert_eq!(gone.unwrap_err().kind, ryn_api::ErrorKind::NotConnected);
        assert!(!first.join(path).exists(), "the send went to {first:?}");
    };
    send(&library_b);
    b.pair_with(&a, Level::Reading);
    send(&library_a);
}

/// The backups of the e-readers are on the computer that the e-reader is connected to.
/// While Mac B shows the libraries of Mac A, Settings › E-readers on Mac B lists and
/// restores the backups of Mac B, never the backups of Mac A.
#[test]
fn settings_restores_a_backup_of_this_mac_also_while_it_shows_another_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    a.library_with_books();
    let mbp = "documents/Dune - Frank Herbert.mbp";
    let mount = b.kindle();
    write_kindle(&mount, &[]);
    std::fs::write(mount.join(mbp), b"after the backup").unwrap();
    let backup = |mac: &Mac, name: &str, text: &[u8]| {
        let folder = mac.paths.app_support.join("kobo-backups").join(name);
        std::fs::create_dir_all(folder.join("documents")).unwrap();
        std::fs::write(folder.join(mbp), text).unwrap();
    };
    backup(&b, "2026-09-01T10-00-00Z-kindle", b"the backup of Mac B");
    backup(&a, "2026-09-02T10-00-00Z-kindle", b"the backup of Mac A");

    b.pair_with(&a, Level::Reading);
    let names: Vec<String> = b
        .client
        .device_backups()
        .unwrap()
        .into_iter()
        .map(|backup| backup.name)
        .collect();
    assert_eq!(names, ["2026-09-01T10-00-00Z-kindle"]);
    let report = b
        .client
        .restore_device_backup(&mount, "2026-09-01T10-00-00Z-kindle")
        .unwrap();
    assert_eq!(
        std::fs::read(mount.join(mbp)).unwrap(),
        b"the backup of Mac B"
    );
    let undo = report.backup.expect("a backup of the replaced file");
    assert!(
        b.paths
            .app_support
            .join("kobo-backups")
            .join(&undo)
            .is_dir(),
        "the backup that undoes the restore is on Mac B: {undo}"
    );
}

#[test]
fn remove_from_device_takes_a_book_off_the_kobo_card_through_another_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    piranesi_on_the_card(&b.paths.mount_roots[0]);
    let on_card = b.paths.mount_roots[0]
        .join("KOBO SD")
        .join("Susanna Clarke/Piranesi - Susanna Clarke.kepub.epub");

    // The sync records the book on the card; "Remove from device" through the server of
    // Mac A then takes the file off the card, and leaves the device and the card whole.
    b.sync(&library, &b.kobo(), SyncDirection::FromDevice);
    let removed = b.client.remove_from_device(&library, PIRANESI, &b.kobo());
    assert!(
        removed.is_ok() && !on_card.exists(),
        "through another Mac, \"Remove from device\" of a book on the card of the Kobo must \
         remove its file from the card: {removed:?}, the file is still there: {}",
        on_card.exists()
    );
    assert!(b.kobo().join(".kobo/KoboReader.sqlite").is_file());
    assert!(
        b.paths.mount_roots[0]
            .join("KOBO SD/driveinfo.calibre")
            .is_file()
    );
}

#[test]
fn a_second_send_through_another_mac_updates_the_row_and_keeps_the_reading_state() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let mount = b.kobo();
    write_device(&mount, &[]);

    // The first send through Mac B writes Piranesi to the Kobo on Mac B.
    let first = b.client.send_to_device(&library, &[PIRANESI]).unwrap();
    assert_eq!(first.copied, [PIRANESI], "precondition: {first:?}");
    let files = b.client.device_files(&library, PIRANESI).unwrap();
    assert_eq!(files.len(), 1, "precondition: {files:?}");
    let path = files[0].path.clone();
    let bytes = std::fs::read(mount.join(&path)).unwrap();

    // The Kobo adds the book when it leaves USB mode, and the reader reads 40 % of it.
    // The book has no highlight on the Kobo.
    std::fs::remove_dir_all(mount.join(".kobo")).unwrap();
    let mut on_kobo = KoboBook::new(&path, "Piranesi", "Susanna Clarke");
    on_kobo.read_status = 1;
    on_kobo.percent_read = 40;
    on_kobo.date_last_read = Some("2026-11-20T08:00:00.000".into());
    on_kobo.file = Some(bytes.clone());
    write_device(&mount, &[on_kobo]);

    // The reader corrects the title on Mac A and sends the book again through Mac B, as
    // the sheet of "Edit details" tells.
    let edit = BookEdit {
        title: Some("Piranesi: A Novel".into()),
        ..BookEdit::default()
    };
    a.client.edit_details(&library, PIRANESI, &edit).unwrap();
    let again = b.client.send_to_device(&library, &[PIRANESI]).unwrap();
    assert_eq!(again.copied, [PIRANESI], "{again:?}");

    // Control: the new file with the new details (and a new size) is on the Kobo.
    let file = ryn_formats::read_metadata(&mount.join(&path), Format::Epub).unwrap();
    assert_eq!(file.title.as_deref(), Some("Piranesi: A Novel"), "control");
    let size = std::fs::metadata(mount.join(&path)).unwrap().len();
    assert_ne!(size, bytes.len() as u64, "control: the file changed size");

    // The row of the book must have the new details (and the size of the new file), as
    // after the same send on the Mac of the library. Else the Kobo sees a file whose size
    // differs from `___FileSize` and adds the book again as a new book, without its
    // reading state and its collections.
    let device = ryn_kobo::detect(&b.paths.mount_roots[0]).remove(0);
    let rows: Vec<(String, String, i64)> = device
        .list_books()
        .unwrap()
        .into_iter()
        .filter(|book| book.in_database)
        .map(|book| (book.path, book.title, book.read_status))
        .collect();
    assert_eq!(
        rows,
        [(path.clone(), "Piranesi: A Novel".to_owned(), 1)],
        "through another Mac, the second send of a book that the Kobo has added wrote the new \
         file but left the row of the book with the old details and the old size: the copy \
         of the device must hold the file of each book of the send in full, so that the send \
         sees a file that differs only in its package document and updates the row"
    );
}

/// Every file under `dir`.
fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            files_under(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// The books of the Kobo under `mount_root` that have a row: path, title, reading state,
/// and the card.
fn kobo_rows(mount_root: &Path) -> Vec<(String, String, i64, bool)> {
    ryn_kobo::detect(mount_root)
        .remove(0)
        .list_books()
        .unwrap()
        .into_iter()
        .map(|book| {
            assert!(book.in_database, "a book file without a row: {book:?}");
            (book.path, book.title, book.read_status, book.on_card)
        })
        .collect()
}

/// The fault is on a computer that compares names byte for byte (Linux, Windows). APFS
/// finds a name also in another Unicode form, so a test folder on a Mac cannot hold the
/// decomposed name apart from the composed path.
#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "APFS finds a name in any Unicode form by design"
)]
fn a_second_send_through_another_computer_keeps_the_row_of_a_book_with_a_decomposed_name() {
    // The title as the library has it, in composed form (NFC).
    const TITLE: &str = "Piranesi (\u{c9}dition fran\u{e7}aise)";
    // Both computers compare names byte for byte, as Linux and Windows do.
    let a = Mac::on_byte_names("Mac A");
    let b = Mac::on_byte_names("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let title = BookEdit {
        title: Some(TITLE.into()),
        ..BookEdit::default()
    };
    a.client.edit_details(&library, PIRANESI, &title).unwrap();
    let mount = b.kobo();
    write_device(&mount, &[]);

    // The first send writes the book; the library records its path in composed form.
    let first = b.client.send_to_device(&library, &[PIRANESI]).unwrap();
    assert_eq!(first.copied, [PIRANESI], "precondition: {first:?}");
    let files = b.client.device_files(&library, PIRANESI).unwrap();
    assert_eq!(files.len(), 1, "precondition: {files:?}");
    let path = files[0].path.clone();
    let decomposed = path
        .replace('\u{c9}', "E\u{301}")
        .replace('\u{e7}', "c\u{327}");
    assert_ne!(
        decomposed, path,
        "precondition: the recorded path is composed"
    );
    let bytes = std::fs::read(mount.join(&path)).unwrap();

    // The Kobo adds the book (its database names the file in NFC), and the reader reads
    // 40 % of it. The file name on the FAT volume is in decomposed form, as macOS writes a
    // name to a FAT volume: the book went to the Kobo from a Mac.
    std::fs::remove_dir_all(mount.join(".kobo")).unwrap();
    let mut on_kobo = KoboBook::new(&path, TITLE, "Susanna Clarke");
    on_kobo.read_status = 1;
    on_kobo.percent_read = 40;
    on_kobo.date_last_read = Some("2026-11-20T08:00:00.000".into());
    on_kobo.file = Some(bytes.clone());
    write_device(&mount, &[on_kobo]);
    std::fs::rename(mount.join(&path), mount.join(&decomposed)).unwrap();
    assert!(
        !mount.join(&path).exists() && mount.join(&decomposed).is_file(),
        "precondition: a file system that compares names byte for byte"
    );

    // The reader corrects the details on Mac A and sends the book again through Mac B,
    // as the sheet of "Edit details" tells.
    let edit = BookEdit {
        title: Some(format!("{TITLE}: A Novel")),
        description: Some(Some("A house of endless halls.".into())),
        ..BookEdit::default()
    };
    a.client.edit_details(&library, PIRANESI, &edit).unwrap();
    let again = b.client.send_to_device(&library, &[PIRANESI]).unwrap();
    assert!(again.skipped.is_empty(), "{again:?}");
    assert_eq!(again.copied, [PIRANESI], "{again:?}");

    // The copy of the Kobo that Mac B uploaded for the send is in the uploads of Mac A.
    let mut uploaded = Vec::new();
    files_under(
        &a.paths.cache_root.join("Server").join("uploads"),
        &mut uploaded,
    );
    let copies: Vec<&PathBuf> = uploaded
        .iter()
        .filter(|file| file.ends_with(&decomposed))
        .collect();
    assert!(
        !copies.is_empty(),
        "control: the copy of the send names the file of the book: {uploaded:?}"
    );
    for copy in copies {
        let len = std::fs::metadata(copy).unwrap().len();
        assert!(
            len > 0,
            "through another computer, the device copy of \"Send to device\" must hold the \
             file of the book of the send in full, also when the library records its path \
             in composed form and the file name on the Kobo is decomposed: {} bytes on the \
             Kobo, {len} in the copy",
            bytes.len()
        );
    }

    // The new file took the place of the file of the book, and the row has the new
    // details: the Kobo keeps the book with its reading state.
    let size = std::fs::metadata(mount.join(&decomposed)).unwrap().len();
    assert_ne!(size, bytes.len() as u64, "the file of the book changed");
    assert!(
        !mount.join(&path).exists(),
        "the send must write over the file of the book, not beside it"
    );
    assert_eq!(
        kobo_rows(&b.paths.mount_roots[0]),
        [(path.clone(), format!("{TITLE}: A Novel"), 1, false)],
        "the row of the book must have the new details and keep its reading state"
    );
}

#[test]
fn a_second_send_through_another_computer_keeps_the_row_of_a_card_book_in_another_case() {
    const STORED: &str = "books/Susanna Clarke - Piranesi.kepub.epub";
    let a = Mac::on_byte_names("Mac A");
    let b = Mac::on_byte_names("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let mount = b.kobo();
    let card = b.paths.mount_roots[0].join("KOBO SD");
    write_device(&mount, &[]);

    // The first send writes the file of the book.
    let first = b.client.send_to_device(&library, &[PIRANESI]).unwrap();
    assert_eq!(first.copied, [PIRANESI], "precondition: {first:?}");
    let path = b.client.device_files(&library, PIRANESI).unwrap()[0]
        .path
        .clone();
    assert_eq!(path, "Books/Susanna Clarke - Piranesi.kepub.epub");
    let bytes = std::fs::read(mount.join(&path)).unwrap();
    std::fs::remove_file(mount.join(&path)).unwrap();

    // The book is on the card of the Kobo, which has added it; a sync records its path
    // on the card.
    let on_card = |path: &str| {
        let mut book = KoboBook::new(path, "Piranesi", "Susanna Clarke");
        book.on_card = true;
        book.read_status = 1;
        book.percent_read = 40;
        book.date_last_read = Some("2026-11-20T08:00:00.000".into());
        book
    };
    std::fs::remove_dir_all(mount.join(".kobo")).unwrap();
    write_device(&mount, &[on_card(&path)]);
    write_calibre_device_files(&card, "A", &[]);
    std::fs::create_dir_all(card.join("Books")).unwrap();
    std::fs::write(card.join(&path), &bytes).unwrap();
    b.sync(&library, &b.kobo(), SyncDirection::FromDevice);
    let files = b.client.device_files(&library, PIRANESI).unwrap();
    assert_eq!(
        files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(),
        [format!("card:{path}")],
        "precondition"
    );

    // The card stores the folder in lowercase, and the Kobo names the file as the card
    // stores it. The FAT volume finds the recorded path in any letter case.
    std::fs::rename(card.join("Books"), card.join("books")).unwrap();
    std::fs::remove_dir_all(mount.join(".kobo")).unwrap();
    write_device(&mount, &[on_card(STORED)]);
    let files = b.client.device_files(&library, PIRANESI).unwrap();
    assert_eq!(
        files.len(),
        1,
        "the file of the book on the card is found in another letter case: {files:?}"
    );

    let edit = BookEdit {
        title: Some("Piranesi: A Novel".into()),
        ..BookEdit::default()
    };
    a.client.edit_details(&library, PIRANESI, &edit).unwrap();
    let again = b.client.send_to_device(&library, &[PIRANESI]).unwrap();
    assert!(again.skipped.is_empty(), "{again:?}");
    assert_eq!(again.copied, [PIRANESI], "{again:?}");

    let size = std::fs::metadata(card.join(STORED)).unwrap().len();
    assert_ne!(size, bytes.len() as u64, "the file of the book changed");
    let mut on_the_card = Vec::new();
    files_under(&card, &mut on_the_card);
    let books: Vec<&PathBuf> = on_the_card
        .iter()
        .filter(|file| file.to_string_lossy().ends_with(".epub"))
        .collect();
    assert_eq!(
        books.len(),
        1,
        "one file of the book on the card: {books:?}"
    );
    assert!(
        !mount.join(&path).exists(),
        "the send writes to the card, not to the main storage"
    );
    assert_eq!(
        kobo_rows(&b.paths.mount_roots[0]),
        [(STORED.to_owned(), "Piranesi: A Novel".to_owned(), 1, true)],
        "the row of the book on the card must have the new details and keep its reading state"
    );
}

/// The largest name, in bytes of UTF-8, that the device copy of Mac B holds in the tests
/// below. A test folder (APFS, ext4) cannot hold a name over 255 bytes, so it cannot hold
/// the long name of a FAT volume (255 UTF-16 units: 100 CJK characters are 300 bytes).
/// The copy gets a lower limit, and a name over it stands for such a name.
const COPY_NAME_LIMIT: usize = 64;

/// Emma on the Kobo under a CJK file name that is longer than [`COPY_NAME_LIMIT`]: 28
/// characters, 84 bytes of UTF-8.
fn emma_with_a_long_name() -> String {
    format!("Books/{}.kepub.epub", "吾輩は猫である".repeat(4))
}

/// A Kobo at `mount` with Emma under a long file name (read to 30 %) and, if `with_piranesi`,
/// Piranesi (read to 40 %), all added by the Kobo. Returns the bytes of the file of Emma.
fn kobo_with_a_long_name(mount: &Path, with_piranesi: bool) -> Vec<u8> {
    let mut piranesi = KoboBook::new(
        "Susanna Clarke/Piranesi - Susanna Clarke.kepub.epub",
        "Piranesi",
        "Susanna Clarke",
    );
    piranesi.read_status = 1;
    piranesi.percent_read = 40;
    piranesi.date_last_read = Some("2026-11-20T08:00:00.000".into());
    piranesi.file = Some(ryn_fixtures::books::kepub(&spec_of(7), "OEBPS"));
    let mut emma = KoboBook::new(&emma_with_a_long_name(), "Emma", "Jane Austen");
    emma.read_status = 1;
    emma.percent_read = 30;
    emma.date_last_read = Some("2026-11-21T08:00:00.000".into());
    let bytes = ryn_fixtures::books::kepub(&spec_of(3), "OEBPS");
    emma.file = Some(bytes.clone());
    let books = if with_piranesi {
        vec![piranesi, emma]
    } else {
        vec![emma]
    };
    write_device(mount, &books);
    bytes
}

#[test]
fn a_kobo_book_whose_file_name_the_copy_cannot_hold_keeps_its_file_and_the_sync_goes_on() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client.set_copy_name_limit(COPY_NAME_LIMIT);
    let mount = b.kobo();
    let emma_bytes = kobo_with_a_long_name(&mount, true);
    let emma_file = mount.join(emma_with_a_long_name());

    // Device → Readwyn through the server of Mac A.
    let preview = b
        .client
        .preview_device_sync(&library, &mount, SyncDirection::FromDevice);
    let preview = match preview {
        Ok(preview) => preview,
        Err(error) => panic!(
            "through another computer, a Kobo book whose file name the copy cannot hold must \
             not stop the sync of the other books: {error:?}"
        ),
    };
    b.client
        .apply_device_sync(
            &library,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap();

    // The other book syncs, and so does the row of the long-named book: the sync reads
    // the reading state from the database of the Kobo.
    let percent = |id: BookId| a.client.book(&library, id).unwrap().row.percent_read;
    assert_eq!(percent(PIRANESI), Some(40.0), "the other book syncs");
    let emma = a.book_titled(&library, "Emma");
    assert_eq!(
        percent(emma),
        Some(30.0),
        "the reading state of the long-named book comes from its row"
    );

    // The file of the long-named book stays as it is, and the review says why the sync
    // leaves it out.
    assert_eq!(std::fs::read(&emma_file).unwrap(), emma_bytes);
    assert!(
        preview
            .left_out_rows
            .iter()
            .any(|row| row.book_title == "Emma"
                && row.reason == ryn_text::text!("client-device-name-too-long")),
        "the review names the book whose file the copy leaves out: {:?}",
        preview.left_out_rows
    );
}

#[test]
fn send_through_another_computer_leaves_out_only_a_book_whose_file_name_the_copy_cannot_hold() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client.set_copy_name_limit(COPY_NAME_LIMIT);
    let mount = b.kobo();
    let emma_bytes = kobo_with_a_long_name(&mount, false);
    let emma_file = mount.join(emma_with_a_long_name());
    let emma = a.book_titled(&library, "Emma");

    // A sync records the path of Emma on the Kobo.
    b.sync(&library, &mount, SyncDirection::FromDevice);
    let files = b.client.device_files(&library, emma).unwrap();
    assert_eq!(files.len(), 1, "precondition: {files:?}");

    // "Send to device" of Emma and Piranesi through the server of Mac A.
    let report = b.client.send_to_device(&library, &[emma, PIRANESI]);
    let report = match report {
        Ok(report) => report,
        Err(error) => panic!(
            "through another computer, a Kobo book whose file name the copy cannot hold must \
             not stop the send of the other books: {error:?}"
        ),
    };
    assert_eq!(report.copied, [PIRANESI], "{report:?}");
    assert_eq!(
        report.skipped,
        [(
            emma,
            ryn_text::text!("client-device-name-too-long").to_owned()
        )],
        "{report:?}"
    );

    // Emma keeps its one file, as it was: the send wrote no second file of it.
    assert_eq!(std::fs::read(&emma_file).unwrap(), emma_bytes);
    let mut books = Vec::new();
    files_under(&mount.join("Books"), &mut books);
    books.sort();
    assert_eq!(
        books,
        [
            mount.join("Books/Susanna Clarke - Piranesi.kepub.epub"),
            emma_file
        ],
        "the Kobo holds the long-named book and the sent book"
    );
}

#[test]
fn send_through_another_computer_skips_a_book_whose_recorded_path_the_copy_cannot_hold() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client.set_copy_name_limit(COPY_NAME_LIMIT);
    let mount = b.kobo();
    kobo_with_a_long_name(&mount, false);
    let emma = a.book_titled(&library, "Emma");

    // A sync records the long path of Emma on the Kobo.
    b.sync(&library, &mount, SyncDirection::FromDevice);
    let files = b.client.device_files(&library, emma).unwrap();
    assert_eq!(files.len(), 1, "precondition: {files:?}");

    // The reader deletes Emma on the Kobo, and the Kobo forgets its row. The library still
    // records the long path: a send writes the book there.
    std::fs::remove_file(mount.join(emma_with_a_long_name())).unwrap();
    std::fs::remove_dir_all(mount.join(".kobo")).unwrap();
    write_device(&mount, &[]);

    let report = b.client.send_to_device(&library, &[emma, PIRANESI]);
    let report = match report {
        Ok(report) => report,
        Err(error) => panic!(
            "through another computer, a book whose recorded path the copy cannot hold must \
             not stop the send of the other books: {error:?}"
        ),
    };
    assert_eq!(
        report.skipped,
        [(
            emma,
            ryn_text::text!("client-device-name-too-long").to_owned()
        )],
        "the send through another computer must skip a book whose recorded path the copy \
         cannot hold, also when its file is not on the device: the send on the copy writes \
         to that path, and the write-back takes no such path: {report:?}"
    );
    assert_eq!(report.copied, [PIRANESI], "{report:?}");
    let mut books = Vec::new();
    files_under(&mount.join("Books"), &mut books);
    assert_eq!(
        books,
        [mount.join("Books/Susanna Clarke - Piranesi.kepub.epub")],
        "only the sent book is on the Kobo"
    );
}

/// A Kobo at `mount` with one book under a long file name, added by the Kobo: its row has
/// the title Emma and the attribution `author`, its file the text of Emma. Returns the path
/// and the bytes of the file.
fn kobo_with_a_long_name_by(mount: &Path, author: &str) -> (PathBuf, Vec<u8>) {
    let mut emma = KoboBook::new(&emma_with_a_long_name(), "Emma", author);
    emma.read_status = 1;
    emma.percent_read = 30;
    let bytes = ryn_fixtures::books::kepub(&spec_of(3), "OEBPS");
    emma.file = Some(bytes.clone());
    write_device(mount, &[emma]);
    (mount.join(emma_with_a_long_name()), bytes)
}

#[test]
fn send_through_another_computer_sends_a_book_without_a_recorded_path_beside_a_left_out_file() {
    // A file that the copy leaves out has the title of the book, with its author, another
    // author, or no author. No library records its path: the send writes the book to its
    // own path, as the send on the Mac of the Kobo does, and the file stays.
    for author in ["Jane Austen", "Another Writer", ""] {
        let a = Mac::new("Mac A");
        let b = Mac::new("Mac B");
        let library = a.library_with_books();
        b.pair_with(&a, Level::Reading);
        b.client.set_copy_name_limit(COPY_NAME_LIMIT);
        let mount = b.kobo();
        let (long_file, long_bytes) = kobo_with_a_long_name_by(&mount, author);
        let emma = a.book_titled(&library, "Emma");

        let report = b.client.send_to_device(&library, &[emma]).unwrap();
        assert_eq!(report.copied, [emma], "author {author:?}: {report:?}");
        assert!(report.skipped.is_empty(), "author {author:?}: {report:?}");
        assert_eq!(std::fs::read(&long_file).unwrap(), long_bytes);
        assert!(
            mount.join("Books/Jane Austen - Emma.kepub.epub").is_file(),
            "author {author:?}"
        );
    }
}

/// A highlight in the library of the first 20 characters of the first chapter of `book`.
fn highlight_the_start(mac: &Mac, library: &LibraryId, book: BookId) {
    let epub = mac.server.core().book_file(library, book).unwrap();
    let text = ryn_formats::BookText::open(&epub)
        .unwrap()
        .chapter("OEBPS/text/chapter1.xhtml")
        .unwrap()
        .text();
    assert!(text.chars().count() > 20, "precondition: {text:?}");
    mac.client
        .create_highlight(
            library,
            book,
            &NewHighlight {
                chapter: 0,
                start: 0,
                end: 20,
                color: HighlightColor::Yellow,
                note: None,
            },
        )
        .unwrap();
}

/// The rows of "Left out" of `preview` that name `book`, the library book titled Emma.
fn rows_of_emma(preview: &SyncPreview, book: BookId) -> Vec<&LeftOutRow> {
    preview
        .left_out_rows
        .iter()
        .filter(|row| row.book == Some(book) || row.book_title == "Emma")
        .collect()
}

/// The review names a left-out book once, with the reason of the client.
fn named_once_as_too_long(rows: &[&LeftOutRow], book: BookId) {
    assert_eq!(
        rows.len(),
        1,
        "the review of Readwyn → Device through another computer must name the book whose \
         file the copy leaves out once, with the reason of the client: {rows:?}"
    );
    assert_eq!(rows[0].kind, LeftOutKind::Book, "{rows:?}");
    assert_eq!(
        rows[0].reason,
        ryn_text::text!("client-device-name-too-long"),
        "{rows:?}"
    );
    assert_eq!(rows[0].book, Some(book), "the row names the library book");
}

#[test]
fn the_review_names_a_kobo_book_whose_file_name_the_copy_cannot_hold_once() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client.set_copy_name_limit(COPY_NAME_LIMIT);
    let mount = b.kobo();
    kobo_with_a_long_name(&mount, false);
    let emma = a.book_titled(&library, "Emma");
    b.sync(&library, &mount, SyncDirection::FromDevice);

    // A highlight of the library, which Readwyn → Device puts into the book on the Kobo.
    highlight_the_start(&a, &library, emma);
    let preview = b.preview(&library, &mount, SyncDirection::ToDevice);
    named_once_as_too_long(&rows_of_emma(&preview, emma), emma);
}

/// Counts the lookups of books that the server of `mac` answers: the recorded paths of
/// one book (`BookDevicePaths`) and the list of the books (`ListBooks`).
fn count_book_lookups(mac: &Mac) -> Arc<AtomicUsize> {
    let count = Arc::new(AtomicUsize::new(0));
    let seen = count.clone();
    mac.server.watch_calls(move |call| {
        if matches!(call, Call::BookDevicePaths { .. } | Call::ListBooks { .. }) {
            seen.fetch_add(1, Ordering::SeqCst);
        }
    });
    count
}

#[test]
fn the_review_names_a_left_out_book_without_a_lookup_of_each_book() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client.set_copy_name_limit(COPY_NAME_LIMIT);
    let mount = b.kobo();
    kobo_with_a_long_name(&mount, true);
    let emma = a.book_titled(&library, "Emma");
    b.sync(&library, &mount, SyncDirection::FromDevice);
    highlight_the_start(&a, &library, emma);
    highlight_the_start(&a, &library, PIRANESI);

    let lookups = count_book_lookups(&a);
    let preview = b.preview(&library, &mount, SyncDirection::ToDevice);
    named_once_as_too_long(&rows_of_emma(&preview, emma), emma);
    assert_eq!(
        lookups.load(Ordering::SeqCst),
        0,
        "the review through another computer must find the book of a left-out file from \
         the rows of the review, not with a call to the server for each book of a row: \
         with the highlights of hundreds of books, the review waits for hundreds of calls"
    );
}

#[test]
fn the_review_names_a_left_out_file_only_for_its_own_book_when_two_books_share_its_title() {
    const DUNE: BookId = BookId(1);
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    let emma = a.book_titled(&library, "Emma");
    // Dune takes the title of Emma: two books of the library share it.
    a.client
        .edit_details(
            &library,
            DUNE,
            &BookEdit {
                title: Some("Emma".into()),
                ..BookEdit::default()
            },
        )
        .unwrap();
    b.pair_with(&a, Level::Reading);
    b.client.set_copy_name_limit(COPY_NAME_LIMIT);

    // The Kobo holds Emma of Jane Austen under a long name, and the book "Emma" of Frank
    // Herbert under a short name, in a file without the text of its library highlight. No
    // sync has recorded a path: the server matches each by its title and its author.
    let mount = b.kobo();
    let mut austen = KoboBook::new(&emma_with_a_long_name(), "Emma", "Jane Austen");
    austen.file = Some(ryn_fixtures::books::kepub(&spec_of(3), "OEBPS"));
    let mut herbert = KoboBook::new(
        "Frank Herbert/Emma - Frank Herbert.kepub.epub",
        "Emma",
        "Frank Herbert",
    );
    herbert.file = Some(ryn_fixtures::books::kepub(&spec_of(7), "OEBPS"));
    write_device(&mount, &[herbert, austen]);
    highlight_the_start(&a, &library, emma);
    highlight_the_start(&a, &library, DUNE);

    let preview = b.preview(&library, &mount, SyncDirection::ToDevice);
    let rows_of = |book: BookId| -> Vec<&LeftOutRow> {
        preview
            .left_out_rows
            .iter()
            .filter(|row| row.book == Some(book))
            .collect()
    };
    let dune = rows_of(DUNE);
    assert!(
        !dune.is_empty()
            && dune
                .iter()
                .all(|row| row.reason != ryn_text::text!("client-device-name-too-long")),
        "the other book of the title keeps the rows of the server: the left-out file is not \
         its file: {:?}",
        preview.left_out_rows
    );
    named_once_as_too_long(&rows_of(emma), emma);
}

/// Copies the files and folders under `from` to `to`.
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

/// Emma on a Kindle under a CJK file name that is longer than [`COPY_NAME_LIMIT`].
fn kindle_emma_with_a_long_name() -> String {
    format!("documents/{}.mobi", "吾輩は猫である".repeat(4))
}

#[test]
fn the_review_names_a_kindle_book_whose_file_name_the_copy_cannot_hold_once() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    let emma = a.book_titled(&library, "Emma");

    // A Kindle on Mac A with Emma under a long name: a sync on Mac A records its path.
    let path = kindle_emma_with_a_long_name();
    write_kindle(&a.kindle(), &[KindleBook::new(&path, spec_of(3), 0xE33A)]);
    std::fs::write(
        a.kindle().join("system/version.txt"),
        "Kindle 5.16.2.1.1 (1234)\n",
    )
    .unwrap();
    a.sync(&library, &a.kindle(), SyncDirection::FromDevice);
    let files = a.client.device_files(&library, emma).unwrap();
    assert_eq!(files.len(), 1, "precondition: {files:?}");

    // The same Kindle on Mac B, which shows the library of Mac A.
    copy_tree(&a.kindle(), &b.kindle());
    b.pair_with(&a, Level::Reading);
    b.client.set_copy_name_limit(COPY_NAME_LIMIT);
    let preview = b.preview(&library, &b.kindle(), SyncDirection::ToDevice);
    named_once_as_too_long(&rows_of_emma(&preview, emma), emma);
}

#[test]
fn your_devices_through_another_computer_lists_a_kindle_book_whose_file_name_the_copy_cannot_hold()
{
    const OTHER_TITLE: &str = "吾輩は猫である";
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client.set_copy_name_limit(COPY_NAME_LIMIT);
    let emma = a.book_titled(&library, "Emma");

    // A Kindle with Emma and a book that is not in the library, both under long names.
    let emma_path = kindle_emma_with_a_long_name();
    let other_path = format!("documents/{}.mobi", OTHER_TITLE.repeat(5));
    let mut other = spec_of(3);
    other.title = OTHER_TITLE.to_owned();
    other.authors = vec!["夏目漱石".to_owned()];
    write_kindle(
        &b.kindle(),
        &[
            KindleBook::new(&emma_path, spec_of(3), 0xE33A),
            KindleBook::new(&other_path, other, 0xCA7),
        ],
    );
    std::fs::write(
        b.kindle().join("system/version.txt"),
        "Kindle 5.16.2.1.1 (1234)\n",
    )
    .unwrap();

    let contents = b.client.device_books(&library).unwrap();
    assert!(
        contents.in_library.contains(&emma),
        "through another computer, a Kindle book of the library whose file name the copy \
         cannot hold must count as on the device: {contents:?}"
    );
    let listed = contents
        .not_in_library
        .iter()
        .find(|book| book.title == OTHER_TITLE)
        .unwrap_or_else(|| {
            panic!(
                "through another computer, a Kindle book whose file name the copy cannot hold \
                 must be in the device contents: {contents:?}"
            )
        });
    assert_eq!(listed.path, other_path, "its name on the device");
    let size = std::fs::metadata(b.kindle().join(&other_path))
        .unwrap()
        .len();
    assert_eq!(
        listed.size,
        Some(size),
        "the size of its file on the device"
    );
}

#[test]
fn your_devices_through_another_computer_lists_a_new_kobo_book_under_its_name_on_the_device() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client.set_copy_name_limit(COPY_NAME_LIMIT);
    let mount = b.kobo();
    write_device(&mount, &[]);

    // Two book files that the Kobo has not added yet: one under a long name.
    let long = emma_with_a_long_name();
    let short = "Books/Notes of the reader.epub";
    std::fs::create_dir_all(mount.join("Books")).unwrap();
    std::fs::write(mount.join(&long), b"a book that the Kobo has not added").unwrap();
    std::fs::write(mount.join(short), b"notes").unwrap();
    let size = |path: &str| std::fs::metadata(mount.join(path)).unwrap().len();

    let contents = b.client.device_books(&library).unwrap();
    let new = contents
        .not_in_library
        .iter()
        .find(|book| book.path == long)
        .unwrap_or_else(|| {
            panic!(
                "through another computer, a new Kobo book whose file name the copy cannot \
                 hold must be listed under its name on the device, not under its stand-in: \
                 {contents:?}"
            )
        });
    assert_eq!(
        new.title,
        "吾輩は猫である".repeat(4),
        "the name of its file"
    );
    assert!(!new.in_device_database);
    assert_eq!(
        new.size,
        Some(size(&long)),
        "the size of its file on the device"
    );
    let notes = contents
        .not_in_library
        .iter()
        .find(|book| book.path == short)
        .unwrap();
    assert_eq!(
        notes.size,
        Some(size(short)),
        "the size of a book file on the device, not of its empty file in the copy"
    );
}

/// A send through another Mac to the Kobo looks up only the recorded paths of the Kobo: a
/// folder of a Kindle on the same Mac that does not read does not stop it.
/// The folder fault comes from `ryn_device::files::test_faults`: root reads a folder
/// without permission.
#[test]
fn a_folder_fault_of_another_e_reader_does_not_stop_a_send_through_another_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    let dune = a.book_titled(&library, "Dune");
    b.pair_with(&a, Level::Reading);

    // Dune goes to a Kindle, the only e-reader of Mac B: the library records its path.
    let kindle = b.kindle();
    write_kindle(&kindle, &[]);
    let report = b.client.send_to_device(&library, &[dune]).unwrap();
    assert_eq!(report.copied, [dune], "{report:?}");
    // The name in another letter case on the Kindle: its lookup reads the folder.
    let documents = kindle.join("documents");
    std::fs::rename(
        documents.join("Dune - Frank Herbert.mobi"),
        documents.join("dune - frank herbert.mobi"),
    )
    .unwrap();

    // A Kobo comes: it is the first e-reader of the list now.
    write_device(&b.kobo(), &[]);
    let _fault = ryn_device::files::test_faults::fail_reads_of(&documents);
    let report = b.client.send_to_device(&library, &[dune]);
    assert!(
        matches!(&report, Ok(r) if r.copied == [dune]),
        "a fault of the Kindle stopped the send to the Kobo: {report:?}"
    );
}

/// "Remove from device" through another Mac refuses a book only for a file that the copy
/// noted as left out. A recorded path that the copy cannot hold, with no file there (the
/// user removed the file on the e-reader), is no such file: the removal removes the record.
#[test]
fn a_removal_through_another_mac_drops_the_record_of_a_long_name_without_a_file() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client.set_copy_name_limit(COPY_NAME_LIMIT);
    let mount = b.kobo();
    kobo_with_a_long_name(&mount, false);
    // The sync records the long path of Emma on the Kobo.
    b.sync(&library, &mount, SyncDirection::FromDevice);
    let emma = a.book_titled(&library, "Emma");
    // The records of the library on Mac A, which holds it.
    let recorded = || {
        a.server
            .core()
            .book_device_paths(&library, emma)
            .unwrap()
            .into_iter()
            .map(|(_, path, _)| path)
            .collect::<Vec<String>>()
    };
    assert_eq!(recorded(), [emma_with_a_long_name()]);

    // With the file there, the copy leaves it out, and the removal refuses.
    let refused = b.client.remove_from_device(&library, emma, &mount);
    assert_eq!(
        refused.unwrap_err().message,
        ryn_text::text!("client-device-name-too-long")
    );
    assert!(mount.join(emma_with_a_long_name()).is_file());

    // The user removed the file on the Kobo: the removal removes the record.
    std::fs::remove_file(mount.join(emma_with_a_long_name())).unwrap();
    b.client.remove_from_device(&library, emma, &mount).unwrap();
    assert!(recorded().is_empty());
}

/// A write to the database of a Kobo stopped during its commit: `KoboReader.sqlite` holds
/// pages that were not committed, and its `-journal` file holds the pages before them. The
/// sync through another Mac reads the committed rows, and its rows stay on the Kobo: no old
/// `-journal` file goes over the new database at the next open.
#[test]
fn a_sync_through_another_mac_rolls_back_a_stopped_write_of_the_kobo_database() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    // The count of the highlights, and the reading states: 1 is "Reading", 0 is "Unread".
    let state = |mac: &Mac| -> (usize, Vec<i64>) {
        let device = ryn_kobo::detect(&mac.paths.mount_roots[0]).remove(0);
        let books = device.list_books().unwrap();
        (
            device.read_annotations().unwrap().len(),
            books.iter().map(|book| book.read_status).collect(),
        )
    };
    for mac in [&a, &b] {
        piranesi_with_highlights(
            &mac.kobo(),
            vec![KoboHighlight::new(
                "kobo-1",
                "text/chapter1.xhtml",
                "Made on the Kobo.",
                None,
            )],
        );
        let database = mac.kobo().join(".kobo/KoboReader.sqlite");
        ryn_fixtures::sqlite::write_hot_journal(&database, "DELETE FROM Bookmark;");
        assert_eq!(state(mac), (1, vec![1]), "the committed rows");
    }

    // Control: the sync on the Mac of the library, where Piranesi is unread.
    let direct = a.sync(&library, &a.kobo(), SyncDirection::ToDevice);
    assert_eq!(state(&a), (1, vec![0]), "control: {direct:?}");

    let through = b.sync(&library, &b.kobo(), SyncDirection::ToDevice);
    let journal = b.kobo().join(".kobo/KoboReader.sqlite-journal");
    assert_eq!(
        (journal.exists(), state(&b)),
        (false, (1, vec![0])),
        "the old journal is beside the new database, and the rows of the Kobo: {through:?}"
    );
}

/// "Import from <e-reader>" with the library on Mac A and the Kobo on Mac B: Mac A says which
/// books it has, and gets the others. The job runs on Mac B, whose list of jobs shows it.
#[test]
fn the_books_of_an_e_reader_come_into_the_library_of_another_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Admin);
    let on_kobo = |path: &str, spec: ryn_fixtures::BookSpec| {
        let mut book = KoboBook::new(path, &spec.title, &spec.authors[0]);
        book.file = Some(ryn_fixtures::books::epub(&spec));
        book
    };
    write_device(
        &b.kobo(),
        &[
            on_kobo("Piranesi.epub", spec_of(PIRANESI.0 as i64)),
            on_kobo(
                "Provenance.epub",
                ryn_fixtures::BookSpec::new("Provenance", "Ann Leckie"),
            ),
        ],
    );
    let found = b.client.device_import_books(&library, &b.kobo()).unwrap();
    assert_eq!(found.in_library, 1);
    let keys: Vec<String> = found.books.iter().map(|book| book.key.clone()).collect();
    assert_eq!(keys, ["Provenance.epub"]);
    let looks = b.client.device_import_looks(&b.kobo(), &keys).unwrap();
    assert_eq!((looks.len(), looks[0].cannot.clone()), (1, None));

    let done = b
        .client
        .import_device_books(&library, &b.kobo(), &keys)
        .unwrap();
    assert_eq!((done.report.added.len(), done.fault), (1, None));
    assert_eq!(
        a.book_titled(&library, "Provenance"),
        done.report.added[0],
        "the book is not in the library of Mac A"
    );
    let jobs = b.client.jobs().unwrap();
    let here = |job: &ryn_api::Job| job.device.as_ref().is_some_and(|device| device.here);
    assert_eq!(jobs.iter().filter(|job| here(job)).count(), 1, "{jobs:?}");
    let in_app = b.client.app_jobs().unwrap();
    assert!(
        in_app.iter().eq(jobs.iter().filter(|job| here(job))),
        "{in_app:?}"
    );
}

/// An Android Tolino gives its highlights, lists its books, takes a book, and loses it
/// through another computer, as on the computer of the library. Only the title of the
/// package of its EPUB names the entry of `notes.txt`.
#[test]
fn an_android_tolino_works_through_another_mac() {
    use ryn_fixtures::mtp::{Band, TOLINO_BOOK, TOLINO_HIGHLIGHT};
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    let emma = a.book_titled(&library, "Emma");
    let mount = b.paths.mount_roots[0].join("tolino");
    ryn_fixtures::mtp::write_device(Band::TolinoA4, &mount).unwrap();
    let kept = ["notes.txt", TOLINO_BOOK].map(|path| std::fs::read(mount.join(path)).unwrap());

    let listed = b.client.device_books(&library).unwrap();
    assert_eq!(listed.in_library, [emma], "{listed:?}");
    b.sync(&library, &mount, SyncDirection::FromDevice);
    let annotations = a.client.book(&library, emma).unwrap().annotations;
    assert!(
        annotations
            .iter()
            .any(|h| h.source == "tolino" && h.text == TOLINO_HIGHLIGHT),
        "{annotations:?}"
    );
    b.client.sync_counts(&library, &mount).unwrap();
    b.preview(&library, &mount, SyncDirection::ToDevice);

    let report = b.client.send_to_device(&library, &[PIRANESI]).unwrap();
    assert_eq!(report.copied, [PIRANESI], "{report:?}");
    let files = b.client.device_files(&library, PIRANESI).unwrap();
    assert_eq!(files.len(), 1, "{files:?}");
    let sent = mount.join(&files[0].path);
    let meta = ryn_formats::read_metadata(&sent, Format::Epub).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Piranesi"));
    let again = b.client.send_to_device(&library, &[PIRANESI]).unwrap();
    assert_eq!(again.already_on_device, [PIRANESI], "{again:?}");

    b.client
        .remove_from_device(&library, PIRANESI, &mount)
        .unwrap();
    assert!(!sent.exists());
    // The files of the Tolino are as they were, not the parts that the copy holds.
    let now = ["notes.txt", TOLINO_BOOK].map(|path| std::fs::read(mount.join(path)).unwrap());
    assert!(now == kept, "a file of the Tolino changed");
}

/// An Android Tolino adds each book of its folders, so a book whose file name the copy cannot
/// hold is no book that waits for the device.
#[test]
fn your_devices_through_another_computer_lists_a_tolino_book_whose_file_name_the_copy_cannot_hold()
{
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    b.pair_with(&a, Level::Reading);
    b.client.set_copy_name_limit(COPY_NAME_LIMIT);
    let emma = a.book_titled(&library, "Emma");
    let mount = b.paths.mount_roots[0].join("tolino");
    let long = |name: &str| format!("Books/{}.epub", name.repeat(4));
    let other = ryn_fixtures::BookSpec::new("Provenance", "Ann Leckie");
    std::fs::create_dir_all(mount.join(".tolino")).unwrap();
    std::fs::create_dir_all(mount.join("Books")).unwrap();
    for (name, spec) in [("吾輩は猫である", spec_of(3)), ("坊っちゃんの本", other)] {
        std::fs::write(mount.join(long(name)), ryn_fixtures::books::epub(&spec)).unwrap();
    }

    let contents = b.client.device_books(&library).unwrap();
    assert_eq!(contents.in_library, [emma], "{contents:?}");
    let [listed] = &contents.not_in_library[..] else {
        panic!("{contents:?}");
    };
    assert_eq!(listed.path, long("坊っちゃんの本"));
    assert_eq!(listed.title, "Provenance");
    assert_eq!(listed.author.as_deref(), Some("Ann Leckie"));
    assert!(listed.in_device_database);

    // The review names each book once, and has no row of a stand-in.
    let preview = b.preview(&library, &mount, SyncDirection::FromDevice);
    let mut titles: Vec<&str> = preview
        .left_out_rows
        .iter()
        .map(|row| row.book_title.as_str())
        .collect();
    titles.sort_unstable();
    assert_eq!(
        titles,
        ["Emma", "Provenance"],
        "{:?}",
        preview.left_out_rows
    );
}
