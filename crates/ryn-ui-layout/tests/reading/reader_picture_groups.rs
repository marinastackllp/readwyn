use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use crate::common::{PROSE, reader_book};
use ryn_api::{
    Bookmark, LibraryId, ReaderBook, ReaderSettings, ReadingPosition, ReadingView, RenderBlock,
    RenderChapter, Timestamp,
};
use ryn_fixtures::books::{BookSpec, cover_jpeg, epub};
use ryn_view::reader::blocks::Spot;
use ryn_view::reader::bookmarks::BookmarkToggle;
use ryn_view::reader::geometry::{Geometry, geometry};
use ryn_view::reader::layout::{
    ChapterLayout, FragmentFont, LayoutConfig, Line, Measure, PlacedImage, Spacing, hyphenates,
    paginate,
};
use ryn_view::reader::model::{KeptFor, LayoutKey, ReaderModel};
use ryn_view::reader::source::Source;
use ryn_view::reader::turn::Direction;

const PLATE: &str = "<div><img src=\"../images/plate.jpg\" alt=\"\"/></div>";
const EMPTY_LINE: &str = "<p>&#160;</p>";
const RULE: &str = "<hr/>";
const TEXT: &str = "<p>The lanterns go out one by one on the long road to the sea.</p>";
const CAPTION: &str = "<p>A caption.</p>";

const MARK: &str = "mark";

const WINDOWS: [(f32, f32); 3] = [(700., 600.), (1280., 800.), (520., 420.)];
const TEXT_SIZES: [f32; 2] = [18., 26.];

/// Each letter has one width, so a layout is fast and the same on each computer.
struct EqualLetters;

impl Measure for EqualLetters {
    fn width(&self, text: &str, _: FragmentFont, size: f32) -> f32 {
        text.chars().count() as f32 * size * 0.5
    }
    fn metrics(&self, _: FragmentFont, size: f32) -> (f32, f32) {
        (size * 0.8, size * 0.2)
    }
    fn x_for_char(&self, _: &str, _: FragmentFont, size: f32, index: usize) -> f32 {
        index as f32 * size * 0.5
    }
    fn char_at_x(&self, text: &str, _: FragmentFont, size: f32, x: f32) -> usize {
        ((x / (size * 0.5)).round().max(0.0) as usize).min(text.chars().count())
    }
}

