//! The file of Open English WordNet as the build of the index reads it: WN-LMF XML, plain
//! or gzip, read as a stream with the bounds of `docs/security.md` ("The offline
//! dictionary").
//!
//! - [`read`] gives the lexical entries and the synsets of the English lexicons one by
//!   one. It keeps no other part of the document in memory.
//! - The reader reads no DTD and fetches nothing: the `DOCTYPE` is a name only, and a
//!   `DOCTYPE` with declarations fails the read. It expands no entity other than the five
//!   entities of XML and the character references.
//! - Each event of the XML (a tag, or a piece of text) is at most [`ELEMENT_BYTES`], the
//!   text of one element at most [`TEXT_BYTES`], an element at most [`DEPTH`] deep with at
//!   most [`ATTRIBUTES`] attributes. The file is at most [`XML_BYTES`] after gzip, and at
//!   most [`INFLATE_RATIO`] times the bytes of the download plus [`INFLATE_MARGIN`]. A
//!   file over a bound fails the read.
//! - A list of an element keeps at most its bound of items ([`PRONUNCIATIONS`],
//!   [`FORMS`], [`SENSES`], [`LINKS`]); the reader reads past the others without keeping
//!   them.

use std::cell::Cell;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;
use std::rc::Rc;

use flate2::read::MultiGzDecoder;
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use ryn_api::fault::Fault;
use ryn_text::text;

/// The most bytes of one event of the XML that the reader takes: a tag with its
/// attributes, or one piece of text (`docs/security.md`). The longest tag of the real file
/// (2026 edition) is under 700 bytes, and the longest text 511 bytes.
pub(super) const ELEMENT_BYTES: u64 = 64 << 10;

/// The most bytes of the text of one element (a definition, an example, a pronunciation),
/// with its entities (`docs/security.md`). The longest text of the real file is 511 bytes.
pub(super) const TEXT_BYTES: usize = 64 << 10;

/// The deepest nesting of elements (`docs/security.md`). The real file nests 5 deep.
pub(super) const DEPTH: usize = 32;

/// The most attributes of one element (`docs/security.md`). An element of the real file
/// has at most 9. The reader unescapes each attribute, also one that it does not keep, so
/// the bound also bounds the work of one start tag.
pub(super) const ATTRIBUTES: usize = 64;

/// The most bytes of the file after gzip (`docs/security.md`). The real file is 88 MB.
pub(super) const XML_BYTES: u64 = 1 << 30;

/// The most bytes of XML that one byte of the download gives (`docs/security.md`). The real
/// file inflates about 8 times with gzip; a file of zeros inflates a thousand times.
pub(super) const INFLATE_RATIO: u64 = 100;

/// The bytes of XML that a download may give over [`INFLATE_RATIO`] times its bytes
/// (16 MiB, `docs/security.md`). So a file of at most 16 MiB of XML never fails for its
/// inflation, and a small download gives at most 16 MiB of XML more than the ratio allows.
/// The real file does not need the margin: at each point of the stream, its XML is at most
/// about 10 times the bytes of the download that the reader took.
pub(super) const INFLATE_MARGIN: u64 = 16 << 20;

/// The most pronunciations of one lemma that the reader keeps. A lemma of the real file has
/// at most 6.
pub(super) const PRONUNCIATIONS: usize = 16;

/// The most irregular forms of one entry that the reader keeps. An entry of the real file
/// has at most 7.
pub(super) const FORMS: usize = 64;

/// The most senses of one entry that the reader keeps. An entry of the real file has at
/// most 59 ("break", verb).
pub(super) const SENSES: usize = 1000;

/// The most `derivation` links of one sense that the reader keeps. A sense of the real file
/// has at most 15.
pub(super) const LINKS: usize = 64;

/// The size of a read of the download.
const BUFFER: usize = 1 << 20;

