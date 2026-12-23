//! A PDF document: its objects, its trailer, its page tree, and stream decoding.
//!
//! The reader does not trust the cross-reference table. It scans the file for
//! `N G obj` headers and `trailer` dictionaries, and reads the objects inside object
//! streams. This also reads files with a damaged or missing cross-reference table. If
//! an object is defined twice, the later definition wins, as in an incremental update.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::Arc;

use flate2::read::{DeflateDecoder, ZlibDecoder};
use parking_lot::Mutex;

use super::object::{Dict, Lexer, Object, Stream, Token, is_regular, is_whitespace};
use crate::FormatError;

/// The largest decoded stream that the reader accepts. Each filter that can make its
/// output larger than its input (Flate, LZW, run length, ASCII85, and the predictors)
/// stops with an error at this size.
pub(crate) const MAX_STREAM_SIZE: u64 = 256 * 1024 * 1024;
/// The bytes that the objects of all object streams of one document may take in their
/// decoded data, together. Each object stream also gives at most as many bytes of
/// objects as its decoded data holds, so that entries that point at one offset do not
/// copy one object many times. Real object streams hold small dictionaries: the largest
/// PDF of `corpus/` is 18 MB as a whole file.
const MAX_OBJECT_STREAM_BYTES: usize = 512 * 1024 * 1024;
/// The bytes that the filters of all object streams of one document give together, at
/// the load: 256 MiB. An object stream that gives no object (`/N` of 0 or less) does not
/// decode. Each decoded byte costs time also when no object reads it, so a file of many
/// small object streams that each inflate to `MAX_STREAM_SIZE` must not inflate each of
/// them: 400 of them took 100 GB of inflation before the first page. The object streams
/// of a real file decode to some megabytes; the largest PDF of `corpus/` has 18 MB.
const MAX_OBJECT_STREAM_DECODED: u64 = 256 * 1024 * 1024;
/// A dictionary of more keys than this gets an index of its keys for
/// [`Document::entry`]. A smaller dictionary is searched key by key: a real resource
/// dictionary names a few fonts and images.
const MAX_SCANNED_KEYS: usize = 32;
/// The object scan of [`Document::load`] first parses each object only up to the next
/// object header or `trailer` keyword. If that fails, it parses again without that end,
/// for an object whose string holds such a keyword. The second parses that fail may
/// read this many times the size of the file together, and at least
/// `MIN_RETRY_SCAN` bytes: unterminated strings after many `obj` keywords then cannot
/// make the scan quadratic.
const RETRY_SCAN_FACTOR: usize = 4;
/// The smallest budget of the second parses of the object scan: 16 MiB. Only second
/// parses that fail take from it; a second parse that succeeds reads its object once.
const MIN_RETRY_SCAN: usize = 16 * 1024 * 1024;
/// The bytes before an object header or a `trailer` keyword that the object scan of
/// [`Document::load`] reads to find a comment mark on the same line: 256. A header
/// after a `%` on its line is a part of a comment, not an object. A line of real
/// files holds one header and a few keywords; the bound keeps the check of many
/// headers on one long line linear.
const MAX_COMMENT_LOOKBACK: usize = 256;
/// The bytes of zeros that a PNG predictor may add to pad a short last row to a whole
/// row, beyond twice the input: 64 KiB. Real streams lose at most a few bytes of their
/// last row. Without this bound, a row of 256 MiB (`/Columns` of 2^24) padded from one
/// byte of input made 256 MiB of output and 768 MiB of buffers from an object of about
/// 100 bytes.
const MAX_PREDICTOR_PADDING: usize = 64 * 1024;
/// The deepest node of the page tree that the walk of the pages reads. A node below this
/// depth is left out, with its pages. The walk is a recursion, and a recursion stays under
/// a depth limit (`docs/information/security.md`, "A parser: limits, memory, and time").
const MAX_PAGE_TREE_DEPTH: usize = 64;

pub struct Document {
    objects: HashMap<u32, Object>,
    /// The `Root`, `Info`, and `Encrypt` entries of the last trailer that has them.
    trailer: Dict,
    /// The index of the keys of each large dictionary that [`Document::entry`] searched:
    /// the position of the first entry of each key. The key is the address of the
    /// dictionary, the address of its entries, and their count. The document does not
    /// change after the load, so an address names one dictionary.
    key_indexes: Mutex<HashMap<(usize, usize, usize), Arc<KeyIndex>>>,
}

/// The position of the first entry of each key of a dictionary.
type KeyIndex = HashMap<Vec<u8>, usize>;

/// A page and the resources that it inherits from its ancestors.
pub struct Page<'d> {
    pub dict: &'d Dict,
    pub resources: Option<&'d Dict>,
    pub id: Option<u32>,
    /// The visible area of the page: the crop box, else the media box, as
    /// `[x0, y0, x1, y1]` with `x0 < x1` and `y0 < y1`.
    pub area: Option<[f64; 4]>,
    /// The rotation of the page, clockwise in degrees: 0, 90, 180, or 270.
    pub rotate: i64,
}

#[derive(Clone, Copy, Default)]
struct Inherited<'d> {
    resources: Option<&'d Dict>,
    media_box: Option<&'d Object>,
    crop_box: Option<&'d Object>,
    rotate: Option<i64>,
}

/// What the walk of the page tree read, by address in the document: each node and each
/// `Kids` array is walked once. A direct dictionary has no object number, and nodes that
/// share their `Kids` array would else double the walk at each level: 2^64 visits for a
/// tree of three direct nodes. Two sets, because a direct node can
/// have the address of the array that holds it.
#[derive(Default)]
struct Visited {
    nodes: HashSet<usize>,
    kids: HashSet<usize>,
}

fn malformed(message: &str) -> FormatError {
    FormatError::Malformed(message.to_owned())
}

// Not UI text: an error of the reader of the file format, for developers.
const TOO_LARGE: &str = "PDF stream larger than";

fn too_large() -> FormatError {
    // Not UI text: an error of the reader of the file format, for developers.
    FormatError::Unsupported(format!("{TOO_LARGE} {MAX_STREAM_SIZE} bytes"))
}

// Not UI text: an error of the reader of the file format, for developers.
const ENCRYPTED: &str = "encrypted PDF";