fn book_of(blocks: &[String]) -> Chapter {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("plates.epub");
    let mut spec = BookSpec::new("Plates", "Wren Aldous");
    spec.chapters = vec![vec![]];
    spec.images = vec![(
        "plate.jpg".to_owned(),
        cover_jpeg([200, 30, 30], [30, 30, 200]),
    )];
    spec.blocks = vec![(0, 0, blocks.concat())];
    std::fs::write(&path, epub(&spec)).unwrap();
    let doc = ryn_reader::ReaderDoc::open(&path, &dir.path().join("images")).unwrap();
    let chapter = doc.chapter(0).unwrap();
    let mut book = reader_book("Plates", &chapter, 1);
    book.chapter_lengths = doc.chapter_lengths();
    Chapter {
        book,
        render: Arc::new(chapter),
        laid: RefCell::default(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Shape {
    view: ReadingView,
    window: (f32, f32),
    text_size: f32,
}

impl Shape {
    fn all(view: ReadingView) -> impl Iterator<Item = Shape> {
        let sizes = WINDOWS
            .into_iter()
            .flat_map(|window| TEXT_SIZES.map(|text_size| (window, text_size)));
        sizes.map(move |(window, text_size)| Shape {
            view,
            window,
            text_size,
        })
    }

    fn geometry(self) -> Geometry {
        geometry(self.window.0, self.window.1, &self.settings(), false)
    }

    fn settings(self) -> ReaderSettings {
        ReaderSettings {
            view: self.view,
            ..ReaderSettings::default()
        }
    }
}

struct Laid {
    shape: Shape,
    layout: Arc<ChapterLayout>,
    items: Rc<Vec<Item>>,
}

struct Chapter {
    book: ReaderBook,
    render: Arc<RenderChapter>,
    /// The readers of a sweep use the same few layouts: each layout is made one time.
    laid: RefCell<Vec<Laid>>,
}

fn items(layout: &ChapterLayout, render: &RenderChapter) -> Vec<Item> {
    let is_table = |block: &RenderBlock| matches!(block, RenderBlock::Table { .. });
    // The rules of such a chapter are the lines of its tables.
    let has_rules = !render.blocks.iter().any(is_table);
    let mut blocks = 0;
    let mut items = Vec::new();
    for (page, shown) in layout.pages.iter().enumerate() {
        let line_of = |image: &PlacedImage| {
            let lines = shown.lines.iter().filter(|line| {
                let height = line.top..line.top + line.height;
                image.in_line && height.contains(&image.rect.y)
            });
            // The line of a text in the next cell is less tall.
            lines.max_by(|a, b| a.height.total_cmp(&b.height))
        };
        let images = shown.images.iter().map(|image| {
            let (top, height) = line_of(image).map_or((image.rect.y, image.rect.height), |line| {
                (line.top, line.height)
            });
            (top, image.rect.x, top + height, None)
        });
        let rules = shown
            .rules
            .iter()
            .filter(|_| has_rules)
            .map(|rule| (rule.y, rule.x, rule.y, None));
        let holds_picture = |line: &Line| {
            let mut of_images = shown.images.iter().filter_map(line_of);
            of_images.any(|with| std::ptr::eq(with, line))
        };
        let lines = shown.lines.iter().filter_map(|line| {
            let text = line.fragments.iter().find(|f| !f.text.trim().is_empty());
            let shows = text.is_some() || !holds_picture(line);
            let x = text.map_or(0.0, |text| text.x);
            shows.then_some((line.top, x, line.top, text.map(|text| text.start)))
        });
        let mut row: Vec<_> = images.chain(rules).chain(lines).collect();
        row.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        for (top, _, bottom, text) in row {
            let what = text.map_or(Top::Block(blocks), Top::Text);
            blocks += usize::from(text.is_none());
            items.push(Item {
                what,
                page,
                top,
                bottom,
            });
        }
    }
    items
}

struct Reader<'a> {
    model: ReaderModel,
    shape: Shape,
    chapter: &'a Chapter,
    items: Rc<Vec<Item>>,
    stored: Option<ReadingPosition>,
    /// The app lays out the rest of a chapter after the page shows.
    is_laid_out_whole: bool,
}

#[derive(Debug, Clone, Copy)]
struct Item {
    what: Top,
    page: usize,
    top: f32,
    bottom: f32,
}

/// What is at the top: a picture, a rule, or an empty line by its number, or a text.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Top {
    Block(usize),
    Text(u32),
}

impl<'a> Reader<'a> {
    fn open(chapter: &'a Chapter, book: ReaderBook, shape: Shape) -> Reader<'a> {
        let source = Source::Library(LibraryId("a".into()));
        let stored = book.position.clone();
        let mut model = ReaderModel::new(source, book, shape.settings());
        model.pages.chapters.insert(0, chapter.render.clone());
        let mut reader = Reader {
            model,
            shape,
            chapter,
            items: Rc::default(),
            stored,
            is_laid_out_whole: false,
        };
        reader.show_in(shape);
        reader
    }

    fn lay_out_whole(&mut self) {
        self.is_laid_out_whole = true;
        self.show_in(self.shape);
    }

    fn close_and_open(&self) -> Self {
        let mut again = self.close_and_open_first_pages();
        again.lay_out_whole();
        again
    }

    fn close_and_open_first_pages(&self) -> Self {
        let book = ReaderBook {
            position: self.stored.clone(),
            ..self.model.doc.book.clone()
        };
        Reader::open(self.chapter, book, self.shape)
    }

    fn show_in(&mut self, shape: Shape) {
        let geometry = shape.geometry();
        self.shape = shape;
        self.model.use_settings(shape.settings());
        self.model.use_layout_key(LayoutKey {
            width: geometry.text_width(),
            height: geometry.text_height(),
            family: "Literata",
            font_size: shape.text_size,
            line_spacing: 1.5,
            spacing: Spacing::NONE,
            fonts: 0,
            scroll: geometry.scroll,
        });
        self.lay_out();
        self.frame();
    }

    fn lay_out(&mut self) {
        let mut made = self.chapter.laid.borrow_mut();
        let known = made.iter().position(|laid| laid.shape == self.shape);
        let known = known.unwrap_or_else(|| {
            let geometry = self.shape.geometry();
            let config = LayoutConfig {
                width: geometry.text_width(),
                height: geometry.text_height(),
                font_size: self.shape.text_size,
                line_spacing: 1.5,
                hyphenate: hyphenates(self.chapter.book.language.as_deref()),
                scroll: geometry.scroll,
            };
            let layout = Arc::new(paginate(&self.chapter.render, &config, &EqualLetters));
            made.push(Laid {
                shape: self.shape,
                items: Rc::new(items(&layout, &self.chapter.render)),
                layout,
            });
            made.len() - 1
        });
        self.items = made[known].items.clone();
        if self.is_laid_out_whole {
            let layout = made[known].layout.clone();
            self.model.pages.layouts.insert(0, layout);
        }
    }

    fn frame(&mut self) {
        let geometry = self.shape.geometry();
        let model = &mut self.model;
        model.pages.geometry = Some(geometry);
        if geometry.scroll {
            model.update_column(geometry, &EqualLetters);
        } else {
            model.update_spread_layouts(geometry, &EqualLetters);
        }
        assert!(model.place.target().is_none(), "the place shows");
        model.settle_back();
        // In the view Scroll, the app stores the place of a scroll on one page only at the close.
        if let Some(save) = model.save_position_request() {
            model.position_stored(&save.position);
            self.stored = Some(save.position);
        }
    }

    fn go(&mut self, direction: Direction) {
        if self.model.scrolls() {
            let step = match direction {
                Direction::Forward => 0.8,
                Direction::Backward => -0.8,
            };
            self.model.scroll_by(self.shape.window.1 * step);
        } else {
            let to = self.model.turn_destination(direction, Some(&EqualLetters));
            let to = to.expect("a spread to turn to");
            self.model.begin_turn(to, direction, Instant::now());
            assert!(self.model.finish_turn());
        }
        self.frame();
    }

    fn go_to(&mut self, place: Spot) {
        self.model.go_to_spot(place);
        self.frame();
    }

    fn top_item(&self) -> Option<Item> {
        let place = self.model.column_place();
        let y = if self.model.scrolls() {
            place.y - self.model.column().head(0, place.page)
        } else {
            0.0
        };
        let mut below = self.items.iter().copied().filter(|item| {
            let is_cut = item.top < y && item.bottom > y + 8.0;
            item.page > place.page || item.page == place.page && (item.top >= y - 0.5 || is_cut)
        });
        below.next()
    }

    fn items_at_top(&self) -> impl Iterator<Item = &Item> {
        let top = self.top_item();
        let is_there = move |item: &&Item| {
            top.is_some_and(|top| item.page == top.page && (item.top - top.top).abs() < 0.5)
        };
        self.items.iter().filter(is_there)
    }

    fn top(&self) -> Option<Top> {
        self.top_item().map(|item| item.what)
    }

    /// In the view Pages, on the spread; in the view Scroll, at the top, or below it at the end.
    /// A new layout breaks the lines at other places.
    fn shows(&self, what: Option<Top>) -> bool {
        let mut items = self.items.iter().copied().rev();
        let item = items.find(|item| match (what, item.what) {
            (Some(Top::Text(offset)), Top::Text(start)) => start <= offset,
            (what, here) => what == Some(here),
        });
        let Some(item) = item else {
            return false;
        };
        if self.model.scrolls() {
            let row = self.top_item().map(|top| (top.page, top.top));
            return row == Some((item.page, item.top)) || self.model.at_last_spread();
        }
        let first = self.model.place.spread.page;
        (first..first + self.shape.geometry().pages).contains(&item.page)
    }

    fn bookmark(&mut self) -> &'static str {
        let Some(BookmarkToggle::Add(add)) = self.model.begin_toggle_bookmark() else {
            panic!("a page without a bookmark");
        };
        self.model.apply_add_bookmark(Ok(Bookmark {
            id: MARK.into(),
            position: add.position,
            title: None,
            text: String::new(),
            created: Timestamp(0),
        }));
        MARK
    }
}

/// `at_end`: the last page of a book that was read opens at the start of the book.
fn check(reader: &mut Reader, others: &[Shape], at_end: bool, faults: &mut Vec<String>) {
    let shape = reader.shape;
    let top = reader.top();
    let spread = reader.model.place.spread;
    let mut expect = |same: bool, what: &str| {
        if !same {
            faults.push(format!("{shape:?} page {} ({top:?}): {what}", spread.page));
        }
    };
    if !at_end {
        let mut again = reader.close_and_open_first_pages();
        expect(again.top() == top, "close and open, the first pages");
        // A layout of the first pages takes long, so not each page gets a new window.
        if spread.page.is_multiple_of(3) {
            let other = others[spread.page / 3 % others.len()];
            again.show_in(other);
            expect(again.shows(top), &format!("the first pages in {other:?}"));
            again.show_in(shape);
            expect(
                again.top() == top,
                &format!("the first pages back from {other:?}"),
            );
        }
        again.lay_out_whole();
        expect(again.top() == top, "the rest of the chapter");
        again.go(Direction::Forward);
        again.go(Direction::Backward);
        let turned = again.top();
        expect(again.close_and_open().top() == turned, "after a turn back");
        again.go_to(reader.model.place_to_show().expect("a place"));
        for other in others {
            again.show_in(*other);
            expect(again.shows(top), &format!("in {other:?}"));
            again.show_in(shape);
            expect(again.top() == top, &format!("back from {other:?}"));
        }
    }
    let mut marked = reader.close_and_open();
    marked.go_to(reader.model.place_to_show().expect("a place"));
    let id = marked.bookmark();
    let is_shown = |marked: &Reader| marked.model.shown_bookmarks() == [id];
    expect(is_shown(&marked), "the bookmark shows on its page");
    let place = marked.model.bookmark_place(id).expect("a place");
    let far = if spread.page == 0 { u32::MAX } else { 0 };
    let far = Spot::text(0, far.min(marked.model.doc.book.chapter_lengths[0] - 1));
    marked.model.keep_place_for(KeptFor::Jump, far);
    marked.go_to(far);
    if marked.model.place.spread != spread {
        let scrolls = marked.model.scrolls();
        expect(scrolls || !is_shown(&marked), "a bookmark of another page");
        if marked.model.go_back().is_some() {
            marked.frame();
            expect(marked.top() == top, "the way back");
        }
    }
    marked.go_to(far);
    marked.go_to(place);
    expect(marked.top() == top, "to the bookmark");
    for other in others.iter().filter(|_| !at_end) {
        marked.show_in(*other);
        let shows = marked.shows(top) == is_shown(&marked);
        expect(shows, &format!("the bookmark in {other:?}"));
    }
}

fn is_at_start(reader: &Reader) -> bool {
    let place = reader.model.place_to_show().expect("a place");
    let position = ReadingPosition {
        block: place.block,
        ..ReadingPosition::new(String::new(), place.offset)
    };
    position.is_start_of_chapter()
}

fn sweep(view: ReadingView, blocks: &[String]) {
    let chapter = book_of(blocks);
    let shapes: Vec<Shape> = Shape::all(view).collect();
    let other_view = match view {
        ReadingView::Scroll => ReadingView::Pages,
        _ => ReadingView::Scroll,
    };
    let mut faults = Vec::new();
    let mut stops = 0;
    for (index, shape) in shapes.iter().enumerate() {
        let others = [
            shapes[(index + 1) % shapes.len()],
            shapes[(index + 2) % shapes.len()],
            Shape {
                view: other_view,
                ..*shape
            },
        ];
        let mut reader = Reader::open(&chapter, chapter.book.clone(), *shape);
        assert!(is_at_start(&reader), "{shape:?}: opened, not read");
        reader.lay_out_whole();
        loop {
            stops += 1;
            let at_end = reader.model.at_last_spread();
            check(&mut reader, &others, at_end, &mut faults);
            if at_end {
                break;
            }
            reader.go(Direction::Forward);
            assert!(!is_at_start(&reader), "{shape:?}: after a page turn");
            assert!(stops < 1000, "{shape:?}: no end");
        }
    }
    assert!(stops > 12, "{view:?}: a precondition: {stops} pages");
    let few = &faults[..faults.len().min(20)];
    assert!(faults.is_empty(), "{} of {stops}: {few:#?}", faults.len());
}

fn blocks(parts: &[(&str, usize)]) -> Vec<String> {
    parts
        .iter()
        .map(|(block, count)| block.repeat(*count))
        .collect()
}

fn at_the_start() -> Vec<String> {
    blocks(&[(PLATE, 4), (EMPTY_LINE, 1), (TEXT, 8)])
}

fn between_texts() -> Vec<String> {
    let prose = format!("<p>{PROSE}</p>");
    blocks(&[
        (&prose, 1),
        (PLATE, 4),
        (TEXT, 1),
        (PLATE, 1),
        (RULE, 1),
        (PLATE, 2),
        (&prose, 2),
    ])
}

fn before_a_caption() -> Vec<String> {
    blocks(&[(TEXT, 3), (PLATE, 4), (CAPTION, 1)])
}

fn of_pictures_and_empty_lines() -> Vec<String> {
    blocks(&[
        (EMPTY_LINE, 6),
        (PLATE, 1),
        (EMPTY_LINE, 6),
        (PLATE, 1),
        (TEXT, 2),
        (&[PLATE, EMPTY_LINE].concat(), 4),
        (TEXT, 2),
    ])
}

/// The space keeps the pictures in the line: a cell shows no other pictures.
fn line_of_plates(count: usize, text: &str) -> String {
    let image = "<img src=\"../images/plate.jpg\" alt=\"\" style=\"width:4em;height:3em\"/>";
    format!("<p>&#160;{} {text}</p>", image.repeat(count))
}

fn row(cells: &[&str]) -> String {
    let cells = cells.iter().map(|cell| format!("<td>{cell}</td>"));
    format!("<table><tr>{}</tr></table>", cells.collect::<String>())
}

fn of_pictures_in_a_cell() -> Vec<String> {
    let row = row(&[&line_of_plates(60, "")]);
    vec![TEXT.repeat(2), row, TEXT.repeat(4)]
}

fn of_empty_lines_in_a_cell() -> Vec<String> {
    let empty = EMPTY_LINE.repeat(20);
    let words = "<p>One.</p>";
    let texts = TEXT.repeat(2);
    let between = row(&[&[words, &empty, words].concat()]);
    vec![texts.clone(), row(&[&empty]), texts.clone(), between, texts]
}

fn before_a_text_in_its_line() -> Vec<String> {
    let line = line_of_plates(40, "The lanterns go out one by one.");
    vec![TEXT.repeat(2), line, TEXT.repeat(14)]
}

fn of_rules() -> Vec<String> {
    blocks(&[(TEXT, 2), (RULE, 60), (TEXT, 6)])
}

fn of_empty_lines() -> Vec<String> {
    blocks(&[(TEXT, 2), (EMPTY_LINE, 45), (TEXT, 2)])
}

#[test]
fn each_page_of_a_book_opens_again_with_pictures_at_the_start() {
    sweep(ReadingView::Pages, &at_the_start());
}

#[test]
fn each_page_of_a_book_opens_again_with_pictures_between_texts() {
    sweep(ReadingView::Pages, &between_texts());
}

#[test]
fn each_page_of_a_book_opens_again_with_pictures_before_a_caption() {
    sweep(ReadingView::Pages, &before_a_caption());
}

#[test]
fn each_page_of_a_book_opens_again_with_rules() {
    sweep(ReadingView::Pages, &of_rules());
}

#[test]
fn each_page_of_a_book_opens_again_with_empty_lines() {
    sweep(ReadingView::Pages, &of_empty_lines());
}

#[test]
fn each_view_of_a_column_opens_again_with_pictures_at_the_start() {
    sweep(ReadingView::Scroll, &at_the_start());
}

#[test]
fn each_view_of_a_column_opens_again_with_pictures_between_texts() {
    sweep(ReadingView::Scroll, &between_texts());
}

#[test]
fn each_view_of_a_column_opens_again_with_pictures_before_a_caption() {
    sweep(ReadingView::Scroll, &before_a_caption());
}

#[test]
fn each_view_of_a_column_opens_again_with_rules() {
    sweep(ReadingView::Scroll, &of_rules());
}

#[test]
fn each_view_of_a_column_opens_again_with_empty_lines() {
    sweep(ReadingView::Scroll, &of_empty_lines());
}

fn in_a_paragraph() -> Vec<String> {
    let image = "<img src=\"../images/plate.jpg\" alt=\"\"/>";
    vec![between_words(image, 6), TEXT.repeat(4)]
}

fn side_by_side_in_a_paragraph() -> Vec<String> {
    let image = "<img src=\"../images/plate.jpg\" alt=\"\" style=\"width:10em\"/>";
    vec![between_words(image, 12), TEXT.repeat(4)]
}

fn between_words(image: &str, count: usize) -> String {
    let words = "The lanterns go out one by one on the long road.";
    format!("<p>{words} {} {words}</p>", image.repeat(count))
}

#[test]
fn each_page_of_a_book_opens_again_with_pictures_in_a_paragraph() {
    sweep(ReadingView::Pages, &in_a_paragraph());
}

#[test]
fn each_page_of_a_book_opens_again_with_pictures_side_by_side_in_a_paragraph() {
    sweep(ReadingView::Pages, &side_by_side_in_a_paragraph());
}

#[test]
fn each_view_of_a_column_opens_again_with_pictures_in_a_paragraph() {
    sweep(ReadingView::Scroll, &in_a_paragraph());
}

#[test]
fn each_view_of_a_column_opens_again_with_pictures_side_by_side_in_a_paragraph() {
    sweep(ReadingView::Scroll, &side_by_side_in_a_paragraph());
}

fn of_small_pictures_in_a_paragraph() -> Vec<String> {
    let image = "<img src=\"../images/plate.jpg\" alt=\"\" style=\"width:1.5em\"/>";
    let words = "One two three.";
    let paragraph = format!("<p>{words} {} {words}</p>", image.repeat(240));
    vec![paragraph, TEXT.repeat(4)]
}

#[test]
fn each_page_of_a_book_opens_again_with_small_pictures_in_a_paragraph() {
    sweep(ReadingView::Pages, &of_small_pictures_in_a_paragraph());
}

#[test]
fn each_view_of_a_column_opens_again_with_small_pictures_in_a_paragraph() {
    sweep(ReadingView::Scroll, &of_small_pictures_in_a_paragraph());
}

/// A bookmark keeps this place if a merge gives the book another file.
#[test]
fn a_place_after_the_last_text_opens_at_the_picture_of_a_file_with_fewer_pictures() {
    let old = book_of(&blocks(&[(TEXT, 6), (PLATE, 4)]));
    let picture_offsets = |chapter: &Chapter| {
        let pictures = chapter
            .render
            .blocks
            .iter()
            .filter_map(|block| match block {
                RenderBlock::Image(image) => Some(image.offset),
                _ => None,
            });
        pictures.collect::<Vec<u32>>()
    };
    let places = picture_offsets(&old);
    assert_eq!(places.len(), 4, "a precondition");
    for texts in [6, 2] {
        let new = book_of(&blocks(&[(TEXT, texts), (PLATE, 1)]));
        for view in [ReadingView::Pages, ReadingView::Scroll] {
            for (offset, block) in places.iter().zip(1..) {
                let position = ReadingPosition {
                    block,
                    ..ReadingPosition::new(new.book.chapters[0].clone(), *offset)
                };
                let book = ReaderBook {
                    position: Some(position),
                    ..new.book.clone()
                };
                let shape = Shape::all(view).next().expect("a shape");
                let reader = Reader::open(&new, book, shape);
                let shown = reader.shows(Some(Top::Block(0)));
                assert!(shown, "{view:?}, {texts} texts, block {block}");
            }
        }
    }
}

#[test]
fn each_page_of_a_book_opens_again_with_pictures_and_empty_lines() {
    sweep(ReadingView::Pages, &of_pictures_and_empty_lines());
}

#[test]
fn each_view_of_a_column_opens_again_with_pictures_and_empty_lines() {
    sweep(ReadingView::Scroll, &of_pictures_and_empty_lines());
}

#[test]
fn each_page_of_a_book_opens_again_with_pictures_in_a_cell_of_a_table() {
    sweep(ReadingView::Pages, &of_pictures_in_a_cell());
}

#[test]
fn each_page_of_a_book_opens_again_with_empty_lines_in_a_cell_of_a_table() {
    sweep(ReadingView::Pages, &of_empty_lines_in_a_cell());
}

#[test]
fn each_view_of_a_column_opens_again_with_pictures_in_a_cell_of_a_table() {
    sweep(ReadingView::Scroll, &of_pictures_in_a_cell());
}

#[test]
fn each_view_of_a_column_opens_again_with_empty_lines_in_a_cell_of_a_table() {
    sweep(ReadingView::Scroll, &of_empty_lines_in_a_cell());
}

#[test]
fn each_page_of_a_book_opens_again_with_pictures_before_a_text_in_its_line() {
    sweep(ReadingView::Pages, &before_a_text_in_its_line());
}

#[test]
fn each_view_of_a_column_opens_again_with_pictures_before_a_text_in_its_line() {
    sweep(ReadingView::Scroll, &before_a_text_in_its_line());
}

#[test]
fn a_view_beside_the_pictures_of_a_table_row_opens_again_at_the_picture_before_it() {
    let cells = [line_of_plates(30, ""), EMPTY_LINE.repeat(15)];
    let row = row(&[&cells[0], &cells[1]]);
    let chapter = book_of(&[TEXT.repeat(2), row, TEXT.repeat(9)]);
    for shape in Shape::all(ReadingView::Scroll).take(1) {
        let mut reader = Reader::open(&chapter, chapter.book.clone(), shape);
        reader.lay_out_whole();
        let y = |reader: &Reader| {
            let place = reader.model.column_place();
            let column = reader.model.column();
            let before = (0..place.page).filter_map(|page| column.extent(0, page));
            before.sum::<f32>() + place.y
        };
        let pictures = reader.items.iter().filter(|item| item.bottom > item.top);
        let picture = pictures.map(|item| item.bottom - item.top);
        let picture = picture.fold(0.0, f32::max);
        while !reader.model.at_last_spread() {
            reader.model.scroll_by(4.0);
            reader.frame();
            if !matches!(reader.top(), Some(Top::Block(_))) {
                continue;
            }
            let closed = reader.model.close_request().position;
            reader.stored = closed.or(reader.stored.take());
            let again = reader.close_and_open();
            let moved = y(&again) - y(&reader);
            // The line that the top cuts, and the space above a table.
            let below = shape.text_size * 2.5;
            let is_near = (-picture - 1.0..=below).contains(&moved);
            assert!(
                is_near || reader.model.at_last_spread(),
                "{shape:?}: {moved} from {}",
                y(&reader)
            );
        }
    }
}

/// The row stands at the top of a page, and its picture stands lower, beside the empty lines.
#[test]
fn a_page_that_starts_with_a_table_row_opens_again_at_the_row() {
    let of = |plates, lines| row(&[&line_of_plates(plates, ""), &EMPTY_LINE.repeat(lines)]);
    let mut blocks = vec![[TEXT.repeat(3), of(1, 12)].concat(); 4];
    // No line of one cell has the top of a line of the other cell.
    blocks.push(of(60, 40));
    blocks.push(TEXT.repeat(3));
    let chapter = book_of(&blocks);
    let mut rows = 0;
    for shape in Shape::all(ReadingView::Pages) {
        let mut reader = Reader::open(&chapter, chapter.book.clone(), shape);
        reader.lay_out_whole();
        while !reader.model.at_last_spread() {
            let page = reader.model.place.spread.page;
            let again = reader.close_and_open_first_pages();
            assert_eq!(again.model.place.spread.page, page, "{shape:?}");
            rows += usize::from(matches!(reader.top(), Some(Top::Block(_))));
            reader.go(Direction::Forward);
        }
    }
    assert!(rows > 3, "a precondition: {rows} pages start with a row");
}

#[test]
fn a_view_of_pictures_and_a_text_in_one_line_opens_in_a_narrow_window_at_the_first_picture() {
    let line = line_of_plates(7, "One.");
    let chapter = book_of(&[TEXT.repeat(2), line, TEXT.repeat(30)]);
    let shape = |window| Shape {
        view: ReadingView::Scroll,
        window,
        text_size: 18.0,
    };
    let mut reader = Reader::open(&chapter, chapter.book.clone(), shape((1280.0, 800.0)));
    let lines = |reader: &Reader| {
        let pictures = reader.items.iter().filter(|item| item.bottom > item.top);
        let tops: Vec<f32> = pictures.map(|item| item.top).collect();
        tops.iter().filter(|top| **top != tops[0]).count()
    };
    assert_eq!(lines(&reader), 0, "a precondition: one line");
    while reader.top() != Some(Top::Block(0)) {
        assert!(!reader.model.at_last_spread(), "the line has the top");
        reader.model.scroll_by(20.0);
        reader.frame();
    }
    let closed = reader.model.close_request().position;
    reader.stored = closed.or(reader.stored.take());
    reader.shape = shape((520.0, 420.0));
    let again = reader.close_and_open();
    assert!(lines(&again) > 0, "a precondition: more than one line");
    assert_eq!(again.top(), Some(Top::Block(0)));
}

fn close_above_a_text<'a>(chapter: &'a Chapter, offset: u32, above: f32) -> Reader<'a> {
    let shape = Shape::all(ReadingView::Scroll).next().expect("a shape");
    let mut reader = Reader::open(chapter, chapter.book.clone(), shape);
    reader.lay_out_whole();
    reader.go_to(Spot::text(0, offset));
    reader.model.scroll_by(-above);
    reader.frame();
    let closed = reader.model.close_request().position;
    reader.stored = closed.or(reader.stored.take());
    reader
}

