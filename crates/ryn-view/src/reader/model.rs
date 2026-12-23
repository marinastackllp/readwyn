//! The state of the book reader that every front end shares: the book and its source,
//! the laid-out pages, the place in the book, the marks on the page, and the find bar.
//! It holds plain data. The front end holds the pointer, the popovers, the panels, the
//! tasks, and the paint state.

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

pub struct ReaderModel {
    pub doc: ReaderDoc,
    pub pages: ReaderPages,
    pub place: ReaderPlace,
    pub marks: ReaderMarks,
    pub find: Option<Find>,
    /// The searches in the book. An older answer is dropped.
    pub finds_asked: Asks,
    /// Listening: the player bar, the offer, and the sentence that is spoken.
    pub listen: crate::listen::reader::ReaderListen,
    /// What the reader says last to a screen reader as a live status: a change that moves
    /// no focus (a new bookmark, a new highlight, the end of the book).
    pub said: Said,
}

/// A short message for a screen reader (`ReaderModel::say`). The front end shows it as a
/// live status that draws nothing. Each message has a new number: the status of a new
/// message is a new node, so that a screen reader says the same words again.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Said {
    pub serial: u64,
    pub words: Option<String>,
}

/// The book, what it reads from, and the facts that do not change with the page.
pub struct ReaderDoc {
    pub source: Source,
    /// The bar of a book file outside every library. The reader then reads privately.
    pub file: Option<OutsideFile>,
    pub notices: Notices,
    /// The file that became a book of a library. Its copy goes when the reader closes: a
    /// chapter that the reader asked for before the add still reads from it.
    pub spent_file: Option<FileId>,
    pub book: ReaderBook,
    pub settings: ReaderSettings,
    /// The zoom of the window (Larger text): the layout takes
    /// [`ReaderSettings::page_size`].
    pub zoom: f32,
    /// Less motion: a turn that moves the page fades instead.
    pub less_motion: bool,
    /// Private reading: the reader stores no position, and makes no highlight, note, or
    /// My Words entry. The top line says so.
    pub private: bool,
    /// The voice of the book as a BCP 47 tag, for "Speaking, English (UK)".
    pub voice: Option<String>,
    pub voice_asked: bool,
    /// The credit of each dictionary whose licence asks for one, by name: the lookup
    /// popover shows it with an entry of the dictionary.
    pub credits: HashMap<String, String>,
    /// The dictionaries of this computer, for the popover without a ready dictionary: it
    /// offers the download of one (`lookup::no_dictionary`).
    pub dictionaries: Vec<DictionaryInfo>,
    /// "Trying again…" of the popover without a ready dictionary.
    pub retry: crate::settings::retry::Retry,
    /// The chapter of each chapter path, for the places of the bookmarks: the first
    /// chapter of a path that the spine lists twice.
    pub chapter_numbers: HashMap<String, u32>,
    /// The message of the font file that failed last, in the row Font, in place of the help
    /// line.
    pub font_error: Option<String>,
}

/// The chapters that the reader holds, and their pages.
pub struct ReaderPages {
    pub chapters: HashMap<u32, Arc<RenderChapter>>,
    /// The number of the backend read that gave each chapter in `chapters`.
    pub chapter_reads: HashMap<u32, u64>,
    /// The count of chapter reads. A read of a chapter holds the lock while it reads and
    /// takes the next number, so a higher number is a later read. Loads run on
    /// background threads and can end in another order than their reads.
    pub reads: Arc<parking_lot::Mutex<u64>>,
    pub loading: HashSet<u32>,
    pub layouts: HashMap<u32, Arc<ChapterLayout>>,
    /// The chapters that are laid out in part: `layouts` holds their finished pages.
    pub paginators: HashMap<u32, Paginator>,
    /// The page count of each chapter that was laid out in full. Only the chapters near
    /// the spread keep their pages; the others keep this count, for the page numbers.
    pub counts: HashMap<u32, usize>,
    /// The start of each page and the note ends of each counted chapter: the layout that
    /// its count belongs to. "Go to page…" and the page of a place in a far chapter take
    /// the starts.
    pub counted: HashMap<u32, CountedChapter>,
    /// The page starts of the whole book that the reader gave the backend last
    /// (`ReaderModel::page_starts_to_keep`): the same starts go once.
    pub kept_starts: Option<ryn_api::PageStarts>,
    /// The chapters whose counts came from the remembered counts and did not load since.
    /// The counting loads each of them once, and counts a chapter with other note ends
    /// again.
    pub unchecked: HashSet<u32>,
    pub layout_key: Option<LayoutKey>,
    /// True after the book closed: the view can outlive the book for a moment, and it
    /// counts no more.
    pub closed: bool,
    /// True while a screen reader reads the window. Its document holds the whole chapter
    /// of the spread (`docs/information/reader.md`, "The page for a screen reader"), so the
    /// counting lays that chapter out in full also in the view Pages
    /// (`ReaderModel::near_chapter`), and the reader draws again when the chapter is
    /// complete. A jump (Go to Page, the contents, a link) lays out the chapter only up to
    /// the spread, and when each page count is known no other counting runs. The UI sets it
    /// at each frame.
    pub whole_chapter: bool,
    /// The page numbers that the last render showed. The counting draws again only when
    /// they change.
    pub shown: ShownNumbers,
    pub geometry: Option<Geometry>,
    /// The pages of a spread of the view Pages in the last frame. The contents panel makes
    /// one page of a spread of two and keeps the column of the page, so the layout stays: a
    /// change of this count is a new layout of the place all the same
    /// (`ReaderModel::update_spread_layouts`).
    pub spread_pages: Option<usize>,
    /// The view Scroll: the space above each chapter, and the name of its part.
    pub chapter_heads: Vec<f32>,
    pub part_labels: Vec<Option<String>>,
}

