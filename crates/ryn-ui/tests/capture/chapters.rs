//! The sample chapters of the capture screens of the reader: the text of Middlemarch, the
//! table of contents of a book in the middle, links, footnotes, Japanese, the scroll, the
//! bookmarks, a table, and a poem.

use super::*;

/// The sentence of `ReaderLookup.dc.html` with "gave up". The lookup screens start the
/// chapter with it, so the popover has room under it.
pub(crate) const GAVE_UP: &str = "In the end she gave up on him and went home. ";

/// The phrase of the Linux lookups without a dictionary (`LinuxReaderLookup.dc.html`,
/// `LinuxLookupDownload.dc.html`), near the foot of the left page.
pub(crate) const FIND_THEIR_FEET: &str = "find their feet";

pub(crate) fn chapter() -> RenderChapter {
    chapter_for("")
}

/// The reader screens whose board shows a spread in the middle of the book: pages 195
/// and 196 of 880 at 22 %, with the running head "Middlemarch" on the left page, the
/// turn buttons, the ticks of the chapters on the track, and the pink highlight
/// (`Reader.dc.html`, `ReaderFullScreen*.dc.html`, `ReaderSelect.dc.html`, `ReaderFind.dc.html`,
/// `ReaderListen*.dc.html`, `ReaderVoicePicker.dc.html`, `ReaderHighlightDeleted.dc.html`,
/// `ReaderBackAfterJump.dc.html`). The spread is the last one of
/// Chapter XX: one round of the four paragraphs, from "Our moods are apt…" at the top of
/// the left page to the pink highlight on the right page.
pub(crate) fn mid_book(screen: &str) -> bool {
    matches!(
        screen,
        "reader"
            | "reader-full-screen"
            | "reader-full-screen-top"
            | "reader-full-screen-bottom"
            | "reader-select"
            | "reader-highlight-deleted"
            | "reader-back-after-jump"
            | "reader-voice-picker"
            | "reader-listen-offer"
            | "reader-listen-offer-downloading"
            | "reader-listening"
            | "reader-listening-away"
            | "reader-listening-preparing"
            | "find"
    )
}

/// The Prelude and the chapters of the mid book, each of the sample chapter.
pub(crate) const MID_BOOK_CHAPTERS: u32 = 63;

/// The chapter of the spread: Chapter XX. Its file holds the paragraphs of the chapter
/// before the spread ([`LAST_ROUND`]).
pub(crate) const MID_CHAPTER: u32 = 13;

/// The file of the spread: the rest of Chapter XX, one round of the four paragraphs. No
/// entry of the contents starts in it, so it continues Chapter XX, and the running heads
/// stay on its pages. The pages of a file start on a left page: the spread starts with
/// "Our moods are apt…" whatever the fonts lay out before it.
pub(crate) const MID_SPREAD: u32 = MID_CHAPTER + 1;

/// The chapters where the eight Books of the mid book start: the ticks of the track of
/// `Reader.dc.html` at 6, 14, 27, 39, 52, 64, 77, and 90 % of [`MID_BOOK_CHAPTERS`]
/// chapters of one length. [`MID_CHAPTER`] is in Book II.
pub(crate) const MID_BOOK_PARTS: [u32; 8] = [4, 9, 17, 25, 33, 40, 49, 57];

/// The file of chapter `n` of the mid book: the chapters after [`MID_CHAPTER`] come one
/// file later, after [`MID_SPREAD`].
pub(crate) fn mid_book_file(n: u32) -> u32 {
    if n > MID_CHAPTER { n + 1 } else { n }
}

/// The title of chapter `n` of the mid book: chapter [`MID_CHAPTER`] is "Chapter XX".
fn mid_book_chapter_title(n: u32) -> String {
    format!("Chapter {}", roman(n + 20 - MID_CHAPTER))
}

