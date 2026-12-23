//! The mirror against a virtual device of `mtp-rs` with the rules of a firmware band.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ryn_fixtures::mtp::{self as band_fixtures, Band};

use super::*;
use crate::testing::{Rules, VirtualBus, VirtualDevice};
use crate::{Bus, KINDLE, Limits, Plugged};

#[path = "mirror_names_of_windows_tests.rs"]
mod names_of_windows_tests;

/// A responder that counts the reads of the files of the device, and the bytes that the
/// device sends for each file. A device without a partial read (`partial_reads`) sends a
/// file from its start: a read of a range sends each byte before the range too.
struct Counting {
    inner: Box<dyn Responder>,
    reads: Arc<AtomicUsize>,
    partial_reads: bool,
    sent: Arc<Mutex<HashMap<String, u64>>>,
    /// True for a device that gives no modification time of a file.
    no_times: bool,
}

impl Counting {
    fn count(&self, path: &str, bytes: u64) {
        *self
            .sent
            .lock()
            .unwrap()
            .entry(path.to_owned())
            .or_default() += bytes;
    }
}

impl Responder for Counting {
    fn model(&mut self) -> Option<String> {
        self.inner.model()
    }
    fn space(&mut self) -> Result<ryn_device::facts::Space, MtpError> {
        self.inner.space()
    }
    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError> {
        let mut entries = self.inner.list(folder)?;
        if self.no_times {
            for entry in &mut entries {
                entry.modified = None;
            }
        }
        Ok(entries)
    }
    fn forget(&mut self) {
        self.inner.forget();
    }
    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        let bytes = self.inner.read(path, size)?;
        self.count(path, bytes.len() as u64);
        Ok(bytes)
    }
    fn read_range(&mut self, path: &str, offset: u64, len: u32) -> Result<Vec<u8>, MtpError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        let bytes = self.inner.read_range(path, offset, len)?;
        let before = if self.partial_reads { 0 } else { offset };
        self.count(path, before + bytes.len() as u64);
        Ok(bytes)
    }
    fn reads_parts(&self) -> bool {
        self.inner.reads_parts()
    }
    fn write(&mut self, path: &str, bytes: Vec<u8>, modified: Option<i64>) -> Result<(), MtpError> {
        self.inner.write(path, bytes, modified)
    }
    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        self.inner.delete(path)
    }
    fn busy(&self) -> bool {
        self.inner.busy()
    }
    fn close(&mut self) {
        self.inner.close();
    }
}

struct Setup {
    _dir: tempfile::TempDir,
    device: std::path::PathBuf,
    backups: std::path::PathBuf,
    bus: VirtualBus,
    mirror: Mirror,
    responder: Counting,
    reads: Arc<AtomicUsize>,
    /// The bytes that the device sent for each file ([`Counting`]).
    sent: Arc<Mutex<HashMap<String, u64>>>,
}

fn rules(band: Band) -> Rules {
    Rules::new(band.hidden(), band.blocked_extensions())
}

fn setup(band: Band, supports_rename: bool) -> Setup {
    setup_with(band, |device| device.supports_rename = supports_rename)
}

/// The setup of `band`, with the virtual device that `change` changes.
fn setup_with(band: Band, change: impl FnOnce(&mut VirtualDevice)) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let device = dir.path().join("device");
    band_fixtures::write_device(band, &device).unwrap();
    let bus = VirtualBus::new();
    let mut virtual_device = VirtualDevice::new(KINDLE, 7, "Kindle", device.clone());
    virtual_device.rules = rules(band);
    change(&mut virtual_device);
    let partial_reads = virtual_device.partial_reads;
    bus.plug(virtual_device);
    let plugged: Plugged = bus.plugged().unwrap().remove(0);
    let reads = Arc::new(AtomicUsize::new(0));
    let sent = Arc::new(Mutex::new(HashMap::new()));
    let responder = Counting {
        inner: bus.open(&plugged, Limits::default()).unwrap(),
        reads: reads.clone(),
        partial_reads,
        sent: sent.clone(),
        no_times: false,
    };
    let mirror = Mirror::open(&dir.path().join("mirror"), Maker::Kindle);
    Setup {
        device,
        backups: dir.path().join("kobo-backups"),
        bus,
        mirror,
        responder,
        reads,
        sent,
        _dir: dir,
    }
}