/// What moved the page away from the kept place (`ReaderPlace::back_to`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeptFor {
    /// A search or a link inside the book: a look at another place. The kept place stays
    /// the stored reading position until the user goes back or stays.
    Look,
    /// A jump from the contents, to a bookmark, or to a highlight: the user reads on there.
    /// The stored reading position goes with the page, so a book that closes after an hour
    /// in the chosen chapter opens there.
    Jump,
}

/// The place in the book, the turn in progress, and the stored position.
pub struct ReaderPlace {
    /// The spread that shows, or that shows when a turn ends. In the view Scroll: the page
    /// at the top of the view.
    pub spread: SpreadRef,
    /// The view Scroll: the distance from the top of that page to the top of the view.
    pub scroll_y: f32,
    /// The view Scroll: the offset that a jump or a new layout put at the top of the view.
    /// It is the place until the column moves, so that a new layout does not move the place
    /// by the rest of a line each time. The view Pages: the offset of the last jump, until a
    /// turn moves the spread; a new layout shows the spread that holds it.
    pub anchor: Option<u32>,
    pub column_chapters: (u32, u32),
    /// The view Scroll: the page that was last stored, and whether it showed the end of
    /// the book. A new page counts as a new spread does; a move inside a page is not one.
    pub settled_page: Option<(SpreadRef, bool)>,
    /// The view Scroll: the chapter of the last press. The selection, the popovers, and
    /// the menu belong to it. In the view Pages they belong to the chapter of the spread.
    pub pressed_chapter: Option<u32>,
    /// A canonical-text offset in `spread.chapter` to show, once the chapter is laid
    /// out.
    pub target: Option<u32>,
    /// The chapter and the id of the highlight that a jump goes to, until the chapter loads:
    /// `target` is then the place of its anchor, which can be of another file of the book.
    pub awaited_highlight: Option<(u32, String)>,
    pub turn: Option<Turn>,
    /// Holds a turn at this progress, for tests.
    pub frozen_turn: Option<f32>,
    /// The last position that the reader gave to a store or that the book opened with: the
    /// next frame does not store it again.
    pub saved: Option<ReadingPosition>,
    /// The last position that the reader gave to a store, until the store of it worked
    /// (`ReaderModel::position_stored`). The close of the book stores it again: its store
    /// can fail, for example while the drive of the library is away.
    pub unstored: Option<ReadingPosition>,
    /// The place the user was reading before a search, a link, or a jump moved the page: a
    /// chapter and an offset (`BackToReading`). `kept_for` says which.
    pub back_to: Option<(u32, u32)>,
    /// What moved the page away from `back_to`.
    pub kept_for: KeptFor,
    /// The target of the search, the link, or the jump that `back_to` was kept for: a chapter
    /// and an offset. `None` once another move of the page left it. In the view Scroll, the
    /// target and the kept place can show together (`ReaderModel::settle_back`).
    pub kept_jump: Option<(u32, u32)>,
    /// True if the voice read `back_to`: it read on a page that showed when the page left the
    /// place, or it read over the place later. A start of the voice at another place clears it.
    pub kept_heard: bool,
    /// The time left in the chapter and in the book from the current spread, and the
    /// position that it is for. Private reading asks for none.
    pub time_left: Option<TimeLeft>,
    pub time_left_for: Option<ReadingPosition>,
    /// The caret of the document of the chapter for a screen reader (`continuous`): a
    /// chapter and an offset. `None`: the start of the spread. A turn or a jump of the
    /// reader puts it there; a turn that the screen reader asks for keeps it
    /// (`ReaderModel::caret_after_reach`), and a caret that the screen reader moves stays
    /// there. Page Down, Space, and the turn buttons move the caret on every system:
    /// VoiceOver needs the move on macOS. On Linux, a turn with → or ← keeps the caret where
    /// it is (`ReaderView::arrow_turn`). VoiceOver ends its reading when the caret of the
    /// focused document moves.
    pub a11y_caret: Option<(u32, u32)>,
    /// The place that the footer says to a screen reader while the screen reader turns the
    /// pages itself (`continuous`): the place before its first turn. A new place would
    /// be a live announcement, and VoiceOver ends its reading for it. The node of the place
    /// keeps its id (`A11y::key`). A turn or a jump of the reader ends it, and speaks the new
    /// place again. The owner decided that the turns of the screen reader stay silent on
    /// every system, also on Linux, where Orca keeps reading through a live announcement. A
    /// reader who stops the screen reader hears the place with the next key of the reader or
    /// with Where Am I.
    pub quiet_place: Option<String>,
    /// The address of the link that leaves the book under the pointer or with the
    /// keyboard focus. The end of the footer shows it.
    pub link_address: Option<String>,
    /// What the footer said of the place to a screen reader (`folio::SpokenPlace`).
    pub spoken: folio::SpokenPlace,
    /// The printed note that "Go to the note" reached: its chapter and the canonical range
    /// of its block (`ReaderModel::wash_note`). The page draws the accent wash on it until
    /// the page turns, the reader jumps, or a click on the page (`ReaderFootnoteEnd.dc.html`).
    pub note_wash: Option<(u32, std::ops::Range<u32>)>,
    /// The offset that the last new layout kept in the view Pages. Until a turn or a jump,
    /// the next new layout keeps the same offset, not the start of the spread that the
    /// first one showed: a panel that opens and closes does not move the place.
    pub relaid: Option<u32>,
    /// The place where the book opened at its reading position: a chapter and an offset.
    /// Until the first turn or jump, the footer gives its percent, and a new layout keeps
    /// it: the start of its spread can give another percent (83% for the place of 88% that
    /// the book page says).
    pub opening: Option<(u32, u32)>,
    /// True after a jump, and after the open at a reading position, until a turn or a
    /// scroll moves the place. A jump to the last spread of the book (End, the contents,
    /// the slider) does not read the book to its end: the last spread is the end of the
    /// book only if a turn or a scroll reached it (`ReaderModel::at_end_of_book`).
    pub jumped: bool,
    /// The end of the text of the last chapter, once a turn or a scroll reached the end of
    /// the book, until the next turn, scroll, or jump. After a new layout (the contents
    /// panel, a larger text), the spread that shows can be before the last spread: the place
    /// stays the end of the book, so the book stays read.
    pub end: Option<u32>,
    /// The geometry and the layout key in which the last turn or scroll moved the place. Only
    /// there can the last spread become [`Self::end`]: a smaller text or a wider window can
    /// show the last spread too, and the next layout can take it away again.
    pub moved_in: Option<(Option<Geometry>, Option<LayoutKey>)>,
}