/// `n` in Roman numerals: 20 is "XX".
fn roman(mut n: u32) -> String {
    const DIGITS: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for (value, digit) in DIGITS {
        while n >= value {
            out.push_str(digit);
            n -= value;
        }
    }
    out
}

/// The contents of the mid book: the Prelude, then the eight Books at the top level, each
/// with its chapters one level down. The track has a tick for each Book, not for each
/// chapter (`chapter_ticks`), as `Reader.dc.html`. The app joins a chapter and its Book:
/// "Book II · Chapter XX".
pub(crate) fn mid_book_toc() -> Vec<TocEntry> {
    let mut toc = vec![TocEntry {
        title: "Prelude".into(),
        depth: 0,
        chapter: 0,
        offset: 0,
    }];
    for n in 1..MID_BOOK_CHAPTERS {
        let file = mid_book_file(n);
        if let Some(part) = MID_BOOK_PARTS.iter().position(|start| *start == n) {
            toc.push(TocEntry {
                title: format!("Book {}", roman(part as u32 + 1)),
                depth: 0,
                chapter: file,
                offset: 0,
            });
        }
        toc.push(TocEntry {
            title: mid_book_chapter_title(n),
            depth: 1,
            chapter: file,
            offset: 0,
        });
    }
    toc
}

/// The paragraphs of Chapter XX before the spread: six rounds of the four paragraphs.
pub(crate) const LAST_ROUND: usize = 24;

/// The sentence of the third paragraph that the reader boards leave out: without it, a
/// round of the four paragraphs fills a spread.
pub(crate) const ELEMENT: &str = "That element of tragedy which lies in the very fact of frequency, has not yet wrought itself into the coarse emotion of mankind; and perhaps our frames could hardly bear much of it. ";

/// The pink highlight of the reader boards.
pub(crate) const DOROTHEA: &str =
    "However, Dorothea was crying, and if she had been required to state the cause,";

/// The chapter (the file) and the round of the paragraphs that the spread of `screen`
/// shows.
pub(crate) fn reading_place(screen: &str) -> (u32, usize) {
    if mid_book(screen) {
        (MID_SPREAD, 0)
    } else {
        (0, 0)
    }
}

/// The file `index` of the book of `screen`. In the mid book, [`MID_SPREAD`] is the
/// spread of the board, [`MID_CHAPTER`] the start of Chapter XX up to it, and every other
/// file the sample chapter without highlights.
pub(crate) fn chapter_at(screen: &str, index: u32) -> RenderChapter {
    if !mid_book(screen) {
        return chapter_for(screen);
    }
    let mut chapter = if index == MID_SPREAD {
        chapter_for(screen)
    } else {
        let mut whole = chapter_for("");
        whole.highlights.clear();
        if index == MID_CHAPTER {
            let rest = match &whole.blocks[LAST_ROUND] {
                RenderBlock::Text(text) => text.start(),
                _ => None,
            };
            if let Some(rest) = rest {
                whole.blocks.truncate(LAST_ROUND);
                whole.length = rest;
            }
        }
        whole
    };
    // The highlight of the spread is deleted: its Undo is in the toast.
    if screen == "reader-highlight-deleted" {
        chapter.highlights.clear();
    }
    chapter.index = index;
    chapter.path = format!("text/chapter{}.xhtml", index + 1);
    chapter
}

/// The lengths of the files of the mid book of `screen`.
pub(crate) fn mid_book_lengths(screen: &str) -> Vec<u32> {
    (0..=MID_BOOK_CHAPTERS)
        .map(|index| chapter_at(screen, index).length)
        .collect()
}

/// The text of the link of `reader-link-focus` in the first paragraph.
pub(crate) const LINK_TEXT: &str = "the vastness of St. Peter’s";

/// The address of the link of `reader-web-link`.
pub(crate) const WEB_ADDRESS: &str = "https://example.com/rome/via-sistina";

