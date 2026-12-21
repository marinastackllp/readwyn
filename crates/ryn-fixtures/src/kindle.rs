//! A synthetic Kindle: a folder with `documents/` and `system/`, MOBI books with page
//! breaks between their chapters, and the `.mbp` files of a classic Kindle (firmware 1 to
//! 4). `docs/devices/kindle.md` and `docs/clean-room/kindle-mbp.md` describe the files.

use std::fs;
use std::path::Path;

use ryn_parse::escape;

use crate::books::BookSpec;
use crate::sqlite::with_suffix;

#[derive(Debug, Clone)]
pub struct KindleBook {
    /// The path under the mount, for example `documents/Dune - Frank Herbert.mobi`.
    pub path: String,
    pub spec: BookSpec,
    /// The unique ID of the MOBI header.
    pub uid: u32,
    /// The `.mbp` file beside the book, if the Kindle opened it.
    pub mbp: Option<Vec<u8>>,
}

impl KindleBook {
    pub fn new(path: &str, spec: BookSpec, uid: u32) -> KindleBook {
        KindleBook {
            path: path.to_owned(),
            spec,
            uid,
            mbp: None,
        }
    }

    /// The text stream of the book: the HTML that [`kindle_mobi`] writes.
    pub fn html(&self) -> String {
        kindle_html(&self.spec)
    }

    /// The byte offset of the `n`-th occurrence (from 0) of `text` in the text stream.
    pub fn position_of(&self, text: &str, n: usize) -> u32 {
        let html = self.html();
        let escaped = escape::text(text);
        html.match_indices(escaped.as_str())
            .nth(n)
            .map(|(i, _)| i as u32)
            .expect("the text is in the book")
    }
}

/// The text stream of a MOBI book of `spec`: the paragraphs of each chapter, with a page
/// break between two chapters.
pub fn kindle_html(spec: &BookSpec) -> String {
    let chapters: Vec<String> = spec
        .chapters
        .iter()
        .map(|c| {
            c.iter()
                .map(|p| format!("<p>{}</p>", escape::text(p)))
                .collect()
        })
        .collect();
    format!(
        "<html><head><guide></guide></head><body>{}</body></html>",
        chapters.join("<mbp:pagebreak/>")
    )
}

fn be32(value: u32) -> [u8; 4] {
    value.to_be_bytes()
}

/// A MOBI 6 book of `spec` with the unique ID `uid`: uncompressed text records of 4096
/// bytes, the title, and the authors.
pub fn kindle_mobi(spec: &BookSpec, uid: u32) -> Vec<u8> {
    let html = kindle_html(spec);
    let text = html.as_bytes();
    let records: Vec<&[u8]> = text.chunks(4096).collect();
    let mut exth = Vec::new();
    let mut count = 0u32;
    for author in &spec.authors {
        exth.extend(be32(100));
        exth.extend(be32(author.len() as u32 + 8));
        exth.extend(author.as_bytes());
        count += 1;
    }
    exth.extend(be32(503));
    exth.extend(be32(spec.title.len() as u32 + 8));
    exth.extend(spec.title.as_bytes());
    count += 1;
    let mut record0 = vec![0u8; 16 + 232];
    record0[0..2].copy_from_slice(&1u16.to_be_bytes());
    record0[4..8].copy_from_slice(&be32(text.len() as u32));
    record0[8..10].copy_from_slice(&(records.len() as u16).to_be_bytes());
    record0[10..12].copy_from_slice(&4096u16.to_be_bytes());
    record0[16..20].copy_from_slice(b"MOBI");
    record0[20..24].copy_from_slice(&be32(232));
    record0[24..28].copy_from_slice(&be32(2));
    record0[28..32].copy_from_slice(&be32(65001));
    record0[32..36].copy_from_slice(&be32(uid));
    record0[36..40].copy_from_slice(&be32(6));
    for at in (40..80).step_by(4) {
        record0[at..at + 4].copy_from_slice(&be32(0xFFFF_FFFF));
    }
    record0[80..84].copy_from_slice(&be32(records.len() as u32 + 1));
    record0[92..96].copy_from_slice(&be32(9));
    record0[104..108].copy_from_slice(&be32(6));
    record0[108..112].copy_from_slice(&be32(0xFFFF_FFFF));
    record0[128..132].copy_from_slice(&be32(0x40));
    record0[192..196].copy_from_slice(&be32(0xFFFF_FFFF));
    record0[244..248].copy_from_slice(&be32(0xFFFF_FFFF));
    record0.extend(b"EXTH");
    record0.extend(be32(exth.len() as u32 + 12));
    record0.extend(be32(count));
    record0.extend(&exth);
    let name_at = record0.len() as u32;
    record0.extend(spec.title.as_bytes());
    record0.extend([0, 0]);
    record0[84..88].copy_from_slice(&be32(name_at));
    record0[88..92].copy_from_slice(&be32(spec.title.len() as u32));
    let mut all: Vec<Vec<u8>> = vec![record0];
    all.extend(records.iter().map(|r| r.to_vec()));
    let name: String = spec
        .title
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(31)
        .collect();
    palm_database(&name, b"BOOKMOBI", &all, 0)
}