#[test]
fn a_view_with_the_edge_of_a_picture_above_a_text_opens_again_at_the_text() {
    let line = format!("<div>{}</div>", TEXT.repeat(30));
    let chapter = book_of(&[TEXT.repeat(2), line_of_plates(3, ""), line]);
    for (above, top) in [(5.0, Top::Text(120)), (40.0, Top::Block(0))] {
        let reader = close_above_a_text(&chapter, 120, above);
        let picture = reader.items.iter().find(|item| item.bottom > item.top);
        let text = reader.items.iter().find(|item| item.what == Top::Text(120));
        let (picture, text) = (picture.expect("a picture"), text.expect("a text"));
        assert_eq!(picture.bottom, text.top, "a precondition");
        assert_eq!(reader.close_and_open().top(), Some(top), "{above}");
    }
}

/// The empty row can stand at the end of the page before the text.
#[test]
fn a_view_of_a_text_after_an_empty_table_row_opens_in_the_view_pages_at_the_text() {
    for texts in 1..=12 {
        let chapter = book_of(&[TEXT.repeat(texts), row(&[""]), TEXT.repeat(30)]);
        let offset = texts as u32 * 60;
        let mut reader = close_above_a_text(&chapter, offset, 26.0);
        reader.shape.view = ReadingView::Pages;
        let again = reader.close_and_open();
        assert!(again.shows(Some(Top::Text(offset))), "{texts} texts");
    }
}

