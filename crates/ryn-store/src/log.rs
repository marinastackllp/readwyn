//! The order of the log is the order of `seq`. `ts` gives dates, and it never decides the order.

#[cfg(test)]
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use ryn_api::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::StoreError;
use crate::blob::sync_dir;
use crate::event::{self, CURRENT_VERSION, Event};

#[derive(Debug, Clone, PartialEq)]
pub struct LogRecord {
    pub seq: u64,
    pub ts: Timestamp,
    pub by: String,
    pub event: Event,
}

#[derive(Serialize)]
struct RecordOut<'a> {
    seq: u64,
    ts: Timestamp,
    v: u32,
    by: &'a str,
    event: &'a Event,
    /// The number of records of the same append after this one.
    #[serde(skip_serializing_if = "is_zero")]
    more: u64,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

#[derive(Deserialize)]
struct LineIn<'a> {
    #[serde(borrow)]
    rec: &'a RawValue,
    sum: String,
}

#[derive(Deserialize)]
struct RecordIn<'a> {
    seq: u64,
    ts: Timestamp,
    v: u32,
    by: String,
    #[serde(borrow)]
    event: &'a RawValue,
    #[serde(default)]
    more: u64,
}

pub fn encode_line(seq: u64, ts: Timestamp, by: &str, event: &Event) -> String {
    encode_line_of_append(seq, ts, by, event, 0)
}

fn encode_line_of_append(seq: u64, ts: Timestamp, by: &str, event: &Event, more: u64) -> String {
    let rec = serde_json::to_string(&RecordOut {
        seq,
        ts,
        v: CURRENT_VERSION,
        by,
        event,
        more,
    })
    .expect("an `Event` holds only text, numbers, lists, and maps with text keys");
    let sum = crc32fast::hash(rec.as_bytes());
    format!("{{\"rec\":{rec},\"sum\":\"{sum:08x}\"}}\n")
}

fn decode_line_of_append(line: &str) -> Result<(LogRecord, u64), String> {
    let parsed: LineIn = serde_json::from_str(line).map_err(|e| e.to_string())?;
    let sum = crc32fast::hash(parsed.rec.get().as_bytes());
    if format!("{sum:08x}") != parsed.sum {
        // Not UI text: an error of the storage, for developers.
        return Err("checksum mismatch".to_owned());
    }
    let rec: RecordIn = serde_json::from_str(parsed.rec.get()).map_err(|e| e.to_string())?;
    let event = event::decode(rec.v, rec.event.get())?;
    Ok((
        LogRecord {
            seq: rec.seq,
            ts: rec.ts,
            by: rec.by,
            event,
        },
        rec.more,
    ))
}

fn unfinished_tail(more: &[u64]) -> usize {
    let mut count = 0;
    let mut expect = None;
    for m in more.iter().rev() {
        match expect {
            None if *m > 0 => {}
            Some(e) if *m == e => {}
            _ => break,
        }
        count += 1;
        expect = Some(m + 1);
    }
    count
}

#[derive(Deserialize)]
struct SeqIn {
    seq: u64,
    #[serde(default)]
    more: u64,
}

/// Also for a record that this app cannot read (of a newer build): its number is taken.
fn sealed_seq(line: &str) -> Option<(u64, u64)> {
    let parsed: LineIn = serde_json::from_str(line).ok()?;
    let sum = crc32fast::hash(parsed.rec.get().as_bytes());
    if format!("{sum:08x}") != parsed.sum {
        return None;
    }
    let rec: SeqIn = serde_json::from_str(parsed.rec.get()).ok()?;
    Some((rec.seq, rec.more))
}

pub(crate) fn unsealed_event(line: &str) -> Option<(Timestamp, serde_json::Value)> {
    sealed_seq(line)?;
    let parsed: LineIn = serde_json::from_str(line).ok()?;
    let rec: RecordIn = serde_json::from_str(parsed.rec.get()).ok()?;
    Some((rec.ts, serde_json::from_str(rec.event.get()).ok()?))
}

pub(crate) fn with_event(line: &str, event: &serde_json::Value) -> Option<String> {
    let parsed: LineIn = serde_json::from_str(line).ok()?;
    let rec: RecordIn = serde_json::from_str(parsed.rec.get()).ok()?;
    let event = event::decode(rec.v, &event.to_string()).ok()?;
    Some(encode_line_of_append(
        rec.seq, rec.ts, &rec.by, &event, rec.more,
    ))
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnreadRecord {
    pub seq: u64,
    pub offset: u64,
    pub line: String,
}

#[derive(Debug, Clone)]
pub struct Segment {
    pub name: String,
    pub path: PathBuf,
    pub len: u64,
    pub records: Vec<LogRecord>,
    pub offsets: Vec<u64>,
    pub discarded_partial: bool,
    pub unread: Vec<UnreadRecord>,
}

#[expect(
    clippy::large_enum_variant,
    reason = "a segment holds mostly records that read, and the list lives for one read"
)]
enum ReadLine {
    Record(LogRecord, u64),
    Unread(UnreadRecord),
}