fn len(path: &Path) -> u64 {
    fs::metadata(path).unwrap().len()
}

#[test]
fn a_refresh_holds_what_the_sync_reads_and_a_second_refresh_reads_nothing_new() {
    let mut s = setup(Band::Kindle5_17_1, true);
    s.mirror.refresh(&mut s.responder).unwrap();
    let volume = s.mirror.volume().to_owned();
    assert_eq!(volume.file_name().unwrap(), "Kindle");
    // The book with a highlight is the parts that its text needs; the other MOBI book is
    // its head; the PDF is a stand-in.
    let dune = band_fixtures::DUNE_PATH;
    let text = ryn_kindle::capture::text_part(&s.device.join(dune)).expect("the text of Dune");
    assert_eq!(fs::read(volume.join(dune)).unwrap(), text);
    assert!(s.mirror.partial(dune));
    let other = band_fixtures::OTHER_PATH;
    assert!(len(&volume.join(other)) > 0);
    assert!(len(&volume.join(other)) < len(&s.device.join(other)));
    assert!(s.mirror.partial(other));
    assert_eq!(len(&volume.join(band_fixtures::PDF_PATH)), 0);
    assert!(volume.join(band_fixtures::DUNE_ANNOTATIONS).is_file());
    assert!(volume.join("documents/My Clippings.txt").is_file());
    // 5.17.1 hides `system/`: the mirror has the folder, empty, for the detection.
    assert!(!s.mirror.system_shown());
    assert!(volume.join("system").is_dir());
    assert_eq!(fs::read_dir(volume.join("system")).unwrap().count(), 0);

    s.reads.store(0, Ordering::SeqCst);
    s.mirror.refresh(&mut s.responder).unwrap();
    assert_eq!(
        s.reads.load(Ordering::SeqCst),
        0,
        "a second refresh downloads nothing"
    );

    // A mirror opened again, as after a new start of the app, keeps its manifest.
    let mut again = Mirror::open(volume.parent().unwrap(), Maker::Kindle);
    again.refresh(&mut s.responder).unwrap();
    assert_eq!(s.reads.load(Ordering::SeqCst), 0);
}

#[test]
fn a_band_that_shows_system_gives_its_version() {
    let mut s = setup(Band::Kindle5_16_6, true);
    s.mirror.refresh(&mut s.responder).unwrap();
    assert!(s.mirror.system_shown());
    assert!(s.mirror.volume().join("system/version.txt").is_file());
}

#[test]
fn a_write_back_writes_a_changed_file_and_backs_up_the_old_one() {
    for rename in [true, false] {
        let mut s = setup(Band::Kindle5_20, rename);
        s.mirror.refresh(&mut s.responder).unwrap();
        let clippings = "documents/My Clippings.txt";
        let old = fs::read(s.device.join(clippings)).unwrap();
        fs::write(s.mirror.volume().join(clippings), b"new clippings").unwrap();
        let report = s.mirror.write_back(&mut s.responder, &s.backups).unwrap();
        assert_eq!(
            report.written,
            vec![clippings.to_owned()],
            "rename {rename}"
        );
        assert!(report.skipped.is_empty());
        assert_eq!(
            fs::read(s.device.join(clippings)).unwrap(),
            b"new clippings"
        );
        let backup = report.backup.expect("a backup");
        assert!(
            backup
                .file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with("-kindle")
        );
        assert_eq!(fs::read(backup.join(clippings)).unwrap(), old);
        // No temporary file stays on the device.
        let names: Vec<String> = fs::read_dir(s.device.join("documents"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.iter().all(|n| !temporary(n)), "{names:?}");
        // The next write-back has nothing to do.
        let report = s.mirror.write_back(&mut s.responder, &s.backups).unwrap();
        assert_eq!(report, WriteReport::default());
    }
}

#[test]
fn a_file_that_changed_on_the_device_is_not_written_and_the_reason_is_named() {
    let mut s = setup(Band::Kindle5_17_1, true);
    s.mirror.refresh(&mut s.responder).unwrap();
    let clippings = "documents/My Clippings.txt";
    // The reader adds a highlight on the device after the refresh.
    fs::write(s.device.join(clippings), b"a highlight made on the Kindle").unwrap();
    assert!(s.bus.rescan(7));
    fs::write(s.mirror.volume().join(clippings), b"the sync's change").unwrap();
    let report = s.mirror.write_back(&mut s.responder, &s.backups).unwrap();
    assert!(report.written.is_empty());
    assert_eq!(
        report.skipped,
        vec![Skipped {
            path: clippings.to_owned(),
            reason: SkipReason::ChangedOnDevice,
        }]
    );
    assert_eq!(
        fs::read(s.device.join(clippings)).unwrap(),
        b"a highlight made on the Kindle"
    );
    assert!(
        report.skipped[0]
            .message("Kindle")
            .contains("My Clippings.txt")
    );
    // The next refresh brings the new file of the device.
    s.mirror.refresh(&mut s.responder).unwrap();
    assert_eq!(
        fs::read(s.mirror.volume().join(clippings)).unwrap(),
        b"a highlight made on the Kindle"
    );
}

#[test]
fn a_new_file_in_a_hidden_folder_is_refused_and_named() {
    let mut s = setup(Band::Kindle5_17_1, true);
    s.mirror.refresh(&mut s.responder).unwrap();
    fs::write(s.mirror.volume().join("system/collections.json"), b"{}").unwrap();
    let report = s.mirror.write_back(&mut s.responder, &s.backups).unwrap();
    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].reason, SkipReason::Refused);
    assert!(!s.device.join("system").exists());
}