fn after_a_row_of_a_text_and_an_empty_line() -> Vec<String> {
    let row = row(&["One.", EMPTY_LINE]);
    let group = [PLATE, EMPTY_LINE].concat().repeat(6);
    vec![TEXT.repeat(2), row, group, TEXT.repeat(8)]
}

#[test]
fn each_page_of_a_book_opens_again_after_a_row_of_a_text_and_an_empty_line() {
    let blocks = after_a_row_of_a_text_and_an_empty_line();
    sweep(ReadingView::Pages, &blocks);
}

#[test]
fn each_view_of_a_column_opens_again_after_a_row_of_a_text_and_an_empty_line() {
    let blocks = after_a_row_of_a_text_and_an_empty_line();
    sweep(ReadingView::Scroll, &blocks);
}

fn close_on_each_page_of_a_row(view: ReadingView, rows: &[String]) {
    for row in rows {
        let before = format!("{}{}", TEXT.repeat(2), PLATE.repeat(3));
        let after = [EMPTY_LINE, PLATE, EMPTY_LINE].concat().repeat(3);
        let chapter = book_of(&[before, row.clone(), after, TEXT.repeat(9)]);
        for shape in Shape::all(view) {
            let mut reader = Reader::open(&chapter, chapter.book.clone(), shape);
            reader.lay_out_whole();
            while !reader.model.at_last_spread() {
                let again = reader.close_and_open_first_pages();
                let place = |reader: &Reader| {
                    let page = reader.model.place.spread.page;
                    (reader.top(), (!reader.model.scrolls()).then_some(page))
                };
                assert_eq!(place(&again), place(&reader), "{shape:?}, {row}");
                reader.go(Direction::Forward);
            }
        }
    }
}