/// The reader leaves out a longer line, and the writer refuses it. The largest record of a real
/// library has some hundred KB.
pub const MAX_RECORD_BYTES: usize = if cfg!(test) {
    256 * 1024
} else {
    16 * 1024 * 1024
};

pub(crate) const EVENT_FRAME_BYTES: usize = 1024;

pub fn fits_in_a_record(event: &Event) -> bool {
    serde_json::to_string(event)
        .is_ok_and(|text| text.len() <= MAX_RECORD_BYTES - EVENT_FRAME_BYTES)
}

const READ_BUFFER: usize = 64 * 1024;

pub const READ_THREADS: usize = 8;

const SEGMENTS_PER_THREAD: usize = 64;

#[cfg(test)]
thread_local! {
    pub(crate) static LISTINGS: Cell<usize> = const { Cell::new(0) };
}

#[cfg(all(test, unix))]
thread_local! {
    pub(crate) static IDENTITY_READS: Cell<usize> = const { Cell::new(0) };
}

struct Line {
    len: u64,
    ended: bool,
    too_long: bool,
}

fn next_line(
    reader: &mut impl BufRead,
    bytes: &mut Vec<u8>,
    path: &Path,
) -> Result<Option<Line>, StoreError> {
    bytes.clear();
    let mut len = 0u64;
    let mut too_long = false;
    loop {
        let available = reader.fill_buf().map_err(|e| StoreError::io(path, e))?;
        if available.is_empty() {
            return Ok((len > 0).then_some(Line {
                len,
                ended: false,
                too_long,
            }));
        }
        let newline = available.iter().position(|b| *b == b'\n');
        let part = &available[..newline.unwrap_or(available.len())];
        len += part.len() as u64;
        if !too_long && bytes.len() + part.len() > MAX_RECORD_BYTES {
            too_long = true;
            *bytes = Vec::new();
        }
        if !too_long {
            bytes.extend_from_slice(part);
        }
        let used = part.len() + usize::from(newline.is_some());
        reader.consume(used);
        if newline.is_some() {
            return Ok(Some(Line {
                len,
                ended: true,
                too_long,
            }));
        }
    }
}

/// A damaged last record is a partial write: the reader leaves it out. The records of an append
/// whose last records are missing go too: a step is all or nothing. Damage elsewhere is an error.
/// A record of a newer build with a good checksum is no damage: it goes to [`Segment::unread`].
/// Of two records with one sequence number, only the first stays, as in the cache.
pub fn read_segment(path: &Path) -> Result<Segment, StoreError> {
    read_segment_with(path, false)
}

fn read_segment_with(path: &Path, skip_damage: bool) -> Result<Segment, StoreError> {
    let (file, len) = open_log_file(path)?;
    // At most the length at the open: the read ends also if another process writes to the file.
    let capacity = usize::try_from(len)
        .unwrap_or(READ_BUFFER)
        .clamp(1, READ_BUFFER);
    let mut reader = BufReader::with_capacity(capacity, file.take(len));
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_owned();
    let mut lines: Vec<(ReadLine, u64)> = Vec::new();
    let mut discarded_partial = false;
    let mut seen: HashSet<u64> = HashSet::new();
    let mut previous: Vec<u8> = Vec::new();
    let mut bytes = Vec::new();
    let mut damaged: Option<(usize, String)> = None;
    let mut offset = 0u64;
    let mut index = 0usize;
    while let Some(line) = next_line(&mut reader, &mut bytes, path)? {
        if let Some((number, message)) = damaged.take()
            && !skip_damage
        {
            return Err(StoreError::Corrupt {
                path: path.to_owned(),
                line: number,
                message,
            });
        }
        let start = offset;
        offset += line.len + u64::from(line.ended);
        index += 1;
        if !line.ended {
            discarded_partial = true;
            break;
        }
        if line.too_long {
            continue;
        }
        let text = if start == 0 {
            ryn_parse::bytes::without_utf8_bom(&bytes)
        } else {
            &bytes[..]
        };
        if !previous.is_empty() && text == previous.as_slice() {
            continue;
        }
        let decoded = std::str::from_utf8(text)
            .map_err(|e| e.to_string())
            .and_then(decode_line_of_append);
        let read = match decoded {
            Ok((record, after)) => Some((record.seq, ReadLine::Record(record, start), after)),
            Err(message) => {
                let sealed = std::str::from_utf8(text)
                    .ok()
                    .and_then(|text| sealed_seq(text).map(|sealed| (text, sealed)));
                match sealed {
                    Some((text, (seq, after))) => {
                        let unread = UnreadRecord {
                            seq,
                            offset: start,
                            line: text.to_owned(),
                        };
                        Some((seq, ReadLine::Unread(unread), after))
                    }
                    None => {
                        damaged = Some((index, message));
                        None
                    }
                }
            }
        };
        if let Some((seq, read, after)) = read {
            previous.clear();
            previous.extend_from_slice(text);
            if seen.insert(seq) {
                lines.push((read, after));
            }
        }
    }
    if damaged.is_some() {
        discarded_partial = true;
    }
    let more: Vec<u64> = lines.iter().map(|(_, after)| *after).collect();
    let unfinished = unfinished_tail(&more);
    if unfinished > 0 {
        lines.truncate(lines.len() - unfinished);
        discarded_partial = true;
    }
    let mut records = Vec::with_capacity(lines.len());
    let mut offsets = Vec::with_capacity(lines.len());
    let mut unread = Vec::new();
    for (read, _) in lines {
        match read {
            ReadLine::Record(record, start) => {
                records.push(record);
                offsets.push(start);
            }
            ReadLine::Unread(record) => unread.push(record),
        }
    }
    Ok(Segment {
        name,
        path: path.to_owned(),
        len: offset,
        records,
        offsets,
        discarded_partial,
        unread,
    })
}