/// True if `error` is the error of a document with an `Encrypt` entry.
pub(super) fn is_encrypted_error(error: &FormatError) -> bool {
    matches!(error, FormatError::Unsupported(message) if message == ENCRYPTED)
}

/// True if `error` is the error of a filter that stopped at its room: it gave all of it.
fn is_too_large(error: &FormatError) -> bool {
    matches!(error, FormatError::Unsupported(message) if message.starts_with(TOO_LARGE))
}

fn exceeds_cap(len: usize) -> bool {
    exceeds(len, MAX_STREAM_SIZE)
}

fn exceeds(len: usize, limit: u64) -> bool {
    u64::try_from(len).unwrap_or(u64::MAX) > limit
}

fn find(data: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    let first = needle[0];
    let mut i = from;
    while i + needle.len() <= data.len() {
        let offset = data[i..=data.len() - needle.len()]
            .iter()
            .position(|&b| b == first)?;
        i += offset;
        if &data[i..i + needle.len()] == needle {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Returns true if a keyword at `start..end` stands alone (not inside a longer word).
fn is_standalone(data: &[u8], start: usize, end: usize) -> bool {
    (start == 0 || !is_regular(data[start - 1])) && data.get(end).is_none_or(|&b| !is_regular(b))
}

/// Returns true if the byte at `at` is a part of a comment: a `%` outside a string
/// comes before it on its line. The check reads back at most `MAX_COMMENT_LOOKBACK`
/// bytes, and starts after the last `endstream` or `endobj` keyword of the line, so
/// that the bytes of a stream without an end of line do not count.
fn in_comment(data: &[u8], at: usize) -> bool {
    let from = at.saturating_sub(MAX_COMMENT_LOOKBACK);
    let Some(before) = data.get(from..at) else {
        return false;
    };
    let mut line = before
        .iter()
        .rposition(|&b| b == b'\n' || b == b'\r')
        .map_or(0, |p| p + 1);
    // Most lines have no `%`: they need no search for the keywords. A file of 300,000
    // headers on one line made each header read its 256 bytes back three times.
    if !before[line..].contains(&b'%') {
        return false;
    }
    for keyword in [&b"endstream"[..], b"endobj"] {
        if let Some(p) = before[line..]
            .windows(keyword.len())
            .rposition(|w| w == keyword)
        {
            line += p + keyword.len();
        }
    }
    let mut depth = 0usize;
    let mut escaped = false;
    for &b in &before[line..] {
        if depth > 0 {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'(' {
                depth += 1;
            } else if b == b')' {
                depth -= 1;
            }
        } else if b == b'(' {
            depth = 1;
        } else if b == b'%' {
            return true;
        }
    }
    false
}

/// Reads the object number before an `obj` keyword at `at`: `<id> <generation> obj`.
/// A header in a comment has no number.
fn object_number_before(data: &[u8], at: usize) -> Option<u32> {
    let mut i = at;
    let skip = |i: &mut usize, test: fn(u8) -> bool| -> usize {
        let start = *i;
        while *i > 0 && test(data[*i - 1]) {
            *i -= 1;
        }
        start - *i
    };
    if skip(&mut i, is_whitespace) == 0 || skip(&mut i, |b| b.is_ascii_digit()) == 0 {
        return None;
    }
    if skip(&mut i, is_whitespace) == 0 {
        return None;
    }
    let id_end = i;
    let digits = skip(&mut i, |b| b.is_ascii_digit());
    if digits == 0 || digits > 10 || (i > 0 && is_regular(data[i - 1])) {
        return None;
    }
    if in_comment(data, i) {
        return None;
    }
    std::str::from_utf8(&data[i..id_end]).ok()?.parse().ok()
}

/// Finds the ends of the first parse of the object scan: the next object header
/// (`N G obj`) and the next `trailer` keyword. The scan asks with growing positions, so
/// each search starts after the last result, and all searches together read the file
/// about once.
struct Boundaries<'a> {
    data: &'a [u8],
    /// The position of the last search, and the header that it found.
    header: Option<(usize, Option<usize>)>,
    /// The position of the last search, and the `trailer` keyword that it found.
    trailer: Option<(usize, Option<usize>)>,
}

impl<'a> Boundaries<'a> {
    fn new(data: &'a [u8]) -> Boundaries<'a> {
        Boundaries {
            data,
            header: None,
            trailer: None,
        }
    }

    fn is_stale(cache: Option<(usize, Option<usize>)>, from: usize) -> bool {
        match cache {
            None => true,
            Some((searched, found)) => from < searched || found.is_some_and(|p| p < from),
        }
    }

    /// The position of the `obj` keyword of the next object header at or after
    /// `from`, or the end of the data.
    fn next_header(&mut self, from: usize) -> usize {
        if Self::is_stale(self.header, from) {
            let data = self.data;
            let mut at = find(data, b"obj", from);
            while let Some(p) = at {
                if is_standalone(data, p, p + 3) && object_number_before(data, p).is_some() {
                    break;
                }
                at = find(data, b"obj", p + 1);
            }
            self.header = Some((from, at));
        }
        self.header
            .and_then(|(_, found)| found)
            .unwrap_or(self.data.len())
    }

    /// The position of the next standalone `trailer` keyword at or after `from`, or
    /// the end of the data.
    fn next_trailer(&mut self, from: usize) -> usize {
        if Self::is_stale(self.trailer, from) {
            let data = self.data;
            let mut at = find(data, b"trailer", from);
            while let Some(p) = at {
                if is_standalone(data, p, p + 7) && !in_comment(data, p) {
                    break;
                }
                at = find(data, b"trailer", p + 1);
            }
            self.trailer = Some((from, at));
        }
        self.trailer
            .and_then(|(_, found)| found)
            .unwrap_or(self.data.len())
    }
}

/// Parses with `parse` from `start` up to `limit` first. If that fails before the end
/// of the data, parses again up to the end of the data, while `retry_budget` lasts. A
/// second parse that fails takes the bytes that it read from `retry_budget`. A parse
/// returns the result and the position after it, or the position where it failed.
fn parse_bounded<T>(
    data: &[u8],
    start: usize,
    limit: usize,
    retry_budget: &mut usize,
    parse: impl Fn(&[u8], usize, usize) -> Result<(T, usize), usize>,
) -> Option<(T, usize)> {
    let limit = limit.max(start).min(data.len());
    match parse(data, start, limit) {
        Ok(found) => return Some(found),
        Err(_) if limit >= data.len() || *retry_budget == 0 => return None,
        Err(_) => {}
    }
    match parse(data, start, data.len()) {
        Ok(found) => Some(found),
        Err(reached) => {
            *retry_budget = retry_budget.saturating_sub(reached.saturating_sub(start));
            None
        }
    }
}

/// Parses the dictionary of a `trailer` keyword that ends before `start`, up to
/// `limit`.
fn parse_trailer(data: &[u8], start: usize, limit: usize) -> Result<(Dict, usize), usize> {
    let mut lexer = Lexer::new(&data[..limit], start);
    match lexer.parse_object() {
        Ok(Object::Dict(dict)) => Ok((dict, lexer.pos)),
        _ => Err(lexer.pos),
    }
}

impl Document {
    pub fn load(data: &[u8]) -> Result<Document, FormatError> {
        Document::load_within(data, MAX_OBJECT_STREAM_DECODED)
    }

    /// Loads a document whose object streams may decode to `object_stream_budget` bytes
    /// together.
    fn load_within(data: &[u8], object_stream_budget: u64) -> Result<Document, FormatError> {
        if !super::has_header(data) {
            // Not UI text: an error of the reader of the file format, for developers.
            return Err(malformed("no %PDF header"));
        }
        let mut objects: HashMap<u32, Object> = HashMap::new();
        // The file position of the definition of each number that `objects` keeps.
        let mut positions: HashMap<u32, usize> = HashMap::new();
        let mut object_streams: Vec<u32> = Vec::new();
        let mut trailers: Vec<Dict> = Vec::new();
        let mut pos = 0;
        let mut next_obj = find(data, b"obj", 0);
        let mut next_trailer = find(data, b"trailer", 0);
        let mut boundaries = Boundaries::new(data);
        let mut retry_budget = data
            .len()
            .saturating_mul(RETRY_SCAN_FACTOR)
            .max(MIN_RETRY_SCAN);
        loop {
            if next_obj.is_some_and(|p| p < pos) {
                next_obj = find(data, b"obj", pos);
            }
            if next_trailer.is_some_and(|p| p < pos) {
                next_trailer = find(data, b"trailer", pos);
            }
            match (next_obj, next_trailer) {
                (Some(o), t) if t.is_none_or(|t| o < t) => {
                    pos = o + 3;
                    if !is_standalone(data, o, o + 3) {
                        continue;
                    }
                    let Some(id) = object_number_before(data, o) else {
                        continue;
                    };
                    let limit = boundaries.next_header(o + 3);
                    if let Some((object, end)) =
                        parse_bounded(data, o + 3, limit, &mut retry_budget, parse_indirect_object)
                    {
                        if let Object::Stream(stream) = &object {
                            match stream.dict.get(b"Type").and_then(Object::as_name) {
                                Some(b"ObjStm") => object_streams.push(id),
                                Some(b"XRef") => trailers.push(stream.dict.clone()),
                                _ => {}
                            }
                        }
                        objects.insert(id, object);
                        positions.insert(id, o);
                        pos = end;
                    }
                }
                (_, Some(t)) => {
                    pos = t + 7;
                    if !is_standalone(data, t, t + 7) || in_comment(data, t) {
                        continue;
                    }
                    let limit = boundaries
                        .next_header(t + 7)
                        .min(boundaries.next_trailer(t + 7));
                    if let Some((dict, end)) =
                        parse_bounded(data, t + 7, limit, &mut retry_budget, parse_trailer)
                    {
                        trailers.push(dict);
                        pos = end;
                    }
                }
                _ => break,
            }
        }
        if objects.is_empty() {
            // Not UI text: an error of the reader of the file format, for developers.
            return Err(malformed("no PDF objects"));
        }

        let mut trailer = Dict::default();
        for key in [&b"Root"[..], b"Info", b"Encrypt"] {
            if let Some(value) = trailers
                .iter()
                .rev()
                .find_map(|t| t.get(key).filter(|v| **v != Object::Null))
            {
                trailer.0.push((key.to_vec(), value.clone()));
            }
        }
        let mut document = Document::new(objects, trailer);

        // Objects in object streams. The position of an object in an object stream is
        // the position of its object stream. Of two definitions of a number, the one
        // later in the file wins, whether it is a direct object or in an object stream,
        // as in an incremental update. Inside one object stream, the first entry of a
        // number wins.
        let mut compressed: HashMap<u32, (usize, Object)> = HashMap::new();
        let mut left = MAX_OBJECT_STREAM_BYTES;
        let mut decode_left = object_stream_budget;
        let mut read = HashSet::new();
        for id in object_streams {
            if left == 0 || decode_left == 0 {
                break;
            }
            if !read.insert(id) {
                continue;
            }
            let (Some(Object::Stream(stream)), Some(&at)) =
                (document.objects.get(&id), positions.get(&id))
            else {
                continue;
            };
            let mut objects = HashMap::new();
            document.read_object_stream(stream, &mut objects, &mut left, &mut decode_left);
            for (number, object) in objects {
                if compressed
                    .get(&number)
                    .is_none_or(|(before, _)| *before < at)
                {
                    compressed.insert(number, (at, object));
                }
            }
        }
        for (id, (at, object)) in compressed {
            if positions.get(&id).is_none_or(|direct| *direct < at) {
                document.objects.insert(id, object);
            }
        }

        if document.trailer.get(b"Encrypt").is_some() {
            return Err(FormatError::Unsupported(ENCRYPTED.into()));
        }
        Ok(document)
    }

    /// Reads the objects of an object stream into `out`. A number that `out` already
    /// has is skipped, so the first entry of a number wins. The objects
    /// read at most as many bytes as the decoded data holds, and at most `left` bytes;
    /// `left` goes down by the bytes that they read. The filters of the stream give at
    /// most `decode_left` bytes; `decode_left` goes down by the bytes that they gave. A
    /// stream whose `/N` gives no object does not decode.
    fn read_object_stream(
        &self,
        stream: &Stream,
        out: &mut HashMap<u32, Object>,
        left: &mut usize,
        decode_left: &mut u64,
    ) {
        let count = self
            .get(&stream.dict, b"N")
            .and_then(Object::as_int)
            .unwrap_or(0);
        let first = self
            .get(&stream.dict, b"First")
            .and_then(Object::as_int)
            .unwrap_or(0);
        let (Ok(count), Ok(first)) = (usize::try_from(count), usize::try_from(first)) else {
            return;
        };
        if count == 0 {
            return;
        }
        let mut spent = 0;
        let decoded =
            self.decode_chain_counted(stream, (*decode_left).min(MAX_STREAM_SIZE), &mut spent);
        *decode_left = decode_left.saturating_sub(spent);
        let Ok(Decoded {
            data,
            image_filter: None,
        }) = decoded
        else {
            return;
        };
        let mut lexer = Lexer::new(&data, 0);
        let mut entries = Vec::new();
        for _ in 0..count.min(1_000_000) {
            match (lexer.next_token(), lexer.next_token()) {
                (Some(Ok(Token::Int(id))), Some(Ok(Token::Int(offset)))) => {
                    if let (Ok(id), Ok(offset)) = (u32::try_from(id), usize::try_from(offset)) {
                        entries.push((id, offset));
                    }
                }
                _ => break,
            }
        }
        let budget_at_start = data.len().min(*left);
        let mut budget = budget_at_start;
        for (id, offset) in entries {
            if budget == 0 {
                break;
            }
            if out.contains_key(&id) {
                continue;
            }
            let Some(start) = first.checked_add(offset).filter(|&s| s < data.len()) else {
                continue;
            };
            // An object that would read past the budget fails at its end, and the
            // reading stops.
            let limit = start.saturating_add(budget).min(data.len());
            let mut lexer = Lexer::new(&data[..limit], start);
            let result = lexer.parse_object();
            budget -= lexer.pos.saturating_sub(start).min(budget);
            match result {
                Ok(object) => {
                    out.insert(id, object);
                }
                Err(_) if limit < data.len() => break,
                Err(_) => {}
            }
        }
        *left -= budget_at_start - budget;
    }

    /// Follows references. A missing object resolves to `null`.
    pub fn resolve<'d>(&'d self, mut object: &'d Object) -> &'d Object {
        for _ in 0..32 {
            match object {
                Object::Ref(id, _) => match self.objects.get(id) {
                    Some(target) => object = target,
                    None => return &Object::Null,
                },
                _ => return object,
            }
        }
        &Object::Null
    }

    /// The object with this number, with references resolved. A missing object is
    /// `null`.
    pub fn object(&self, id: u32) -> &Object {
        match self.objects.get(&id) {
            Some(object) => self.resolve(object),
            None => &Object::Null,
        }
    }

    pub fn get<'d>(&'d self, dict: &'d Dict, key: &[u8]) -> Option<&'d Object> {
        let value = self.resolve(dict.get(key)?);
        (*value != Object::Null).then_some(value)
    }

    /// A document of these objects and this trailer.
    fn new(objects: HashMap<u32, Object>, trailer: Dict) -> Document {
        Document {
            objects,
            trailer,
            key_indexes: Mutex::new(HashMap::new()),
        }
    }

    /// The entry `key` of `dict`, unresolved, as [`Dict::get`] gives it: the first entry
    /// of the key. `dict` must be a dictionary of this document. A dictionary of more
    /// than [`MAX_SCANNED_KEYS`] keys gets an index of its keys at its first search, so
    /// that each later search takes constant time: a content stream can name a resource
    /// of a dictionary of 200,000 keys a million times.
    pub(super) fn entry<'d>(&'d self, dict: &'d Dict, key: &[u8]) -> Option<&'d Object> {
        if dict.0.len() <= MAX_SCANNED_KEYS {
            return dict.get(key);
        }
        let address = (
            std::ptr::from_ref(dict) as usize,
            dict.0.as_ptr() as usize,
            dict.0.len(),
        );
        let known = self.key_indexes.lock().get(&address).cloned();
        let index = match known {
            Some(index) => index,
            None => {
                let mut index = KeyIndex::with_capacity(dict.0.len());
                for (position, (name, _)) in dict.0.iter().enumerate() {
                    index.entry(name.clone()).or_insert(position);
                }
                // Another thread can make the same index at the same time: the first
                // copy stays.
                self.key_indexes
                    .lock()
                    .entry(address)
                    .or_insert_with(|| Arc::new(index))
                    .clone()
            }
        };
        let position = *index.get(key)?;
        match dict.0.get(position) {
            Some((name, value)) if name.as_slice() == key => Some(value),
            _ => dict.get(key),
        }
    }

    pub fn trailer_dict(&self, key: &[u8]) -> Option<&Dict> {
        self.get(&self.trailer, key).and_then(Object::as_dict)
    }

    /// Returns the document catalog. Without a trailer `Root`, the last object of type
    /// `Catalog` is the catalog.
    pub fn catalog(&self) -> Option<&Dict> {
        self.trailer_dict(b"Root").or_else(|| {
            let mut ids: Vec<&u32> = self.objects.keys().collect();
            ids.sort();
            ids.into_iter().rev().find_map(|id| {
                let dict = self.objects[id].as_dict()?;
                (dict.get(b"Type").and_then(Object::as_name) == Some(b"Catalog")).then_some(dict)
            })
        })
    }

    pub fn info(&self) -> Option<&Dict> {
        self.trailer_dict(b"Info")
    }

    /// Returns the pages in page-tree order. Without a usable page tree, the pages are
    /// all objects of type `Page`, in object number order.
    pub fn pages(&self) -> Vec<Page<'_>> {
        let mut pages = Vec::new();
        if let Some(root) = self.catalog().and_then(|c| c.get(b"Pages")) {
            let mut visited = Visited::default();
            self.walk_pages(
                root,
                None,
                Inherited::default(),
                0,
                &mut visited,
                &mut pages,
            );
        }
        if pages.is_empty() {
            let mut ids: Vec<&u32> = self.objects.keys().collect();
            ids.sort();
            for id in ids {
                if let Some(dict) = self.objects[id].as_dict()
                    && dict.get(b"Type").and_then(Object::as_name) == Some(b"Page")
                {
                    let inherited = Inherited {
                        resources: self.get(dict, b"Resources").and_then(Object::as_dict),
                        ..Inherited::default()
                    };
                    pages.push(self.page(dict, Some(*id), self.inherit(dict, inherited)));
                }
            }
        }
        pages
    }

    fn inherit<'d>(&'d self, dict: &'d Dict, inherited: Inherited<'d>) -> Inherited<'d> {
        Inherited {
            resources: self
                .get(dict, b"Resources")
                .and_then(Object::as_dict)
                .or(inherited.resources),
            media_box: self.get(dict, b"MediaBox").or(inherited.media_box),
            crop_box: self.get(dict, b"CropBox").or(inherited.crop_box),
            rotate: self
                .get(dict, b"Rotate")
                .and_then(Object::as_int)
                .or(inherited.rotate),
        }
    }

    fn rectangle(&self, object: Option<&Object>) -> Option<[f64; 4]> {
        let items = object?.as_array()?;
        let v: Vec<f64> = items
            .iter()
            .filter_map(|o| self.resolve(o).as_f64())
            .collect();
        if v.len() != 4 || v.iter().any(|x| !x.is_finite()) {
            return None;
        }
        let r = [
            v[0].min(v[2]),
            v[1].min(v[3]),
            v[0].max(v[2]),
            v[1].max(v[3]),
        ];
        (r[2] - r[0] > 1.0 && r[3] - r[1] > 1.0).then_some(r)
    }

    fn page<'d>(&'d self, dict: &'d Dict, id: Option<u32>, inherited: Inherited<'d>) -> Page<'d> {
        let media = self.rectangle(inherited.media_box);
        let crop = self.rectangle(inherited.crop_box);
        // The crop box is clipped to the media box.
        let area = match (crop, media) {
            (Some(c), Some(m)) => {
                let r = [
                    c[0].max(m[0]),
                    c[1].max(m[1]),
                    c[2].min(m[2]),
                    c[3].min(m[3]),
                ];
                Some(if r[2] - r[0] > 1.0 && r[3] - r[1] > 1.0 {
                    r
                } else {
                    m
                })
            }
            (c, m) => c.or(m),
        };
        Page {
            dict,
            resources: inherited.resources,
            id,
            area,
            rotate: inherited.rotate.unwrap_or(0).rem_euclid(360) / 90 * 90,
        }
    }

    fn walk_pages<'d>(
        &'d self,
        node: &'d Object,
        id: Option<u32>,
        inherited: Inherited<'d>,
        depth: usize,
        visited: &mut Visited,
        pages: &mut Vec<Page<'d>>,
    ) {
        if depth > MAX_PAGE_TREE_DEPTH {
            return;
        }
        let id = match node {
            Object::Ref(id, _) => Some(*id),
            _ => id,
        };
        let Some(dict) = self.resolve(node).as_dict() else {
            return;
        };
        if !visited.nodes.insert(std::ptr::from_ref(dict) as usize) {
            return;
        }
        let inherited = self.inherit(dict, inherited);
        let kind = dict.get(b"Type").and_then(Object::as_name);
        let kids = self.get(dict, b"Kids").and_then(Object::as_array);
        match (kind, kids) {
            (Some(b"Page"), _) | (None, None) => pages.push(self.page(dict, id, inherited)),
            (_, Some(kids)) => {
                if !visited.kids.insert(kids.as_ptr() as usize) {
                    return;
                }
                for kid in kids {
                    self.walk_pages(kid, None, inherited, depth + 1, visited, pages);
                }
            }
            _ => {}
        }
    }

    fn filters<'d>(&'d self, dict: &'d Dict) -> Result<Vec<&'d [u8]>, FormatError> {
        match self.get(dict, b"Filter") {
            None => Ok(Vec::new()),
            Some(Object::Name(name)) => Ok(vec![name.as_slice()]),
            Some(Object::Array(items)) => Ok(items
                .iter()
                .filter_map(|item| self.resolve(item).as_name())
                .collect()),
            // Not UI text: an error of the reader of the file format, for developers.
            Some(_) => Err(malformed("a stream filter is not a name")),
        }
    }

    /// The first image filter of a stream, by its full name: the filter of
    /// [`Decoded::image_filter`], without a decode of the data before it.
    pub(super) fn image_filter(&self, dict: &Dict) -> Result<Option<&'static [u8]>, FormatError> {
        Ok(self.filters(dict)?.into_iter().find_map(image_filter_name))
    }

    /// Decodes the data of a stream. Supports FlateDecode, LZWDecode (both with
    /// predictors), ASCIIHexDecode, ASCII85Decode, and RunLengthDecode. An image filter
    /// (DCTDecode, JPXDecode, CCITTFaxDecode, JBIG2Decode) is an error here: see
    /// [`Document::decode_stream_parts`].
    pub fn decode_stream(&self, stream: &Stream) -> Result<Vec<u8>, FormatError> {
        self.decode_stream_within(stream, MAX_STREAM_SIZE, &mut 0)
    }

    /// Decodes the data of a stream as [`Document::decode_stream`] does, with at most
    /// `limit` bytes (and at most [`MAX_STREAM_SIZE`]) of output over all filters of the
    /// chain. For a stream of which the reader needs only a few bytes. `spent` is as in
    /// [`Document::decode_chain_adding`].
    pub(super) fn decode_stream_within(
        &self,
        stream: &Stream,
        limit: u64,
        spent: &mut u64,
    ) -> Result<Vec<u8>, FormatError> {
        let decoded = self.decode_chain_adding(stream, limit, spent)?;
        match decoded.image_filter {
            None => Ok(decoded.data),
            Some((name, _)) => Err(FormatError::Unsupported(format!(
                // Not UI text: an error of the reader of the file format, for developers.
                "PDF filter {}",
                String::from_utf8_lossy(&name)
            ))),
        }
    }

    /// Decodes the data of a stream up to the first image filter. The result holds the
    /// data before that filter, and the filter with its parameters. The outputs of all
    /// filters of the chain together are at most [`MAX_STREAM_SIZE`] bytes, else the
    /// result is an error: a chain of filters must not decode the limit at each step.
    pub fn decode_stream_parts(&self, stream: &Stream) -> Result<Decoded, FormatError> {
        self.decode_chain(stream, MAX_STREAM_SIZE)
    }

    /// Decodes the data of a stream up to the first image filter, with at most `limit`
    /// bytes of output over all filters of the chain.
    fn decode_chain(&self, stream: &Stream, limit: u64) -> Result<Decoded, FormatError> {
        self.decode_chain_counted(stream, limit, &mut 0)
    }

    /// Decodes as [`Document::decode_chain`] does, with at most [`MAX_STREAM_SIZE`] bytes,
    /// and adds the bytes that the filters gave to `spent`, also on an error.
    pub(super) fn decode_chain_adding(
        &self,
        stream: &Stream,
        limit: u64,
        spent: &mut u64,
    ) -> Result<Decoded, FormatError> {
        let mut given = 0;
        let decoded = self.decode_chain_counted(stream, limit.min(MAX_STREAM_SIZE), &mut given);
        *spent = spent.saturating_add(given);
        decoded
    }

    /// Decodes as [`Document::decode_chain`] does. `spent` gets the bytes that the filters
    /// gave together, also on an error: a filter that stopped at its room gave all of it,
    /// so `spent` is then `limit`.
    fn decode_chain_counted(
        &self,
        stream: &Stream,
        limit: u64,
        spent: &mut u64,
    ) -> Result<Decoded, FormatError> {
        *spent = 0;
        let filters = self.filters(&stream.dict)?;
        let params: Vec<Option<&Dict>> = match self
            .get(&stream.dict, b"DecodeParms")
            .or_else(|| self.get(&stream.dict, b"DP"))
        {
            Some(Object::Array(items)) => items.iter().map(|i| self.resolve(i).as_dict()).collect(),
            Some(params) => vec![params.as_dict()],
            None => Vec::new(),
        };
        let mut data = stream.data.clone();
        // `spent`: the bytes that the filters of the chain gave so far, never more than
        // `limit`.
        for (index, filter) in filters.iter().enumerate() {
            let params = params.get(index).copied().flatten();
            let room = limit.saturating_sub(*spent);
            // What the filter gave counts also if its predictor then fails.
            let mut given = 0;
            let predict = |out: Vec<u8>| {
                given = u64::try_from(out.len()).unwrap_or(u64::MAX);
                self.predict(params, out)
            };
            let step = match *filter {
                b"FlateDecode" | b"Fl" => inflate(&data, room).and_then(predict),
                b"LZWDecode" | b"LZW" => {
                    let early = params
                        .and_then(|p| self.get(p, b"EarlyChange"))
                        .and_then(Object::as_int)
                        .unwrap_or(1);
                    lzw_decode(&data, early != 0, room).and_then(predict)
                }
                // The output is at most about half of the input; the check below counts it.
                b"ASCIIHexDecode" | b"AHx" => Ok(ascii_hex_decode(&data)),
                b"ASCII85Decode" | b"A85" => ascii85_decode(&data, room),
                b"RunLengthDecode" | b"RL" => run_length_decode(&data, room),
                other => {
                    if let Some(name) = image_filter_name(other) {
                        return Ok(Decoded {
                            data,
                            image_filter: Some((name.to_vec(), params.cloned())),
                        });
                    }
                    return Err(FormatError::Unsupported(format!(
                        // Not UI text: an error of the reader of the file format, for developers.
                        "PDF filter {}",
                        String::from_utf8_lossy(other)
                    )));
                }
            };
            data = match step {
                Ok(out) => out,
                Err(error) => {
                    *spent = if is_too_large(&error) {
                        limit
                    } else {
                        spent.saturating_add(given)
                    };
                    return Err(error);
                }
            };
            *spent = spent.saturating_add(u64::try_from(data.len()).unwrap_or(u64::MAX));
            if *spent > limit {
                return Err(too_large());
            }
        }
        Ok(Decoded {
            data,
            image_filter: None,
        })
    }

    /// Undoes the PNG or TIFF predictor of FlateDecode or LZWDecode data.
    fn predict(&self, params: Option<&Dict>, data: Vec<u8>) -> Result<Vec<u8>, FormatError> {
        let Some(params) = params else {
            return Ok(data);
        };
        let int = |key: &[u8], default: i64| {
            self.get(params, key)
                .and_then(Object::as_int)
                .unwrap_or(default)
        };
        let predictor = int(b"Predictor", 1);
        if predictor <= 1 {
            return Ok(data);
        }
        let colors = int(b"Colors", 1).clamp(1, 32) as usize;
        let bits = int(b"BitsPerComponent", 8).clamp(1, 16) as usize;
        let columns = int(b"Columns", 1).clamp(1, 1 << 24) as usize;
        unpredict(predictor, colors, bits, columns, data)
    }
}