#[test]
fn a_removed_book_goes_with_its_sdr_folder_contents_first() {
    let mut s = setup(Band::Kindle5_16_3, true);
    s.mirror.refresh(&mut s.responder).unwrap();
    let volume = s.mirror.volume().to_owned();
    fs::remove_file(volume.join(band_fixtures::DUNE_PATH)).unwrap();
    fs::remove_dir_all(volume.join("documents/Dune - Frank Herbert.sdr")).unwrap();
    let report = s.mirror.write_back(&mut s.responder, &s.backups).unwrap();
    assert!(report.skipped.is_empty(), "{:?}", report.skipped);
    assert!(!s.device.join(band_fixtures::DUNE_PATH).exists());
    assert!(!s.device.join("documents/Dune - Frank Herbert.sdr").exists());
    // The annotation file has a backup; the book has none.
    let backup = report.backup.expect("a backup");
    assert!(backup.join(band_fixtures::DUNE_ANNOTATIONS).is_file());
    assert!(!backup.join(band_fixtures::DUNE_PATH).exists());
}

#[test]
fn a_head_or_a_stand_in_never_goes_back_unless_the_sync_wrote_the_file() {
    let mut s = setup(Band::Kindle5_17_1, true);
    s.mirror.refresh(&mut s.responder).unwrap();
    let volume = s.mirror.volume().to_owned();
    // A new time on the head of a book: the same bytes.
    let other = volume.join(band_fixtures::OTHER_PATH);
    fs::File::options()
        .write(true)
        .open(&other)
        .unwrap()
        .set_modified(SystemTime::now())
        .unwrap();
    let report = s.mirror.write_back(&mut s.responder, &s.backups).unwrap();
    assert_eq!(report, WriteReport::default());
    let device_len = len(&s.device.join(band_fixtures::OTHER_PATH));
    assert!(device_len > len(&other));
}

#[test]
fn a_refresh_deletes_the_part_of_a_write_that_stopped() {
    let mut s = setup(Band::Kindle5_16_3, true);
    // The part of a send that stopped when the device left the bus during the upload.
    let part = format!(
        "documents/{}",
        ryn_api::fs_temp::temporary_name("Emma - Jane Austen.mobi")
    );
    fs::write(s.device.join(&part), b"BOOKMOBI part").unwrap();
    // A file of another program with a name of the same form but no ID stays.
    let other = "documents/.notes.tmp";
    fs::write(s.device.join(other), b"x").unwrap();
    assert!(s.bus.rescan(7));
    s.mirror.refresh(&mut s.responder).unwrap();
    assert!(!s.device.join(&part).exists(), "the part goes");
    assert!(!s.mirror.volume().join(&part).exists());
    assert!(s.device.join(other).is_file());
}