fn empty_lines_beside_a_short_text() -> [String; 2] {
    let empty = EMPTY_LINE.repeat(45);
    [row(&["One.", &empty]), row(&[&empty, "One."])]
}

fn pictures_between_two_texts() -> [String; 1] {
    [row(&["One.", &line_of_plates(60, ""), "One."])]
}

fn empty_lines_before_a_long_text() -> [String; 1] {
    [row(&[&EMPTY_LINE.repeat(24), &TEXT.repeat(20)])]
}

fn empty_lines_after_a_long_text() -> [String; 1] {
    [row(&[&TEXT.repeat(20), &EMPTY_LINE.repeat(24)])]
}

fn empty_lines_between_the_texts_of_a_cell() -> [String; 2] {
    let short = TEXT.repeat(2);
    let between = format!("{short}{}{short}", EMPTY_LINE.repeat(45));
    [
        row(&[&EMPTY_LINE.repeat(30), &between]),
        row(&[&between, EMPTY_LINE]),
    ]
}

#[test]
fn a_page_in_a_table_row_opens_again_with_empty_lines_beside_a_short_text() {
    close_on_each_page_of_a_row(ReadingView::Pages, &empty_lines_beside_a_short_text());
}

#[test]
fn a_view_in_a_table_row_opens_again_with_empty_lines_beside_a_short_text() {
    close_on_each_page_of_a_row(ReadingView::Scroll, &empty_lines_beside_a_short_text());
}

