//! A write that stops at each of its steps, on a device of the tests that stops where a
//! test tells it to.

use std::collections::BTreeMap;

use super::*;

const FOLDER: &str = "documents";
const PATH: &str = "documents/Dune.mobi";
const OTHER: &str = "documents/Other.mobi";
const OLD: &[u8] = b"the old book, which the user reads";
const NEW: &[u8] = b"the new book, which the sync sends to the device";

/// How the device stops at a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stop {
    /// The device refuses the step, and stays.
    Refused,
    /// The device leaves during the step. The step is not done, but an upload leaves the
    /// first half of its file.
    Leaves,
    /// The device does the step, and leaves before its answer.
    LeavesAfter,
    /// The device does the step, but its answer comes after the time limit. It stays, and
    /// answers the next call.
    Late,
    /// The device does the step, but answers with a fault that does not end the session. It
    /// stays.
    Fails,
}

/// A device of one folder of files.
struct Device {
    files: BTreeMap<String, Vec<u8>>,
    renames: bool,
    /// True if the device says that it renames, but refuses each rename.
    refuses_renames: bool,
    /// The number of steps (uploads, renames, deletes) that the device took or refused.
    steps: usize,
    /// The step at which the device stops, and how.
    stop: Option<(usize, Stop)>,
    gone: bool,
}

impl Device {
    fn new(renames: bool, old: Option<&[u8]>) -> Device {
        let mut files = BTreeMap::new();
        files.insert(OTHER.to_owned(), b"another book".to_vec());
        if let Some(old) = old {
            files.insert(PATH.to_owned(), old.to_vec());
        }
        Device {
            files,
            renames,
            refuses_renames: false,
            steps: 0,
            stop: None,
            gone: false,
        }
    }

    /// How the device stops at this step, if it stops.
    fn step(&mut self) -> Result<Option<Stop>, MtpError> {
        if self.gone {
            return Err(MtpError::Gone);
        }
        let n = self.steps;
        self.steps += 1;
        Ok(self.stop.filter(|(at, _)| *at == n).map(|(_, stop)| stop))
    }

    /// The answer of the device after it did a step.
    fn answer(&mut self, stop: Option<Stop>) -> Result<(), MtpError> {
        match stop {
            Some(Stop::LeavesAfter) => {
                self.gone = true;
                Err(MtpError::Gone)
            }
            Some(Stop::Late) => Err(MtpError::Busy),
            Some(Stop::Fails) => Err(MtpError::Other("a general error".to_owned())),
            _ => Ok(()),
        }
    }

    /// The device comes back, and stops no more.
    fn back(&mut self) {
        self.gone = false;
        self.stop = None;
    }
}

impl Files for Device {
    fn renames(&self) -> bool {
        self.renames
    }

    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError> {
        if self.gone {
            return Err(MtpError::Gone);
        }
        Ok(self
            .files
            .iter()
            .filter(|(path, _)| split(path).0 == folder)
            .map(|(path, bytes)| Entry {
                name: split(path).1.to_owned(),
                folder: false,
                size: bytes.len() as u64,
                modified: None,
            })
            .collect())
    }

    fn entry(&mut self, path: &str) -> Result<Option<Entry>, MtpError> {
        let (folder, name) = split(path);
        Ok(self.list(folder)?.into_iter().find(|e| e.name == name))
    }

    fn upload(&mut self, path: &str, bytes: &[u8], _: Option<i64>) -> Result<(), MtpError> {
        assert!(
            !self.files.contains_key(path),
            "an upload to {path}, where the device has a file"
        );
        match self.step()? {
            Some(Stop::Refused) => Err(MtpError::Refused(path.to_owned())),
            Some(Stop::Leaves) => {
                self.files
                    .insert(path.to_owned(), bytes[..bytes.len() / 2].to_vec());
                self.gone = true;
                Err(MtpError::Gone)
            }
            done => {
                self.files.insert(path.to_owned(), bytes.to_vec());
                self.answer(done)
            }
        }
    }