/// The full name of an image filter; `None` for another filter.
fn image_filter_name(filter: &[u8]) -> Option<&'static [u8]> {
    match filter {
        b"DCTDecode" | b"DCT" => Some(b"DCTDecode"),
        b"JPXDecode" => Some(b"JPXDecode"),
        b"CCITTFaxDecode" | b"CCF" => Some(b"CCITTFaxDecode"),
        b"JBIG2Decode" => Some(b"JBIG2Decode"),
        _ => None,
    }
}

/// Stream data decoded up to an image filter.
pub struct Decoded {
    pub data: Vec<u8>,
    /// The image filter that is still to apply, and its parameters.
    pub image_filter: Option<(Vec<u8>, Option<Dict>)>,
}

/// Undoes a predictor: 2 is the TIFF predictor, 10 to 15 are the PNG predictors (each
/// row then starts with its own predictor byte). If a row or the output would be larger
/// than [`MAX_STREAM_SIZE`], the result is an error. A PNG predictor pads a short last
/// row to a whole row only if the output then stays within twice the input and
/// [`MAX_PREDICTOR_PADDING`]; else the last row keeps only the bytes that it has. The
/// output is then always O(input), also for a huge row from a few bytes.
pub fn unpredict(
    predictor: i64,
    colors: usize,
    bits: usize,
    columns: usize,
    data: Vec<u8>,
) -> Result<Vec<u8>, FormatError> {
    let bpp = (colors * bits).div_ceil(8).max(1);
    let Some(row) = colors
        .checked_mul(bits)
        .and_then(|b| b.checked_mul(columns))
        .map(|b| b.div_ceil(8))
    else {
        return Err(too_large());
    };
    if predictor == 2 {
        let mut data = data;
        if bits == 8 {
            for line in data.chunks_mut(row) {
                for i in bpp..line.len() {
                    line[i] = line[i].wrapping_add(line[i - bpp]);
                }
            }
        } else if bits == 16 {
            for line in data.chunks_mut(row) {
                let mut i = colors * 2;
                while i + 1 < line.len() {
                    let prev = u16::from_be_bytes([line[i - colors * 2], line[i - colors * 2 + 1]]);
                    let cur = u16::from_be_bytes([line[i], line[i + 1]]).wrapping_add(prev);
                    line[i..i + 2].copy_from_slice(&cur.to_be_bytes());
                    i += 2;
                }
            }
        }
        return Ok(data);
    }
    if predictor < 10 {
        return Err(FormatError::Unsupported(format!(
            // Not UI text: an error of the reader of the file format, for developers.
            "PDF stream predictor {predictor}"
        )));
    }
    let rows = data.len().div_ceil(row + 1);
    if exceeds_cap(row) || exceeds_cap(rows.saturating_mul(row)) {
        return Err(too_large());
    }
    // With two rows or more, the first row is whole, so the padding of the last row is
    // smaller than the input. Only a single short row can ask for much more.
    let pad = rows.saturating_mul(row)
        <= data
            .len()
            .saturating_mul(2)
            .saturating_add(MAX_PREDICTOR_PADDING);
    let mut out = Vec::with_capacity(data.len());
    // The row above the first row is all zeros; a missing byte of `previous` is zero, so
    // that no buffer of a whole row is allocated before the data shows a whole row.
    let mut previous: Vec<u8> = Vec::new();
    for chunk in data.chunks(row + 1) {
        let kind = chunk[0];
        let mut line = chunk[1..].to_vec();
        if pad {
            line.resize(row, 0);
        }
        for i in 0..line.len() {
            let left = if i >= bpp { line[i - bpp] } else { 0 };
            let up = previous.get(i).copied().unwrap_or(0);
            let upper_left = if i >= bpp {
                previous.get(i - bpp).copied().unwrap_or(0)
            } else {
                0
            };
            line[i] = match kind {
                0 => line[i],
                1 => line[i].wrapping_add(left),
                2 => line[i].wrapping_add(up),
                3 => line[i].wrapping_add(((u16::from(left) + u16::from(up)) / 2) as u8),
                4 => line[i].wrapping_add(paeth(left, up, upper_left)),
                _ => line[i],
            };
        }
        out.extend_from_slice(&line);
        previous = line;
    }
    Ok(out)
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = i16::from(a) + i16::from(b) - i16::from(c);
    let (pa, pb, pc) = (
        (p - i16::from(a)).abs(),
        (p - i16::from(b)).abs(),
        (p - i16::from(c)).abs(),
    );
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

/// Decodes LZW data with 9- to 12-bit codes, as PDF defines it. An output of more than
/// `limit` bytes (at most [`MAX_STREAM_SIZE`]) is an error.
fn lzw_decode(data: &[u8], early_change: bool, limit: u64) -> Result<Vec<u8>, FormatError> {
    let limit = limit.min(MAX_STREAM_SIZE);
    let mut out = Vec::new();
    let mut table: Vec<Vec<u8>> = (0..=255u8).map(|b| vec![b]).collect();
    table.push(Vec::new());
    table.push(Vec::new());
    let mut width = 9;
    let mut previous: Option<Vec<u8>> = None;
    let mut buffer: u32 = 0;
    let mut count = 0;
    for &byte in data {
        buffer = buffer << 8 | u32::from(byte);
        count += 8;
        while count >= width {
            let code = ((buffer >> (count - width)) & ((1 << width) - 1)) as usize;
            count -= width;
            match code {
                256 => {
                    table.truncate(258);
                    width = 9;
                    previous = None;
                    continue;
                }
                257 => return Ok(out),
                _ => {}
            }
            let entry = if code < table.len() {
                table[code].clone()
            } else if let Some(p) = &previous {
                let mut e = p.clone();
                e.push(p[0]);
                e
            } else {
                return Ok(out);
            };
            if exceeds(out.len() + entry.len(), limit) {
                return Err(too_large());
            }
            out.extend_from_slice(&entry);
            if let Some(mut p) = previous.take()
                && table.len() < 4096
            {
                p.push(entry[0]);
                table.push(p);
            }
            previous = Some(entry);
            let next = table.len() + usize::from(early_change);
            width = if next >= 2048 {
                12
            } else if next >= 1024 {
                11
            } else if next >= 512 {
                10
            } else {
                9
            };
        }
    }
    Ok(out)
}

/// Decodes run-length data. An output of more than `limit` bytes (at most
/// [`MAX_STREAM_SIZE`]) is an error.
fn run_length_decode(data: &[u8], limit: u64) -> Result<Vec<u8>, FormatError> {
    let limit = limit.min(MAX_STREAM_SIZE);
    let mut out = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let length = data[i];
        i += 1;
        match length {
            128 => break,
            0..=127 => {
                let n = usize::from(length) + 1;
                let literal = &data[i..(i + n).min(data.len())];
                if exceeds(out.len() + literal.len(), limit) {
                    return Err(too_large());
                }
                out.extend_from_slice(literal);
                i += n;
            }
            _ => {
                if let Some(&b) = data.get(i) {
                    let n = 257 - usize::from(length);
                    if exceeds(out.len() + n, limit) {
                        return Err(too_large());
                    }
                    out.extend(std::iter::repeat_n(b, n));
                }
                i += 1;
            }
        }
    }
    Ok(out)
}