#[expect(
    clippy::large_enum_variant,
    reason = "one value lives for one line of a compaction"
)]
pub(crate) enum Rewrite {
    Drop,
    /// The line stays byte for byte, with the fields that a newer build added.
    Keep,
    Replace(LogRecord),
}

/// If some records of an append go, the lines that stay get a new `more`: else the reader would
/// take the append as unfinished and drop it.
pub(crate) fn rewrite(
    segment: &Segment,
    mut decide: impl FnMut(&LogRecord) -> Rewrite,
) -> Result<String, StoreError> {
    let path = &segment.path;
    let mut wanted: Vec<(u64, u64, Rewrite)> = segment
        .records
        .iter()
        .zip(&segment.offsets)
        .map(|(record, offset)| (*offset, record.seq, decide(record)))
        .chain(
            segment
                .unread
                .iter()
                .map(|u| (u.offset, u.seq, Rewrite::Keep)),
        )
        .collect();
    wanted.sort_by_key(|(offset, _, _)| *offset);
    let mut lines: Vec<(Rewrite, String, u64)> = Vec::with_capacity(wanted.len());
    let (file, _) = open_log_file(path)?;
    let mut reader = BufReader::with_capacity(READ_BUFFER, file.take(segment.len));
    let mut bytes = Vec::new();
    let mut offset = 0u64;
    let mut next = wanted.into_iter().peekable();
    while let Some(line) = next_line(&mut reader, &mut bytes, path)? {
        let start = offset;
        offset += line.len + u64::from(line.ended);
        let Some((_, seq, action)) = next.next_if(|(at, _, _)| *at == start) else {
            continue;
        };
        let text = if start == 0 {
            ryn_parse::bytes::without_utf8_bom(&bytes)
        } else {
            &bytes[..]
        };
        let text = std::str::from_utf8(text).ok();
        let Some((text, (_, more))) = text
            .and_then(|text| sealed_seq(text).map(|sealed| (text, sealed)))
            .filter(|(_, (read, _))| *read == seq)
        else {
            return Err(changed_under_compaction(path));
        };
        let text = if matches!(action, Rewrite::Keep) {
            text.to_owned()
        } else {
            String::new()
        };
        lines.push((action, text, more));
    }
    if next.next().is_some() {
        return Err(changed_under_compaction(path));
    }
    let mut counts = vec![0u64; lines.len()];
    let mut dropped_after = 0u64;
    for (index, (action, _, more)) in lines.iter().enumerate().rev() {
        if *more == 0 {
            dropped_after = 0;
        }
        counts[index] = more.saturating_sub(dropped_after);
        if matches!(action, Rewrite::Drop) {
            dropped_after += 1;
        }
    }
    let mut out = String::new();
    for ((action, text, more), more_now) in lines.into_iter().zip(counts) {
        match action {
            Rewrite::Drop => {}
            Rewrite::Keep if more_now == more => {
                out.push_str(&text);
                out.push('\n');
            }
            Rewrite::Keep => {
                // The words of the parser can quote a note of the user.
                out.push_str(&with_more(&text, more_now).map_err(|_| {
                    // Not UI text: an error of the storage, for developers.
                    StoreError::Invalid(format!("{}: a record does not parse", path.display()))
                })?);
            }
            Rewrite::Replace(record) => out.push_str(&encode_line_of_append(
                record.seq,
                record.ts,
                &record.by,
                &record.event,
                more_now,
            )),
        }
    }
    Ok(out)
}