/// The runs of `text` from `offset`, with `link` in it as a link to the start of the chapter,
/// or to the address `web` outside the book.
fn link_inlines(text: &str, offset: u32, link: &str, web: Option<&str>) -> Vec<Inline> {
    let run = |text: &str, start: u32, target: Option<LinkTarget>| {
        Inline::Text(StyledRun {
            text: text.into(),
            start,
            style: RunStyle {
                scale: 1.0,
                ..RunStyle::default()
            },
            link: target.map(std::sync::Arc::new),
            ..Default::default()
        })
    };
    let Some(at) = text.find(link) else {
        return vec![run(text, offset, None)];
    };
    let before = text[..at].chars().count() as u32;
    let inside = link.chars().count() as u32;
    let target = LinkTarget {
        chapter: 0,
        offset: 0,
        footnote: None,
        web: web.map(str::to_owned),
    };
    vec![
        run(&text[..at], offset, None),
        run(link, offset + before, Some(target)),
        run(&text[at + link.len()..], offset + before + inside, None),
    ]
}

/// The note of the footnote on `ReaderLight.dc.html`.
pub(crate) const READER_FOOTNOTE: &str = "The Via Sistina runs from the top of the Spanish Steps in Rome. The Casaubons spend their wedding journey in the city.";

/// The opening of "I Am a Cat" (Natsume Sōseki, 1905, in the public domain): a book in
/// Japanese for the offer of a font (`ReaderScriptOffer.dc.html`).
pub(crate) const JAPANESE: [&str; 3] = [
    "吾輩は猫である。名前はまだ無い。どこで生れたかとんと見当がつかぬ。何でも薄暗いじめじめした所でニャーニャー泣いていた事だけは記憶している。",
    "吾輩はここで始めて人間というものを見た。しかもあとで聞くとそれは書生という人間中で一番獰悪な種族であったそうだ。",
    "この書生というのは時々我々を捕えて煮て食うという話である。しかしその当時は何という考もなかったから別段恐しいとも思わなかった。",
];

fn japanese_chapter() -> RenderChapter {
    let mut blocks = Vec::new();
    let mut offset = 0u32;
    for _ in 0..4 {
        for text in JAPANESE {
            blocks.push(RenderBlock::Text(TextBlock {
                align: TextAlignment::Justify,
                text_indent: 1.0,
                scale: 1.0,
                inlines: vec![Inline::Text(StyledRun {
                    text: text.into(),
                    start: offset,
                    style: RunStyle {
                        scale: 1.0,
                        ..RunStyle::default()
                    },
                    link: None,
                    ..Default::default()
                })],
                ..TextBlock::default()
            }));
            offset += text.chars().count() as u32 + 1;
        }
    }
    RenderChapter {
        index: 0,
        path: "text/chapter1.xhtml".into(),
        blocks,
        length: offset,
        ..RenderChapter::default()
    }
}