/// Parses an indirect object that starts after its `obj` keyword. The object itself
/// must end before `limit`; the data of a stream may go on after it. Returns the object
/// and the position after it, or the position where the parse failed.
fn parse_indirect_object(
    data: &[u8],
    start: usize,
    limit: usize,
) -> Result<(Object, usize), usize> {
    let mut lexer = Lexer::new(&data[..limit.max(start).min(data.len())], start);
    let object = match lexer.parse_object() {
        Ok(object) => object,
        Err(_) => return Err(lexer.pos),
    };
    let mut lexer = Lexer::new(data, lexer.pos);
    lexer.skip_whitespace();
    let Object::Dict(dict) = object else {
        return Ok((object, lexer.pos));
    };
    if !data[lexer.pos..].starts_with(b"stream") {
        return Ok((Object::Dict(dict), lexer.pos));
    }
    let mut begin = lexer.pos + 6;
    if data.get(begin) == Some(&b'\r') {
        begin += 1;
    }
    if data.get(begin) == Some(&b'\n') {
        begin += 1;
    }
    let declared_end = dict
        .get(b"Length")
        .and_then(Object::as_int)
        .and_then(|len| usize::try_from(len).ok())
        .and_then(|len| begin.checked_add(len))
        .filter(|&end| end <= data.len())
        .filter(|&end| {
            let mut after = Lexer::new(data, end);
            after.skip_whitespace();
            data[after.pos..].starts_with(b"endstream")
        });
    let (end, next) = match declared_end {
        Some(end) => (end, end),
        None => match find(data, b"endstream", begin) {
            Some(e) => {
                let mut end = e;
                if end > begin && data[end - 1] == b'\n' {
                    end -= 1;
                }
                if end > begin && data[end - 1] == b'\r' {
                    end -= 1;
                }
                (end, e + 9)
            }
            None => (data.len(), data.len()),
        },
    };
    let stream = Stream {
        dict,
        data: data[begin..end].to_vec(),
    };
    Ok((Object::Stream(stream), next))
}