fn changed_under_compaction(path: &Path) -> StoreError {
    StoreError::Invalid(format!(
        // Not UI text: an error of the storage, for developers.
        "{}: the segment changed while compaction read it",
        path.display()
    ))
}

/// The fields of a record in their order, with their exact bytes.
struct Fields<'a>(Vec<(String, &'a RawValue)>);

impl<'de: 'a, 'a> Deserialize<'de> for Fields<'a> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visit<'a>(std::marker::PhantomData<&'a ()>);
        impl<'de: 'a, 'a> serde::de::Visitor<'de> for Visit<'a> {
            type Value = Fields<'a>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                // Not UI text: an error of the storage, for developers.
                f.write_str("a record")
            }
            fn visit_map<M: serde::de::MapAccess<'de>>(
                self,
                mut map: M,
            ) -> Result<Fields<'a>, M::Error> {
                let mut fields = Vec::new();
                while let Some(key) = map.next_key::<String>()? {
                    fields.push((key, map.next_value::<&'a RawValue>()?));
                }
                Ok(Fields(fields))
            }
        }
        deserializer.deserialize_map(Visit(std::marker::PhantomData))
    }
}

fn with_more(line: &str, more: u64) -> Result<String, String> {
    let parsed: LineIn = serde_json::from_str(line).map_err(|e| e.to_string())?;
    let fields: Fields = serde_json::from_str(parsed.rec.get()).map_err(|e| e.to_string())?;
    let count = more.to_string();
    let mut rec = String::from("{");
    let mut placed = false;
    for (key, value) in &fields.0 {
        let value = if key == "more" {
            placed = true;
            if more == 0 {
                continue;
            }
            count.as_str()
        } else {
            value.get()
        };
        if rec.len() > 1 {
            rec.push(',');
        }
        rec.push_str(&serde_json::to_string(key).map_err(|e| e.to_string())?);
        rec.push(':');
        rec.push_str(value);
    }
    if !placed && more > 0 {
        rec.push_str(&format!(",\"more\":{count}"));
    }
    rec.push('}');
    let sum = crc32fast::hash(rec.as_bytes());
    Ok(format!("{{\"rec\":{rec},\"sum\":\"{sum:08x}\"}}\n"))
}

/// A FIFO would make the open wait for ever, and a device such as `/dev/zero` would make the read
/// never end.
pub(crate) fn open_log_file(path: &Path) -> Result<(File, u64), StoreError> {
    let not_a_file = || {
        StoreError::io(
            path,
            io::Error::new(
                io::ErrorKind::InvalidInput,
                // Not UI text: an error of the storage, for developers.
                "a file of the log must be a regular file",
            ),
        )
    };
    let mut options = ryn_api::fs_open::no_follow();
    options.read(true);
    let file = match ryn_api::fs_open::open(&options, path) {
        Ok(file) => file,
        Err(_) if fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_file()) => {
            return Err(not_a_file());
        }
        Err(e) => return Err(StoreError::io(path, e)),
    };
    let metadata = file.metadata().map_err(|e| StoreError::io(path, e))?;
    if !metadata.is_file() {
        return Err(not_a_file());
    }
    Ok((file, metadata.len()))
}

pub fn list_segments(log_root: &Path) -> Result<Vec<PathBuf>, StoreError> {
    Ok(list(log_root)?.paths)
}

#[derive(Debug, Clone, Default)]
pub struct Listing {
    pub paths: Vec<PathBuf>,
    /// Of any `.jsonl` entry, also one that the list leaves out: the writer must not take its name.
    pub highest: u64,
}

pub(crate) fn folder_exists(log_root: &Path) -> Result<bool, StoreError> {
    match fs::symlink_metadata(log_root) {
        // The log behind the link can be whole, so this is no damage.
        Ok(metadata) if metadata.file_type().is_symlink() => Err(StoreError::io(
            log_root,
            // Not UI text: an error of the storage, for developers.
            io::Error::new(io::ErrorKind::InvalidInput, "the log is a link"),
        )),
        Ok(metadata) if !metadata.file_type().is_dir() => Err(StoreError::Invalid(format!(
            // Not UI text: an error of the storage, for developers.
            "{}: the log is not a folder",
            log_root.display()
        ))),
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(StoreError::io(log_root, e)),
    }
}

pub fn list(log_root: &Path) -> Result<Listing, StoreError> {
    if !folder_exists(log_root)? {
        return Ok(Listing::default());
    }
    let (paths, highest) = segment_files(log_root)?;
    Ok(Listing { paths, highest })
}