/// A write that stopped between its two renames left the old book under a name of the
/// write, and the new book under a temporary name: the next refresh puts the old book back
/// at its path, whole (`crate::replace::recover`).
#[test]
fn a_refresh_puts_back_the_old_file_of_a_write_that_stopped_between_its_renames() {
    let mut s = setup(Band::Kindle5_16_3, true);
    let book = band_fixtures::OTHER_PATH;
    let (folder, name) = book.rsplit_once('/').unwrap();
    let old = fs::read(s.device.join(book)).unwrap();
    let kept = format!("{folder}/{}", crate::replace::kept_name(name));
    fs::rename(s.device.join(book), s.device.join(&kept)).unwrap();
    let temporary = format!("{folder}/{}", ryn_api::fs_temp::temporary_name(name));
    fs::write(s.device.join(&temporary), b"BOOKMOBI the new book").unwrap();
    assert!(s.bus.rescan(7));
    s.mirror.refresh(&mut s.responder).unwrap();
    assert_eq!(fs::read(s.device.join(book)).unwrap(), old);
    assert!(!s.device.join(&kept).exists());
    assert!(!s.device.join(&temporary).exists());
    assert!(s.mirror.volume().join(book).is_file());
    assert!(!s.mirror.volume().join(&kept).exists());
}

/// A write without a rename that stopped after its whole copy of the new file: the next
/// refresh puts the copy in place. A copy whose bytes do not give its hash is a part of the
/// copy: it goes, and the old file stays.
#[test]
fn a_refresh_finishes_a_write_without_a_rename_from_its_whole_copy_only() {
    let mut s = setup(Band::Kindle5_16_3, false);
    let clippings = "documents/My Clippings.txt";
    let old = fs::read(s.device.join(clippings)).unwrap();
    let new = b"the clippings that the sync wrote".to_vec();
    let copy = format!(
        "documents/{}",
        crate::replace::new_name("My Clippings.txt", &new)
    );
    fs::write(s.device.join(&copy), &new[..10]).unwrap();
    assert!(s.bus.rescan(7));
    s.mirror.refresh(&mut s.responder).unwrap();
    assert_eq!(fs::read(s.device.join(clippings)).unwrap(), old);
    assert!(!s.device.join(&copy).exists(), "the part of the copy goes");

    fs::write(s.device.join(&copy), &new).unwrap();
    fs::remove_file(s.device.join(clippings)).unwrap();
    assert!(s.bus.rescan(7));
    s.mirror.refresh(&mut s.responder).unwrap();
    assert_eq!(fs::read(s.device.join(clippings)).unwrap(), new);
    assert!(!s.device.join(&copy).exists());
    assert_eq!(fs::read(s.mirror.volume().join(clippings)).unwrap(), new);
}

/// A folder of the mirror that does not read: a `.sdr` folder of a book.
fn sdr_does_not_read(dir: &Path) -> std::io::Result<Vec<(String, Found)>> {
    if dir.extension().is_some_and(|e| e == "sdr") {
        return Err(std::io::Error::other("a read error of the test"));
    }
    read_folder(dir)
}

/// A folder of the mirror that does not read is no folder without files: the write-back
/// stops before any change, and the files of the folder stay on the device. A refresh stops
/// too.
#[test]
fn a_folder_of_the_mirror_that_does_not_read_deletes_nothing_on_the_device() {
    let mut s = setup(Band::Kindle5_16_3, true);
    s.mirror.refresh(&mut s.responder).unwrap();
    let annotations = s.device.join(band_fixtures::DUNE_ANNOTATIONS);
    let before = fs::read(&annotations).unwrap();
    // A change that the write-back would write, beside the folder that does not read.
    let clippings = "documents/My Clippings.txt";
    let device_clippings = fs::read(s.device.join(clippings)).unwrap();
    fs::write(s.mirror.volume().join(clippings), b"the sync's change").unwrap();
    s.mirror.read_folder = sdr_does_not_read;
    let result = s.mirror.write_back(&mut s.responder, &s.backups);
    assert!(
        matches!(result, Err(MtpError::Local(_))),
        "the write-back went on: {result:?}"
    );
    assert_eq!(fs::read(&annotations).unwrap(), before);
    assert_eq!(
        fs::read(s.device.join(clippings)).unwrap(),
        device_clippings
    );
    assert!(
        !s.backups.exists(),
        "no backup: the write-back wrote nothing"
    );
    assert!(matches!(
        s.mirror.refresh(&mut s.responder),
        Err(MtpError::Local(_))
    ));
    // The folder reads again: the refresh brings the state of the device, and the write-back
    // has nothing to do.
    s.mirror.read_folder = read_folder;
    s.mirror.refresh(&mut s.responder).unwrap();
    let report = s.mirror.write_back(&mut s.responder, &s.backups).unwrap();
    assert_eq!(report, WriteReport::default());
    assert_eq!(fs::read(&annotations).unwrap(), before);
}

