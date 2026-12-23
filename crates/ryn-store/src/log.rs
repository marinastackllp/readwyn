//! The append-only log.
//!
//! Layout: `log/<segment>.jsonl`, one folder for each library and one for My Words. Each
//! line is one record:
//!
//! ```text
//! {"rec":{"seq":7,"ts":1700000000000,"v":1,"by":"<person>","event":{...}},"sum":"1a2b3c4d"}
//! ```
//!
//! `by` names the person who made the change: the owner ID of the server that wrote the
//! record (`owner_id` in `crates/ryn-core/src/config.rs`).
//!
//! `sum` is the CRC-32 of the exact bytes of `rec`. The log has one writer: the server of
//! the Mac that holds the library (`docs/engine/server.md`). `seq` increases by one for each
//! record of the library, across segments, and the order of the log is the order of
//! `seq`. `ts` is the time of the change: it gives dates, and it never decides the order.
//! A library that moves to another Mac continues with the next `seq`.
//!
//! Each app launch writes at most one new segment. The writer creates the segment at the
//! first append, so a launch without changes writes no file. After the launch ends, the
//! segment never changes again.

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
    /// The person who made the change.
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
    /// The number of records of the same append after this one. A record without it is
    /// the last record of its append.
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

/// Encodes one record as one line, with the trailing newline. `by` is the person who
/// made the change.
pub fn encode_line(seq: u64, ts: Timestamp, by: &str, event: &Event) -> String {
    encode_line_of_append(seq, ts, by, event, 0)
}

/// Encodes one record of an append, as [`encode_line`]. `more` is the number of records of
/// the same append after this one: the reader drops an append whose last records are
/// missing ([`read_segment`]).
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

#[cfg(test)]
fn decode_line(line: &str) -> Result<LogRecord, String> {
    decode_line_of_append(line).map(|(record, _)| record)
}

/// Decodes one line, with the number of records of the same append after it.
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

/// The number of records at the end of a segment that belong to an append whose last
/// records are missing, from the counts of `more` of the records in their order: the last
/// record says that more records follow it, and each record before it in the same append
/// says one more.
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

/// The sequence number of a complete line whose checksum is good, also if its record does
/// not read: a record of a newer record format, or of a type that this app does not know.
/// Such a record holds its number. With the number of records of the same append after it
/// (`more`, see [`encode_line_of_append`]). `None` for a damaged line.
fn sealed_seq(line: &str) -> Option<(u64, u64)> {
    let parsed: LineIn = serde_json::from_str(line).ok()?;
    let sum = crc32fast::hash(parsed.rec.get().as_bytes());
    if format!("{sum:08x}") != parsed.sum {
        return None;
    }
    let rec: SeqIn = serde_json::from_str(parsed.rec.get()).ok()?;
    Some((rec.seq, rec.more))
}

/// The time and the event of a complete line whose checksum is good, as they are in the file:
/// the upgrade of an early library reads values that [`Event`] does not ([`crate::upgrade`]).
/// `None` for a damaged line.
pub(crate) fn unsealed_event(line: &str) -> Option<(Timestamp, serde_json::Value)> {
    sealed_seq(line)?;
    let parsed: LineIn = serde_json::from_str(line).ok()?;
    let rec: RecordIn = serde_json::from_str(parsed.rec.get()).ok()?;
    Some((rec.ts, serde_json::from_str(rec.event.get()).ok()?))
}

/// The line of the record of `line` with `event` in place of its event. `None` if `event`
/// does not read as an [`Event`].
pub(crate) fn with_event(line: &str, event: &serde_json::Value) -> Option<String> {
    let parsed: LineIn = serde_json::from_str(line).ok()?;
    let rec: RecordIn = serde_json::from_str(parsed.rec.get()).ok()?;
    let event = event::decode(rec.v, &event.to_string()).ok()?;
    Some(encode_line_of_append(
        rec.seq, rec.ts, &rec.by, &event, rec.more,
    ))
}

/// A line of a segment that is complete and has a good checksum, but whose record this app
/// cannot read: a record of a newer build, of a type or a record format that this app does
/// not know (`docs/storage.md`, "Log"). The state skips it. It holds its sequence number,
/// and compaction keeps the line byte for byte.
#[derive(Debug, Clone, PartialEq)]
pub struct UnreadRecord {
    pub seq: u64,
    /// The byte offset of the line in the file.
    pub offset: u64,
    /// The line, without its newline.
    pub line: String,
}

