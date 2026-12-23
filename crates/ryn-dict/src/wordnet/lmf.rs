use std::cell::Cell;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;
use std::rc::Rc;

use flate2::read::MultiGzDecoder;
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use ryn_api::fault::Fault;
use ryn_text::text;

pub(super) const ELEMENT_BYTES: u64 = 64 << 10;

pub(super) const TEXT_BYTES: usize = 64 << 10;

pub(super) const DEPTH: usize = 32;

pub(super) const ATTRIBUTES: usize = 64;

pub(super) const XML_BYTES: u64 = 1 << 30;

/// The real file inflates about 8 times with gzip; a file of zeros inflates a thousand times.
pub(super) const INFLATE_RATIO: u64 = 100;

/// A file of at most 16 MiB of XML never fails for its inflation.
pub(super) const INFLATE_MARGIN: u64 = 16 << 20;

pub(super) const PRONUNCIATIONS: usize = 16;

pub(super) const FORMS: usize = 64;

pub(super) const SENSES: usize = 1000;

pub(super) const LINKS: usize = 64;

const BUFFER: usize = 1 << 20;

#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct LexEntry {
    pub word: String,
    pub pos: String,
    pub pronunciations: Vec<Pronunciation>,
    pub forms: Vec<String>,
    pub senses: Vec<LexSense>,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct Pronunciation {
    /// `None` for a pronunciation of every variety.
    pub variety: Option<String>,
    pub text: String,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct LexSense {
    pub id: String,
    pub synset: String,
    pub derived: Vec<String>,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct Synset {
    pub id: String,
    pub definition: Option<String>,
    pub example: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Item {
    Entry(LexEntry),
    Synset(Synset),
}

#[derive(Default)]
struct Counts {
    xml_bytes: u64,
    wire: Cell<u64>,
    read: Cell<u64>,
    event: Cell<u64>,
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

fn read_error(error: &io::Error) -> String {
    Fault::of_io(Path::new(""), error).map_or_else(
        || {
            log::warn!("the download of Open English WordNet: {error}");
            text!("dict-wordnet-download-stopped").to_owned()
        },
        Fault::message,
    )
}

fn xml_error(error: &quick_xml::Error, counts: &Counts) -> String {
    if let Some(refusal) = counts.refused.get() {
        return refusal.message();
    }
    match error {
        quick_xml::Error::Io(io) => read_error(io),
        other => not_read(&other.to_string()),
    }
}

fn not_read(error: &str) -> String {
    log::warn!("the file of Open English WordNet: {error}");
    text!("dict-wordnet-not-read").to_owned()
}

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

struct Kept {
    text: String,
    variety: Option<String>,
}

#[derive(Default)]
struct State {
    open: Vec<Place>,
    english: Option<bool>,
    any_english: bool,
    ended: bool,
    entry: Option<LexEntry>,
    sense: Option<LexSense>,
    synset: Option<Synset>,
    kept: Option<Kept>,
}

pub(super) fn read(
    data: &mut dyn Read,
    each: impl FnMut(Item) -> Result<(), String>,
) -> Result<bool, String> {
    read_within(data, XML_BYTES, each)
}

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
                if doctype.as_ref().contains(&b'[') {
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
        // `Attribute::unescape_value` of quick-xml 0.40 and later also normalizes the white space
        // of the value.
        let value = std::str::from_utf8(&attribute.value)
            .map_err(|e| quick_xml::Error::from(quick_xml::encoding::EncodingError::from(e)))
            .and_then(|value| quick_xml::escape::unescape(value).map_err(quick_xml::Error::from))
            .map_err(|e| not_read(&e.to_string()));
        let Some(slot) = names.iter().position(|name| name.as_bytes() == key) else {
            // An entity that the reader does not know fails the read, also in a value that it does
            // not keep.
            value?;
            continue;
        };
        values[slot] = Some(value?.into_owned());
    }
    Ok(values)
}

impl State {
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