pub(crate) fn chapter_for(screen: &str) -> RenderChapter {
    match screen {
        "reader-table" => return table_chapter(),
        "reader-poetry" => return poetry_chapter(),
        "reader-maths" => return maths::chapter(),
        "reader-script-offer" => return japanese_chapter(),
        _ => {}
    }
    let mut blocks = Vec::new();
    let mut offset = 0u32;
    let mut highlights = Vec::new();
    let mut paragraphs: Vec<String> = PARAGRAPHS.iter().map(|p| p.to_string()).collect();
    if screen.starts_with("lookup") {
        paragraphs[0].insert_str(0, GAVE_UP);
    }
    // Seven rounds of the four paragraphs; the spread of the mid book is one round
    // (`MID_SPREAD`).
    let more = if mid_book(screen) { 0 } else { 6 };
    for _ in 0..more {
        paragraphs.extend(PARAGRAPHS.iter().map(|p| p.to_string()));
    }
    if mid_book(screen) {
        for text in &mut paragraphs {
            *text = text.replace(ELEMENT, "");
        }
    }
    let (_, round) = reading_place(screen);
    for (index, text) in paragraphs.iter().enumerate() {
        let length = text.chars().count() as u32;
        if mid_book(screen) && index == round + 3 {
            highlights.push(PlacedHighlight {
                id: "dorothea".into(),
                start: offset,
                end: offset + DOROTHEA.chars().count() as u32,
                color: HighlightColor::Pink,
                note: None,
            });
        }
        if index == round + 2 {
            // The blue highlight has a note, as on `Reader.dc.html`.
            for (id, quote, color, note) in [
                ("roar", ROAR, HighlightColor::Yellow, None),
                (
                    "wadded",
                    WADDED,
                    HighlightColor::Blue,
                    Some("Eliot on attention: we survive by not noticing."),
                ),
            ] {
                let at = text[..text.find(quote).unwrap()].chars().count() as u32;
                highlights.push(PlacedHighlight {
                    id: id.into(),
                    start: offset + at,
                    end: offset + at + quote.chars().count() as u32,
                    color,
                    note: note.map(str::to_owned),
                });
            }
        }
        let mut inlines = vec![Inline::Text(StyledRun {
            text: text.clone(),
            start: offset,
            style: RunStyle {
                scale: 1.0,
                ..RunStyle::default()
            },
            link: None,
            ..Default::default()
        })];
        // A link in the first paragraph (`ReaderLinkFocus.dc.html`).
        if screen == "reader-link-focus" && index == 0 {
            inlines = link_inlines(text, offset, LINK_TEXT, None);
        }
        // A link that leaves the book, with its address in the footer (`ReaderWebLink.dc.html`).
        if screen == "reader-web-link" && index == 0 {
            inlines = link_inlines(text, offset, LINK_TEXT, Some(WEB_ADDRESS));
        }
        let mut end = offset + length;
        // The footnote of `ReaderLight.dc.html`, after the first paragraph.
        if matches!(
            screen,
            "reader-light" | "reader-footnote-focus" | "reader-footnote-end"
        ) && index == 0
        {
            inlines.push(Inline::Text(StyledRun {
                text: "1".into(),
                start: end,
                style: RunStyle {
                    scale: 1.0,
                    superscript: true,
                    ..RunStyle::default()
                },
                link: Some(std::sync::Arc::new(LinkTarget {
                    chapter: 0,
                    offset: 0,
                    footnote: Some(READER_FOOTNOTE.into()),
                    web: None,
                })),
                ..Default::default()
            }));
            end += 1;
        }
        // "Our moods…" tops the left page and "Some discouragement…" the right page of the
        // reader boards, each a `p.carry` with no first-line indent (`.prose p.carry` of
        // `quire.css`). Joined to "Not that…", "Some discouragement," would end the left
        // page and the right page would start "some faintness…", unlike every board.
        blocks.push(RenderBlock::Text(TextBlock {
            align: TextAlignment::Justify,
            text_indent: if index % 4 == 0 || index % 4 == 2 {
                0.0
            } else {
                1.5
            },
            scale: 1.0,
            inlines,
            ..TextBlock::default()
        }));
        offset = end + 1;
    }
    // The chapter prints its footnote at its end, under a short rule
    // (`ReaderFootnoteEnd.dc.html`): the reference of the first paragraph points there.
    if screen == "reader-footnote-end" {
        let note_at = offset;
        blocks.push(RenderBlock::Rule {
            offset: note_at,
            width: None,
            space: None,
        });
        blocks.push(RenderBlock::Text(TextBlock {
            align: TextAlignment::Start,
            margin_left: 1.4,
            scale: 14.5 / 19.0,
            marker: Some("1".into()),
            // The block has the small size of the note, as `ryn-reader` gives it: the run
            // keeps the size of its block. A run of 14.5 / 19.0 too made the note smaller
            // than the board.
            inlines: vec![Inline::Text(StyledRun {
                text: READER_FOOTNOTE.into(),
                start: note_at,
                style: RunStyle {
                    scale: 1.0,
                    ..RunStyle::default()
                },
                link: None,
                ..Default::default()
            })],
            ..TextBlock::default()
        }));
        offset = note_at + READER_FOOTNOTE.chars().count() as u32 + 1;
        if let Some(RenderBlock::Text(first)) = blocks.first_mut() {
            for inline in &mut first.inlines {
                if let Inline::Text(StyledRun {
                    link: Some(target), ..
                }) = inline
                {
                    std::sync::Arc::make_mut(target).offset = note_at;
                }
            }
        }
    }
    RenderChapter {
        index: 0,
        path: "text/chapter20.xhtml".into(),
        blocks,
        highlights,
        length: offset,
        ..Default::default()
    }
}

