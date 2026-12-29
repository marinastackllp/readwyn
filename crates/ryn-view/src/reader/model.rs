use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::{
    ApiResult, DictionaryInfo, FileId, HighlightColor, PageTurn, ReaderBook, ReaderSettings,
    ReadingPosition, RenderChapter, TimeLeft,
};

use super::find::Find;
use super::flow;
use super::folio;
use super::geometry::Geometry;
use super::layout::{ChapterLayout, Paginator, Spacing};
use super::lookup::LookupPopover;
use super::source::{Notices, OutsideFile, Source};
use super::turn::Direction;
use crate::asks::Asks;
use crate::store_order::StoreOrder;

pub struct ReaderModel {
    pub doc: ReaderDoc,
    pub pages: ReaderPages,
    pub place: ReaderPlace,
    pub marks: ReaderMarks,
    pub find: Option<Find>,
    pub finds_asked: Asks,
    pub listen: crate::listen::reader::ReaderListen,
    pub said: Said,
    pub follow: super::follow::Follow,
}

/// Each message has a new `serial`, and so a new node: otherwise a screen reader does not say the
/// same words again.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Said {
    pub serial: u64,
    pub words: Option<String>,
}

pub struct ReaderDoc {
    pub source: Source,
    pub file: Option<OutsideFile>,
    pub notices: Notices,
    /// Its copy goes when the reader closes: a chapter asked for before the add still reads from
    /// it.
    pub spent_file: Option<FileId>,
    pub book: ReaderBook,
    pub settings: ReaderSettings,
    pub zoom: f32,
    pub less_motion: bool,
    pub private: bool,
    pub voice: Option<String>,
    pub credits: HashMap<String, String>,
    pub dictionaries: Vec<DictionaryInfo>,
    pub retry: crate::settings::retry::Retry,
    pub chapter_numbers: HashMap<String, u32>,
    pub font_error: Option<String>,
}