/// The write of the text of a book on a disk that is full: the head of the book has room,
/// and its text stops in the middle.
fn no_room_for_a_text(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let held = fs::metadata(path).map_or(0, |m| m.len() as usize);
    if path.ends_with(band_fixtures::DUNE_PATH) && held > 0 && bytes.len() > held {
        fs::write(path, &bytes[..bytes.len() / 2])?;
        return Err(std::io::ErrorKind::StorageFull.into());
    }
    fs::write(path, bytes)
}

/// A refresh that stops at a full disk of this computer leaves a cut file of a book in the
/// mirror. The cut file is no change of the sync: the write-back stops, and the book stays
/// whole on the device. The next refresh makes the mirror whole again.
#[test]
fn a_refresh_that_stops_at_a_full_disk_writes_no_cut_book_to_the_device() {
    let dune = band_fixtures::DUNE_PATH;
    let mut s = setup(Band::Kindle5_17_1, true);
    let book = fs::read(s.device.join(dune)).unwrap();
    s.mirror.write_file = no_room_for_a_text;
    let stopped = s.mirror.refresh(&mut s.responder);
    assert!(matches!(stopped, Err(MtpError::Local(_))), "{stopped:?}");
    let result = s.mirror.write_back(&mut s.responder, &s.backups);
    assert!(
        fs::read(s.device.join(dune)).unwrap() == book,
        "the book on the device changed: {result:?}"
    );
    assert_eq!(result, Err(stopped.unwrap_err()));

    s.mirror.write_file = |path, bytes| fs::write(path, bytes);
    s.mirror.refresh(&mut s.responder).unwrap();
    let report = s.mirror.write_back(&mut s.responder, &s.backups).unwrap();
    assert_eq!(report, WriteReport::default());
    let text = ryn_kindle::capture::text_part(&s.device.join(dune)).unwrap();
    assert_eq!(fs::read(s.mirror.volume().join(dune)).unwrap(), text);
}

/// The disk is full after a write-back wrote a book to the device: the copy in the mirror is
/// cut, and no later write-back sends it, also if the device gives no time and the new book
/// has the size of the old one.
#[test]
fn a_cut_copy_of_a_written_book_never_goes_to_the_device() {
    let other = band_fixtures::OTHER_PATH;
    let mut s = setup(Band::Kindle5_17_1, true);
    s.responder.no_times = true;
    s.mirror.refresh(&mut s.responder).unwrap();
    let book = vec![b'n'; len(&s.device.join(other)) as usize];
    fs::write(s.mirror.volume().join(other), &book).unwrap();
    s.mirror.write_file = |path, bytes| {
        fs::write(path, &bytes[..bytes.len() / 2])?;
        Err(std::io::ErrorKind::StorageFull.into())
    };
    let report = s.mirror.write_back(&mut s.responder, &s.backups).unwrap();
    assert_eq!(report.written, [other]);
    let later = s.mirror.write_back(&mut s.responder, &s.backups);
    assert!(
        fs::read(s.device.join(other)).unwrap() == book,
        "the book on the device changed: {later:?}"
    );
    assert!(matches!(later, Err(MtpError::Local(_))), "{later:?}");
}

/// A write with a rename and a write without one leave the new file at its path, and no
/// other file of the write on the device.
#[test]
fn a_write_back_leaves_no_file_of_the_write() {
    let names = |folder: &Path| {
        let mut names: Vec<_> = fs::read_dir(folder)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        names.sort();
        names
    };
    for renames in [true, false] {
        let mut s = setup(Band::Kindle5_16_3, renames);
        s.mirror.refresh(&mut s.responder).unwrap();
        let clippings = "documents/My Clippings.txt";
        let before = names(&s.device.join("documents"));
        fs::write(s.mirror.volume().join(clippings), b"the sync's change").unwrap();
        let report = s.mirror.write_back(&mut s.responder, &s.backups).unwrap();
        assert_eq!(report.written, [clippings], "rename {renames}");
        assert_eq!(
            fs::read(s.device.join(clippings)).unwrap(),
            b"the sync's change"
        );
        assert_eq!(
            names(&s.device.join("documents")),
            before,
            "rename {renames}"
        );
    }
}

