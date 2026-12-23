use super::*;

use ryn_device::files::test_faults::fail_reads_of;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, KrdsHighlight, krds_annotations, write_kindle};

const QUOTE: &str = "Fear is the mind-killer.";
const DUNE: &str = "documents/Herbert/Dune.mobi";
const EMMA: &str = "documents/Emma.mobi";

fn kindle(base: &Path) -> PathBuf {
    let mount = base.join("Volumes").join("Kindle");
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec![format!("I must not fear. {QUOTE}")]];
    let dune = KindleBook::new(DUNE, spec, 0x0000_ABCD);
    let start = dune.position_of(QUOTE, 0);
    let emma = KindleBook::new(EMMA, BookSpec::new("Emma", "Jane Austen"), 7);
    write_kindle(&mount, &[dune, emma]);
    fs::write(mount.join("system/version.txt"), b"Kindle 5.16.2").unwrap();
    let sdr = mount.join("documents/Herbert/Dune.sdr");
    fs::create_dir(&sdr).unwrap();
    let highlight = KrdsHighlight {
        start,
        end: start + QUOTE.len() as u32,
        time: 1_790_000_000_000,
        color: None,
    };
    fs::write(sdr.join("Dune.mbp1"), krds_annotations(&[highlight])).unwrap();
    mount
}

fn copy_of(base: &Path, mount: &Path) -> ApiResult<DeviceCopy> {
    DeviceCopy::make(
        mount,
        &base.join("Device copies"),
        &base.join("kobo-backups"),
    )
}

fn highlights(mount: &Path) -> Vec<String> {
    let device = ryn_kindle::KindleDevice::at(mount).unwrap();
    let read = device.read_annotations_checked().unwrap();
    read.found.into_iter().map(|a| a.text).collect()
}

fn assert_stops_while_unread(relative: &str) {
    let base = tempfile::tempdir().unwrap();
    let mount = kindle(base.path());
    assert_eq!(highlights(&mount), [QUOTE]);
    let copied = {
        let _fault = fail_reads_of(&mount.join(relative));
        copy_of(base.path(), &mount)
    };
    match copied {
        Ok(copy) => panic!(
            "a copy without a fault: the Kindle has the highlights {:?}, the copy {:?}",
            highlights(&mount),
            highlights(copy.root())
        ),
        Err(error) => assert!(
            [Fault::DiskError, Fault::DeviceGone]
                .iter()
                .any(|fault| fault.message() == error.message),
            "{error:?}"
        ),
    }
    let copy = copy_of(base.path(), &mount).unwrap();
    assert_eq!(highlights(copy.root()), [QUOTE]);
}

#[test]
fn a_copy_stops_when_a_book_with_highlights_does_not_read() {
    assert_stops_while_unread(DUNE);
}

#[test]
fn a_copy_stops_when_a_book_without_highlights_does_not_read() {
    assert_stops_while_unread(EMMA);
}

#[test]
fn a_copy_stops_when_the_folder_of_the_highlights_does_not_read() {
    assert_stops_while_unread("documents/Herbert/Dune.sdr");
}

#[test]
fn a_copy_stops_when_a_folder_of_books_does_not_read() {
    assert_stops_while_unread("documents/Herbert");
}

#[test]
fn a_text_that_does_not_read_is_no_empty_file() {
    let base = tempfile::tempdir().unwrap();
    let mount = kindle(base.path());
    let mut copy = copy_of(base.path(), &mount).unwrap();
    let _fault = fail_reads_of(&mount.join(DUNE));
    copy.copy_text(DUNE).unwrap_err();
    assert_eq!(highlights(copy.root()), [QUOTE]);
}