fn segment_files(dir: &Path) -> Result<(Vec<PathBuf>, u64), StoreError> {
    #[cfg(test)]
    LISTINGS.with(|n| n.set(n.get() + 1));
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((Vec::new(), 0)),
        Err(e) => return Err(StoreError::io(dir, e)),
    };
    let mut segments = Vec::new();
    let mut highest = 0;
    for entry in entries {
        let entry = entry.map_err(|e| StoreError::io(dir, e))?;
        let path = entry.path();
        if !path.extension().is_some_and(|ext| ext == "jsonl") {
            continue;
        }
        // On a disk without extended attributes, macOS keeps those of a file in a file `._<name>`.
        if entry.file_name().as_encoded_bytes().starts_with(b"._") {
            continue;
        }
        let number = segment_number(&path).unwrap_or(0);
        highest = highest.max(number);
        if entry.file_type().is_ok_and(|kind| kind.is_file()) {
            segments.push((number, path, inode_number(&entry)));
        }
    }
    segments.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    // Hard links of one file are one segment: 40 links to a segment of 200 MB would make the store
    // read 8 GB.
    // A file system such as overlayfs can give one inode number in the folder to two files, so
    // names that share a number get the check of the device and the inode.
    let mut shared: HashMap<u64, usize> = HashMap::new();
    for inode in segments.iter().filter_map(|(_, _, inode)| *inode) {
        *shared.entry(inode).or_default() += 1;
    }
    let mut files = HashSet::new();
    let segments = segments
        .into_iter()
        .filter(|(_, path, inode)| {
            let one_name = inode.is_none_or(|inode| shared.get(&inode).is_none_or(|&n| n < 2));
            one_name || file_identity(path).is_none_or(|identity| files.insert(identity))
        })
        .map(|(_, path, _)| path)
        .collect();
    Ok((segments, highest))
}

#[cfg(unix)]
fn inode_number(entry: &fs::DirEntry) -> Option<u64> {
    use std::os::unix::fs::DirEntryExt;
    Some(entry.ino())
}

#[cfg(not(unix))]
fn inode_number(_entry: &fs::DirEntry) -> Option<u64> {
    None
}

#[cfg(unix)]
fn file_identity(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    #[cfg(test)]
    IDENTITY_READS.with(|n| n.set(n.get() + 1));
    fs::symlink_metadata(path).ok().map(|m| (m.dev(), m.ino()))
}

#[cfg(not(unix))]
fn file_identity(_path: &Path) -> Option<(u64, u64)> {
    None
}

pub fn read_all(log_root: &Path) -> Result<Vec<Segment>, StoreError> {
    list_segments(log_root)?
        .iter()
        .map(|path| read_segment(path))
        .collect()
}

pub fn read_each<P, T>(
    paths: &[P],
    keep: impl Fn(usize, Segment) -> T + Sync,
) -> Result<Vec<T>, StoreError>
where
    P: AsRef<Path> + Sync,
    T: Send,
{
    each(paths, |index| {
        read_segment(paths[index].as_ref()).map(|s| keep(index, s))
    })
}

pub(crate) fn check_reads(paths: &[PathBuf]) -> Result<(), StoreError> {
    read_each(paths, |_, _| ()).map(drop)
}

/// Without the damaged lines, and without a segment that does not read.
pub(crate) fn read_each_that_reads<T: Send>(
    paths: &[PathBuf],
    keep: impl Fn(Segment) -> T + Sync,
) -> Result<Vec<T>, StoreError> {
    let read = each(paths, |index| {
        Ok(read_segment_with(&paths[index], true).ok().map(&keep))
    })?;
    Ok(read.into_iter().flatten().collect())
}

fn each<P, T>(
    paths: &[P],
    read: impl Fn(usize) -> Result<T, StoreError> + Sync,
) -> Result<Vec<T>, StoreError>
where
    P: Sync,
    T: Send,
{
    let read_run = |range: std::ops::Range<usize>| {
        let mut out = Vec::with_capacity(range.len());
        for index in range {
            let result = read(index);
            let failed = result.is_err();
            out.push(result);
            if failed {
                break;
            }
        }
        out
    };
    let workers = READ_THREADS.min(paths.len() / SEGMENTS_PER_THREAD);
    if workers < 2 {
        return read_run(0..paths.len()).into_iter().collect();
    }
    let run = paths.len().div_ceil(workers);
    let runs: Vec<Vec<Result<T, StoreError>>> = std::thread::scope(|scope| {
        let read_run = &read_run;
        let handles: Vec<_> = (0..paths.len())
            .step_by(run)
            .map(|start| {
                let range = start..(start + run).min(paths.len());
                let thread = std::thread::Builder::new()
                    .name("ryn-store-log".to_owned())
                    .spawn_scoped(scope, {
                        let range = range.clone();
                        move || read_run(range)
                    });
                (range, thread)
            })
            .collect();
        handles
            .into_iter()
            .map(|(range, thread)| match thread {
                Ok(thread) => thread
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
                Err(_) => read_run(range),
            })
            .collect()
    });
    runs.into_iter().flatten().collect()
}