/// The text of `ReaderScroll.dc.html`, and the end of its chapter on
/// `ReaderScrollContents.dc.html`, with the lines of the epigraph over it.
pub(crate) const SCROLL_EPIGRAPH: [&str; 4] = [
    "A child forsaken, waking suddenly,",
    "Whose gaze afeard on all things round doth rove,",
    "And seeth only that it cannot see",
    "The meeting eyes of love.",
];

pub(crate) const SCROLL_TEXT: [&str; 8] = [
    "Two hours later, Dorothea was seated in an inner room or boudoir of a handsome apartment in the Via Sistina.",
    "I am sorry to add that she was sobbing bitterly, with such abandonment to this relief of an oppressed heart as a woman habitually controlled by pride on her own account and thoughtfulness for others will sometimes allow herself when she feels securely alone.",
    "Our moods are apt to bring with them images which succeed each other like the magic-lantern pictures of a doze; and in certain states of dull forlornness Dorothea all her life continued to see the vastness of St. Peter’s, the huge bronze canopy, the excited intention in the attitudes and garments of the prophets and evangelists in the mosaics above, and the red drapery which was being hung for Christmas spreading itself everywhere like a disease of the retina.",
    "Then came a long passage of the same kind, for the column to pass over before its end.",
    "Not that this inward amazement of Dorothea’s was anything very exceptional: many souls in their young nudity are tumbled out among incongruities and left to “find their feet” among them, while their elders go about their business.",
    "Nor can I suppose that when Mrs. Casaubon is discovered in a fit of weeping six weeks after her wedding, the situation will be regarded as tragic.",
    "Some discouragement, some faintness of heart at the new real future which replaces the imaginary, is not unusual, and we do not expect people to be deeply moved by what is not unusual.",
    "However, Dorothea was crying, and if she had been required to state the cause, she could only have done so in some such general words as I have already used.",
];

pub(crate) const SCROLL_NEXT: [&str; 2] = [
    "Mr. Casaubon, as might be expected, spent a great deal of his time in the Vatican library, and the days of their journey went by in a quiet order.",
    "Dorothea had been accustomed to think of her husband’s learning as a wide landscape, and now she found herself in a long corridor with a door at the end of it.",
];

/// The Books of Middlemarch and their first chapters: the contents of the book of the
/// view Scroll (`ReaderScrollContents.dc.html`).
pub(crate) const MIDDLEMARCH_BOOKS: [(&str, u32); 8] = [
    ("Book I · Miss Brooke", 1),
    ("Book II · Old and Young", 13),
    ("Book III · Waiting for Death", 23),
    ("Book IV · Three Love Problems", 34),
    ("Book V · The Dead Hand", 43),
    ("Book VI · The Widow and the Wife", 54),
    ("Book VII · Two Temptations", 63),
    ("Book VIII · Sunset and Sunrise", 72),
];

/// The chapters of Middlemarch. In the book of the view Scroll, the Prelude is file 0,
/// chapter `n` is file `n`, and the Finale is the last file.
pub(crate) const MIDDLEMARCH_CHAPTERS: u32 = 86;