pub struct ReaderPages {
    pub chapters: HashMap<u32, Arc<RenderChapter>>,
    pub chapter_reads: HashMap<u32, u64>,
    /// A read of a chapter holds the lock while it reads, so a higher number is a later read. Loads
    /// can end in another order than their reads.
    pub reads: Arc<parking_lot::Mutex<u64>>,
    pub loading: HashSet<u32>,
    /// Their load failed. The frames and the counting ask for them again only after a pause.
    pub paused: HashSet<u32>,
    /// It keeps a chapter after its pause, until it loads or the user goes there: a load that fails
    /// again says no second error.
    pub failed: HashSet<u32>,
    pub layouts: HashMap<u32, Arc<ChapterLayout>>,
    pub paginators: HashMap<u32, Paginator>,
    pub counts: HashMap<u32, usize>,
    pub counted: HashMap<u32, CountedChapter>,
    pub kept_starts: Option<ryn_api::PageStarts>,
    pub unchecked: HashSet<u32>,
    pub layout_key: Option<LayoutKey>,
    pub closed: bool,
    pub whole_chapter: bool,
    pub shown: ShownNumbers,
    pub geometry: Option<Geometry>,
    pub spread_pages: Option<usize>,
    pub chapter_heads: Vec<f32>,
    pub part_labels: Vec<Option<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeptFor {
    /// The kept place stays the stored reading position.
    Look,
    /// The stored reading position goes with the page.
    Jump,
}

/// The way to the place that shows. Until a layout knows if this is the last spread, a turn, a
/// scroll, or the open can still read the book to its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    Opened,
    Moved,
    /// Also each jump: it never reads the book to its end.
    Shown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadPlace {
    pub chapter: u32,
    pub offset: u32,
    /// A turn, a scroll, or the open showed the last spread of the book: the place is 100 %, and it
    /// is not at the top of the view.
    pub end: bool,
}

pub struct ReaderPlace {
    pub spread: SpreadRef,
    /// From the top of the page `spread` to the top of the view.
    pub scroll_y: f32,
    pub anchor: Option<u32>,
    pub column_chapters: (u32, u32),
    pub settled_page: Option<(SpreadRef, bool)>,
    pub pressed_chapter: Option<u32>,
    pub target: Option<u32>,
    /// Until the chapter loads, `target` is the place of the anchor, which can be of another file
    /// of the book.
    pub awaited_highlight: Option<(u32, String)>,
    pub turn: Option<Turn>,
    pub frozen_turn: Option<f32>,
    pub saved: Option<ReadingPosition>,
    pub unstored: Option<ReadingPosition>,
    pub order: StoreOrder,
    pub back_to: Option<(u32, u32)>,
    /// [`Self::read`] at `back_to`.
    pub kept_read: Option<ReadPlace>,
    pub kept_for: KeptFor,
    pub kept_jump: Option<(u32, u32)>,
    pub kept_heard: bool,
    pub kept_for_add: Option<ReadingPosition>,
    pub time_left: Option<TimeLeft>,
    pub time_left_for: Option<ReadingPosition>,
    /// `None`: the start of the spread. VoiceOver ends its reading when the caret of the focused
    /// document moves, so a turn that the screen reader asks for keeps the caret.
    pub a11y_caret: Option<(u32, u32)>,
    pub end_caret: Option<super::keyselect::EndCaret>,
    /// The place that the footer keeps while the screen reader turns the pages itself: VoiceOver
    /// ends its reading at a live announcement. It stays silent on Linux too, where Orca reads on
    /// through one.
    pub quiet_place: Option<String>,
    pub link_address: Option<String>,
    pub spoken: folio::SpokenPlace,
    pub note_wash: Option<(u32, std::ops::Range<u32>)>,
    pub relaid: Option<u32>,
    /// The reading position: the place of the open or of the last move, in the layout that showed
    /// it first. Only a move ends it: a new layout can show another start of the page, and the
    /// stored position and the percent stay. `None` until a layout shows the place.
    pub read: Option<ReadPlace>,
    pub arrival: Arrival,
}

pub struct ReaderMarks {
    pub selection: Option<std::ops::Range<u32>>,
    pub key_selection: Option<super::keyselect::KeySelection>,
    pub new_color: HighlightColor,
    pub popover: Option<HighlightPopover>,
    pub made_for_note: Option<String>,
    pub unsaved: super::unsaved::UnsavedNotes,
    pub both_texts: Option<String>,
    /// The text that waits for its store, or whose store failed, as the editor opened.
    pub kept_text: Option<String>,
    /// The late check of a quit has the typed text of the editor.
    pub in_check: bool,
    pub lookup: Option<LookupPopover>,
    pub speeches_asked: Asks,
    pub bookmark_busy: bool,
    pub pending: Vec<PendingHighlight>,
    pub highlight_serial: u64,
    /// The chapter and the id of each highlight that another window or device deleted under an open
    /// card. It shows until the card closes and no text of the user waits for it.
    pub gone: Vec<(u32, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingHighlight {
    pub number: u64,
    pub chapter: u32,
    pub range: std::ops::Range<u32>,
    pub color: HighlightColor,
    pub edit: bool,
}

impl ReaderModel {
    pub fn new(source: Source, book: ReaderBook, settings: ReaderSettings) -> ReaderModel {
        ReaderModel::open(source, book, settings, false)
    }

    pub fn for_file(file: OutsideFile, book: ReaderBook, settings: ReaderSettings) -> ReaderModel {
        let mut model = ReaderModel::open(Source::File(file.id), book, settings, true);
        model.doc.file = Some(file);
        model
    }

    pub fn open(
        source: Source,
        book: ReaderBook,
        settings: ReaderSettings,
        private: bool,
    ) -> ReaderModel {
        ReaderModel::open_at(source, book, None, settings, private)
    }

    pub fn open_at(
        source: Source,
        book: ReaderBook,
        at: Option<ReadingPosition>,
        settings: ReaderSettings,
        private: bool,
    ) -> ReaderModel {
        let start = at.or_else(|| book.position.clone());
        let chapter = start_chapter(&book, start.as_ref());
        let target = start.as_ref().map(|position| position.offset);
        let read = target.map(|offset| ReadPlace {
            chapter,
            offset,
            end: false,
        });
        // The chapter of a stored place can be gone from the book. The open stores no other place.
        let saved = target.and_then(|offset| {
            let chapter = book.chapters.get(chapter as usize)?.clone();
            Some(ReadingPosition { chapter, offset })
        });
        let part_labels: Vec<Option<String>> = (0..book.chapters.len() as u32)
            .map(|chapter| folio::part_label(&book.toc, chapter))
            .collect();
        let chapter_heads = part_labels
            .iter()
            .map(|label| flow::CHAPTER_SPACE + label.as_ref().map_or(0.0, |_| flow::PART_ROOM))
            .collect();
        // A path that the spine lists twice is its first chapter, as in
        // `ReaderBook::chapter_index`.
        let mut chapter_numbers = HashMap::new();
        for (number, path) in book.chapters.iter().enumerate() {
            chapter_numbers.entry(path.clone()).or_insert(number as u32);
        }
        let notices = super::source::device_place_notice(book.opened_from_device).into();
        ReaderModel {
            doc: ReaderDoc {
                source,
                file: None,
                notices,
                spent_file: None,
                book,
                settings,
                zoom: 1.0,
                less_motion: false,
                private,
                voice: None,
                credits: HashMap::new(),
                dictionaries: Vec::new(),
                retry: Default::default(),
                chapter_numbers,
                font_error: None,
            },
            pages: ReaderPages {
                chapters: HashMap::new(),
                chapter_reads: HashMap::new(),
                reads: Arc::default(),
                loading: HashSet::new(),
                paused: HashSet::new(),
                failed: HashSet::new(),
                layouts: HashMap::new(),
                paginators: HashMap::new(),
                counts: HashMap::new(),
                counted: HashMap::new(),
                kept_starts: None,
                unchecked: HashSet::new(),
                layout_key: None,
                closed: false,
                whole_chapter: false,
                shown: ShownNumbers::default(),
                geometry: None,
                spread_pages: None,
                chapter_heads,
                part_labels,
            },
            place: ReaderPlace {
                spread: SpreadRef { chapter, page: 0 },
                scroll_y: 0.0,
                anchor: None,
                column_chapters: (chapter, chapter),
                settled_page: None,
                pressed_chapter: None,
                target,
                awaited_highlight: None,
                turn: None,
                frozen_turn: None,
                saved,
                unstored: None,
                order: StoreOrder::default(),
                back_to: None,
                kept_read: None,
                kept_for: KeptFor::Look,
                kept_jump: None,
                kept_heard: false,
                kept_for_add: None,
                time_left: None,
                time_left_for: None,
                // Orca reads the line of this place, not the top of the page.
                a11y_caret: target.map(|offset| (chapter, offset)),
                end_caret: None,
                quiet_place: None,
                link_address: None,
                spoken: folio::SpokenPlace::default(),
                note_wash: None,
                relaid: None,
                read,
                arrival: if target.is_some() {
                    Arrival::Shown
                } else {
                    Arrival::Opened
                },
            },
            marks: ReaderMarks {
                selection: None,
                key_selection: None,
                new_color: HighlightColor::Yellow,
                popover: None,
                made_for_note: None,
                unsaved: super::unsaved::UnsavedNotes::default(),
                both_texts: None,
                kept_text: None,
                in_check: false,
                lookup: None,
                speeches_asked: Asks::default(),
                bookmark_busy: false,
                pending: Vec::new(),
                highlight_serial: 0,
                gone: Vec::new(),
            },
            find: None,
            finds_asked: Asks::default(),
            listen: crate::listen::reader::ReaderListen::default(),
            said: Said::default(),
            follow: super::follow::Follow::default(),
        }
    }

    pub fn say(&mut self, words: impl Into<String>) {
        self.said.serial = self.said.serial.wrapping_add(1);
        self.said.words = Some(words.into());
    }
}

/// `page` is `usize::MAX` for the last spread until the chapter is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpreadRef {
    pub chapter: u32,
    pub page: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Turn {
    pub from: SpreadRef,
    pub to: SpreadRef,
    pub direction: Direction,
    pub kind: PageTurn,
    pub started: Instant,
    pub duration: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightPopover {
    pub id: String,
    pub color: HighlightColor,
    pub note: Option<String>,
    pub editing: bool,
}

/// `notes`: a note mark takes room in its line, so other note ends can give other pages.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CountedChapter {
    pub starts: Vec<u32>,
    pub notes: Vec<u32>,
}

impl CountedChapter {
    pub fn page_for_offset(&self, offset: u32) -> usize {
        super::layout::page_holding(self.starts.iter().copied(), offset)
    }
}

pub mod remembered {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use super::CountedChapter;

    #[derive(Debug, Clone, PartialEq)]
    pub struct Key {
        pub source: String,
        pub book: u64,
        pub paths: Vec<String>,
        pub lengths: Vec<u32>,
        pub sizes: [u32; 6],
        pub family: &'static str,
        pub hyphenate: bool,
        pub fonts: u64,
        pub private: bool,
        pub scroll: bool,
    }

    const KEEP: usize = 8;

    thread_local! {
        static COUNTS: RefCell<Vec<(Key, HashMap<u32, CountedChapter>)>> = const { RefCell::new(Vec::new()) };
    }

    pub fn get(key: &Key) -> HashMap<u32, CountedChapter> {
        let normal = Key {
            private: false,
            ..key.clone()
        };
        COUNTS.with(|c| {
            let c = c.borrow();
            let find = |key: &Key| c.iter().find(|(k, _)| k == key);
            find(key)
                .or_else(|| find(&normal))
                .map(|(_, counts)| counts.clone())
                .unwrap_or_default()
        })
    }

    pub fn last(source: &str, book: u64) -> Option<(Key, HashMap<u32, CountedChapter>)> {
        last_where(|k| k.source == source && k.book == book)
    }

    pub fn last_normal(source: &str, book: u64) -> Option<(Key, HashMap<u32, CountedChapter>)> {
        last_where(|k| k.source == source && k.book == book && !k.private)
    }

    fn last_where(fits: impl Fn(&Key) -> bool) -> Option<(Key, HashMap<u32, CountedChapter>)> {
        COUNTS.with(|c| {
            c.borrow()
                .iter()
                .rev()
                .find(|(k, _)| fits(k))
                .map(|(k, counts)| (k.clone(), counts.clone()))
        })
    }

    pub fn forget() {
        COUNTS.with(|c| c.borrow_mut().clear())
    }

    pub fn put(key: Key, counts: &HashMap<u32, CountedChapter>) {
        COUNTS.with(|c| {
            let mut c = c.borrow_mut();
            c.retain(|(k, _)| *k != key);
            c.push((key, counts.clone()));
            if c.len() > KEEP {
                c.remove(0);
            }
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutKey {
    pub width: f32,
    pub height: f32,
    pub family: &'static str,
    pub font_size: f32,
    pub line_spacing: f32,
    pub spacing: Spacing,
    pub fonts: u64,
    pub scroll: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShownNumbers {
    pub page: Option<usize>,
    pub total: Option<usize>,
    pub counts: Option<Vec<Option<usize>>>,
}

pub fn turn_duration(kind: PageTurn) -> Duration {
    if let Some(ms) = ryn_knobs::PAGE_TURN_MS
        .var()
        .and_then(|v| v.parse::<u64>().ok())
    {
        return Duration::from_millis(ms);
    }
    Duration::from_millis(match kind {
        PageTurn::Curl => 300,
        PageTurn::Flip => 500,
        PageTurn::None => 0,
        _ => 380,
    })
}

pub fn start_chapter(book: &ReaderBook, place: Option<&ReadingPosition>) -> u32 {
    place.map_or(0, |position| {
        book.chapter_index(&position.chapter).unwrap_or(0) as u32
    })
}

pub fn read_chapter(
    reads: &parking_lot::Mutex<u64>,
    read: impl FnOnce() -> ApiResult<RenderChapter>,
) -> ApiResult<(RenderChapter, u64)> {
    let mut count = reads.lock();
    let chapter = read()?;
    *count += 1;
    Ok((chapter, *count))
}