#[test]
fn a_page_in_a_table_row_opens_again_with_pictures_between_two_texts() {
    close_on_each_page_of_a_row(ReadingView::Pages, &pictures_between_two_texts());
}

#[test]
fn a_view_in_a_table_row_opens_again_with_pictures_between_two_texts() {
    close_on_each_page_of_a_row(ReadingView::Scroll, &pictures_between_two_texts());
}

#[test]
fn a_page_in_a_table_row_opens_again_with_empty_lines_before_a_long_text() {
    close_on_each_page_of_a_row(ReadingView::Pages, &empty_lines_before_a_long_text());
}

#[test]
fn a_view_in_a_table_row_opens_again_with_empty_lines_before_a_long_text() {
    close_on_each_page_of_a_row(ReadingView::Scroll, &empty_lines_before_a_long_text());
}

#[test]
fn a_page_in_a_table_row_opens_again_with_empty_lines_after_a_long_text() {
    close_on_each_page_of_a_row(ReadingView::Pages, &empty_lines_after_a_long_text());
}

#[test]
fn a_view_in_a_table_row_opens_again_with_empty_lines_after_a_long_text() {
    close_on_each_page_of_a_row(ReadingView::Scroll, &empty_lines_after_a_long_text());
}

#[test]
fn a_page_in_a_table_row_opens_again_with_empty_lines_between_the_texts_of_a_cell() {
    close_on_each_page_of_a_row(
        ReadingView::Pages,
        &empty_lines_between_the_texts_of_a_cell(),
    );
}