/// A lexical entry of an English lexicon: one lemma in one part of speech.
#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct LexEntry {
    /// `writtenForm` of the `Lemma`.
    pub word: String,
    /// `partOfSpeech` of the `Lemma`: `n`, `v`, `a`, `s`, `r`, or another letter.
    pub pos: String,
    pub pronunciations: Vec<Pronunciation>,
    /// `writtenForm` of each `Form`: the irregular forms ("gave" of "give").
    pub forms: Vec<String>,
    pub senses: Vec<LexSense>,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct Pronunciation {
    /// `US`, `GB`, or `None` for a pronunciation of every variety.
    pub variety: Option<String>,
    pub text: String,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct LexSense {
    pub id: String,
    pub synset: String,
    /// The targets of the `derivation` relations: the IDs of other senses.
    pub derived: Vec<String>,
}

/// A synset of an English lexicon, with the parts that an entry shows.
#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct Synset {
    pub id: String,
    /// The first `Definition`.
    pub definition: Option<String>,
    /// The first `Example`, without its `dc:source`.
    pub example: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Item {
    Entry(LexEntry),
    Synset(Synset),
}

/// The count of the bytes of the file, shared by the readers of the stream.
#[derive(Default)]
struct Counts {
    /// The most bytes of XML: [`XML_BYTES`], or less in a test.
    xml_bytes: u64,
    /// The bytes of the download that the reader took so far, before gzip.
    wire: Cell<u64>,
    /// The bytes of XML that the parser took so far.
    read: Cell<u64>,
    /// The bytes of XML that the parser took since the end of the last event.
    event: Cell<u64>,
    /// The bound that the file passed, if any.
    refused: Cell<Option<Refusal>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Refusal {
    TooLarge,
    Inflates,
    TooLong,
}

impl Refusal {
    fn message(self) -> String {
        match self {
            Refusal::TooLarge => text!("dict-wordnet-too-large").to_owned(),
            Refusal::Inflates => text!("dict-wordnet-inflates").to_owned(),
            Refusal::TooLong => text!("dict-wordnet-too-long").to_owned(),
        }
    }
}

impl Counts {
    /// The bound that the counts pass now, if any.
    fn over(&self) -> Option<Refusal> {
        let read = self.read.get();
        if read > self.xml_bytes {
            return Some(Refusal::TooLarge);
        }
        let bound = self
            .wire
            .get()
            .saturating_mul(INFLATE_RATIO)
            .saturating_add(INFLATE_MARGIN);
        if read > bound {
            return Some(Refusal::Inflates);
        }
        (self.event.get() > ELEMENT_BYTES).then_some(Refusal::TooLong)
    }
}

/// A reader that counts the bytes that pass it: the bytes of the download, before gzip.
struct Counted<R> {
    inner: R,
    counts: Rc<Counts>,
}

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        let wire = &self.counts.wire;
        wire.set(wire.get().saturating_add(n as u64));
        Ok(n)
    }
}

/// The XML as the parser takes it: it counts each byte that the parser consumes, and
/// refuses more bytes when the counts pass a bound of the module. The parser consumes
/// what it read of a buffer before it asks for the next one, so an event takes at most
/// [`ELEMENT_BYTES`] and one buffer; [`read`] checks the size of each event at its end.
struct Bounded<R> {
    inner: R,
    counts: Rc<Counts>,
}

impl<R: BufRead> Read for Bounded<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let available = self.fill_buf()?;
        let n = available.len().min(buf.len());
        buf[..n].copy_from_slice(&available[..n]);
        self.consume(n);
        Ok(n)
    }
}

impl<R: BufRead> BufRead for Bounded<R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if let Some(refusal) = self.counts.over() {
            self.counts.refused.set(Some(refusal));
            // The read gives the message of the refusal, not this error of the parser.
            // Not UI text: the error that the parser carries.
            return Err(io::Error::other("a bound of the file"));
        }
        self.inner.fill_buf()
    }

    fn consume(&mut self, amount: usize) {
        let counts = &self.counts;
        counts
            .read
            .set(counts.read.get().saturating_add(amount as u64));
        counts
            .event
            .set(counts.event.get().saturating_add(amount as u64));
        self.inner.consume(amount);
    }
}

/// The message of a read error of the download: the message of the fault of the computer
/// if the error is one (`docs/storage.md`, "Faults of the computer"), else
/// `dict-wordnet-download-stopped`, and the words of the system go to the log. The download
/// is a stream here, so it has no path.
fn read_error(error: &io::Error) -> String {
    Fault::of_io(Path::new(""), error).map_or_else(
        || {
            log::warn!("the download of Open English WordNet: {error}");
            text!("dict-wordnet-download-stopped").to_owned()
        },
        Fault::message,
    )
}