/// Reads at most `limit + 1` bytes, so that a caller sees an output over `limit`.
fn read_capped(reader: impl Read, out: &mut Vec<u8>, limit: u64) -> std::io::Result<usize> {
    reader.take(limit.saturating_add(1)).read_to_end(out)
}

/// Inflates zlib data. Falls back to raw deflate data. If the data breaks off, the
/// bytes before the break are kept. An output of more than `limit` bytes (at most
/// [`MAX_STREAM_SIZE`]) is an error.
fn inflate(data: &[u8], limit: u64) -> Result<Vec<u8>, FormatError> {
    let limit = limit.min(MAX_STREAM_SIZE);
    let mut out = Vec::new();
    let result = read_capped(ZlibDecoder::new(data), &mut out, limit);
    if result.is_err() && out.is_empty() {
        out.clear();
        let _ = read_capped(DeflateDecoder::new(data), &mut out, limit);
    }
    if u64::try_from(out.len()).unwrap_or(u64::MAX) > limit {
        return Err(too_large());
    }
    if out.is_empty() && !data.is_empty() && result.is_err() {
        // Not UI text: an error of the reader of the file format, for developers.
        return Err(malformed("invalid Flate data"));
    }
    Ok(out)
}

fn ascii_hex_decode(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() / 2);
    let mut high: Option<u8> = None;
    for &b in data {
        if b == b'>' {
            break;
        }
        let Some(digit) = (b as char).to_digit(16) else {
            continue;
        };
        match high.take() {
            Some(h) => out.push(h << 4 | digit as u8),
            None => high = Some(digit as u8),
        }
    }
    if let Some(h) = high {
        out.push(h << 4);
    }
    out
}