#[test]
fn a_view_in_a_table_row_opens_again_with_empty_lines_between_the_texts_of_a_cell() {
    close_on_each_page_of_a_row(
        ReadingView::Scroll,
        &empty_lines_between_the_texts_of_a_cell(),
    );
}

fn close_on_each_page_that_starts_with_a_text(table: &str, others: &[ReadingView]) {
    let chapter = book_of(&[TEXT.repeat(2), table.to_owned(), TEXT.repeat(9)]);
    let mut texts = 0;
    for shape in Shape::all(ReadingView::Pages) {
        let mut reader = Reader::open(&chapter, chapter.book.clone(), shape);
        reader.lay_out_whole();
        reader.go(Direction::Forward);
        while !reader.model.at_last_spread() {
            let page = reader.model.place.spread.page;
            let mut row = reader.items_at_top();
            let top = row.find(|item| matches!(item.what, Top::Text(_)));
            let top = top.map(|item| item.what);
            drop(row);
            let mut again = reader.close_and_open_first_pages();
            reader.go(Direction::Forward);
            if top.is_none() {
                continue;
            }
            texts += 1;
            assert_eq!(again.model.place.spread.page, page, "{shape:?}");
            let others = others.iter().flat_map(|view| Shape::all(*view));
            for other in others.skip(texts % 3).step_by(3) {
                again.show_in(other);
                assert!(again.shows(top), "{top:?} of {shape:?} in {other:?}");
            }
        }
    }
    assert!(texts > 4, "a precondition: {texts} pages");
}

/// The width of the window gives the cell that is taller.
#[test]
fn a_text_after_rows_of_a_picture_and_empty_lines_shows_in_each_window() {
    let row = row(&[&line_of_plates(1, ""), &EMPTY_LINE.repeat(8)]);
    let views = [ReadingView::Pages, ReadingView::Scroll];
    close_on_each_page_that_starts_with_a_text(&row.repeat(5), &views);
}

#[test]
fn a_text_beside_a_cell_of_two_rows_opens_again_at_its_page() {
    let first = format!("{}{}", TEXT.repeat(4), line_of_plates(1, ""));
    let second = format!("{}{}", EMPTY_LINE.repeat(40), TEXT.repeat(4));
    let table = format!(
        "<table><tr><td rowspan=\"2\">{first}</td><td>{second}</td></tr>\
         <tr><td>{}</td></tr></table>",
        TEXT.repeat(9)
    );
    close_on_each_page_that_starts_with_a_text(&table, &[]);
}

#[test]
fn a_text_beside_empty_lines_shows_in_each_window() {
    let row = row(&[&EMPTY_LINE.repeat(30), &TEXT.repeat(15)]);
    close_on_each_page_that_starts_with_a_text(&row, &[ReadingView::Pages]);
}

fn close_on_each_page_that_starts_with_a_picture(blocks: &[String]) {
    let chapter = book_of(blocks);
    let pictures = |reader: &Reader| {
        let is_picture = |item: &&Item| item.bottom > item.top;
        let pictures = reader.items.iter().filter(is_picture).copied();
        pictures.enumerate().collect::<Vec<_>>()
    };
    let mut stops = 0;
    for shape in Shape::all(ReadingView::Pages) {
        let mut reader = Reader::open(&chapter, chapter.book.clone(), shape);
        while !reader.model.at_last_spread() {
            let row: Vec<Item> = reader.items_at_top().copied().collect();
            let has_text = row.iter().any(|item| matches!(item.what, Top::Text(_)));
            let is_picture = |item: &&Item| !has_text && item.bottom > item.top;
            let top = row.iter().find(is_picture);
            let is_top = |item: &Item| top.is_some_and(|top| item.what == top.what);
            let picture = pictures(&reader).iter().position(|(_, item)| is_top(item));
            let mut again = reader.close_and_open_first_pages();
            reader.go(Direction::Forward);
            let Some(picture) = picture else {
                continue;
            };
            stops += 1;
            for other in Shape::all(ReadingView::Pages).skip(stops % 3).step_by(3) {
                again.show_in(other);
                let first = again.model.place.spread.page;
                let spread = first..first + other.geometry().pages;
                let page = pictures(&again)[picture].1.page;
                assert!(
                    spread.contains(&page),
                    "{picture} of {shape:?} in {other:?}"
                );
            }
        }
    }
    assert!(stops > 4, "a precondition: {stops} pages");
}

/// A narrow page breaks a paragraph of blanks into more lines.
#[test]
fn a_picture_after_paragraphs_of_blanks_shows_in_each_window() {
    let blanks = format!("<p>{}</p>", "&#160; ".repeat(70)).repeat(6);
    let blocks = [TEXT.repeat(2), blanks, PLATE.repeat(6), TEXT.repeat(9)];
    close_on_each_page_that_starts_with_a_picture(&blocks);
}

/// The width of the window tells if the small pictures are in the line of the text.
#[test]
fn a_picture_after_small_pictures_in_the_line_of_a_text_shows_in_each_window() {
    let small = "<img src=\"../images/plate.jpg\" alt=\"\" style=\"width:1em;height:1em\"/>";
    let line = format!("<p>The end. {}</p>", small.repeat(9));
    let blocks = [TEXT.repeat(2), line, PLATE.repeat(6), TEXT.repeat(9)];
    close_on_each_page_that_starts_with_a_picture(&blocks);
}

#[test]
fn a_picture_at_the_end_of_a_text_shows_in_each_window() {
    let small = "<img src=\"../images/plate.jpg\" alt=\"\" style=\"width:6em;height:1em\"/>";
    let line = |words: usize| format!("<p>{} {small}</p>", "lantern ".repeat(words));
    let lines: String = (0..45).map(|index| line(3 + index % 7)).collect();
    close_on_each_page_that_starts_with_a_picture(&[TEXT.repeat(2), lines, TEXT.repeat(9)]);
}