#[derive(Debug, Clone)]
pub struct Segment {
    pub name: String,
    pub path: PathBuf,
    /// The length of the file when it was read.
    pub len: u64,
    pub records: Vec<LogRecord>,
    /// The byte offset in the file of the line of each record of `records`.
    pub offsets: Vec<u64>,
    /// True if the app discarded a partial last record.
    pub discarded_partial: bool,
    /// The complete records that this app cannot read, in the order of the file.
    pub unread: Vec<UnreadRecord>,
}

/// One record of a segment as [`read_segment`] reads it, before the check of the last
/// append.
#[expect(
    clippy::large_enum_variant,
    reason = "a segment holds mostly records that read, and the list lives for one read"
)]
enum ReadLine {
    Record(LogRecord, u64),
    Unread(UnreadRecord),
}

/// The longest line of a segment that the reader decodes, in bytes (`docs/security.md`,
/// "Local storage"). The reader leaves out a longer line without reading it into memory,
/// and the writer refuses it ([`SegmentWriter::append`]).
/// The largest record of a real library (a book with a long description, a highlight with
/// its context) has some hundred KB.
pub const MAX_RECORD_BYTES: usize = 16 * 1024 * 1024;

/// The room that [`fits_in_a_record`] keeps in a line for all but the event: the names of
/// the fields, the numbers, the checksum, and the person (32 characters) have some 200 bytes.
pub(crate) const EVENT_FRAME_BYTES: usize = 1024;

/// True if [`SegmentWriter::append`] takes the record of `event` for its length. A caller
/// that has one step of many values, each from a file of the user, leaves out the values
/// that do not fit, and tells the user.
pub fn fits_in_a_record(event: &Event) -> bool {
    serde_json::to_string(event)
        .is_ok_and(|text| text.len() <= MAX_RECORD_BYTES - EVENT_FRAME_BYTES)
}

/// The largest buffer of the read of one segment. A smaller segment takes a buffer of its
/// own length: a log of 100,000 segments of one record each does not take and give back
/// 64 KiB for each of them.
const READ_BUFFER: usize = 64 * 1024;

/// The most threads that read the segments of one log at once ([`read_each`],
/// `docs/security.md`, "Local storage"). Each thread holds at most two lines of
/// [`MAX_RECORD_BYTES`] beside the records that it keeps.
pub const READ_THREADS: usize = 8;

/// The fewest segments for each thread of [`read_each`]: a log of a few segments reads on
/// the calling thread.
const SEGMENTS_PER_THREAD: usize = 64;

#[cfg(test)]
thread_local! {
    /// The lists of a log folder that this thread made ([`segment_files`]).
    pub(crate) static LISTINGS: Cell<usize> = const { Cell::new(0) };
}

#[cfg(all(test, unix))]
thread_local! {
    /// The reads of the device and the inode of a segment by its path ([`file_identity`]).
    pub(crate) static IDENTITY_READS: Cell<usize> = const { Cell::new(0) };
}

/// One line of a segment, as [`next_line`] reads it.
struct Line {
    /// The length of the line, without its newline.
    len: u64,
    /// True if a newline ends the line; false for the text after the last newline.
    ended: bool,
    /// True if the line is longer than [`MAX_RECORD_BYTES`]: its bytes were not kept.
    too_long: bool,
}

/// Reads the next line of `reader` into `bytes`, without its newline, or `None` at the
/// end. A line longer than [`MAX_RECORD_BYTES`] is read to its end, but its bytes are not
/// kept, so a line of gigabytes takes no memory. `path` names the file in an error.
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