/// The files of the folder `folder`, with their bytes.
fn files_in(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = fs::read_dir(folder)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (
                e.file_name().to_string_lossy().into_owned(),
                fs::read(e.path()).unwrap(),
            )
        })
        .collect();
    files.sort();
    files
}

/// A read of the words in the mirror changes no file of `vocab.db` there, so the
/// write-back writes no file of `vocab.db` to the device and removes none.
#[test]
fn a_read_of_the_words_in_the_mirror_writes_nothing_back_to_the_device() {
    use ryn_fixtures::kindle::{VOCAB_WORDS, VocabFiles, write_vocab};
    let mut s = setup(Band::Kindle5_16_6, true);
    write_vocab(&s.device, VocabFiles::WalWithFrames);
    assert!(s.bus.rescan(7));
    let vocabulary = s.device.join("system/vocabulary");
    let before = files_in(&vocabulary);
    s.mirror.refresh(&mut s.responder).unwrap();
    assert_eq!(
        files_in(&s.mirror.volume().join("system/vocabulary")),
        before
    );
    let device = ryn_kindle::KindleDevice::at(s.mirror.volume()).unwrap();
    let words: Vec<String> = device
        .read_words()
        .unwrap()
        .unwrap()
        .into_iter()
        .map(|w| w.text)
        .collect();
    assert_eq!(words, VOCAB_WORDS);
    let report = s.mirror.write_back(&mut s.responder, &s.backups).unwrap();
    assert_eq!(report, WriteReport::default());
    assert_eq!(files_in(&vocabulary), before);
}

/// A Kindle that stopped in a write of `vocab.db` leaves a hot `-journal` file: the database
/// file holds pages of the write that did not commit. The mirror holds the journal too, so
/// a read of the mirror gives the committed words, and the write-back sends nothing back.
#[test]
fn a_mirror_of_a_hot_journal_gives_the_committed_words() {
    use ryn_fixtures::kindle::{VOCAB_WORDS, VocabFiles, write_vocab};
    let mut s = setup(Band::Kindle5_16_6, true);
    write_vocab(&s.device, VocabFiles::HotJournal);
    assert!(s.bus.rescan(7));
    let vocabulary = s.device.join("system/vocabulary");
    let before = files_in(&vocabulary);
    s.mirror.refresh(&mut s.responder).unwrap();
    assert_eq!(
        files_in(&s.mirror.volume().join("system/vocabulary")),
        before
    );
    let device = ryn_kindle::KindleDevice::at(s.mirror.volume()).unwrap();
    let words: Vec<String> = device
        .read_words()
        .unwrap()
        .unwrap()
        .into_iter()
        .map(|w| w.text)
        .collect();
    assert_eq!(words, VOCAB_WORDS);
    let report = s.mirror.write_back(&mut s.responder, &s.backups).unwrap();
    assert_eq!(report, WriteReport::default());
    assert_eq!(files_in(&vocabulary), before);
}

/// A book with a highlight that is larger than [`select::MAX_FULL_FILE`]: the mirror holds
/// the parts of the book that its text needs (`ryn_kindle::capture::text_part`), not the
/// whole file, and the highlight of the book comes in with its text.
#[test]
fn a_large_book_with_a_highlight_is_held_as_its_text_and_its_highlight_comes_in() {
    let mut s = setup(Band::Kindle5_17_1, true);
    let dune = band_fixtures::DUNE_PATH;
    // The same book, with a hole after its last record.
    let file = fs::OpenOptions::new()
        .write(true)
        .open(s.device.join(dune))
        .unwrap();
    file.set_len(select::MAX_FULL_FILE + 1).unwrap();
    drop(file);
    assert!(s.bus.rescan(7));
    s.mirror.refresh(&mut s.responder).unwrap();
    let held = fs::read(s.mirror.volume().join(dune)).unwrap();
    assert!(
        held.len() <= 2 << 20,
        "the mirror holds {} bytes",
        held.len()
    );
    assert_eq!(
        Some(held),
        ryn_kindle::capture::text_part(&s.device.join(dune))
    );
    assert!(s.mirror.partial(dune));
    let device = ryn_kindle::KindleDevice::at(s.mirror.volume()).unwrap();
    let annotations = device.read_annotations_checked().unwrap().found;
    assert!(
        annotations
            .iter()
            .any(|a| a.text == band_fixtures::DUNE_HIGHLIGHT),
        "{annotations:?}"
    );
}