/// What the reader marks on the page: the selection, the highlight popover, and the
/// lookup popover.
pub struct ReaderMarks {
    /// The selected canonical-text range of the current chapter: a drag selects whole words
    /// ([`ReaderModel::whole_words`]), and nothing is stored for it. After the release of a
    /// drag it lasts while its popover or its menu is open.
    pub selection: Option<std::ops::Range<u32>>,
    /// The ends of the selection of the keyboard (`keyselect`).
    pub key_selection: Option<super::keyselect::KeySelection>,
    pub new_color: HighlightColor,
    pub popover: Option<HighlightPopover>,
    /// The id of the highlight that "Add note" of a selection made, while the note editor
    /// of its first note is open: Cancel, Escape, and a press outside an editor without a
    /// text remove the highlight again.
    pub made_for_note: Option<String>,
    /// The typed notes that no library stored yet. The front end gives each reader the list of
    /// the app.
    pub unsaved: super::unsaved::UnsavedNotes,
    /// The text that the open note editor started with, if the stored note changed after the
    /// store of a typed text failed: both texts (`ReaderModel::begin_note_edit`). Until the
    /// user changes it, it is no typed text.
    pub both_texts: Option<String>,
    /// The lookup popover. Only one popover is open at a time.
    pub lookup: Option<LookupPopover>,
    /// The speeches. A speech that ends after a newer one started, or after a stop, changes
    /// nothing.
    pub speeches_asked: Asks,
    /// A change of the bookmarks waits for its answer: the next one waits for it.
    pub bookmark_busy: bool,
    /// The new highlights that show on the page before their store answers, oldest first
    /// (`ReaderModel::begin_highlight`).
    pub pending: Vec<PendingHighlight>,
    /// The number of the last new highlight that began. The reply of an older one opens no
    /// popover.
    pub highlight_serial: u64,
}