fn palm_database(name: &str, kind: &[u8; 8], records: &[Vec<u8>], date: u32) -> Vec<u8> {
    let mut out = vec![0u8; 78];
    let name = name.as_bytes();
    out[..name.len().min(31)].copy_from_slice(&name[..name.len().min(31)]);
    out[0x24..0x28].copy_from_slice(&be32(date));
    out[0x28..0x2C].copy_from_slice(&be32(date));
    out[60..68].copy_from_slice(kind);
    out[0x44..0x48].copy_from_slice(&be32(records.len() as u32));
    out[76..78].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut at = 78 + 8 * records.len() + 2;
    for (i, record) in records.iter().enumerate() {
        out.extend(be32(at as u32));
        out.extend(be32(i as u32));
        at += record.len();
    }
    out.extend([0, 0]);
    for record in records {
        out.extend(record);
    }
    out
}

#[derive(Debug, Clone)]
pub enum MbpEntry {
    Highlight { start: u32, end: u32, text: String },
    Note { start: u32, end: u32, text: String },
}

fn mbp_record(tag: &[u8; 4], content: &[u8]) -> Vec<u8> {
    let mut out = tag.to_vec();
    out.extend(be32(content.len() as u32));
    out.extend(content);
    out
}

fn ebar(position: u32, kind: u32, size: usize, uid: u32) -> Vec<u8> {
    let mut c = vec![0u8; size];
    c[0..4].copy_from_slice(b"EBAR");
    c[4..8].copy_from_slice(&be32(1));
    c[12..16].copy_from_slice(b"EBVS");
    c[16..20].copy_from_slice(&be32(4));
    c[20..24].copy_from_slice(&be32(uid));
    c[0x2C..0x30].copy_from_slice(&be32(position));
    c[0x30..0x34].copy_from_slice(&be32(kind));
    c
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(|u| u.to_be_bytes()).collect()
}

/// An `.mbp` file of a classic Kindle in the form of the Kindle's own files: the last
/// reading at `last_read`, written at `date` (seconds since 1970), and the annotations.
/// The book's unique ID is `uid`.
pub fn kindle_mbp(
    name: &str,
    uid: u32,
    last_read: u32,
    date: u32,
    entries: &[MbpEntry],
) -> Vec<u8> {
    // Each record with its unique ID; the header of the last reading gets ID 1.
    let mut records: Vec<(u32, Vec<u8>)> = Vec::new();
    let mut bpar = Vec::new();
    for word in [0xFFFF_FFFF, last_read, 7, 1, 0xFFFF_FFFF, 0x7F, uid, 0] {
        bpar.extend(be32(word));
    }
    bpar.resize(56, 0xFF);
    records.push((0, mbp_record(b"BPAR", &bpar)));
    let mut next = 2;
    let mut marks = Vec::new();
    for entry in entries {
        let (start, end, text, note) = match entry {
            MbpEntry::Highlight { start, end, text } => (*start, *end, text, false),
            MbpEntry::Note { start, end, text } => (*start, *end, text, true),
        };
        // The header position is the end of the range; its BKMK record names it.
        let header = end;
        records.push((
            next,
            mbp_record(b"DATA", &ebar(header, if note { 4 } else { 1 }, 144, uid)),
        ));
        next += 1;
        if note {
            records.push((next, mbp_record(b"DATA", &[])));
            next += 1;
        }
        records.push((next, mbp_record(b"DATA", &utf16(text))));
        next += 1;
        marks.push((start, end, header));
    }
    records.push((1, mbp_record(b"DATA", &ebar(last_read, 2, 88, uid))));
    for (start, end, header) in marks {
        let mut content = Vec::new();
        for word in [start, end, header, 0x1C] {
            content.extend(be32(word));
        }
        content.resize(52, 0xFF);
        records.push((next, mbp_record(b"BKMK", &content)));
        next += 1;
    }
    let mut out = vec![0u8; 0x4E];
    let name = format!("{name}_PAR");
    let name = name.as_bytes();
    out[..name.len().min(31)].copy_from_slice(&name[..name.len().min(31)]);
    out[0x24..0x28].copy_from_slice(&be32(date));
    out[0x28..0x2C].copy_from_slice(&be32(date));
    out[0x3C..0x44].copy_from_slice(b"BPARMOBI");
    out[0x44..0x48].copy_from_slice(&be32(next));
    out[0x4C..0x4E].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut at = 0x4E + 8 * records.len() + 2;
    for (id, record) in &records {
        out.extend(be32(at as u32));
        out.extend(be32(*id & 0x00FF_FFFF));
        at += record.len();
    }
    out.extend([0, 0]);
    for (_, record) in &records {
        out.extend(record);
    }
    out
}