/// The file of Chapter XX in the book of the view Scroll: in the middle of the whole
/// book, at 22 % and about p. 196 of 880 (`ReaderScroll.dc.html`). Chapters XIX, XX,
/// and XXI have the text of the boards.
pub(crate) const SCROLL_XX: u32 = 20;

pub(crate) fn scroll_book(book: BookId, title: &str) -> ReaderBook {
    let files = MIDDLEMARCH_CHAPTERS + 2;
    let entry = |title: &str, depth: u32, chapter: u32| TocEntry {
        title: title.into(),
        depth,
        chapter,
        offset: 0,
    };
    let mut toc = vec![entry("Prelude", 0, 0)];
    for n in 1..=MIDDLEMARCH_CHAPTERS {
        if let Some((part, _)) = MIDDLEMARCH_BOOKS.iter().find(|(_, first)| *first == n) {
            toc.push(entry(part, 0, n));
        }
        toc.push(entry(&scroll_title(n), 1, n));
    }
    toc.push(entry("Finale", 0, files - 1));
    ReaderBook {
        opened_from_device: None,
        book,
        title: title.into(),
        chapters: (0..files)
            .map(|n| format!("text/chapter{n}.xhtml"))
            .collect(),
        chapter_lengths: (0..files).map(|n| scroll_chapter(n).length).collect(),
        toc,
        position: None,
        language: Some("eng".into()),
        bookmarks: Vec::new(),
    }
}

/// The title of the file `index` of the book of the view Scroll.
fn scroll_title(index: u32) -> String {
    match index {
        0 => "Prelude".into(),
        n if n > MIDDLEMARCH_CHAPTERS => "Finale".into(),
        n => format!("Chapter {}", roman(n)),
    }
}

pub(crate) fn scroll_offset(index: u32, text: &str) -> u32 {
    scroll_chapter(index)
        .blocks
        .iter()
        .find_map(|block| match block {
            RenderBlock::Text(block) => match &block.inlines[0] {
                Inline::Text(run) if run.text == text => Some(run.start),
                _ => None,
            },
            _ => None,
        })
        .unwrap()
}

pub(crate) fn bookmark_screen(screen: &str) -> bool {
    screen.starts_with("reader-bookmark") || screen == "reader-scroll-bookmark"
}

pub(crate) fn sample_bookmark(
    id: &str,
    chapter: &str,
    offset: u32,
    title: &str,
    text: &str,
    created: Timestamp,
) -> Bookmark {
    Bookmark {
        id: id.into(),
        position: ReadingPosition {
            chapter: chapter.into(),
            offset,
        },
        title: Some(title.into()),
        text: text.into(),
        created,
    }
}