/// A responder whose listings give the size `size` to the file `path`: a device that gives
/// one size and then sends another number of bytes.
struct Resized<'a> {
    inner: &'a mut dyn Responder,
    path: &'static str,
    size: u64,
}

impl Responder for Resized<'_> {
    fn model(&mut self) -> Option<String> {
        self.inner.model()
    }
    fn space(&mut self) -> Result<ryn_device::facts::Space, MtpError> {
        self.inner.space()
    }
    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError> {
        let mut entries = self.inner.list(folder)?;
        for entry in &mut entries {
            if format!("{folder}/{}", entry.name) == self.path {
                entry.size = self.size;
            }
        }
        Ok(entries)
    }
    fn forget(&mut self) {
        self.inner.forget();
    }
    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError> {
        self.inner.read(path, size)
    }
    fn read_range(&mut self, path: &str, offset: u64, len: u32) -> Result<Vec<u8>, MtpError> {
        self.inner.read_range(path, offset, len)
    }
    fn reads_parts(&self) -> bool {
        self.inner.reads_parts()
    }
    fn write(&mut self, path: &str, bytes: Vec<u8>, modified: Option<i64>) -> Result<(), MtpError> {
        self.inner.write(path, bytes, modified)
    }
    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        self.inner.delete(path)
    }
    fn busy(&self) -> bool {
        self.inner.busy()
    }
    fn close(&mut self) {
        self.inner.close();
    }
}

/// A whole read takes at most the size that the listing gave: a device that sends more
/// bytes gives a fault, and the mirror holds none of the file.
#[test]
fn a_file_that_sends_more_bytes_than_its_size_is_a_fault_and_the_mirror_holds_none_of_it() {
    let mut s = setup(Band::Kindle5_17_1, true);
    let clippings = "documents/My Clippings.txt";
    assert!(len(&s.device.join(clippings)) > 10);
    let mut lying = Resized {
        inner: &mut s.responder,
        path: clippings,
        size: 10,
    };
    let error = s.mirror.refresh(&mut lying).unwrap_err();
    assert!(matches!(error, MtpError::Other(_)), "{error:?}");
    let held = s.mirror.volume().join(clippings);
    assert!(!held.exists(), "the mirror holds {} bytes", len(&held));
}

/// A whole read takes the size that the listing gave: a device that ends the stream before
/// that size gives a fault, and the mirror holds none of the file.
#[test]
fn a_file_whose_stream_ends_before_its_size_is_a_fault_and_the_mirror_holds_none_of_it() {
    let mut s = setup(Band::Kindle5_17_1, true);
    let clippings = "documents/My Clippings.txt";
    let mut lying = Resized {
        inner: &mut s.responder,
        path: clippings,
        size: len(&s.device.join(clippings)) + 100,
    };
    let error = s.mirror.refresh(&mut lying).unwrap_err();
    assert!(matches!(error, MtpError::Other(_)), "{error:?}");
    let held = s.mirror.volume().join(clippings);
    assert!(!held.exists(), "the mirror holds {} bytes", len(&held));
}

/// On a device without a partial read, each read of a range sends the file from its start.
/// The mirror reads the text of a book with a highlight from one read of the start of the
/// book, so the device sends each byte of the book once, and the mirror holds the same text
/// as on a device with a partial read. The first pass of the refresh reads the head of
/// each MOBI book (the Palm header and record 0) before the mirror knows its highlights:
/// only that head goes twice.
#[test]
fn a_device_without_a_partial_read_sends_a_book_with_a_highlight_once() {
    use ryn_fixtures::books::{BookSpec, MobiCompression, mobi, paragraphs};
    let mut s = setup_with(Band::Kindle5_17_1, |device| device.partial_reads = false);
    let dune = band_fixtures::DUNE_PATH;
    // A book of about 4 MiB of text, in place of the book of the highlight.
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![paragraphs(4000, 200, "spice")];
    fs::write(s.device.join(dune), mobi(&spec, MobiCompression::None)).unwrap();
    assert!(s.bus.rescan(7));
    let size = len(&s.device.join(dune));
    assert!(size > 3 << 20, "{size}");
    s.mirror.refresh(&mut s.responder).unwrap();
    let text = ryn_kindle::capture::text_part(&s.device.join(dune)).expect("the text of Dune");
    assert_eq!(fs::read(s.mirror.volume().join(dune)).unwrap(), text);
    assert!(s.mirror.partial(dune));
    let sent = s.sent.lock().unwrap().get(dune).copied().unwrap_or(0);
    assert!(
        sent <= size + (64 << 10),
        "the device sent {sent} bytes of a book of {size} bytes"
    );
}