/// Writes a classic Kindle at `mount`: `documents/` with the books and their `.mbp` files,
/// and `system/userannotlog`.
pub fn write_kindle(mount: &Path, books: &[KindleBook]) {
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/userannotlog"), b"").unwrap();
    for book in books {
        let file = mount.join(&book.path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, kindle_mobi(&book.spec, book.uid)).unwrap();
        if let Some(mbp) = &book.mbp {
            fs::write(file.with_extension("mbp"), mbp).unwrap();
        }
    }
}

/// A highlight of a KRDS annotation file of firmware 5: its byte range, its time in
/// milliseconds, and the colour value of firmware 5.18.1 and later (for example `blue`).
#[derive(Debug, Clone)]
pub struct KrdsHighlight {
    pub start: u32,
    pub end: u32,
    pub time: i64,
    pub color: Option<String>,
}

fn krds_string(out: &mut Vec<u8>, text: &str) {
    out.extend([0x03, 0x00]);
    out.extend((text.len() as u16).to_be_bytes());
    out.extend(text.as_bytes());
}

fn krds_object(out: &mut Vec<u8>, name: &str, values: impl FnOnce(&mut Vec<u8>)) {
    out.extend([0xFE, 0x00]);
    out.extend((name.len() as u16).to_be_bytes());
    out.extend(name.as_bytes());
    values(out);
    out.push(0xFF);
}

/// The reading-state file (`.azw3f`, `.mbs`, `.yjf`) of firmware 5 with the last-read
/// position `position` at the time `time` in milliseconds, in the form of
/// `docs/clean-room/kindle-krds.md`: the signature, the version 1, and one `lpr` of the current
/// form (the byte value of version 2, the position, the time).
pub fn krds_reading_state(position: u32, time: i64) -> Vec<u8> {
    let mut out = vec![0, 0, 0, 0, 0, 0x1A, 0xB1, 0x26];
    out.push(0x02);
    out.extend(1i64.to_be_bytes());
    out.push(0x01);
    out.extend(1i32.to_be_bytes());
    krds_object(&mut out, "lpr", |out| {
        out.extend([0x07, 0x02]);
        krds_string(out, &position.to_string());
        out.push(0x02);
        out.extend(time.to_be_bytes());
    });
    out
}

/// The annotation file (`.azw3r`, `.mbp1`, `.yjr`) of firmware 5 with `highlights`, in the
/// form of `docs/clean-room/kindle-krds.md` and of the private note
/// `kindle-annotation-files.md`:
/// the signature, the version 1, and one `annotation.cache.object` with a group of kind 1.
pub fn krds_annotations(highlights: &[KrdsHighlight]) -> Vec<u8> {
    let mut out = vec![0, 0, 0, 0, 0, 0x1A, 0xB1, 0x26];
    out.push(0x02);
    out.extend(1i64.to_be_bytes());
    out.push(0x01);
    out.extend(1i32.to_be_bytes());
    krds_object(&mut out, "annotation.cache.object", |out| {
        out.push(0x01);
        out.extend(1i32.to_be_bytes());
        out.push(0x01);
        out.extend(1i32.to_be_bytes());
        krds_object(out, "saved.avl.interval.tree", |out| {
            out.push(0x01);
            out.extend((highlights.len() as i32).to_be_bytes());
            for h in highlights {
                krds_object(out, "annotation.personal.highlight", |out| {
                    krds_string(out, &h.start.to_string());
                    krds_string(out, &h.end.to_string());
                    for _ in 0..2 {
                        out.push(0x02);
                        out.extend(h.time.to_be_bytes());
                    }
                    // No tags and no flags: `0`, U+FFFC, `0`.
                    krds_string(out, "0\u{FFFC}0");
                    if let Some(color) = &h.color {
                        krds_string(out, color);
                    }
                });
            }
        });
    });
    out
}

