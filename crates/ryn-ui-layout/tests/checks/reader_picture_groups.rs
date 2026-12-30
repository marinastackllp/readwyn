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
    ChapterLayout, FragmentFont, Line, Measure, Need, PlacedImage, Spacing,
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

fn items(layout: &ChapterLayout) -> Vec<Item> {
    let mut blocks = 0;
    let mut items = Vec::new();
    for (page, shown) in layout.pages.iter().enumerate() {
        let line_of = |image: &PlacedImage| {
            let mut lines = shown.lines.iter().filter(|_| image.in_line);
            lines.find(|line| (line.top..line.top + line.height).contains(&image.rect.y))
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
        };
        reader.show_in(shape);
        reader
    }

    fn close_and_open(&self) -> Self {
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
        if let Some(laid) = made.iter().find(|laid| laid.shape == self.shape) {
            self.model.pages.layouts.insert(0, laid.layout.clone());
            self.items = laid.items.clone();
            return;
        }
        self.model.lay_out(0, Need::All, None, &EqualLetters);
        let layout = self.model.pages.layouts[&0].clone();
        self.items = Rc::new(items(&layout));
        made.push(Laid {
            shape: self.shape,
            layout,
            items: self.items.clone(),
        });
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
            let to = self.model.turn_destination(direction, None);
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
            let is_cut = item.top < y && item.bottom > y + 0.5;
            item.page > place.page || item.page == place.page && (item.top >= y - 0.5 || is_cut)
        });
        below.next()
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
        let mut again = reader.close_and_open();
        expect(again.top() == top, "close and open");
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

fn of_rules_and_empty_lines() -> Vec<String> {
    blocks(&[
        (TEXT, 2),
        (RULE, 60),
        (TEXT, 2),
        (EMPTY_LINE, 60),
        (TEXT, 2),
    ])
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
fn each_page_of_a_book_opens_again_with_rules_and_empty_lines() {
    sweep(ReadingView::Pages, &of_rules_and_empty_lines());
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
fn each_view_of_a_column_opens_again_with_rules_and_empty_lines() {
    sweep(ReadingView::Scroll, &of_rules_and_empty_lines());
}

fn in_a_paragraph() -> Vec<String> {
    let image = "<img src=\"../images/plate.jpg\" alt=\"\"/>";
    let small = "<img src=\"../images/plate.jpg\" alt=\"\" style=\"width:10em\"/>";
    let words = "The lanterns go out one by one on the long road.";
    let of = |image: &str, count| format!("<p>{words} {} {words}</p>", image.repeat(count));
    vec![of(image, 6), of(small, 16), TEXT.repeat(4)]
}

#[test]
fn each_page_of_a_book_opens_again_with_pictures_in_a_paragraph() {
    sweep(ReadingView::Pages, &in_a_paragraph());
}

#[test]
fn each_view_of_a_column_opens_again_with_pictures_in_a_paragraph() {
    sweep(ReadingView::Scroll, &in_a_paragraph());
}

fn of_small_pictures_in_a_paragraph() -> Vec<String> {
    let image = "<img src=\"../images/plate.jpg\" alt=\"\" style=\"width:1.5em\"/>";
    let words = "One two three.";
    let paragraph = format!("<p>{words} {} {words}</p>", image.repeat(300));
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