/// A new highlight that shows on the page at once, before its store answers. Its
/// [`ryn_api::PlacedHighlight`] in the kept chapter has the id
/// `highlights::pending_id(number)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingHighlight {
    pub number: u64,
    pub chapter: u32,
    pub range: std::ops::Range<u32>,
    pub color: HighlightColor,
    /// "Add note" made it: the note editor opens with its popover.
    pub edit: bool,
}

impl ReaderModel {
    /// The state of a reader that opens `book`: at the place of the book's position, with
    /// no chapter, page, or mark loaded yet.
    pub fn new(source: Source, book: ReaderBook, settings: ReaderSettings) -> ReaderModel {
        ReaderModel::open(source, book, settings, false)
    }

    /// The reader of a book file outside every library: it reads privately, and its bar
    /// offers the add.
    pub fn for_file(file: OutsideFile, book: ReaderBook, settings: ReaderSettings) -> ReaderModel {
        let mut model = ReaderModel::open(Source::File(file.id), book, settings, true);
        model.doc.file = Some(file);
        model
    }

    /// [`Self::new`], that reads privately if `private` is true. A private reading saves
    /// nothing.
    pub fn open(
        source: Source,
        book: ReaderBook,
        settings: ReaderSettings,
        private: bool,
    ) -> ReaderModel {
        let chapter = start_chapter(&book);
        let target = book.position.as_ref().map(|position| position.offset);
        let part_labels: Vec<Option<String>> = (0..book.chapters.len() as u32)
            .map(|chapter| folio::part_label(&book.toc, chapter))
            .collect();
        let chapter_heads = part_labels
            .iter()
            .map(|label| flow::CHAPTER_SPACE + label.as_ref().map_or(0.0, |_| flow::PART_ROOM))
            .collect();
        // A file that the spine lists twice is its first chapter, as for the core
        // (`ReaderBook::chapter_index`).
        let mut chapter_numbers = HashMap::new();
        for (number, path) in book.chapters.iter().enumerate() {
            chapter_numbers.entry(path.clone()).or_insert(number as u32);
        }
        let saved = book.position.clone();
        // A book that opens at the place of a sync of a device says so.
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
                voice_asked: false,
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
                back_to: None,
                kept_for: KeptFor::Look,
                kept_jump: None,
                kept_heard: false,
                time_left: None,
                time_left_for: None,
                // A book that opens at a place (its reading position, a highlight of "Show
                // in book") has the caret of the screen reader there: Orca reads that line,
                // not the top of the page.
                a11y_caret: target.map(|offset| (chapter, offset)),
                quiet_place: None,
                link_address: None,
                spoken: folio::SpokenPlace::default(),
                note_wash: None,
                relaid: None,
                opening: target.map(|offset| (chapter, offset)),
                jumped: target.is_some(),
                end: None,
                moved_in: None,
            },
            marks: ReaderMarks {
                selection: None,
                key_selection: None,
                new_color: HighlightColor::Yellow,
                popover: None,
                made_for_note: None,
                unsaved: super::unsaved::UnsavedNotes::default(),
                both_texts: None,
                lookup: None,
                speeches_asked: Asks::default(),
                bookmark_busy: false,
                pending: Vec::new(),
                highlight_serial: 0,
            },
            find: None,
            finds_asked: Asks::default(),
            listen: crate::listen::reader::ReaderListen::default(),
            said: Said::default(),
        }
    }

    /// Says `words` to a screen reader as a live status (`Said`).
    pub fn say(&mut self, words: impl Into<String>) {
        self.said.serial = self.said.serial.wrapping_add(1);
        self.said.words = Some(words.into());
    }
}

/// A spread: the chapter, and its first page. `page` [`usize::MAX`] means the last
/// spread of the chapter, which is known once the chapter is laid out.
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