/// A state of the files of the SQLite database `system/vocabulary/vocab.db` that a Kindle
/// can leave on its volume ([`write_vocab`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VocabFiles {
    /// Rollback-journal mode without a `-journal` file: the state after a clean close.
    Journal,
    /// Rollback-journal mode with a hot `-journal` file: a write transaction that stopped
    /// (a power loss) after SQLite wrote pages of the transaction into the database file.
    /// The `-journal` file holds the pages before the transaction.
    HotJournal,
    /// WAL mode with a `-wal` file that holds the last word in its frames, and a `-shm` file:
    /// a Kindle that left without a checkpoint.
    WalWithFrames,
    /// WAL mode without `-wal` and `-shm` files: the state after a clean close.
    Wal,
}

/// The committed words of each database of [`write_vocab`], oldest first. In
/// [`VocabFiles::WalWithFrames`], only the `-wal` file holds the last word.
pub const VOCAB_WORDS: [&str; 2] = ["sere", "perfunctory"];

/// The path of the database of the Vocabulary Builder under a mount.
const VOCAB_PATH: &str = "system/vocabulary/vocab.db";

/// Writes `system/vocabulary/vocab.db` under `mount` in the state `files`, with the words
/// [`VOCAB_WORDS`]. The state with a `-wal` file is made in a temporary folder, and its
/// files are copied while the connection that wrote them is still open: the close of that
/// connection would end the state. [`crate::sqlite::write_hot_journal`] makes the hot
/// journal: its transaction deletes the words.
pub fn write_vocab(mount: &Path, files: VocabFiles) {
    let target = mount.join(VOCAB_PATH);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let database = scratch.path().join("vocab.db");
    let conn = rusqlite::Connection::open(&database).unwrap();
    let wal = matches!(files, VocabFiles::WalWithFrames | VocabFiles::Wal);
    if wal {
        let mode: String = conn
            .query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))
            .unwrap();
        assert_eq!(mode, "wal");
    }
    conn.execute_batch(
        "CREATE TABLE WORDS (id TEXT PRIMARY KEY, word TEXT, stem TEXT, lang TEXT,
             category INTEGER, timestamp INTEGER, profileid TEXT);
         CREATE TABLE LOOKUPS (id TEXT PRIMARY KEY, word_key TEXT, book_key TEXT,
             dict_key TEXT, pos TEXT, usage TEXT, timestamp INTEGER);
         CREATE TABLE BOOK_INFO (id TEXT PRIMARY KEY, asin TEXT, guid TEXT, lang TEXT,
             title TEXT, authors TEXT);",
    )
    .unwrap();
    let add_word = |conn: &rusqlite::Connection, word: &str, time: i64| {
        conn.execute(
            "INSERT INTO WORDS VALUES (?1, ?2, ?2, 'en', 0, ?3, '')",
            rusqlite::params![format!("en:{word}"), word, time],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO LOOKUPS VALUES (?1, ?2, 'b1', 'd', '', 'u', ?3)",
            rusqlite::params![format!("l-{word}"), format!("en:{word}"), time],
        )
        .unwrap();
    };
    add_word(&conn, VOCAB_WORDS[0], 100);
    if files != VocabFiles::WalWithFrames {
        add_word(&conn, VOCAB_WORDS[1], 200);
    }
    match files {
        VocabFiles::Journal | VocabFiles::Wal => {
            // The close of the last connection checkpoints the WAL and removes the `-wal`
            // and `-shm` files.
            drop(conn);
            fs::copy(&database, &target).unwrap();
        }
        VocabFiles::WalWithFrames => {
            conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
                .unwrap();
            conn.query_row("PRAGMA wal_autocheckpoint = 0", [], |_| Ok(()))
                .unwrap();
            add_word(&conn, VOCAB_WORDS[1], 200);
            for suffix in ["", "-wal", "-shm"] {
                fs::copy(with_suffix(&database, suffix), with_suffix(&target, suffix)).unwrap();
            }
            assert!(fs::metadata(with_suffix(&target, "-wal")).unwrap().len() > 0);
            drop(conn);
        }
        VocabFiles::HotJournal => {
            drop(conn);
            fs::copy(&database, &target).unwrap();
            crate::sqlite::write_hot_journal(&target, "DELETE FROM WORDS;");
        }
    }
}

#[cfg(test)]
#[path = "kindle_tests.rs"]
mod tests;