/// Reads one segment. A last record that is incomplete or fails its checksum is a
/// partial write from a crash. The reader discards it and leaves the file unchanged. The
/// records of an append whose last records are missing go too: a step is all or nothing
/// (`docs/storage.md`, "Write order"). A damaged record elsewhere is an error.
///
/// A complete record with a good checksum that does not read (a record of a newer build)
/// is not damage, at any place in the segment: it goes to [`Segment::unread`], unless it is
/// a record of an append whose last records are missing. Its `more` counts in the check of
/// its append.
///
/// The reader takes a segment that another device wrote in a safe form
/// (`docs/security.md`, "Local storage"):
/// - It reads the file line by line, so it never holds the whole segment.
/// - It leaves out a line longer than [`MAX_RECORD_BYTES`].
/// - It skips a byte order mark at the start of the file.
/// - It keeps only the first record of each sequence number of the segment. The cache
///   applies only the first record of a number, and a later record of the same number in
///   the same segment always comes after it in the order of the log. So a segment that
///   repeats one record a million times takes the memory of one record.
pub fn read_segment(path: &Path) -> Result<Segment, StoreError> {
    let (file, len) = open_segment(path)?;
    // At most the length that the file had at the open: the read always ends, also if
    // another process writes to the file meanwhile.
    let capacity = usize::try_from(len)
        .unwrap_or(READ_BUFFER)
        .clamp(1, READ_BUFFER);
    let mut reader = BufReader::with_capacity(capacity, file.take(len));
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_owned();
    // The records in the order of the file, each with its offset and its count of more
    // records of the same append.
    let mut lines: Vec<(ReadLine, u64)> = Vec::new();
    let mut discarded_partial = false;
    let mut seen: HashSet<u64> = HashSet::new();
    // The line before, if it read as a record: an equal line is the same record again.
    let mut previous: Vec<u8> = Vec::new();
    let mut bytes = Vec::new();
    // A line that is damaged (incomplete, or a bad checksum): an error, unless it is the
    // last line of the segment. Its line number and the message.
    let mut damaged: Option<(usize, String)> = None;
    let mut offset = 0u64;
    let mut index = 0usize;
    while let Some(line) = next_line(&mut reader, &mut bytes, path)? {
        if let Some((number, message)) = damaged.take() {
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
            // The text after the last newline is an incomplete record.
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
                // A complete record with a good checksum that this app cannot read holds
                // its number and its place.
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
        // The last line of the segment did not read: a partial write.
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

/// What compaction does with a record of a segment ([`rewrite`]).
#[expect(
    clippy::large_enum_variant,
    reason = "one value lives for one line of a compaction"
)]
pub(crate) enum Rewrite {
    /// The line goes.
    Drop,
    /// The line stays byte for byte: also the fields that a newer build added.
    Keep,
    /// The line takes this record in its place.
    Replace(LogRecord),
}

/// The text of `segment` after compaction: each line of [`Segment::unread`], and the line of
/// each record of [`Segment::records`] as `decide` says, in the order of the file. The lines
/// come from the file, so a line keeps its bytes. The lines of a record that the reader left
/// out (a partial write, a record of an unfinished append, a repeated record) go.
///
/// A line that stays of an append whose records partly go gets the number of the records
/// of its append that stay after it (`more`, [`encode_line_of_append`]), and a new
/// checksum: otherwise the reader would take the append as unfinished and drop it. Only
/// such a line changes, and only in its field `more`.
pub(crate) fn rewrite(
    segment: &Segment,
    mut decide: impl FnMut(&LogRecord) -> Rewrite,
) -> Result<String, StoreError> {
    let path = &segment.path;
    // The lines to read, by their offset in the file.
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
    // Each wanted line: what goes in its place, and its count of `more`. A kept line holds
    // its text.
    let mut lines: Vec<(Rewrite, String, u64)> = Vec::with_capacity(wanted.len());
    let (file, _) = open_segment(path)?;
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
        // The file is the file that the reader read: the same record at the same place.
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
    // The lines of one append end with a line whose `more` is 0. A line that stays counts
    // the lines of its append that stay after it: its `more` less the lines of its append
    // after it that go. The count runs from the end of the file.
    let mut counts = vec![0u64; lines.len()];
    let mut dropped_after = 0u64;
    for (index, (action, _, more)) in lines.iter().enumerate().rev() {
        if *more == 0 {
            // The last line of an append: the lines after it are of another append.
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
                out.push_str(&with_more(&text, more_now).map_err(|message| {
                    // Not UI text: an error of the storage, for developers.
                    StoreError::Invalid(format!("{}: {message}", path.display()))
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

/// One field of the record of a line, in its order, with its exact bytes.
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

/// `line` (without its newline) with the count `more` and a new checksum, and a newline.
/// Every other field of the record keeps its bytes and its place. A count of 0 leaves the
/// field out, as the writer does.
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

/// Opens a segment for reading, with its length. A segment is a regular file: the app
/// never writes anything else into the log. A FIFO would make the open wait for ever,
/// and a device such as `/dev/zero` would make the read never end (`docs/security.md`).
///
/// The open does not follow a symbolic link and does not wait for the writer of a pipe
/// (`ryn_api::fs_open::no_follow`), and the type is checked on the open file. So the path
/// is looked up once: a log of 100,000 segments makes 100,000 lookups, not 200,000.
fn open_segment(path: &Path) -> Result<(File, u64), StoreError> {
    let not_a_file = || {
        StoreError::io(
            path,
            io::Error::new(
                io::ErrorKind::InvalidInput,
                // Not UI text: an error of the storage, for developers.
                "a log segment must be a regular file",
            ),
        )
    };
    let mut options = ryn_api::fs_open::no_follow();
    options.read(true);
    let file = match ryn_api::fs_open::open(&options, path) {
        Ok(file) => file,
        // A symbolic link does not open (`O_NOFOLLOW`), and on Windows a folder does not
        // either: such an entry is not a segment. `symlink_metadata` does not follow a
        // link; it runs only after a failed open.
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

/// Lists the segment files of the log, in write order: by segment number, then by name.
///
/// The log holds only the files that the app writes. A symbolic link can point into
/// another library, and a FIFO or a device file never ends a read: the list leaves out
/// every entry that is not a regular file (`docs/security.md`). It also leaves out every
/// folder: the log has no folder for each device.
pub fn list_segments(log_root: &Path) -> Result<Vec<PathBuf>, StoreError> {
    Ok(segment_files(log_root)?.0)
}

/// One list of a log folder: its segments, as [`list_segments`] gives them, and the
/// highest segment number of any `.jsonl` entry of the folder. The store opens a library
/// with one list, for the writer and for the catch-up: a log of 100,000 segments is
/// listed once.
#[derive(Debug, Clone, Default)]
pub struct Listing {
    pub paths: Vec<PathBuf>,
    /// The writer numbers its new segment after this number, so that it never takes the
    /// name of an entry that the list leaves out.
    pub highest: u64,
}

/// Lists the log folder `log_root`. A missing folder is an empty log. The folder must be a
/// real folder: through a symbolic link, the store would read and write the log of another
/// library (`docs/security.md`).
pub fn list(log_root: &Path) -> Result<Listing, StoreError> {
    match fs::symlink_metadata(log_root) {
        Ok(metadata) if !metadata.file_type().is_dir() => {
            return Err(StoreError::Invalid(format!(
                // Not UI text: an error of the storage, for developers.
                "{}: the log is not a folder",
                log_root.display()
            )));
        }
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Listing::default()),
        Err(e) => return Err(StoreError::io(log_root, e)),
    }
    let (paths, highest) = segment_files(log_root)?;
    Ok(Listing { paths, highest })
}

/// The regular segment files of the log folder, in write order, and the highest segment
/// number of any `.jsonl` entry of the folder.
///
/// The type of each entry and the number of its inode come from the folder itself
/// (`DirEntry::file_type`, `d_ino`): the list makes no call of the system for each entry.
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
        let number = segment_number(&path).unwrap_or(0);
        highest = highest.max(number);
        // `file_type` does not follow a symbolic link.
        if entry.file_type().is_ok_and(|kind| kind.is_file()) {
            segments.push((number, path, inode_number(&entry)));
        }
    }
    segments.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    // Two names of one file (hard links) are one segment: the list keeps the first name in
    // write order. Else 40 links to a segment of 200 MB would make the store read 8 GB.
    // Two names of one file have one inode number in the folder, so only the names that
    // share a number get the check of the device and the inode: a file system such as
    // overlayfs can give one number in the folder to two files of different layers.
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

/// The inode number of the file of `entry`, as the folder gives it (`d_ino`), without a
/// call of the system. Two hard links of one file have the same number.
#[cfg(unix)]
fn inode_number(entry: &fs::DirEntry) -> Option<u64> {
    use std::os::unix::fs::DirEntryExt;
    Some(entry.ino())
}

/// The inode number is not stable on this system: each name is its own segment.
#[cfg(not(unix))]
fn inode_number(_entry: &fs::DirEntry) -> Option<u64> {
    None
}

/// The device and the inode of the file at `path`, which do not follow a symbolic link.
/// Two hard links of one file have the same identity. `None` where the system does not
/// tell it.
#[cfg(unix)]
fn file_identity(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    #[cfg(test)]
    IDENTITY_READS.with(|n| n.set(n.get() + 1));
    // `symlink_metadata` does not follow a symbolic link.
    fs::symlink_metadata(path).ok().map(|m| (m.dev(), m.ino()))
}

/// The identity of a file is not stable on this system: each name is its own segment.
#[cfg(not(unix))]
fn file_identity(_path: &Path) -> Option<(u64, u64)> {
    None
}

/// Reads every segment of the log, in write order.
pub fn read_all(log_root: &Path) -> Result<Vec<Segment>, StoreError> {
    list_segments(log_root)?
        .iter()
        .map(|path| read_segment(path))
        .collect()
}

/// Reads each segment of `paths` ([`read_segment`]) and gives `keep` of its index in
/// `paths` and of the segment, in the order of `paths`. The error is the error of the
/// first segment in that order that does not read.
///
/// The time of a small segment is mostly the wait for the file system: the open, the
/// read, and the close. So a log of many segments reads on up to [`READ_THREADS`] threads,
/// each with one run of consecutive segments (`docs/security.md`, "Local storage"). A log
/// of fewer than 2 × [`SEGMENTS_PER_THREAD`] segments reads on the calling thread.
pub fn read_each<P, T>(
    paths: &[P],
    keep: impl Fn(usize, Segment) -> T + Sync,
) -> Result<Vec<T>, StoreError>
where
    P: AsRef<Path> + Sync,
    T: Send,
{
    let read = |index: usize| read_segment(paths[index].as_ref()).map(|s| keep(index, s));
    // The results of `range`, up to the first error: the segments after it are not read.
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
                // A join fails only after a panic of `keep`: the panic goes on in the
                // caller, as it does on the calling thread.
                Ok(thread) => thread
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
                // A thread that does not start: its segments read on this thread.
                Err(_) => read_run(range),
            })
            .collect()
    });
    // The results in the order of `paths`: the first error of a run stops the collect, so
    // the error is that of the first segment that does not read.
    runs.into_iter().flatten().collect()
}

/// The records of `segments` in the order of the log: the order of `seq`. Records with
/// the same `seq` keep their order in the segments.
pub fn in_order(segments: &[Segment]) -> Vec<LogRecord> {
    let mut records: Vec<LogRecord> = segments
        .iter()
        .flat_map(|s| s.records.iter().cloned())
        .collect();
    records.sort_by_key(|r| r.seq);
    records
}

/// [`in_order`] that takes the records out of `segments`, without a copy of each record.
pub fn into_order(segments: Vec<Segment>) -> Vec<LogRecord> {
    let mut records: Vec<LogRecord> = segments.into_iter().flat_map(|s| s.records).collect();
    records.sort_by_key(|r| r.seq);
    records
}

fn segment_number(path: &Path) -> Option<u64> {
    path.file_stem()?.to_str()?.parse().ok()
}

/// The sequence number of the last complete record of a segment, read from the end of
/// the file. A complete record with a good checksum counts also if it does not read (a
/// newer record format): its number is taken. `None` if the segment has no complete
/// record. A line that the reader leaves out (longer than [`MAX_RECORD_BYTES`]) does not
/// count. If the last record is more than [`MAX_RECORD_BYTES`] from the end, the search
/// reads the segment forward instead, so that it never holds more than one chunk of that
/// size.
fn last_seq_in(path: &Path) -> Result<Option<u64>, StoreError> {
    let (mut file, len) = open_segment(path)?;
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
        // The text after the last newline is empty or an incomplete record, and a chunk
        // that starts inside the file can start inside a line.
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
        // The records of an append whose last records are missing do not count
        // ([`read_segment`]).
        let mut expect: Option<u64> = None;
        // The line after, in the order of the file: an equal line is the same record again,
        // which the reader leaves out ([`read_segment`]).
        let mut after: Option<&[u8]> = None;
        for line in lines.iter().rev() {
            if line.len() > MAX_RECORD_BYTES {
                continue;
            }
            if after == Some(*line) {
                continue;
            }
            // A record with a good checksum counts also if it does not read (a newer
            // record format).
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

/// [`last_seq_in`] for a segment whose last record is far from its end: a read from the
/// start, line by line, that keeps the number of the last record with a good checksum,
/// also if it does not read (a newer record format).
fn last_seq_forward(path: &Path) -> Result<Option<u64>, StoreError> {
    let (file, len) = open_segment(path)?;
    let mut reader = BufReader::with_capacity(64 * 1024, file.take(len));
    let mut bytes = Vec::new();
    // The line before, if it read as a record: an equal line is the same record again.
    let mut previous: Vec<u8> = Vec::new();
    let mut last = None;
    // The records of an append whose last records are missing do not count
    // ([`read_segment`], [`unfinished_tail`]). `run` is the count of more records that the
    // last record of a run of such an append says, and `before_run` is the number of the
    // last record before that run.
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

/// Appends the records of one log. It writes to one new segment per instance.
pub struct SegmentWriter {
    dir: PathBuf,
    next_seq: u64,
    segment_path: PathBuf,
    file: Option<File>,
    /// The length of the segment after the last append that succeeded.
    segment_len: u64,
    /// The person of the records that this writer appends.
    person: String,
    /// True if a failed append could not remove its bytes: see [`SegmentWriter::take_unsure`].
    unsure: bool,
    /// The length of the segment before the last append that succeeded, and the sequence
    /// number of its first record: [`SegmentWriter::undo_last_append`] goes back to them.
    last_append: Option<(u64, u64)>,
    #[cfg(test)]
    faults: Faults,
    /// The next [`SegmentWriter::undo_last_append`] fails (a test).
    #[cfg(test)]
    undo_fails: bool,
}

/// Makes the folder `dir` if it is missing: only `dir`, never a folder above it. If the folder
/// above is gone, the error is the error of the system for it (a missing folder), so that a
/// library whose folder is gone never gets a new folder under its old name
/// (`docs/storage.md`, "Faults of the computer").
pub(crate) fn make_folder(dir: &Path) -> Result<(), StoreError> {
    ryn_api::fs_temp::make_folders(dir, 1).map_err(|e| StoreError::io(dir, e))
}

/// Failures that a test injects into the next append.
#[cfg(test)]
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Faults {
    /// The write stops after this many bytes and fails.
    pub write_bytes: Option<usize>,
    /// The write stops after this many complete lines and fails.
    pub write_lines: Option<usize>,
    /// The flush to disk fails after a good write.
    pub sync: bool,
    /// The removal of the bytes of a failed append fails.
    pub truncate: bool,
}

impl SegmentWriter {
    /// Prepares a writer for the log folder `log_root`, for the records of `person`. It
    /// does not create any file.
    pub fn open(log_root: &Path, person: &str) -> Result<SegmentWriter, StoreError> {
        // The writer writes only into a real folder. Through a symbolic link, the records
        // of this library would go into another folder, perhaps the log of another
        // library (`docs/security.md`).
        let listing = list(log_root)?;
        SegmentWriter::open_listed(log_root, person, &listing)
    }

    /// [`SegmentWriter::open`] with the list of the log folder `log_root` that the caller
    /// made with [`list`]. It does not create any file.
    pub fn open_listed(
        log_root: &Path,
        person: &str,
        listing: &Listing,
    ) -> Result<SegmentWriter, StoreError> {
        let dir = log_root.to_owned();
        let last_segment = listing.highest;
        let mut last_seq = 0;
        // Each launch writes a newer segment with higher sequence numbers, so the last
        // record of the newest segment that has one holds the last number. Only the end
        // of that file is read: the whole log can be tens of megabytes.
        for path in listing.paths.iter().rev() {
            if let Some(seq) = last_seq_in(path)? {
                last_seq = seq;
                break;
            }
        }
        // A number without a successor ends the log: a record after it would need a
        // number that the cache already applied, and the cache would skip it without an
        // error.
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

    /// The length of the segment after the last append that succeeded: the records that
    /// this writer wrote end there. 0 before the first append and after [`Self::rotate`].
    pub fn segment_len(&self) -> u64 {
        self.segment_len
    }

    /// The sequence number of the last record of the log, as `open` found it, or of the
    /// last record that this writer wrote.
    pub fn last_seq(&self) -> u64 {
        // `open` makes `next_seq` at least 1, and an append only raises it.
        self.next_seq.saturating_sub(1)
    }

    /// Makes the next record take a number above `seq`. `open` reads only the end of the
    /// newest segment, so a record with a higher number in an older segment escapes it:
    /// the cache would skip every later record without an error (`docs/security.md`).
    /// The store passes the highest number that the cache applied. A `seq` at or below
    /// the last number changes nothing. It fails if no number follows `seq`.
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

    /// Opens the segment again by its path, so that the next append never writes into a file
    /// that is no longer in the log. False if the file at the path is gone, or if it does not
    /// end where the records of this writer end: the folder of the library went away, or
    /// another folder took its place (`docs/storage.md`, "A folder that is gone"). The writer
    /// then stays as it was. Also false without an open segment (before the first append, and
    /// after [`Self::rotate`]): the writer then has no file that shows the log.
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

    /// True if the next append creates a new segment after every segment of `listing`, the
    /// list of the log folder. Else the writer must start again ([`Self::start_again`]).
    pub(crate) fn begins_after(&self, listing: &Listing) -> bool {
        self.file.is_none()
            && segment_number(&self.segment_path).is_some_and(|n| n > listing.highest)
    }

    /// Starts again after the log of `listing`, the list of the log folder, as
    /// [`Self::open_listed`] does: the next append creates a new segment. Its records take
    /// numbers above every record that this writer wrote.
    pub(crate) fn start_again(&mut self, listing: &Listing) -> Result<(), StoreError> {
        let written = self.last_seq();
        *self = SegmentWriter::open_listed(&self.dir, &self.person, listing)?;
        self.continue_after(written)
    }

    /// Appends the events and flushes them to disk before it returns. It refuses all of them
    /// before a write if the line of one is longer than [`MAX_RECORD_BYTES`]: the reader
    /// would leave the line out.
    pub fn append(
        &mut self,
        ts: Timestamp,
        events: &[Event],
    ) -> Result<Vec<LogRecord>, StoreError> {
        if events.is_empty() {
            return Ok(Vec::new());
        }
        // The numbers of the records and the number after them must exist: a wrapped
        // number would be one that the cache already applied, and it would skip the change.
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
            let len = line.len() - 1; // without the newline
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
        // The records go at the end of the segment. The file is open for a write, not for an
        // append: Windows truncates only a file that is open for a write, and the removal of
        // the bytes of an append truncates the file.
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
        // A failed write (a full disk) can leave part of a line, and a failed flush leaves
        // lines that the caller takes as not written. Both go, so that the next append
        // starts on a line of its own and with the same sequence numbers.
        #[cfg(test)]
        let undone = if faults.truncate {
            Err(io::Error::other("injected: the truncation failed"))
        } else {
            file.set_len(start).and_then(|()| file.sync_data())
        };
        #[cfg(not(test))]
        let undone = file.set_len(start).and_then(|()| file.sync_data());
        if undone.is_err() {
            // The segment can end in a broken line, which the reader discards as the
            // partial last record, or hold some of the records. The records count only if
            // all of them are there ([`read_segment`]). The next append goes to a new
            // segment, with numbers after those of every record of this append, and the
            // caller learns that the records may be in the log.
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

    /// True once if the last append failed and some of its records may be in the log.
    pub fn take_unsure(&mut self) -> bool {
        std::mem::take(&mut self.unsure)
    }

    /// Removes the records of the last append that succeeded: the store calls it if the cache
    /// did not take them, so that the step changes nothing (`docs/storage.md`, "Write
    /// order"). The segment ends where it ended before that append, and the next append uses
    /// the same sequence numbers. Without such an append, nothing happens.
    ///
    /// If the bytes do not go, the records stay in the log and count: the next append goes
    /// to a new segment with numbers after them, [`Self::take_unsure`] is true, and the error
    /// says that the change may have been saved, as after a failed append.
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

    /// Makes the next [`Self::undo_last_append`] fail.
    #[cfg(test)]
    pub(crate) fn fail_next_undo(&mut self) {
        self.undo_fails = true;
    }

    fn file(&mut self) -> Result<&mut File, StoreError> {
        if self.file.is_none() {
            // Only the folder of the log, never the library folder above it: a library whose
            // folder is gone gives the error of the fault, not a second library under the old
            // name (`docs/storage.md`, "Faults of the computer").
            make_folder(&self.dir)?;
            // Open for a write, not for an append: see [`Self::append`].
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

    /// Ends the current segment. The next append creates a new segment.
    pub fn rotate(&mut self) {
        if self.file.take().is_some() {
            // `open` refuses a log without a next segment number. At the largest number,
            // the name stays, and the next append fails to create the file that exists.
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
