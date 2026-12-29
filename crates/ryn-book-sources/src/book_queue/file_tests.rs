use ryn_api::{BookQueueState, BookQueueStop};

use super::super::saved::tests::asked;
use super::*;

struct Home {
    _dir: tempfile::TempDir,
    folder: QueueFolder,
}

impl Home {
    fn new() -> Home {
        let dir = tempfile::tempdir().unwrap();
        let folder = QueueFolder(dir.path().to_owned());
        Home { _dir: dir, folder }
    }

    fn open(&self) -> (QueueFile, Saved) {
        match QueueFile::open(&self.folder).unwrap() {
            Opened::Queue(file, saved) => (file, saved),
            Opened::Busy => panic!("another process has the queue"),
        }
    }

    fn write(&self, changes: Vec<Change>) -> (Vec<u8>, Saved) {
        let (mut file, mut saved) = self.open();
        for change in changes {
            file.write(&change, &saved).unwrap();
            saved.apply(change);
        }
        (fs::read(self.folder.queue()).unwrap(), saved)
    }

    fn read(&self, bytes: &[u8]) -> Saved {
        fs::write(self.folder.queue(), bytes).unwrap();
        self.open().1
    }

    fn set_aside(&self) -> Vec<Vec<u8>> {
        fs::read_dir(&self.folder.0)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains("damaged"))
            .map(|e| fs::read(e.path()).unwrap())
            .collect()
    }
}

#[test]
fn the_next_start_reads_each_change() {
    let home = Home::new();
    let (_, saved) = home.write(vec![
        asked(&[1, 2, 3]),
        Change::Added(1),
        Change::Stopped(BookQueueStop::User),
    ]);
    assert_eq!(home.open().1, saved);
}

#[test]
fn a_line_that_the_end_of_the_process_cut_off_loses_only_itself() {
    let home = Home::new();
    let (whole, _) = home.write(vec![asked(&[1, 2]), Change::Added(1)]);
    // The first line is the empty queue before the first change.
    let lines = whole.split_inclusive(|b| *b == b'\n');
    let first = lines.take(2).map(<[u8]>::len).sum();
    let mut expected = Saved::default();
    expected.apply(asked(&[1, 2]));
    for end in first..whole.len() - 1 {
        assert_eq!(home.read(&whole[..end]), expected, "{end}");
    }
    assert!(home.set_aside().is_empty());

    let (mut file, mut saved) = home.open();
    let change = Change::Added(2);
    file.write(&change, &saved).unwrap();
    saved.apply(change);
    drop(file);
    assert_eq!(home.open().1, saved);
}

#[test]
fn a_damaged_line_stays_beside_the_queue_and_the_other_lines_count() {
    let home = Home::new();
    let (mut bytes, saved) = home.write(vec![asked(&[1, 2])]);
    bytes.extend_from_slice(b"{\"added\":\"no number\"}\n");
    assert_eq!(home.read(&bytes), saved);
    assert_eq!(home.set_aside(), [bytes]);
}

#[test]
fn a_damaged_line_never_takes_another_book_out_of_the_queue() {
    let home = Home::new();
    let (bytes, _) = home.write(vec![
        asked(&[1]),
        asked(&[2]),
        asked(&[3]),
        Change::Added(2),
        Change::TakenOut(1),
    ]);
    let text = String::from_utf8(bytes).unwrap();
    let mut lines: Vec<&str> = text.lines().collect();
    assert!(lines[2].contains("sample-2"));
    lines[2] = "{\"asked\"";
    let saved = home.read(format!("{}\n", lines.join("\n")).as_bytes());
    let left: Vec<&str> = saved.unfinished().map(|(_, b)| b.entry.as_str()).collect();
    assert_eq!(left, ["sample-1", "sample-3"]);
}

#[test]
fn the_first_line_of_a_queue_goes_through_a_replace() {
    let home = Home::new();
    let (mut file, mut saved) = home.open();
    for _ in 0..2 {
        file.write(&asked(&[1]), &saved).unwrap();
        saved.apply(asked(&[1]));
        let text = fs::read_to_string(home.folder.queue()).unwrap();
        assert!(text.starts_with("{\"whole\""), "{text}");
        file.remove().unwrap();
        saved = Saved::default();
    }
}

#[cfg(target_os = "linux")]
#[test]
fn the_next_line_also_brings_a_change_that_a_full_disk_refused() {
    let home = Home::new();
    let (mut file, mut saved) = home.open();
    file.write(&asked(&[1, 2]), &saved).unwrap();
    saved.apply(asked(&[1, 2]));
    let (path, kept) = (home.folder.queue(), home.folder.0.join("kept"));
    fs::rename(&path, &kept).unwrap();
    std::os::unix::fs::symlink("/dev/full", &path).unwrap();
    assert!(file.write(&Change::Added(1), &saved).is_err());
    saved.apply(Change::Added(1));
    fs::rename(&kept, &path).unwrap();
    let stopped = Change::Stopped(BookQueueStop::User);
    file.write(&stopped, &saved).unwrap();
    saved.apply(stopped);
    drop(file);
    assert_eq!(home.open().1, saved);
}

#[test]
fn sec_a_file_over_the_limit_is_refused_and_stays() {
    let home = Home::new();
    let file = fs::File::create(home.folder.queue()).unwrap();
    file.set_len(MAX_FILE_BYTES + 1).unwrap();
    assert!(QueueFile::open(&home.folder).is_err());
    assert_eq!(
        fs::metadata(home.folder.queue()).unwrap().len(),
        MAX_FILE_BYTES + 1
    );
}