/// Decodes ASCII85 data. An output of more than `limit` bytes (at most
/// [`MAX_STREAM_SIZE`]) is an error.
fn ascii85_decode(data: &[u8], limit: u64) -> Result<Vec<u8>, FormatError> {
    let limit = limit.min(MAX_STREAM_SIZE);
    let mut out = Vec::with_capacity(data.len() * 4 / 5);
    let mut group = [0u8; 5];
    let mut count = 0;
    for &b in data {
        match b {
            b'~' => break,
            b'z' if count == 0 => {
                if exceeds(out.len() + 4, limit) {
                    return Err(too_large());
                }
                out.extend_from_slice(&[0; 4]);
            }
            b'!'..=b'u' => {
                group[count] = b - b'!';
                count += 1;
                if count == 5 {
                    if exceeds(out.len() + 4, limit) {
                        return Err(too_large());
                    }
                    out.extend_from_slice(&ascii85_group(&group)?);
                    count = 0;
                }
            }
            b if is_whitespace(b) => {}
            // Not UI text: an error of the reader of the file format, for developers.
            _ => return Err(malformed("invalid ASCII85 data")),
        }
    }
    if count == 1 {
        // Not UI text: an error of the reader of the file format, for developers.
        return Err(malformed("invalid ASCII85 data"));
    }
    if count > 1 {
        for slot in group.iter_mut().skip(count) {
            *slot = 84;
        }
        let decoded = ascii85_group(&group)?;
        if exceeds(out.len() + count - 1, limit) {
            return Err(too_large());
        }
        out.extend_from_slice(&decoded[..count - 1]);
    }
    Ok(out)
}