    fn rename(&mut self, path: &str, name: &str) -> Result<(), MtpError> {
        assert!(self.renames, "a rename on a device without a rename");
        let stop = self.step()?;
        let target = join(split(path).0, name);
        // As Android (`MtpStorageManager`): no rename to a name that the folder has.
        if self.refuses_renames || self.files.contains_key(&target) {
            return Err(MtpError::Refused(path.to_owned()));
        }
        let Some(bytes) = self.files.get(path).cloned() else {
            return Err(MtpError::NotFound(path.to_owned()));
        };
        match stop {
            Some(Stop::Refused) => return Err(MtpError::Refused(path.to_owned())),
            Some(Stop::Leaves) => {
                self.gone = true;
                return Err(MtpError::Gone);
            }
            _ => {}
        }
        self.files.remove(path);
        self.files.insert(target, bytes);
        self.answer(stop)
    }

    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        let stop = self.step()?;
        if !self.files.contains_key(path) {
            return Err(MtpError::NotFound(path.to_owned()));
        }
        match stop {
            Some(Stop::Refused) => return Err(MtpError::Refused(path.to_owned())),
            Some(Stop::Leaves) => {
                self.gone = true;
                return Err(MtpError::Gone);
            }
            _ => {}
        }
        self.files.remove(path);
        self.answer(stop)
    }

    fn read(&mut self, path: &str, _: u64) -> Result<Vec<u8>, MtpError> {
        if self.gone {
            return Err(MtpError::Gone);
        }
        self.files
            .get(path)
            .cloned()
            .ok_or_else(|| MtpError::NotFound(path.to_owned()))
    }
}

/// The list of the folder after the device came back: it ends the write that stopped.
fn list_again(device: &mut Device) -> Vec<String> {
    device.back();
    let listed = device.list(FOLDER).unwrap();
    recover(device, FOLDER, listed)
        .unwrap()
        .into_iter()
        .map(|e| e.name)
        .collect()
}

/// The file at the path is the old file or the new file, whole, or no file if the device
/// had none before the write. The folder holds no other file of the write.
fn assert_whole(device: &Device, old: Option<&[u8]>, listed: &[String], case: &str) {
    let now = device.files.get(PATH).map(Vec::as_slice);
    assert!(
        now == old || now == Some(NEW),
        "{case}: the file at the path is neither the old file nor the new file: {:?}",
        now.map(String::from_utf8_lossy)
    );
    let mut names: Vec<&str> = device.files.keys().map(String::as_str).collect();
    names.sort();
    let mut expected = vec![OTHER];
    if now.is_some() {
        expected.insert(0, PATH);
    }
    assert_eq!(names, expected, "{case}: files of the write stay");
    let mut listed: Vec<String> = listed.to_vec();
    listed.sort();
    let expected: Vec<String> = expected.iter().map(|p| split(p).1.to_owned()).collect();
    assert_eq!(listed, expected, "{case}: the list");
}

/// A write that stops at any step leaves the device files whole: the old state or the new
/// state.
#[test]
fn a_write_that_stops_at_any_step_leaves_the_old_file_or_the_new_file() {
    for renames in [true, false] {
        for old in [Some(OLD), None] {
            for stop in [Stop::Refused, Stop::Leaves, Stop::LeavesAfter, Stop::Late] {
                for at in 0.. {
                    let case = format!(
                        "rename {renames}, old file {}, {stop:?} at step {at}",
                        old.is_some()
                    );
                    let mut device = Device::new(renames, old);
                    device.stop = Some((at, stop));
                    let result = write(&mut device, PATH, NEW, Some(1_800_000_000));
                    if device.steps <= at {
                        // The write ended before the step.
                        assert_eq!(result, Ok(()), "{case}");
                        let listed = list_again(&mut device);
                        assert_whole(&device, Some(NEW), &listed, &case);
                        break;
                    }
                    if stop == Stop::Refused && renames {
                        // The device stays: the write rolls back at once.
                        let now = device.files.get(PATH).map(Vec::as_slice);
                        assert!(now == old || now == Some(NEW), "{case}: at once");
                    }
                    let listed = list_again(&mut device);
                    assert_whole(&device, old, &listed, &case);
                    if result.is_ok() {
                        assert_eq!(device.files.get(PATH).unwrap(), NEW, "{case}");
                    }
                }
            }
        }
    }
}