/// The message of an error of the parser.
fn xml_error(error: &quick_xml::Error, counts: &Counts) -> String {
    if let Some(refusal) = counts.refused.get() {
        return refusal.message();
    }
    match error {
        quick_xml::Error::Io(io) => read_error(io),
        other => not_read(&other.to_string()),
    }
}

/// `dict-wordnet-not-read`; the words of the XML reader go to the log.
fn not_read(error: &str) -> String {
    log::warn!("the file of Open English WordNet: {error}");
    text!("dict-wordnet-not-read").to_owned()
}

/// The element of the document that the reader is in, as far as the entries need it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Place {
    Lexicon,
    Entry,
    Lemma,
    Pronunciation,
    Form,
    Sense,
    Synset,
    Definition,
    Example,
    Other,
}

/// The text of an element that the reader keeps: a pronunciation, a definition, or an
/// example.
struct Kept {
    text: String,
    variety: Option<String>,
}

/// The state of the reader in the document.
#[derive(Default)]
struct State {
    /// The open elements, outermost first.
    open: Vec<Place>,
    /// Whether the open lexicon is in English. `None` outside a lexicon.
    english: Option<bool>,
    /// Whether the file had an English lexicon.
    any_english: bool,
    /// Whether the root element ended.
    ended: bool,
    entry: Option<LexEntry>,
    sense: Option<LexSense>,
    synset: Option<Synset>,
    kept: Option<Kept>,
}

/// Reads the WN-LMF file `data` (XML, plain or gzip) and gives each lexical entry and each
/// synset of an English lexicon to `each`, in the order of the file. It gives whether the
/// file has an English lexicon. An error of `each` ends the read with that error. A file
/// that starts with a web page (`ryn_http::is_web_page`) is the answer of the portal of a
/// network in place of the server: the read fails with `fault-network-portal`.
pub(super) fn read(
    data: &mut dyn Read,
    each: impl FnMut(Item) -> Result<(), String>,
) -> Result<bool, String> {
    read_within(data, XML_BYTES, each)
}

/// [`read`] with `xml_bytes` in place of [`XML_BYTES`].
fn read_within(
    data: &mut dyn Read,
    xml_bytes: u64,
    mut each: impl FnMut(Item) -> Result<(), String>,
) -> Result<bool, String> {
    let counts = Rc::new(Counts {
        xml_bytes,
        ..Counts::default()
    });
    let mut input = BufReader::with_capacity(
        BUFFER,
        Counted {
            inner: data,
            counts: Rc::clone(&counts),
        },
    );
    let head = input.fill_buf().map_err(|e| read_error(&e))?;
    // The portal of a network answers the download with its web page.
    if ryn_http::is_web_page(head) {
        return Err(Fault::NetworkPortal.message());
    }
    let gzip = head.starts_with(&[0x1f, 0x8b]);
    let xml: Box<dyn BufRead + '_> = if gzip {
        Box::new(BufReader::with_capacity(BUFFER, MultiGzDecoder::new(input)))
    } else {
        Box::new(input)
    };
    let mut reader = Reader::from_reader(Bounded {
        inner: xml,
        counts: Rc::clone(&counts),
    });
    reader.config_mut().check_end_names = true;

    let mut state = State::default();
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        let event = reader
            .read_event_into(&mut buffer)
            .map_err(|e| xml_error(&e, &counts))?;
        // An event that fit in the buffers of the stream passes no check of a read.
        if counts.event.get() > ELEMENT_BYTES {
            return Err(Refusal::TooLong.message());
        }
        counts.event.set(0);
        match event {
            Event::Start(start) => state.start(&start)?,
            Event::Empty(start) => {
                state.start(&start)?;
                state.end(&mut each)?;
            }
            Event::End(_) => state.end(&mut each)?,
            Event::Text(part) => {
                let part = part.decode().map_err(|e| not_read(&e.to_string()))?;
                state.text(&part)?;
            }
            Event::CData(part) => {
                let part = part.decode().map_err(|e| not_read(&e.to_string()))?;
                state.text(&part)?;
            }
            Event::GeneralRef(reference) => {
                let resolved = entity(&reference)?;
                state.text(resolved.encode_utf8(&mut [0; 4]))?;
            }
            Event::DocType(doctype) => {
                // A name and an address only: a DOCTYPE with an internal subset declares
                // entities or elements, which the reader never reads.
                if doctype.as_ref().contains(&b'[') {
                    // The message of the build carries this error of the XML in English.
                    // Not UI text: the error of the XML.
                    return Err(not_read("the DOCTYPE has declarations"));
                }
            }
            Event::Eof => break,
            Event::Decl(_) | Event::Comment(_) | Event::PI(_) => {}
        }
    }
    if !state.open.is_empty() || !state.ended {
        // Not UI text: the error of the XML, which the message of the build carries.
        return Err(not_read("the file ends inside an element"));
    }
    Ok(state.any_english)
}