#[test]
fn a_picture_after_a_row_that_ends_with_empty_lines_shows_in_each_window() {
    let row = row(&[&EMPTY_LINE.repeat(40), TEXT]);
    let blocks = [TEXT.repeat(2), row, PLATE.repeat(6), TEXT.repeat(9)];
    close_on_each_page_that_starts_with_a_picture(&blocks);
}

/// Each line has one height. The width of the window moves the pictures past other empty lines.
#[test]
fn a_picture_beside_an_empty_line_shows_in_each_window() {
    let small = "<img src=\"../images/plate.jpg\" alt=\"\" style=\"width:1em;height:0.5em\"/>";
    let pictures = format!("<p>&#160;{small}</p>").repeat(30);
    let row = row(&[
        &EMPTY_LINE.repeat(55),
        &[&TEXT.repeat(9), &*pictures].concat(),
    ]);
    close_on_each_page_that_starts_with_a_picture(&[row, TEXT.repeat(9)]);
}

/// The app has only the first pages of the chapter, and none of the text of the jump.
#[test]
fn a_book_closed_after_a_jump_from_rules_and_a_picture_opens_at_the_text() {
    let group = [RULE.repeat(20), PLATE.to_owned(), RULE.repeat(60)].concat();
    let chapter = book_of(&[TEXT.to_owned(), group, TEXT.repeat(30)]);
    let offset = 60 * 20;
    let mut stops = 0;
    for shape in Shape::all(ReadingView::Pages) {
        for turns in 1..6 {
            let mut reader = Reader::open(&chapter, chapter.book.clone(), shape);
            (0..turns).for_each(|_| reader.go(Direction::Forward));
            if !matches!(reader.top(), Some(Top::Block(_))) {
                break;
            }
            stops += 1;
            reader.go_to(Spot::text(0, offset));
            let again = reader.close_and_open_first_pages();
            let page = again.model.place.spread.page;
            assert_eq!(page, reader.model.place.spread.page, "{turns} {shape:?}");
        }
    }
    assert!(stops > 6, "a precondition: {stops} pages");
}

#[test]
fn a_bookmark_of_a_text_beside_more_empty_lines_shows_only_on_its_page() {
    let row = row(&[&EMPTY_LINE.repeat(60), TEXT]);
    let chapter = book_of(&[row, TEXT.repeat(30)]);
    for shape in Shape::all(ReadingView::Pages) {
        let mut reader = Reader::open(&chapter, chapter.book.clone(), shape);
        reader.lay_out_whole();
        let id = reader.bookmark();
        assert_eq!(reader.model.shown_bookmarks(), [id], "{shape:?}");
        reader.go(Direction::Forward);
        assert!(reader.model.shown_bookmarks().is_empty(), "{shape:?}");
    }
}

#[test]
fn a_jump_to_a_text_beside_more_empty_lines_shows_the_text() {
    let row = row(&[&EMPTY_LINE.repeat(40), TEXT]);
    let chapter = book_of(&[row, TEXT.repeat(30)]);
    let views = [ReadingView::Pages, ReadingView::Scroll];
    for shape in views.into_iter().flat_map(Shape::all) {
        for offset in [1, 5, 50] {
            let mut reader = Reader::open(&chapter, chapter.book.clone(), shape);
            reader.go_to(Spot::text(0, offset));
            let text = Some(Top::Text(offset));
            assert!(reader.shows(text), "{offset} in {shape:?}");
        }
    }
}

#[test]
fn a_view_that_cuts_a_line_of_a_text_with_a_picture_at_its_start_opens_again_at_the_next_line() {
    let image = "<img src=\"../images/plate.jpg\" alt=\"\" style=\"width:1em;height:1em\"/>";
    let line = format!("<p>The first line.<br/>{image} the second line.<br/>The third line.</p>");
    let chapter = book_of(&[TEXT.repeat(9), line, TEXT.repeat(30)]);
    let mut reader = close_above_a_text(&chapter, 9 * 60, 0.0);
    let line_height = reader.shape.text_size * 1.5;
    reader.model.scroll_by(line_height * 1.4);
    reader.frame();
    let is_third = |line: &&Line| line.fragments.iter().any(|f| f.text.trim() == "third");
    let layout = &reader.model.pages.layouts[&0];
    let mut lines = layout.pages.iter().flat_map(|page| &page.lines);
    let third = lines.find(is_third).expect("the line").fragments[0].start;
    assert_eq!(reader.model.place_to_show(), Some(Spot::text(0, third)));
}

fn beside_empty_lines() -> Chapter {
    let row = row(&[&TEXT.repeat(40), &EMPTY_LINE.repeat(45)]);
    book_of(&[TEXT.repeat(2), row, TEXT.repeat(30)])
}

#[test]
fn a_page_of_a_text_beside_empty_lines_keeps_the_offset_of_the_text() {
    let chapter = beside_empty_lines();
    for shape in Shape::all(ReadingView::Pages) {
        let mut reader = Reader::open(&chapter, chapter.book.clone(), shape);
        reader.go(Direction::Forward);
        let place = reader.model.place_to_show().expect("a place");
        assert!((120..120 + 40 * 60).contains(&place.offset), "{place:?}");
        assert_eq!(place.block, 0, "{shape:?}");
    }
}

#[test]
fn a_view_of_a_text_beside_empty_lines_keeps_the_offset_of_the_text() {
    let chapter = beside_empty_lines();
    let mut reader = close_above_a_text(&chapter, 120, 0.0);
    let mut texts = 0;
    for _ in 0..9 {
        reader.model.scroll_by(33.0);
        reader.frame();
        let top = reader.top_item().expect("a line");
        let mut row = reader.items.iter();
        let text = row.find_map(|item| match item.what {
            Top::Text(start) if (item.page, item.top) == (top.page, top.top) => Some(start),
            _ => None,
        });
        if let Some(text) = text {
            texts += 1;
            assert_eq!(reader.model.place_to_show(), Some(Spot::text(0, text)));
        }
    }
    assert!(texts > 1, "a precondition");
}
