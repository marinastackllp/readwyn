//! The list of a log folder of many segments and the read of each segment cost few calls
//! of the system (`docs/security.md`, "Local storage").

use super::*;
use ryn_api::BookId;

fn line(seq: u64) -> String {
    let event = Event::TitleSet {
        book: BookId(1),
        title: format!("T{seq}"),
    };
    encode_line(seq, Timestamp(1), "other-mac", &event)
}

/// The inode number of the folder entry finds the names of one file: only names that
/// share a number get a read of the device and the inode.
#[cfg(unix)]
#[test]
fn the_list_reads_the_identity_only_of_names_that_share_an_inode_number() {
    let dir = tempfile::tempdir().unwrap();
    for number in 1..=3u64 {
        fs::write(dir.path().join(format!("{number:06}.jsonl")), line(number)).unwrap();
    }
    let first = dir.path().join("000001.jsonl");
    for number in [4, 5] {
        fs::hard_link(&first, dir.path().join(format!("{number:06}.jsonl"))).unwrap();
    }
    let before = IDENTITY_READS.with(Cell::get);
    let listing = list(dir.path()).unwrap();
    assert_eq!(IDENTITY_READS.with(Cell::get) - before, 3);
    let names: Vec<_> = listing
        .paths
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["000001.jsonl", "000002.jsonl", "000003.jsonl"]);
    assert_eq!(listing.highest, 5);
}

#[test]
fn a_missing_log_folder_lists_as_an_empty_log() {
    let dir = tempfile::tempdir().unwrap();
    let listing = list(&dir.path().join("log")).unwrap();
    assert!(listing.paths.is_empty());
    assert_eq!(listing.highest, 0);
}

#[cfg(unix)]
#[test]
fn a_log_folder_that_is_a_link_does_not_list() {
    let dir = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let link = dir.path().join("log");
    std::os::unix::fs::symlink(elsewhere.path(), &link).unwrap();
    assert!(matches!(list(&link), Err(StoreError::Invalid(_))));
}

/// The open of a segment does not follow a link: a link to a regular file of another
/// library is no segment.
#[cfg(unix)]
#[test]
fn a_segment_that_is_a_link_to_a_regular_file_does_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("other.jsonl");
    fs::write(&target, line(1)).unwrap();
    let link = dir.path().join("000001.jsonl");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let error = read_segment(&link).unwrap_err();
    let StoreError::Io { source, .. } = &error else {
        panic!("{error}");
    };
    assert_eq!(source.kind(), io::ErrorKind::InvalidInput, "{error}");
}

/// The segments read in their order on several threads, and each gives its index.
#[test]
fn read_each_gives_the_segments_in_their_order() {
    let dir = tempfile::tempdir().unwrap();
    let count = 300u64;
    for number in 1..=count {
        fs::write(dir.path().join(format!("{number:06}.jsonl")), line(number)).unwrap();
    }
    let listing = list(dir.path()).unwrap();
    let read = read_each(&listing.paths, |index, segment| {
        (index, segment.name, segment.records[0].seq)
    })
    .unwrap();
    assert_eq!(read.len() as u64, count);
    for (position, (index, name, seq)) in read.into_iter().enumerate() {
        assert_eq!(index, position);
        assert_eq!(name, format!("{:06}.jsonl", position + 1));
        assert_eq!(seq, position as u64 + 1);
    }
}

#[test]
fn the_writer_opens_the_same_from_a_list() {
    let dir = tempfile::tempdir().unwrap();
    for number in 1..=3u64 {
        fs::write(
            dir.path().join(format!("{number:06}.jsonl")),
            line(number * 2),
        )
        .unwrap();
    }
    let listing = list(dir.path()).unwrap();
    let listed = SegmentWriter::open_listed(dir.path(), "owner-1", &listing).unwrap();
    let opened = SegmentWriter::open(dir.path(), "owner-1").unwrap();
    assert_eq!(listed.segment_path(), opened.segment_path());
    assert_eq!(listed.last_seq(), 6);
    assert_eq!(opened.last_seq(), 6);
}