/// The character of an entity reference: one of the five entities of XML, or a character
/// reference. Any other entity fails the read: the reader reads no declaration of it.
fn entity(reference: &quick_xml::events::BytesRef<'_>) -> Result<char, String> {
    if reference.is_char_ref() {
        return reference
            .resolve_char_ref()
            .map_err(|e| not_read(&e.to_string()))?
            // Not UI text: the error of the XML, which the message of the build carries.
            .ok_or_else(|| not_read("a character reference of no character"));
    }
    match reference.as_ref() {
        b"lt" => Ok('<'),
        b"gt" => Ok('>'),
        b"amp" => Ok('&'),
        b"apos" => Ok('\''),
        b"quot" => Ok('"'),
        other => Err(not_read(&format!(
            // Not UI text: the error of the XML, which the message of the build carries.
            "the entity `{}` is not declared",
            String::from_utf8_lossy(other)
        ))),
    }
}

/// The values of the attributes `names` of `start`, in the order of `names`. It reads at
/// most [`ATTRIBUTES`] attributes.
fn attributes<const N: usize>(
    start: &BytesStart<'_>,
    names: [&str; N],
) -> Result<[Option<String>; N], String> {
    let mut values: [Option<String>; N] = std::array::from_fn(|_| None);
    for (index, attribute) in start.attributes().enumerate() {
        if index >= ATTRIBUTES {
            return Err(Refusal::TooLong.message());
        }
        let attribute = attribute.map_err(|e| not_read(&e.to_string()))?;
        let key = attribute.key.as_ref();
        // Decoded and unescaped, with its white space: `Attribute::unescape_value` of
        // quick-xml 0.40 and later also normalizes the white space of the value.
        let value = std::str::from_utf8(&attribute.value)
            .map_err(|e| quick_xml::Error::from(quick_xml::encoding::EncodingError::from(e)))
            .and_then(|value| quick_xml::escape::unescape(value).map_err(quick_xml::Error::from))
            .map_err(|e| not_read(&e.to_string()));
        let Some(slot) = names.iter().position(|name| name.as_bytes() == key) else {
            // The value is checked also when the reader does not keep it: an entity that
            // it does not know fails the read.
            value?;
            continue;
        };
        values[slot] = Some(value?.into_owned());
    }
    Ok(values)
}

impl State {
    /// Whether the reader is in an English lexicon.
    fn in_english(&self) -> bool {
        self.english == Some(true)
    }

    fn parent(&self) -> Option<Place> {
        self.open.last().copied()
    }