/// The book of `ReaderBookmarks`: three chapters of the sample text, with the bookmarks of
/// the board. The page of the last bookmark is the page that shows.
pub(crate) fn bookmark_book(book: BookId, title: &str, screen: &str) -> ReaderBook {
    const DAY: i64 = 86_400_000;
    let date = |text: &str| Timestamp::parse_rfc3339(&format!("{text}T12:00:00Z")).unwrap();
    let ago = |days: i64| Timestamp(Timestamp::now().0 - days * DAY);
    let chapters = [
        "text/prelude.xhtml",
        "text/chapter5.xhtml",
        "text/chapter20.xhtml",
    ];
    let mut reader = ReaderBook {
        opened_from_device: None,
        book,
        title: title.into(),
        chapters: chapters.iter().map(|c| (*c).to_owned()).collect(),
        chapter_lengths: vec![chapter().length * 4; 3],
        toc: ["Prelude", "Book I · Chapter V", "Book II · Chapter XX"]
            .iter()
            .enumerate()
            .map(|(chapter, title)| TocEntry {
                title: (*title).into(),
                depth: 0,
                chapter: chapter as u32,
                offset: 0,
            })
            .collect(),
        position: None,
        language: Some("eng".into()),
        bookmarks: Vec::new(),
    };
    let here = chapter().highlights[0].start;
    let marks = match screen {
        "reader-bookmarks-empty" => Vec::new(),
        "reader-bookmark-spread" => vec![sample_bookmark(
            "spread",
            chapters[2],
            0,
            "Book II · Chapter XX",
            "Two hours later, Dorothea was seated in an inner room or boudoir of a handsome apartment in the Via Sistina.",
            ago(0),
        )],
        _ => vec![
            sample_bookmark(
                "prelude",
                chapters[0],
                0,
                "Prelude",
                "Who that cares much to know the history of man, and how the mysterious mixture behaves under the varying experiments of Time, has not dwelt",
                date("2026-10-02"),
            ),
            sample_bookmark(
                "brooke",
                chapters[1],
                0,
                "Book I · Chapter V",
                "My dear Miss Brooke,—I have your guardian’s permission to address you on a subject than which I have none more at heart.",
                date("2026-10-09"),
            ),
            sample_bookmark(
                "rome",
                chapters[2],
                0,
                "Book II · Chapter XX",
                "Two hours later, Dorothea was seated in an inner room or boudoir of a handsome apartment in the Via Sistina.",
                ago(1),
            ),
            sample_bookmark(
                "here",
                chapters[2],
                here,
                "Book II · Chapter XX",
                "Some discouragement, some faintness of heart at the new real future which replaces the imaginary, is not unusual, and we do not expect people",
                ago(0),
            ),
        ],
    };
    reader.set_bookmarks(marks);
    reader
}

/// A chapter of the view Scroll: its title in the flow, as `.brk h2` sets it, then its
/// epigraph and its text as the board sets them.
pub(crate) fn scroll_chapter(index: u32) -> RenderChapter {
    let mut offset = 0u32;
    let mut blocks = Vec::new();
    let mut add = |text: &str, block: TextBlock, style: RunStyle| {
        let run = Inline::Text(StyledRun {
            text: text.into(),
            start: offset,
            style,
            link: None,
            ..Default::default()
        });
        offset += text.chars().count() as u32 + 1;
        blocks.push(RenderBlock::Text(TextBlock {
            inlines: vec![run],
            ..block
        }));
    };
    let body = RunStyle {
        scale: 1.0,
        ..RunStyle::default()
    };
    let title = scroll_title(index);
    add(
        &title,
        TextBlock {
            role: BlockRole::Heading(2),
            align: TextAlignment::Center,
            scale: 24.0 / 19.0,
            space_after: 28.0 / 19.0,
            ..TextBlock::default()
        },
        // `.prose h2` of `ReaderScroll.dc.html`: weight 500.
        RunStyle {
            medium: true,
            ..body
        },
    );
    if index == SCROLL_XX {
        for (n, line) in SCROLL_EPIGRAPH.iter().enumerate() {
            add(
                line,
                TextBlock {
                    align: TextAlignment::Center,
                    scale: 15.0 / 19.0,
                    space_after: if n == 3 { 22.0 / 19.0 } else { 0.0 },
                    ..TextBlock::default()
                },
                RunStyle {
                    scale: 1.0,
                    italic: true,
                    ..RunStyle::default()
                },
            );
        }
    }
    // The other files: the four paragraphs of the reader boards again, about ten pages
    // a chapter, so that the book has about 880 pages.
    let paragraphs = match index {
        0 => 4,
        n if n > MIDDLEMARCH_CHAPTERS => 16,
        _ => 23,
    };
    let text: Vec<&str> = match index {
        n if n == SCROLL_XX - 1 || n == SCROLL_XX => SCROLL_TEXT.to_vec(),
        n if n == SCROLL_XX + 1 => SCROLL_NEXT.to_vec(),
        _ => PARAGRAPHS
            .iter()
            .copied()
            .cycle()
            .take(paragraphs)
            .collect(),
    };
    for (n, paragraph) in text.iter().enumerate() {
        add(
            paragraph,
            TextBlock {
                align: TextAlignment::Justify,
                text_indent: if n == 0 { 0.0 } else { 1.4 },
                scale: 1.0,
                ..TextBlock::default()
            },
            body,
        );
    }
    RenderChapter {
        index,
        path: format!("text/chapter{index}.xhtml"),
        blocks,
        highlights: Vec::new(),
        length: offset,
        ..Default::default()
    }
}