pub fn into_order(segments: Vec<Segment>) -> Vec<LogRecord> {
    let mut records: Vec<LogRecord> = segments.into_iter().flat_map(|s| s.records).collect();
    records.sort_by_key(|r| r.seq);
    records
}

fn segment_number(path: &Path) -> Option<u64> {
    path.file_stem()?.to_str()?.parse().ok()
}

fn last_seq_in(path: &Path) -> Result<Option<u64>, StoreError> {
    let (mut file, len) = open_log_file(path)?;
    let mut chunk: u64 = 64 * 1024;
    loop {
        let start = len.saturating_sub(chunk);
        file.seek(SeekFrom::Start(start))
            .map_err(|e| StoreError::io(path, e))?;
        let mut bytes = Vec::new();
        (&mut file)
            .take(len - start)
            .read_to_end(&mut bytes)
            .map_err(|e| StoreError::io(path, e))?;
        let mut lines: Vec<&[u8]> = bytes.split(|b| *b == b'\n').collect();
        lines.pop();
        if start > 0 && !lines.is_empty() {
            lines.remove(0);
        }
        if start == 0
            && let Some(first) = lines.first_mut()
            && let Some(rest) = ryn_parse::bytes::after_utf8_bom(first)
        {
            *first = rest;
        }
        // The records of an append whose last records are missing do not count, as in
        // [`read_segment`].
        let mut expect: Option<u64> = None;
        let mut after: Option<&[u8]> = None;
        for line in lines.iter().rev() {
            if line.len() > MAX_RECORD_BYTES {
                continue;
            }
            if after == Some(*line) {
                continue;
            }
            if let Some((seq, more)) = std::str::from_utf8(line).ok().and_then(sealed_seq) {
                after = Some(line);
                match expect {
                    None if more > 0 => expect = Some(more + 1),
                    Some(e) if more == e => expect = Some(more + 1),
                    _ => return Ok(Some(seq)),
                }
            }
        }
        if start == 0 {
            return Ok(None);
        }
        if chunk >= MAX_RECORD_BYTES as u64 {
            return last_seq_forward(path);
        }
        chunk = chunk.saturating_mul(4);
    }
}

fn last_seq_forward(path: &Path) -> Result<Option<u64>, StoreError> {
    let (file, len) = open_log_file(path)?;
    let mut reader = BufReader::with_capacity(64 * 1024, file.take(len));
    let mut bytes = Vec::new();
    let mut previous: Vec<u8> = Vec::new();
    let mut last = None;
    let mut run: Option<u64> = None;
    let mut before_run = None;
    let mut start = true;
    while let Some(line) = next_line(&mut reader, &mut bytes, path)? {
        let text = if start {
            ryn_parse::bytes::without_utf8_bom(&bytes)
        } else {
            &bytes[..]
        };
        start = false;
        if !line.ended || line.too_long {
            continue;
        }
        if !previous.is_empty() && text == previous.as_slice() {
            continue;
        }
        if let Some((seq, more)) = std::str::from_utf8(text).ok().and_then(sealed_seq) {
            if more > 0 {
                if run != Some(more + 1) {
                    before_run = last;
                }
                run = Some(more);
            } else {
                run = None;
            }
            last = Some(seq);
            previous.clear();
            previous.extend_from_slice(text);
        }
    }
    Ok(if run.is_some() { before_run } else { last })
}

pub struct SegmentWriter {
    dir: PathBuf,
    next_seq: u64,
    segment_path: PathBuf,
    file: Option<File>,
    segment_len: u64,
    person: String,
    unsure: bool,
    /// The length of the segment before the last append, and the sequence number of its first
    /// record.
    last_append: Option<(u64, u64)>,
    #[cfg(test)]
    faults: Faults,
    #[cfg(test)]
    undo_fails: bool,
}

/// Only `dir`, never a folder above it: a library whose folder is gone must not get a new folder
/// under its old name.
pub(crate) fn make_folder(dir: &Path) -> Result<(), StoreError> {
    ryn_api::fs_temp::make_folders(dir, 1).map_err(|e| StoreError::io(dir, e))
}

#[cfg(test)]
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Faults {
    pub write_bytes: Option<usize>,
    pub write_lines: Option<usize>,
    pub sync: bool,
    pub truncate: bool,
}

impl SegmentWriter {
    pub fn open(log_root: &Path, person: &str) -> Result<SegmentWriter, StoreError> {
        let listing = list(log_root)?;
        SegmentWriter::open_listed(log_root, person, &listing)
    }