/// The popover of a highlight on the page: a new highlight, or a highlight that was
/// clicked. It offers the four colours, "Add note" (or "Edit note") and a trash
/// button. A highlight with a note shows the note above them; a click on the note opens
/// the note editor. With `editing`, the note editor shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightPopover {
    pub id: String,
    pub color: HighlightColor,
    pub note: Option<String>,
    pub editing: bool,
}

/// A chapter that was laid out in full for its page count: the start of each of its pages,
/// and the canonical offsets where a highlight with a note ends (`layout::note_ends`).
/// A note mark takes room in its line, so other note ends can give other pages.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CountedChapter {
    pub starts: Vec<u32>,
    pub notes: Vec<u32>,
}

impl CountedChapter {
    /// The index of the page that holds `offset`.
    pub fn page_for_offset(&self, offset: u32) -> usize {
        super::layout::page_holding(self.starts.iter().copied(), offset)
    }
}

/// The page counts of the books that the reader showed in this session, for each layout:
/// a book that opens again has its page numbers at once, without a layout of the whole
/// book. The reader keeps the counts of the last few layouts.
pub mod remembered {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use super::CountedChapter;

    /// The book (its library, ID, and chapter lengths) and the layout: its size and text
    /// settings as bits, the font, whether the book hyphenates, the count of the changes of
    /// the fonts of the scripts, and whether the reading is private.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Key {
        pub source: String,
        pub book: u64,
        pub lengths: Vec<u32>,
        pub sizes: [u32; 6],
        pub family: &'static str,
        pub hyphenate: bool,
        pub fonts: u64,
        pub private: bool,
    }

    const KEEP: usize = 8;

    thread_local! {
        static COUNTS: RefCell<Vec<(Key, HashMap<u32, CountedChapter>)>> = const { RefCell::new(Vec::new()) };
    }

    /// The counts of the layout `key`. A private reading also takes the counts of a normal
    /// reading, but not the reverse: the counts of a normal reading go to the disk.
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

    /// The chapter lengths and the counts of the last layout of book `book` of `source`:
    /// the layout that the reader used last for the book in this session. Its counts can
    /// still miss chapters while the reader counts.
    pub fn last(source: &str, book: u64) -> Option<(Vec<u32>, HashMap<u32, CountedChapter>)> {
        last_where(|k| k.source == source && k.book == book)
    }

    /// [`last`] without the layouts of private readings.
    pub fn last_normal(
        source: &str,
        book: u64,
    ) -> Option<(Vec<u32>, HashMap<u32, CountedChapter>)> {
        last_where(|k| k.source == source && k.book == book && !k.private)
    }

    fn last_where(fits: impl Fn(&Key) -> bool) -> Option<(Vec<u32>, HashMap<u32, CountedChapter>)> {
        COUNTS.with(|c| {
            c.borrow()
                .iter()
                .rev()
                .find(|(k, _)| fits(k))
                .map(|(k, counts)| (k.lengths.clone(), counts.clone()))
        })
    }

    /// Forgets the counts of every layout, as at the start of the thread. The capture
    /// binary of `ryn-ui` shows many screens in one process, each as in a new process.
    pub fn forget() {
        COUNTS.with(|c| c.borrow_mut().clear())
    }

    /// Keeps `counts` for `key`, as the last layout of its book.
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
    /// The count of the changes of the fonts of the scripts (`generation` of
    /// `ryn_ui::languages::fonts`), which the measure of the reader keeps too. At the end of
    /// a download, the font is in the text system at once, and the book lays out again with
    /// the new font.
    pub fonts: u64,
}

/// What the page counts change on the screen: the number of the first page of the
/// spread (its folios follow it), the pages of the book, and, while the contents panel,
/// the find bar, the kept place, or private reading shows pages of other chapters, the
/// counts themselves.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShownNumbers {
    pub page: Option<usize>,
    pub total: Option<usize>,
    pub counts: Option<Vec<Option<usize>>>,
}

/// The duration of a page turn. The knob `RYN_PAGE_TURN_MS` ([`ryn_knobs::PAGE_TURN_MS`])
/// makes it longer, for screen captures of an animation.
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

/// Reads a chapter with `read` under the lock of the read count `reads`, and gives it
/// with the number of the read.
/// The chapter that the reader of `book` shows first: the chapter of the stored place, else
/// the first chapter.
pub fn start_chapter(book: &ReaderBook) -> u32 {
    book.position.as_ref().map_or(0, |position| {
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