/// In a write without a rename, the copy of the new file goes only if the old file is still
/// there: a device can delete the old file and still answer with a fault.
#[test]
fn a_failed_delete_of_the_old_file_keeps_one_whole_file_on_the_device() {
    for (stop, left) in [
        (Stop::Refused, OLD),
        (Stop::Late, NEW),
        (Stop::Fails, NEW),
        (Stop::LeavesAfter, NEW),
    ] {
        let case = format!("{stop:?} at the delete of the old file");
        let mut device = Device::new(false, Some(OLD));
        // Step 0 uploads the copy, step 1 deletes the old file.
        device.stop = Some((1, stop));
        assert!(write(&mut device, PATH, NEW, None).is_err(), "{case}");
        let listed = list_again(&mut device);
        assert_whole(&device, Some(left), &listed, &case);
        assert_eq!(device.files.get(PATH).unwrap(), left, "{case}");
    }
}

/// A device that says that it renames, but refuses the rename of a file, still takes the
/// write: the write goes on without a rename.
#[test]
fn a_device_that_refuses_a_rename_takes_the_write_without_one() {
    for old in [Some(OLD), None] {
        let mut device = Device::new(true, old);
        device.refuses_renames = true;
        write(&mut device, PATH, NEW, None).unwrap();
        let listed = list_again(&mut device);
        assert_whole(&device, Some(NEW), &listed, "a refused rename");
    }
}

/// The list leaves out the files of a write that stopped, and never shows them as files of
/// the device.
#[test]
fn a_list_ends_each_stopped_write_of_the_folder() {
    let mut device = Device::new(true, Some(OLD));
    device.stop = Some((1, Stop::Leaves));
    assert!(write(&mut device, PATH, NEW, None).is_err());
    assert!(device.files.len() > 2, "the stop left a file of the write");
    let listed = list_again(&mut device);
    assert_whole(&device, Some(OLD), &listed, "a stop after the upload");
}

/// The name of a new copy on the device keeps its form: the first 16 hexadecimal digits
/// of the SHA-256 of the bytes.
#[test]
fn the_short_hash_is_the_start_of_the_sha256_in_hexadecimal() {
    assert_eq!(short_hash(b"abc"), "ba7816bf8f01cfea");
}

/// The names of a write of a book with the longest name of a send, without a number, fit the
/// file system, and a list after a stop still puts the book back under its whole name.
#[test]
fn a_list_ends_a_stopped_write_of_a_book_with_a_long_name() {
    let name = format!(
        "{}.mobi",
        "a".repeat(ryn_device::files::MAX_SENT_NAME_BYTES)
    );
    let path = join(FOLDER, &name);
    let kept = kept_name(&name);
    let copy = new_name(&name, NEW);
    for (part, bytes) in [(kept, OLD), (copy, NEW)] {
        assert!(part.len() <= MAX_NAME_BYTES, "{part}");
        let mut device = Device::new(true, None);
        device.files.insert(join(FOLDER, &part), bytes.to_vec());
        list_again(&mut device);
        assert_eq!(device.files.get(&path).map(Vec::as_slice), Some(bytes));
        assert!(!device.files.contains_key(&join(FOLDER, &part)));
    }
    // A part of the copy never takes the place of the book.
    let mut device = Device::new(false, None);
    let copy = join(FOLDER, &new_name(&name, NEW));
    device.files.insert(copy, NEW[..10].to_vec());
    list_again(&mut device);
    assert!(device.files.keys().eq([OTHER]));
}