#[test]
fn a_file_that_does_not_read_stays_as_it_is() {
    let home = Home::new();
    fs::create_dir(home.folder.queue()).unwrap();
    assert!(QueueFile::open(&home.folder).is_err());
    assert!(home.folder.queue().is_dir());
}

#[test]
fn a_long_queue_is_written_again_before_it_grows_without_end() {
    let books: Vec<u8> = (1..=20).collect();
    let changes = [Change::Stopped(BookQueueStop::User), asked(&books)];
    for starts_again in [false, true] {
        let home = Home::new();
        let (mut file, mut saved) = home.open();
        let length = || fs::metadata(home.folder.queue()).map_or(0, |file| file.len());
        let mut written = 0;
        let mut written_again = 0;
        while written < 4 * MIN_AGAIN_BYTES {
            for change in changes.clone() {
                let line = line_of(&change).unwrap().len() as u64;
                let before = length();
                file.write(&change, &saved).unwrap();
                saved.apply(change);
                written += line;
                written_again += u32::from(length() != before + line);
            }
            if starts_again {
                drop(file);
                (file, saved) = home.open();
            }
        }
        // The first line also makes a new file.
        assert!((2..=5).contains(&written_again), "{written_again}");
        assert!(length() < 2 * MIN_AGAIN_BYTES, "{}", length());
        drop(file);
        assert_eq!(home.open().1, saved);
    }
}

fn is_sound(saved: &Saved) {
    let waits = saved.next().is_some();
    match saved.state() {
        BookQueueState::Running | BookQueueState::Stopped(_) => assert!(waits),
        BookQueueState::Idle | BookQueueState::Ended { .. } => assert!(!waits),
    }
    for file in saved.files() {
        assert_eq!(file.sha256.as_str().len(), 64);
    }
    if let Some((_, book)) = saved.next() {
        assert!(saved.place(&book.library).is_some());
    }
}

#[test]
fn sec_a_hostile_file_of_the_queue_gives_a_sound_queue() {
    let (line, _) = Home::new().write(vec![asked(&[1])]);
    let line = String::from_utf8(line).unwrap();
    let (whole, _) = {
        let home = Home::new();
        let (mut file, mut saved) = home.open();
        saved.apply(asked(&[1, 2]));
        file.behind = true;
        file.write(&Change::Continued, &saved).unwrap();
        (fs::read_to_string(home.folder.queue()).unwrap(), ())
    };
    let hash = crate::support::entry(1).epub.sha256.as_str().to_owned();
    let deep = "[".repeat(200_000);
    let hostile = [
        "\0\0\0\0".to_owned(),
        deep,
        "null\n{}\n[]\n\"continued\"\n\"end-shown\"\n".to_owned(),
        line.replace(&hash, "../../../outside"),
        line.replace("sample-1", "../../outside"),
        line.replace("Sample Book 1", "a\\u0000b\\u202e"),
        line.replace("\"size\":1", "\"size\":18446744073709551615"),
        line.replace("Home library", &"a".repeat(3_000)),
        line.replace("\"waiting\"", "{\"failed\":\"library-gone\"}"),
        whole.replace("\"running\"", "\"idle\""),
        whole.replace("\"running\"", "{\"ended\":{\"shown\":true}}"),
        whole.replace("{\"1\":", "{\"18446744073709551615\":"),
        whole.replace("\"id\":\"home\"", "\"id\":\"other\""),
        format!("{whole}{{\"again\":[1,1,1,99]}}\n{{\"added\":99}}\n{{\"taken-out\":0}}\n"),
    ];
    for text in hostile {
        let home = Home::new();
        let saved = home.read(text.as_bytes());
        is_sound(&saved);
        for file in saved.files() {
            assert!(file.size < 1 << 40, "{}", &text[..text.len().min(300)]);
        }
        for (_, book) in saved.unfinished() {
            let path = home.folder.book(book);
            assert_eq!(path.matches('/').count(), 1, "{path}");
            assert!(!path.contains(".."), "{path}");
        }
        let (mut file, mut saved) = home.open();
        file.write(&asked(&[3]), &saved).unwrap();
        saved.apply(asked(&[3]));
        is_sound(&saved);
    }
}

#[test]
fn sec_each_changed_byte_of_the_file_gives_a_sound_queue() {
    let (bytes, _) = Home::new().write(vec![
        asked(&[1, 2]),
        Change::Added(1),
        Change::Stopped(BookQueueStop::DiskFull),
    ]);
    for at in 0..bytes.len() {
        for byte in [b'0', b'"', b'}', b'\n', 0xff] {
            let mut changed = bytes.clone();
            changed[at] = byte;
            is_sound(&replay(&changed).0);
        }
    }
}

#[test]
fn sec_the_time_of_a_hostile_file_does_not_grow_with_the_square_of_its_lines() {
    let line = String::from_utf8(line_of(&asked(&[1, 2, 3])).unwrap()).unwrap();
    ryn_test_rules::cpu::assert_linear(
        "the read of the queue",
        250,
        |lines| {
            let mut text = String::new();
            for n in 0..lines {
                text += &line.replace("sample-1", &format!("sample-{n}"));
                text += "{\"failed\":{\"books\":[1,2,3],\"fault\":\"library-gone\"}}\n";
            }
            text
        },
        |text| is_sound(&replay(text.as_bytes()).0),
    );
}