    pub fn open_listed(
        log_root: &Path,
        person: &str,
        listing: &Listing,
    ) -> Result<SegmentWriter, StoreError> {
        let dir = log_root.to_owned();
        let last_segment = listing.highest;
        let mut last_seq = 0;
        for path in listing.paths.iter().rev() {
            if let Some(seq) = last_seq_in(path)? {
                last_seq = seq;
                break;
            }
        }
        let next_seq = last_seq.checked_add(1).ok_or_else(|| {
            StoreError::Invalid(format!(
                // Not UI text: an error of the storage, for developers.
                "{}: a record has the largest sequence number, so no record can follow it",
                dir.display()
            ))
        })?;
        let next_segment = last_segment.checked_add(1).ok_or_else(|| {
            StoreError::Invalid(format!(
                // Not UI text: an error of the storage, for developers.
                "{}: a segment has the largest segment number, so no segment can follow it",
                dir.display()
            ))
        })?;
        Ok(SegmentWriter {
            segment_path: dir.join(format!("{next_segment:06}.jsonl")),
            dir,
            next_seq,
            file: None,
            segment_len: 0,
            person: person.to_owned(),
            unsure: false,
            last_append: None,
            #[cfg(test)]
            faults: Faults::default(),
            #[cfg(test)]
            undo_fails: false,
        })
    }

    pub fn segment_path(&self) -> &Path {
        &self.segment_path
    }

    pub fn segment_name(&self) -> &str {
        self.segment_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
    }

    pub fn segment_len(&self) -> u64 {
        self.segment_len
    }

    pub fn last_seq(&self) -> u64 {
        self.next_seq.saturating_sub(1)
    }

    /// `open` reads only the end of the newest segment. If an older segment has a higher number,
    /// the cache would skip every later record without an error.
    pub fn continue_after(&mut self, seq: u64) -> Result<(), StoreError> {
        let next = seq.checked_add(1).ok_or_else(|| {
            StoreError::Invalid(format!(
                // Not UI text: an error of the storage, for developers.
                "{}: a record has the largest sequence number, so no record can follow it",
                self.dir.display()
            ))
        })?;
        self.next_seq = self.next_seq.max(next);
        Ok(())
    }

    /// False if the file is gone or does not end where the records of this writer end: the folder
    /// of the library went away, or another one took its place.
    pub(crate) fn reopen(&mut self) -> Result<bool, StoreError> {
        if self.file.is_none() {
            return Ok(false);
        }
        let failed = |e| StoreError::io(&self.segment_path, e);
        match fs::symlink_metadata(&self.segment_path) {
            Ok(m) if m.is_file() && m.len() == self.segment_len => {}
            Ok(_) => return Ok(false),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(failed(e)),
        }
        let mut options = ryn_api::fs_open::no_follow();
        options.write(true);
        self.file = Some(ryn_api::fs_open::open(&options, &self.segment_path).map_err(failed)?);
        Ok(true)
    }

    pub(crate) fn begins_after(&self, listing: &Listing) -> bool {
        self.file.is_none()
            && segment_number(&self.segment_path).is_some_and(|n| n > listing.highest)
    }

    pub(crate) fn start_again(&mut self, listing: &Listing) -> Result<(), StoreError> {
        let written = self.last_seq();
        *self = SegmentWriter::open_listed(&self.dir, &self.person, listing)?;
        self.continue_after(written)
    }