fn ascii85_group(group: &[u8; 5]) -> Result<[u8; 4], FormatError> {
    let value = group
        .iter()
        .try_fold(0u32, |acc, &d| {
            acc.checked_mul(85)?.checked_add(u32::from(d))
        })
        // Not UI text: an error of the reader of the file format, for developers.
        .ok_or_else(|| malformed("invalid ASCII85 group"))?;
    Ok(value.to_be_bytes())
}

#[cfg(test)]
#[path = "document_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "document_stream_limits_tests.rs"]
mod document_stream_limits_tests;

#[cfg(test)]
#[path = "document_object_stream_offsets_tests.rs"]
mod document_object_stream_offsets_tests;

#[cfg(test)]
#[path = "document_lzw_output_limit_tests.rs"]
mod document_lzw_output_limit_tests;

#[cfg(test)]
#[path = "document_png_predictor_limit_tests.rs"]
mod document_png_predictor_limit_tests;

#[cfg(test)]
#[path = "document_object_stream_budget_tests.rs"]
mod document_object_stream_budget_tests;

#[cfg(test)]
#[path = "document_page_tree_shared_kids_tests.rs"]
mod document_page_tree_shared_kids_tests;

#[cfg(test)]
#[path = "document_key_index_tests.rs"]
mod document_key_index_tests;

#[cfg(test)]
#[path = "document_comment_tests.rs"]
mod document_comment_tests;