const CAPITALS: &str = "ΦΩΣ.mobi";
const FINAL: &str = "Φως.mobi";

/// A device that lists the book [`CAPITALS`] of `documents/` a second time as [`FINAL`]: two
/// books, also if the disk of the test holds only one of the names. It records each delete
/// and carries none out.
struct TwoNames<'a> {
    inner: &'a mut dyn Responder,
    deleted: Vec<String>,
}

impl Responder for TwoNames<'_> {
    fn model(&mut self) -> Option<String> {
        self.inner.model()
    }
    fn space(&mut self) -> Result<ryn_device::facts::Space, MtpError> {
        self.inner.space()
    }
    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError> {
        let mut entries = self.inner.list(folder)?;
        if let Some(book) = entries.iter().find(|e| e.name == CAPITALS) {
            let mut second = book.clone();
            second.name = FINAL.to_owned();
            entries.push(second);
        }
        Ok(entries)
    }
    fn forget(&mut self) {
        self.inner.forget();
    }
    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError> {
        self.inner.read(&path.replace(FINAL, CAPITALS), size)
    }
    fn read_range(&mut self, path: &str, offset: u64, len: u32) -> Result<Vec<u8>, MtpError> {
        self.inner
            .read_range(&path.replace(FINAL, CAPITALS), offset, len)
    }
    fn reads_parts(&self) -> bool {
        self.inner.reads_parts()
    }
    fn write(&mut self, path: &str, bytes: Vec<u8>, modified: Option<i64>) -> Result<(), MtpError> {
        self.inner.write(path, bytes, modified)
    }
    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        self.deleted.push(path.to_owned());
        Ok(())
    }
    fn busy(&self) -> bool {
        self.inner.busy()
    }
    fn close(&mut self) {
        self.inner.close();
    }
}

/// A folder of the mirror as Windows holds it: it compares the names by their capitals, so
/// of two names with the same capitals the folder has only the first.
fn one_name_of_the_same_capitals(dir: &Path) -> std::io::Result<Vec<(String, Found)>> {
    let mut found = read_folder(dir)?;
    found.sort_by(|a, b| a.0.cmp(&b.0));
    let mut capitals = std::collections::HashSet::new();
    found.retain(|(name, _)| capitals.insert(name.to_uppercase()));
    Ok(found)
}

/// `ς` and `σ` have one capital, `Σ`, so the folder of the mirror on Windows holds one file
/// for `ΦΩΣ.mobi` and `Φως.mobi`. The mirror takes one of the two books and names the other
/// as left out. If it took both, the write-back took the name that the folder does not have
/// as a removed book, and deleted that book from the device.
#[test]
fn a_write_back_deletes_no_book_whose_name_differs_only_in_a_final_sigma() {
    let mut s = setup(Band::Kindle5_17_1, true);
    let documents = s.device.join("documents");
    fs::copy(
        s.device.join(band_fixtures::OTHER_PATH),
        documents.join(CAPITALS),
    )
    .unwrap();
    assert!(s.bus.rescan(7));
    s.mirror.read_folder = one_name_of_the_same_capitals;
    let mut device = TwoNames {
        inner: &mut s.responder,
        deleted: Vec::new(),
    };
    s.mirror.refresh(&mut device).unwrap();
    let report = s.mirror.write_back(&mut device, &s.backups).unwrap();
    assert_eq!(device.deleted, Vec::<String>::new());
    assert_eq!(report, WriteReport::default());
    assert!(s.mirror.partial(&format!("documents/{CAPITALS}")));
    assert_eq!(s.mirror.left_out(), [format!("documents/{FINAL}")]);
}