    pub fn append(
        &mut self,
        ts: Timestamp,
        events: &[Event],
    ) -> Result<Vec<LogRecord>, StoreError> {
        if events.is_empty() {
            return Ok(Vec::new());
        }
        let Some(after) = self.next_seq.checked_add(events.len() as u64) else {
            return Err(StoreError::Invalid(format!(
                // Not UI text: an error of the storage, for developers.
                "{}: the sequence numbers of the log are used up",
                self.dir.display()
            )));
        };
        let mut text = String::new();
        let mut records = Vec::with_capacity(events.len());
        for (offset, event) in events.iter().enumerate() {
            let seq = self.next_seq + offset as u64;
            let more = (events.len() - 1 - offset) as u64;
            let line = encode_line_of_append(seq, ts, &self.person, event, more);
            let len = line.len() - 1;
            if len > MAX_RECORD_BYTES {
                return Err(StoreError::Invalid(format!(
                    // Not UI text: an error of the storage, for developers.
                    "a record has {len} bytes; a record has at most {MAX_RECORD_BYTES}"
                )));
            }
            text.push_str(&line);
            records.push(LogRecord {
                seq,
                ts,
                by: self.person.clone(),
                event: event.clone(),
            });
        }
        #[cfg(test)]
        let faults = std::mem::take(&mut self.faults);
        let path = self.segment_path.clone();
        self.last_append = None;
        let file = self.file()?;
        let start = file.metadata().map_err(|e| StoreError::io(&path, e))?.len();
        // The file is open for a write, not for an append: Windows truncates only a file that is
        // open for a write.
        file.seek(SeekFrom::Start(start))
            .map_err(|e| StoreError::io(&path, e))?;
        #[cfg(test)]
        let written = write_with_faults(file, text.as_bytes(), faults);
        #[cfg(not(test))]
        let written = file
            .write_all(text.as_bytes())
            .and_then(|()| file.sync_data());
        let Err(error) = written else {
            self.last_append = Some((start, self.next_seq));
            self.next_seq = after;
            self.segment_len = start + text.len() as u64;
            return Ok(records);
        };
        // A failed write can leave a part of a line, and a failed flush leaves lines that the
        // caller takes as not written.
        #[cfg(test)]
        let undone = if faults.truncate {
            Err(io::Error::other("injected: the truncation failed"))
        } else {
            file.set_len(start).and_then(|()| file.sync_data())
        };
        #[cfg(not(test))]
        let undone = file.set_len(start).and_then(|()| file.sync_data());
        if undone.is_err() {
            // The segment can end in a broken line or hold the records: the next append goes to a
            // new segment, with numbers after them.
            self.rotate();
            self.next_seq = after;
            self.unsure = true;
            let error = io::Error::new(
                error.kind(),
                // Not UI text: an error of the storage, for developers.
                format!("{error}; the change may have been saved"),
            );
            return Err(StoreError::io(&path, error));
        }
        Err(StoreError::io(&path, error))
    }

    pub fn take_unsure(&mut self) -> bool {
        std::mem::take(&mut self.unsure)
    }

    pub fn undo_last_append(&mut self) -> Result<(), StoreError> {
        let Some((start, first_seq)) = self.last_append.take() else {
            return Ok(());
        };
        let path = self.segment_path.clone();
        let Some(file) = self.file.as_mut() else {
            return Ok(());
        };
        #[cfg(test)]
        let undone = if std::mem::take(&mut self.undo_fails) {
            Err(io::Error::other("injected: the truncation failed"))
        } else {
            file.set_len(start).and_then(|()| file.sync_data())
        };
        #[cfg(not(test))]
        let undone = file.set_len(start).and_then(|()| file.sync_data());
        match undone {
            Ok(()) => {
                self.next_seq = first_seq;
                self.segment_len = start;
                Ok(())
            }
            Err(error) => {
                self.rotate();
                self.unsure = true;
                let error = io::Error::new(
                    error.kind(),
                    // Not UI text: an error of the storage, for developers.
                    format!("{error}; the change may have been saved"),
                );
                Err(StoreError::io(&path, error))
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn inject(&mut self, faults: Faults) {
        self.faults = faults;
    }

    #[cfg(test)]
    pub(crate) fn fail_next_undo(&mut self) {
        self.undo_fails = true;
    }

    fn file(&mut self) -> Result<&mut File, StoreError> {
        if self.file.is_none() {
            make_folder(&self.dir)?;
            let file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&self.segment_path)
                .map_err(|e| StoreError::io(&self.segment_path, e))?;
            sync_dir(&self.dir)?;
            self.file = Some(file);
        }
        Ok(self.file.as_mut().expect("the file was just opened"))
    }

    pub fn rotate(&mut self) {
        if self.file.take().is_some() {
            let next = segment_number(&self.segment_path)
                .unwrap_or(0)
                .saturating_add(1);
            self.segment_path = self.dir.join(format!("{next:06}.jsonl"));
            self.segment_len = 0;
        }
    }
}

#[cfg(test)]
fn write_with_faults(file: &mut File, bytes: &[u8], faults: Faults) -> io::Result<()> {
    if let Some(lines) = faults.write_lines {
        let count: usize = bytes
            .split_inclusive(|b| *b == b'\n')
            .take(lines)
            .map(<[u8]>::len)
            .sum();
        file.write_all(&bytes[..count])?;
        return Err(io::Error::other("injected: the disk is full"));
    }
    if let Some(count) = faults.write_bytes {
        file.write_all(&bytes[..count.min(bytes.len())])?;
        return Err(io::Error::other("injected: the disk is full"));
    }
    file.write_all(bytes)?;
    if faults.sync {
        return Err(io::Error::other("injected: the flush failed"));
    }
    file.sync_data()
}

#[cfg(test)]
#[path = "log_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "log_unfinished_append_tests.rs"]
mod unfinished_append_tests;

#[cfg(test)]
#[path = "log_foreign_segments_tests.rs"]
mod foreign_segments_tests;

#[cfg(test)]
#[path = "log_listing_tests.rs"]
mod listing_tests;

#[cfg(test)]
#[path = "log_unread_records_tests.rs"]
mod unread_records_tests;