fn block(inlines: Vec<Inline>) -> TextBlock {
    TextBlock {
        align: TextAlignment::Start,
        scale: 1.0,
        inlines,
        ..TextBlock::default()
    }
}

fn text_run(text: &str, start: u32) -> Inline {
    Inline::Text(StyledRun {
        text: text.into(),
        start,
        style: RunStyle {
            scale: 1.0,
            ..RunStyle::default()
        },
        link: None,
        ..Default::default()
    })
}

/// A chapter with a table of five narrow columns, whose second row has a cell longer
/// than a page.
fn table_chapter() -> RenderChapter {
    let mut offset = 0u32;
    let mut cell = |text: &str| {
        let run = text_run(text, offset);
        offset += text.chars().count() as u32 + 1;
        vec![block(vec![run])]
    };
    let intro = cell(
        "The table below has five narrow columns, and the first cell of its second row is longer than a page.",
    );
    let header = ["Year", "Event", "Place", "Incongruities", "Notes"]
        .map(&mut cell)
        .to_vec();
    let long = PARAGRAPHS.join(" ") + " " + &PARAGRAPHS.join(" ");
    let mut tall = vec![cell(&long)];
    tall.extend(["1829", "Rome", "Unaccountableness", "See the letters"].map(&mut cell));
    let last = ["1830", "Lowick", "Characteristically", "End"]
        .map(&mut cell)
        .to_vec();
    let mut blocks = vec![RenderBlock::Text(intro.into_iter().next().unwrap())];
    blocks.push(RenderBlock::Table {
        headers: Vec::new(),
        rows: vec![header, tall, last],
        style: ryn_api::TableStyle::default(),
    });
    RenderChapter {
        index: 0,
        path: "text/chapter20.xhtml".into(),
        blocks,
        highlights: Vec::new(),
        length: offset,
        ..Default::default()
    }
}

/// A chapter of a poem: lines with `<br/>`, stanzas with `<br/><br/>`.
fn poetry_chapter() -> RenderChapter {
    let stanzas = [
        [
            "The grass grows on the quiet hill,",
            "The squirrel keeps its beating heart,",
            "And all the town is lying still",
            "Before the morning bells can start.",
        ],
        [
            "We walk about well wadded so,",
            "With nothing loud to hear or see,",
            "And never ask how much we know",
            "Of all the roar there seems to be.",
        ],
        [
            "But some one hour, by chance, by grace,",
            "The silence opens like a door,",
            "And every ordinary face",
            "Is louder than it was before.",
        ],
    ];
    let mut inlines = Vec::new();
    let mut offset = 0u32;
    for (s, stanza) in stanzas.iter().enumerate() {
        if s > 0 {
            inlines.push(Inline::LineBreak);
            inlines.push(Inline::LineBreak);
            offset += 2;
        }
        for (l, line) in stanza.iter().enumerate() {
            if l > 0 {
                inlines.push(Inline::LineBreak);
                offset += 1;
            }
            inlines.push(text_run(line, offset));
            offset += line.chars().count() as u32;
        }
    }
    RenderChapter {
        index: 0,
        path: "text/chapter20.xhtml".into(),
        blocks: vec![RenderBlock::Text(block(inlines))],
        highlights: Vec::new(),
        length: offset,
        ..Default::default()
    }
}