    fn start(&mut self, start: &BytesStart<'_>) -> Result<(), String> {
        if self.open.len() >= DEPTH {
            return Err(Refusal::TooLong.message());
        }
        if self.ended {
            // Not UI text: the error of the XML, which the message of the build carries.
            return Err(not_read("an element after the root element"));
        }
        let name = start.local_name();
        let parent = self.parent();
        let english = self.in_english();
        let place = match (name.as_ref(), parent) {
            (b"Lexicon", _) => {
                let [language] = attributes(start, ["language"])?;
                let language = language.unwrap_or_default();
                let is_english = language == "en" || language.starts_with("en-");
                self.english = Some(is_english);
                self.any_english |= is_english;
                Place::Lexicon
            }
            (b"LexicalEntry", Some(Place::Lexicon)) if english => {
                self.entry = Some(LexEntry::default());
                Place::Entry
            }
            (b"Lemma", Some(Place::Entry)) => {
                let [word, pos] = attributes(start, ["writtenForm", "partOfSpeech"])?;
                if let Some(entry) = &mut self.entry {
                    entry.word = word.unwrap_or_default();
                    entry.pos = pos.unwrap_or_default();
                }
                Place::Lemma
            }
            (b"Pronunciation", Some(Place::Lemma)) => {
                let [variety] = attributes(start, ["variety"])?;
                self.kept = Some(Kept {
                    text: String::new(),
                    variety,
                });
                Place::Pronunciation
            }
            (b"Form", Some(Place::Entry)) => {
                let [word] = attributes(start, ["writtenForm"])?;
                if let (Some(entry), Some(word)) = (&mut self.entry, word)
                    && entry.forms.len() < FORMS
                {
                    entry.forms.push(word);
                }
                Place::Form
            }
            (b"Sense", Some(Place::Entry)) => {
                let [id, synset] = attributes(start, ["id", "synset"])?;
                self.sense = Some(LexSense {
                    id: id.unwrap_or_default(),
                    synset: synset.unwrap_or_default(),
                    derived: Vec::new(),
                });
                Place::Sense
            }
            (b"SenseRelation", Some(Place::Sense)) => {
                let [kind, target] = attributes(start, ["relType", "target"])?;
                if kind.as_deref() == Some("derivation")
                    && let (Some(sense), Some(target)) = (&mut self.sense, target)
                    && sense.derived.len() < LINKS
                {
                    sense.derived.push(target);
                }
                Place::Other
            }
            (b"Synset", Some(Place::Lexicon)) if english => {
                let [id] = attributes(start, ["id"])?;
                self.synset = Some(Synset {
                    id: id.unwrap_or_default(),
                    ..Synset::default()
                });
                Place::Synset
            }
            (b"Definition", Some(Place::Synset)) => {
                if self.synset.as_ref().is_some_and(|s| s.definition.is_none()) {
                    self.kept = Some(Kept {
                        text: String::new(),
                        variety: None,
                    });
                }
                Place::Definition
            }
            (b"Example", Some(Place::Synset)) => {
                if self.synset.as_ref().is_some_and(|s| s.example.is_none()) {
                    self.kept = Some(Kept {
                        text: String::new(),
                        variety: None,
                    });
                }
                Place::Example
            }
            _ => {
                // The attributes of the other elements are checked too.
                let [] = attributes(start, [])?;
                Place::Other
            }
        };
        self.open.push(place);
        Ok(())
    }

    fn text(&mut self, part: &str) -> Result<(), String> {
        if let Some(kept) = &mut self.kept {
            if kept.text.len() + part.len() > TEXT_BYTES {
                return Err(Refusal::TooLong.message());
            }
            kept.text.push_str(part);
        }
        Ok(())
    }

    fn end(&mut self, each: &mut impl FnMut(Item) -> Result<(), String>) -> Result<(), String> {
        let Some(place) = self.open.pop() else {
            // Not UI text: the error of the XML, which the message of the build carries.
            return Err(not_read("an end tag without its start tag"));
        };
        if self.open.is_empty() {
            self.ended = true;
        }
        match place {
            Place::Lexicon => self.english = None,
            Place::Entry => {
                if let Some(entry) = self.entry.take() {
                    each(Item::Entry(entry))?;
                }
            }
            Place::Pronunciation => {
                if let (Some(kept), Some(entry)) = (self.kept.take(), &mut self.entry) {
                    let text = kept.text.trim();
                    if !text.is_empty() && entry.pronunciations.len() < PRONUNCIATIONS {
                        entry.pronunciations.push(Pronunciation {
                            variety: kept.variety,
                            text: text.to_owned(),
                        });
                    }
                }
            }
            Place::Sense => {
                if let (Some(sense), Some(entry)) = (self.sense.take(), &mut self.entry)
                    && entry.senses.len() < SENSES
                {
                    entry.senses.push(sense);
                }
            }
            Place::Synset => {
                if let Some(synset) = self.synset.take() {
                    each(Item::Synset(synset))?;
                }
            }
            Place::Definition | Place::Example => {
                if let (Some(kept), Some(synset)) = (self.kept.take(), &mut self.synset) {
                    let text = kept.text.trim();
                    if !text.is_empty() {
                        let slot = if place == Place::Definition {
                            &mut synset.definition
                        } else {
                            &mut synset.example
                        };
                        *slot = Some(text.to_owned());
                    }
                }
            }
            Place::Lemma | Place::Form | Place::Other => {}
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "lmf_bounds_tests.rs"]
mod bounds_tests;
