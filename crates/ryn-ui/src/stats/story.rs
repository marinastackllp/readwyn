//! Year in review (`YearReview*.dc.html`): a story of cards over the whole window: the title at the
//! top, the close button, one card (`CARD_W` by `CARD_H`) between a previous and a next button, the
//! keys under it, and a bar with one segment for each card. The story plays by itself with music;
//! the arrow keys, a click on a card, and the turn buttons move; Space and P pause it; a press on
//! the card holds it; Escape closes. The last card copies the summary as a PNG, or saves it through
//! the save panel.

use std::time::Instant;

use gpui::{Hsla, KeyDownEvent};
use ryn_api::{ReviewBook, ReviewCard};
use ryn_view::stats::{
    self as view, CaptionedBook, CardText, CardVisual, Framing, LineLook, STREAK_ROW, ShelfPhase,
    StoryCard,
};

use crate::card_image::CardWords;
use crate::stats::music::StoryMusic;
use crate::window::prelude::*;

/// The time between two ticks of the clock of the story: the bar moves 20 times a second.
const TICK: Duration = Duration::from_millis(50);
/// The controls over the card (`.ctl`): 28 px buttons, 45 px from the top of the card and
/// 26 px from its right edge, so that their icons line up with the words of the card.
const CONTROL: f32 = 28.;
const CONTROLS_TOP: f32 = 45.;
const CONTROLS_RIGHT: f32 = 26.;
/// The room that the kicker leaves at its right for the controls (`.yc .kick`).
const KICKER_ROOM: f32 = 64.;
/// The music pill: 28 px high, closed on its bars, open on the bars, the song, and the
/// button of mute.
const PILL_CLOSED: f32 = PILL_PAD_LEFT + PILL_BARS_W + PILL_PAD_LEFT;
const PILL_OPEN_MAX: f32 = 280.;
const PILL_PAD_LEFT: f32 = 10.;
const PILL_PAD_RIGHT: f32 = 3.;
const PILL_GAP: f32 = 8.;
const PILL_BARS_W: f32 = 16.;
const PILL_MUTE: f32 = 22.;
/// The song in the open pill: the title, a dot, and the artist.
const SONG_SIZE: f32 = 12.5;
const SONG_DOT: f32 = 3.;
const SONG_DOT_GAP: f32 = 6.;
const SONG_DOT_ROOM: f32 = SONG_DOT_GAP + SONG_DOT + SONG_DOT_GAP;
/// The time of the opening and of the closing of the pill, eased in and out
/// (`ryn_view::reader::turn::ease`).
const PILL_TIME: Duration = Duration::from_millis(250);
/// The covers of the shelf: 96 px wide, 12 px apart.
const SHELF_COVER_W: f32 = 96.;
const SHELF_GAP: f32 = 12.;

/// The state of the story that only the desktop needs: its clock, the press on the card, and its
/// music.
#[derive(Default)]
pub(crate) struct StoryDesk {
    /// The clock: a tick every [`TICK`] while the story shows.
    clock: Option<Task<()>>,
    /// The time of the last tick.
    ticked: Option<Instant>,
    /// The time when the pointer pressed on the card.
    pressed: Option<Instant>,
    music: Option<StoryMusic>,
    /// The pointer is on the music pill.
    pill_hovered: bool,
    /// How open the pill is, from 0 (closed) to 1 (open).
    pill_open: f32,
    /// The time that the music played: the bars of the pill move with it.
    music_time: Duration,
}

/// What a move of the story changed on screen (`LibraryWindow::advance_story`).
struct StoryMotion {
    /// The story needs a new frame.
    redraw: bool,
    /// The story needs each frame of the display: the pill opens or closes, or the shelf
    /// plays. 20 ticks a second ([`TICK`]) move them in visible jumps.
    frames: bool,
}

/// The card (`.yc`): 420 by 640, radius 20.
const CARD_W: f32 = 420.;
const CARD_H: f32 = 640.;
const CARD_TOP: f32 = 22.;
const CARD_X: f32 = 32.;
const CARD_BOTTOM: f32 = 30.;
const INNER: f32 = CARD_W - 2. * CARD_X;
/// The gap between the toolbar and the card (`.stage`, `margin-top: 8px`).
const STAGE_TOP: f32 = 8.;
/// The room under the card: 18 px, the buttons of the image (32 px), 18 px, the line of keys
/// (16 px), and 16 px to the edge of the window.
const BELOW_CARD: f32 = 18. + 32. + 18. + 16. + 16.;
/// The lowest card. A window too low for it scrolls the story.
const CARD_MIN_H: f32 = 480.;

/// The height of the card in a window `window_h` high: 640 px, or less in a low window,
/// so that the buttons of the image and the line of keys stay inside it
/// (`YearReviewSummaryLow.dc.html`). A card whose words need more grows, and the story
/// scrolls.
fn card_height(window_h: f32) -> f32 {
    (window_h - TOOLBAR_HEIGHT - STAGE_TOP - BELOW_CARD).clamp(CARD_MIN_H, CARD_H)
}

#[derive(Clone, Copy)]
struct Look {
    fill: u32,
    ink: u32,
    strong: u32,
    soft: Hsla,
    on_accent: bool,
}

fn look(t: &Theme, on_accent: bool) -> Look {
    let colors = &t.colors;
    if on_accent {
        Look {
            fill: colors.accent,
            ink: colors.on_accent,
            strong: colors.on_accent,
            soft: c(colors.on_accent).opacity(0.85),
            on_accent,
        }
    } else {
        Look {
            fill: colors.panel,
            ink: colors.ink,
            strong: colors.accent_ink,
            soft: c(colors.ink_2),
            on_accent,
        }
    }
}

fn book_cover(t: &Theme, book: &ReviewBook, width: f32) -> Div {
    let author = book.authors.first().cloned().unwrap_or_default();
    div()
        .relative()
        .flex_none()
        .child(ui::scaled_cover(t, book.cover.as_ref(), width))
        .when(book.cover.is_none(), |d| {
            d.child(ui::blank_cover_words(t, width, &book.title, &author))
        })
}

/// A caption (`.cap`): a bold line and a small line.
fn caption(look: Look, title: &str, line: String) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .min_w_0()
        .child(
            div()
                .text_size(px(15.))
                .line_height(px(21.))
                .font_weight(FontWeight(600.))
                .child(title.to_owned()),
        )
        .child(
            div()
                .text_size(px(12.5))
                .line_height(px(17.))
                .text_color(if look.on_accent {
                    c(look.ink).opacity(0.8)
                } else {
                    look.soft
                })
                .child(line),
        )
}

fn covers_row(t: &Theme, books: &[ReviewBook], width: f32, gap: f32) -> Div {
    div()
        .flex()
        .items_end()
        .gap(px(gap))
        .children(books.iter().map(|b| book_cover(t, b, width)))
}

/// The four bars of the music pill, 12 px high. While the music plays, each moves up and
/// down at its own speed with `music_time`. Muted or paused, they are flat.
fn pill_bars(ink: Hsla, sounds: bool, music_time: Duration) -> Div {
    let t = music_time.as_secs_f32();
    let speeds = [5.1_f32, 6.7, 4.3, 7.9];
    let phases = [0.0_f32, 1.9, 3.4, 0.8];
    div()
        .flex()
        .flex_none()
        .items_end()
        .gap(px(2.))
        .w(px(PILL_BARS_W))
        .h(px(12.))
        .a11y_hidden()
        .children((0..4).map(|i| {
            let height = if sounds {
                3. + 9. * (0.5 + 0.5 * (t * speeds[i] + phases[i]).sin())
            } else {
                3.
            };
            div().w(px(3.)).h(px(height)).rounded(px(1.)).bg(ink)
        }))
}

/// The mark at the left of the music pill (the owner, 2026-12-07, option "A"): the bars, or,
/// with the music muted, the icon of the sound off in their place. As the pill opens
/// (`open`, 0 to 1), the icon fades into the flat bars: the open pill shows the icon only on
/// its button "Turn on the music".
fn pill_mark(ink: Hsla, sounds: bool, muted: bool, open: f32, music_time: Duration) -> Div {
    let bars = pill_bars(ink, sounds, music_time);
    if !muted {
        return bars;
    }
    div()
        .relative()
        .flex_none()
        .w(px(PILL_BARS_W))
        .h(px(PILL_BARS_W))
        .flex()
        .items_center()
        .a11y_hidden()
        .child(bars.opacity(open))
        .child(
            div()
                .debug_selector(|| "story-pill-muted".into())
                .absolute()
                .top_0()
                .left_0()
                .child(icon(Icon::SoundOff, PILL_BARS_W, ink.opacity(1. - open))),
        )
}

/// The size and the line of the quote of "Words that stayed with you": smaller as it grows,
/// so that a long quote stays on the card.
fn quote_size(quote: &str) -> (f32, f32) {
    match quote.chars().count() {
        0..=120 => (28., 38.),
        121..=200 => (24., 34.),
        _ => (20., 30.),
    }
}

/// One line of a framing card or of the card of the shelf, with its look and its alpha.
fn framing_line(t: &Theme, lk: Look, text: String, line: LineLook, alpha: f32, size: f32) -> Div {
    let d = div().opacity(alpha).child(text);
    match line {
        LineLook::Headline => d
            .font_family(crate::theme::HEADLINE_FACE)
            .font_weight(FontWeight(500.))
            .text_size(px(size))
            .line_height(px((size * 1.24).round())),
        // A language of a script without italic letters keeps the line upright: its
        // colour marks it (`ryn_text::writes_italics`).
        LineLook::Emphasis => d
            .font_family(crate::theme::HEADLINE_FACE)
            .font_weight(FontWeight(500.))
            .when(ryn_text::writes_italics(ryn_text::language()), |d| {
                d.italic()
            })
            .text_size(px(size))
            .line_height(px((size * 1.24).round()))
            .text_color(if lk.on_accent {
                c(lk.ink).opacity(0.9)
            } else {
                c(t.colors.accent_ink)
            }),
        LineLook::Soft => d
            .mt(px(6.))
            .text_size(px(16.))
            .line_height(px(24.))
            .text_color(lk.soft),
    }
}

/// The words of a framing card in the middle of the card: each line fades in after the one
/// before (`view::line_alpha`).
fn framing_body(
    t: &Theme,
    lk: Look,
    framing: Framing,
    shown: Duration,
    less_motion: bool,
    window: &Window,
) -> Div {
    let size = if view::framing_stacked(framing) {
        32.
    } else {
        34.
    };
    let size = headline_size(window, &view::framing_lines(framing), size);
    div()
        .debug_selector(|| "story-framing".into())
        // The card says its words as one text (`view::story_card_spoken`).
        .a11y_hidden()
        .flex_1()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(10.))
        .children(
            view::framing_lines(framing)
                .into_iter()
                .enumerate()
                .map(|(i, line)| {
                    let alpha = view::line_alpha(i, shown, less_motion);
                    framing_line(t, lk, line.text, line.look, alpha, size)
                        .debug_selector(move || format!("story-framing-line-{i}"))
                }),
        )
}

/// The size of the headline of a framing card: `size`, or smaller until the widest word
/// of its lines fits the card. A translation can have a word wider than the card at
/// `size` (Tamil "சந்தித்திருக்கிறீர்கள்"), and the line would break inside the word.
fn headline_size(window: &Window, lines: &[view::FramingLine], size: f32) -> f32 {
    let widest = lines
        .iter()
        .filter(|line| line.look != LineLook::Soft)
        .map(|line| {
            ui::widest_word_width(window, &line.text, crate::theme::HEADLINE_FACE, size, 500.)
        })
        .fold(0., f32::max);
    if widest <= INNER {
        size
    } else {
        // Half pixels down, so that the word fits after the rounding of its width.
        ((size * INNER / widest) * 2.).floor() / 2.
    }
}

/// Two lines in the middle of the card: the words of the breather or of the end of the
/// shelf.
fn shelf_words(t: &Theme, lk: Look, lines: [String; 2], alpha: [f32; 2]) -> Div {
    let [first, second] = lines;
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(framing_line(
            t,
            lk,
            first,
            LineLook::Headline,
            alpha[0],
            34.,
        ))
        .child(framing_line(
            t,
            lk,
            second,
            LineLook::Emphasis,
            alpha[1],
            34.,
        ))
}

/// The card of the shelf at `shown`: the breather over the faint covers of the year, the
/// row of covers that glides back from December to January, and the last words.
fn shelf_body(
    t: &Theme,
    lk: Look,
    shelf: &[ryn_api::ShelfMonth],
    shown: Duration,
    less_motion: bool,
) -> Div {
    let (breath, end) = view::shelf_lines(shelf);
    let books = view::shelf_books(shelf);
    let room = div()
        .debug_selector(|| "story-shelf".into())
        // The card says its words as one text (`view::story_card_spoken`).
        .a11y_hidden()
        .flex_1()
        .relative()
        .flex()
        .flex_col()
        .justify_center();
    match view::shelf_phase(shelf, shown, less_motion) {
        ShelfPhase::Breath { lines, covers } => {
            // The covers of the year, faint, behind the words: a grid of small covers.
            let faint = div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .flex_wrap()
                .content_center()
                .justify_center()
                .gap(px(8.))
                .opacity(0.16 * covers)
                .children(books.iter().take(24).map(|b| book_cover(t, b.book, 48.)));
            room.child(faint)
                .child(shelf_words(t, lk, breath, lines).relative())
        }
        ShelfPhase::Glide { progress, alpha } => {
            let step = SHELF_COVER_W + SHELF_GAP;
            let cover_h = (SHELF_COVER_W * 1.5).round();
            let (shown_books, offset): (Vec<(usize, &view::ShelfBook)>, f32) = if less_motion {
                // One month at a time, in the middle of the card.
                let month = view::shelf_month_shown(shelf, progress);
                let list: Vec<_> = books.iter().filter(|b| b.month == month).collect();
                let width = list.len() as f32 * step - SHELF_GAP;
                (list.into_iter().enumerate().collect(), (INNER - width) / 2.)
            } else {
                // From the latest cover at the left edge to the first cover in the middle.
                let n = books.len().max(1) as f32;
                let start = -(n - 1.) * step;
                let stop = (INNER - SHELF_COVER_W) / 2.;
                (
                    books.iter().enumerate().collect(),
                    start + (stop - start) * progress,
                )
            };
            let x_of = |i: usize| offset + i as f32 * step;
            let mut row = div()
                .relative()
                .w_full()
                .h(px(cover_h + 44.))
                .opacity(alpha);
            for (k, &(i, b)) in shown_books.iter().enumerate() {
                let x = x_of(i);
                if x > INNER + CARD_X || x + SHELF_COVER_W < -CARD_X {
                    continue;
                }
                row = row.child(
                    book_cover(t, b.book, SHELF_COVER_W)
                        .absolute()
                        .left(px(x))
                        .top_0(),
                );
                // The faint line under the books of one month, from its first book to its
                // last, and the name under its last book.
                let next_same = shown_books
                    .get(k + 1)
                    .is_some_and(|(_, n)| n.month == b.month);
                let width = if next_same { step } else { SHELF_COVER_W };
                row = row.child(
                    div()
                        .absolute()
                        .left(px(x))
                        .top(px(cover_h + 10.))
                        .w(px(width))
                        .h(px(1.))
                        .bg(c(lk.ink).opacity(0.35)),
                );
                if let Some(label) = &b.label {
                    row = row.child(
                        div()
                            .absolute()
                            .left(px(x))
                            .top(px(cover_h + 18.))
                            .whitespace_nowrap()
                            .text_size(px(13.))
                            .line_height(px(18.))
                            .font_weight(FontWeight(600.))
                            .child(label.clone()),
                    );
                }
            }
            room.child(row)
        }
        ShelfPhase::End { lines } => room.child(shelf_words(t, lk, end, lines)),
    }
}

/// The gap over the covers of the summary card (`.fill`, empty when the room is full).
const COVERS_GAP: f32 = 14.;

/// The covers of the summary card: the grid of `view::summary_grid`, centred on the card, and
/// centred between the figures and the mark.
///
/// With six figures of one line and a headline of one line, the room is 222 px on a card of
/// 640 px and 62 px on the card of 480 px; a figure on two lines takes 28 px of it.
/// `ROOM_640` and `ROOM_480` of `crates/ryn-view/src/stats/card_summary_grid_tests.rs` copy
/// these values: change them with the layout.
fn summary_covers(t: &Theme, covers: &[ReviewBook]) -> impl IntoElement {
    grid_covers(
        t,
        covers.to_vec(),
        view::summary_grid,
        GridPlace::Middle,
        "story-summary-covers",
    )
}

/// The covers of the card of the top author or of the highest rated books: the grid of
/// `view::card_grid`, at the left of the card and at the bottom of its room
/// (`docs/information/reader.md`, "Cards of year in review").
fn card_grid_covers(t: &Theme, covers: Vec<ReviewBook>) -> impl IntoElement {
    grid_covers(
        t,
        covers,
        view::card_grid,
        GridPlace::Bottom,
        "story-grid-covers",
    )
}

/// The place of a grid of covers in the free room of its card.
#[derive(Clone, Copy)]
enum GridPlace {
    /// At the bottom of the room, [`COVERS_GAP`] under the words.
    Bottom,
    /// In the middle of the room: the space over the grid is the space under it.
    Middle,
}

/// The covers of a grid in the free room of the card. `grid` places `covers` in the width
/// of the room and its height less [`COVERS_GAP`], and `place` gives the place of the grid
/// in the room: the size of the covers does not change with the place. The room is known
/// only after the layout, so the grid lays out its covers in the prepaint of a canvas, as a
/// list lays out its items. A card too low for the smallest covers gives them the gap over
/// them.
fn grid_covers(
    t: &Theme,
    covers: Vec<ReviewBook>,
    grid: fn(usize, f32, f32) -> view::CoverGrid,
    place: GridPlace,
    selector: &'static str,
) -> impl IntoElement {
    let t = *t;
    gpui::canvas(
        move |bounds, window, cx| {
            let grid = grid(
                covers.len(),
                f32::from(bounds.size.width),
                (f32::from(bounds.size.height) - COVERS_GAP).max(0.),
            );
            let mut element = div()
                .debug_selector(move || selector.into())
                .a11y_hidden()
                .relative()
                .w(px(grid.width()))
                .h(px(grid.height()))
                .children(covers.iter().take(grid.count).enumerate().map(|(i, book)| {
                    let (x, y) = grid.place(i);
                    // A cover without a picture shows its title, if it is readable at
                    // the size of the grid (`CoverGrid::title`).
                    let title = if book.cover.is_none() {
                        let widest =
                            ui::widest_title_word(window, &book.title, view::GRID_TITLE_MAX);
                        grid.title(widest)
                    } else {
                        None
                    };
                    grid_cover(&t, book, grid.cover_w, title)
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                }))
                .into_any_element();
            let size = gpui::size(px(grid.width()), px(grid.height()));
            element.layout_as_root(size.map(gpui::AvailableSpace::Definite), window, cx);
            let top = match place {
                GridPlace::Bottom => bounds.bottom() - size.height,
                // The gap of the card over the room and the gap under it are both 14 px,
                // so the middle of the room is the middle between the figures and the mark.
                GridPlace::Middle => bounds.top() + (bounds.size.height - size.height) / 2.,
            };
            let origin = gpui::point(bounds.left() + px(grid.left), top);
            element.prepaint_at(origin, window, cx);
            element
        },
        |_, mut element, window, cx| element.paint(window, cx),
    )
    .w_full()
    .flex_1()
    .min_h(px(COVERS_GAP))
}

/// A cover of the grid of the summary (`.cover.blank.mini`): without a picture, its title
/// only, never broken inside a word, and no title if it is not readable.
fn grid_cover(t: &Theme, book: &ReviewBook, width: f32, title: Option<view::GridTitle>) -> Div {
    div()
        .relative()
        .flex_none()
        .child(ui::scaled_cover(t, book.cover.as_ref(), width))
        .when_some(title, |d, title| {
            d.child(
                div()
                    .absolute()
                    .inset_0()
                    .p(px(title.padding))
                    .overflow_hidden()
                    .font_family(crate::theme::BOOK_FACE)
                    .font_weight(FontWeight(500.))
                    .text_size(px(title.size))
                    .line_height(px(title.line_height))
                    .text_color(c(t.colors.ink))
                    .line_clamp(title.lines)
                    .child(book.title.clone()),
            )
        })
}

/// Mini bars (`.mini`): the peak in the accent, the others at 30 %.
/// Bars of `values`: the bar `peak` in full `colour`, the others faint.
fn mini(colour: Hsla, values: &[u64], height: f32, gap: f32, peak: usize, floor: f32) -> Div {
    let top = values.iter().copied().max().unwrap_or(1).max(1) as f32;
    let accent = colour;
    div()
        .flex()
        .items_end()
        .gap(px(gap))
        .h(px(height))
        .children(values.iter().enumerate().map(|(i, v)| {
            let share = (*v as f32 / top).max(floor);
            div()
                .flex_1()
                .flex_basis(px(0.))
                .h(px((share * height).round()))
                .rounded_t(px(3.))
                .bg(if i == peak {
                    accent
                } else {
                    accent.opacity(0.3)
                })
        }))
}

/// The toasts of the image of the card.
const CARD_WORDS: CardWords = CardWords {
    copied: || ryn_text::text!("stats-story-copied-the-image"),
    not_copied: || ryn_text::text!("stats-story-not-copied"),
    saved: || ryn_text::text!("stats-story-saved-the-image"),
    not_saved: |reason| ryn_text::text!("stats-story-not-saved", reason = reason),
};

impl LibraryWindow {
    /// Opens the story of `year` of the current library.
    pub fn open_story(&mut self, year: i32, cx: &mut Context<Self>) {
        let library = self.state.library.current.clone();
        let Some(request) = self.state.stats.begin_story(year, library.as_ref()) else {
            return;
        };
        self.focus.focus_story = true;
        self.start_story_clock(cx);
        if self.state.stats.story_closes_card(year) {
            self.close_review_card(cx);
        }
        self.call(
            None,
            cx,
            {
                let request = request.clone();
                move |backend| ryn_view::stats::actions::open_story(backend, &request)
            },
            move |view, review, cx| {
                view.state.stats.apply_story(review, &request);
                cx.notify();
            },
        );
        cx.notify();
    }

    /// Closes the story without a control to give the focus back to. Over the library, the
    /// search takes the focus in the frame of the close: the card that opened the story
    /// goes with it, and with the focus on the window for a frame, Orca says the name of
    /// the screen and no control.
    pub fn close_story(&mut self, cx: &mut Context<Self>) {
        self.end_story();
        if self.state.screen == Screen::Library && !self.state.shows_welcome() {
            self.desk.focus_search = true;
        } else {
            self.focus.focus_window = true;
        }
        cx.notify();
    }

    /// Closes the story with Escape or its close button. The focus goes back to the button
    /// of its year on Stats (`back`), not to the window. A story that the card of
    /// the library opened has no such button: the window takes the focus.
    fn close_story_to(&mut self, back: &FocusHandle, window: &mut Window, cx: &mut Context<Self>) {
        let year = self.state.stats.story.as_ref().map(|s| s.year);
        let button = self.state.screen == Screen::Stats
            && self.state.stats.stats.as_ref().is_some_and(|s| {
                view::sections(s).years && year.is_some_and(|y| s.review_years.contains(&y))
            });
        if !button {
            self.close_story(cx);
            return;
        }
        self.end_story();
        window.focus(back);
        cx.notify();
    }

    /// The story goes: its clock stops, its music fades out, and the device closes.
    fn end_story(&mut self) {
        self.state.stats.story = None;
        self.desk.story = StoryDesk::default();
    }

    /// Starts the clock and the music of a story that opens.
    fn start_story_clock(&mut self, cx: &mut Context<Self>) {
        let clock = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                match this.update(cx, |view, cx| view.tick_story(cx)) {
                    Ok(true) => {}
                    _ => break,
                }
            }
        });
        self.desk.story = StoryDesk {
            clock: Some(clock),
            ticked: Some(cx.background_executor().now()),
            pressed: None,
            music: StoryMusic::start(),
            ..StoryDesk::default()
        };
    }

    /// Opens the music pill at once, as if the pointer were on it: the capture
    /// `story-1-music-open` draws it open.
    pub fn open_story_pill(&mut self) {
        self.desk.story.pill_hovered = true;
        self.desk.story.pill_open = 1.0;
    }

    /// Stops the clock of the story: the captures draw a card at a set time
    /// (`StoryPlay::shown`) with the controls of a story that plays.
    pub fn stop_story_clock(&mut self) {
        self.desk.story.clock = None;
    }

    /// One tick of the clock: the story moves by the time since the last tick, and the
    /// music follows the story. False once no story shows: the clock ends.
    fn tick_story(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(motion) = self.advance_story(cx) else {
            return false;
        };
        if motion.redraw {
            cx.notify();
        }
        true
    }

    /// The story, its music, and the pill move by the time since the last move: on a tick
    /// of the clock, and on each frame while a motion needs the frames. `None` once no story
    /// shows.
    fn advance_story(&mut self, cx: &mut Context<Self>) -> Option<StoryMotion> {
        // The clock of the executor: the tests move it (`advance_clock`).
        let now = cx.background_executor().now();
        let elapsed = self
            .desk
            .story
            .ticked
            .replace(now)
            .map_or(Duration::ZERO, |then| now.saturating_duration_since(then));
        let story = self.state.stats.story.as_mut()?;
        let runs = story.runs();
        story.advance(elapsed);
        let shelf = matches!(story.card(), Some(StoryCard::Shelf(_)));
        let music = story.music(theme::appearance(cx).story_muted);
        if let Some(player) = &self.desk.story.music {
            player.set(music);
        }
        let less_motion = crate::a11y::less_motion(cx);
        let desk = &mut self.desk.story;
        // The bars of the pill move while the music plays, also on the last card.
        let bars = music == view::Music::Plays && !less_motion;
        if bars {
            desk.music_time = desk.music_time.saturating_add(elapsed);
        }
        let target = if desk.pill_hovered { 1.0 } else { 0.0 };
        let pill = desk.pill_open != target;
        if pill {
            let step = elapsed.as_secs_f32() / PILL_TIME.as_secs_f32();
            desk.pill_open = if less_motion {
                target
            } else if target > desk.pill_open {
                (desk.pill_open + step).min(target)
            } else {
                (desk.pill_open - step).max(target)
            };
        }
        Some(StoryMotion {
            redraw: runs || bars || pill,
            frames: (pill && !less_motion) || (runs && shelf && !less_motion),
        })
    }

    /// The pointer comes onto the music pill, or leaves it: the pill opens or closes. With
    /// less motion, at once.
    fn hover_story_pill(&mut self, hovered: bool, cx: &mut Context<Self>) {
        let desk = &mut self.desk.story;
        desk.pill_hovered = hovered;
        if crate::a11y::less_motion(cx) {
            desk.pill_open = if hovered { 1.0 } else { 0.0 };
        }
        cx.notify();
    }

    /// Play and pause, with the button, Space, or P.
    pub fn toggle_story_play(&mut self, cx: &mut Context<Self>) {
        if let Some(story) = self.state.stats.story.as_mut() {
            story.toggle_play();
        }
        cx.notify();
    }

    /// Mutes the music or turns it on, with the button or M. The app remembers the choice.
    pub fn toggle_story_music(&mut self, cx: &mut Context<Self>) {
        let appearance = theme::appearance(cx);
        self.set_appearance(
            Appearance {
                story_muted: !appearance.story_muted,
                ..appearance
            },
            cx,
        );
        cx.notify();
    }

    /// The pointer presses on the card: the story holds until it lets go.
    fn press_story(&mut self, cx: &mut Context<Self>) {
        if let Some(story) = self.state.stats.story.as_mut() {
            story.hold();
            self.desk.story.pressed = Some(cx.background_executor().now());
        }
        cx.notify();
    }

    /// The pointer lets the card go. A short press is a click: the next card shows
    /// (`clicked`). A long press only held the story.
    fn release_story(&mut self, clicked: bool, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let held_for = self
            .desk
            .story
            .pressed
            .take()
            .map_or(Duration::ZERO, |then| now.saturating_duration_since(then));
        let Some(story) = self.state.stats.story.as_mut() else {
            return;
        };
        if story.release(held_for) && clicked {
            self.turn_story(true, cx);
        }
        cx.notify();
    }

    pub fn turn_story(&mut self, forward: bool, cx: &mut Context<Self>) {
        if let Some(story) = self.state.stats.story.as_mut() {
            if forward {
                story.forward();
            } else {
                story.back();
            }
        }
        cx.notify();
    }

    /// Follows the day every [`REVIEW_CARD_CHECK`] ([`Self::follow_day`]), so that the card
    /// comes on 1 December and goes on 8 January while the window stays open. The backend
    /// decides the season from the clock of this Mac.
    pub(crate) fn watch_review_card(&self, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(REVIEW_CARD_CHECK).await;
                if this.update(cx, |view, cx| view.follow_day(cx)).is_err() {
                    break;
                }
            }
        })
    }

    /// The day can be another one than before: asks for the card of the library again, and
    /// counts Stats again if it shows the figures of another day. A count that fails, for
    /// example while the other device sleeps, says nothing: the next check counts again.
    pub(crate) fn follow_day(&mut self, cx: &mut Context<Self>) {
        self.load_review_card(cx);
        let now = ryn_api::Timestamp::now();
        if self.state.stats_reload().load && self.state.stats.is_of_another_day(now) {
            self.count_stats(false, cx);
        }
    }

    /// Loads the card of the current library. The answer for a library that is no longer
    /// current is dropped.
    pub(crate) fn load_review_card(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.state.library.current.clone() else {
            return;
        };
        self.call(
            None,
            cx,
            {
                let library = library.clone();
                move |backend| ryn_view::stats::actions::load_review_card(backend, &library)
            },
            move |view, card, cx| {
                if view.state.library.current.as_ref() == Some(&library) {
                    view.state.stats.apply_review_card(card);
                    cx.notify();
                }
            },
        );
    }

    pub fn close_review_card(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.state.library.current.clone() else {
            return;
        };
        let Some(year) = self.state.stats.close_card() else {
            return;
        };
        self.call(
            None,
            cx,
            move |backend| ryn_view::stats::actions::close_review_card(backend, &library, year),
            |_, (), _| {},
        );
        cx.notify();
    }

    /// The card "Your 2026 in books" over the library (`LibraryYearCard.dc.html`), in
    /// the season of year in review.
    pub(crate) fn render_review_card(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let colors = &t.colors;
        let card = self.state.stats.shown_card().cloned()?;
        let year = card.year;
        Some(
            div()
                .debug_selector(|| "review-card".into())
                .flex()
                .items_center()
                .gap(px(14.))
                .pt(px(12.))
                .pb(px(12.))
                .pl(px(16.))
                .pr(px(12.))
                .rounded(px(12.))
                .bg(c(colors.accent_wash))
                .child(
                    div()
                        .size(px(36.))
                        .flex_none()
                        .rounded(px(10.))
                        .bg(c(colors.accent))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(Icon::Gift, 18., c(colors.on_accent))),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .child(
                            div()
                                .font_weight(FontWeight(600.))
                                .text_color(c(colors.accent_ink))
                                .child(view::year_title(year)),
                        )
                        .child(ui::sm(t).child(view::card_line(&card))),
                )
                .child(div().flex_1())
                .child(
                    ui::button("review-card-open", Kind::Primary)
                        .label(ryn_text::text!("stats-story-see-your-year"))
                        .build(t)
                        // The button says that the story is of this year, and where the
                        // other years are: readers who look for a past year try many other
                        // places before Stats. It also names the key: the sidebar comes last
                        // in the Tab order, and readers take the status tabs for it.
                        .a11y(
                            gpui::A11y::new(gpui::Role::Button).description(ryn_text::text!(
                                "stats-story-see-your-year-spoken",
                                year = year,
                                back = crate::keys::label("⇧Tab").as_str()
                            )),
                        )
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.open_story(year, cx)
                        })),
                )
                .child(
                    ui::button("review-card-dismiss", Kind::Ghost)
                        .icon(Icon::Close)
                        .icon_px(14.)
                        .tooltip(ryn_text::text!("stats-story-not-now"))
                        .build(t)
                        .on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| this.close_review_card(cx)),
                        ),
                ),
        )
    }

    /// What the image of the summary card shows, in the colours and faces of the theme.
    /// None if no summary card shows.
    fn story_image(&self, cx: &mut Context<Self>) -> Option<crate::stats::review_image::Summary> {
        let story = self.state.stats.story.as_ref()?;
        let year = story.year;
        let card = story.image_card()?;
        let t = theme::active(cx);
        let text = view::card_text(year, card);
        let colors = &t.colors;
        Some(crate::stats::review_image::Summary {
            kicker: text.kicker,
            headline: text.headline,
            figures: view::summary_figures(card)
                .into_iter()
                .map(|(v, l)| (v, l.to_owned()))
                .collect(),
            covers: view::image_covers(card),
            panel: c(colors.panel),
            ink: c(colors.ink),
            ink_2: c(colors.ink_2),
            accent: c(colors.accent),
            accent_ink: c(colors.accent_ink),
            on_accent: c(colors.on_accent),
            cover_blank: c(colors.cover_blank),
            ui_face: t.text.body.family.to_owned(),
            headline_face: crate::theme::HEADLINE_FACE.to_owned(),
            figure_face: crate::theme::TITLE_FACE.to_owned(),
        })
    }

    /// "Copy image": the PNG of the summary card on the clipboard of the system.
    fn copy_story_image(&mut self, cx: &mut Context<Self>) {
        let Some(summary) = self.story_image(cx) else {
            return;
        };
        let paint = move || crate::stats::review_image::paint(&summary);
        self.copy_card(paint, CARD_WORDS, cx);
    }

    /// "Save as image…": the PNG of the summary card.
    fn save_story_image(&mut self, cx: &mut Context<Self>) {
        let Some(year) = self.state.stats.story.as_ref().map(|story| story.year) else {
            return;
        };
        let Some(summary) = self.story_image(cx) else {
            return;
        };
        let paint = move || crate::stats::review_image::paint(&summary);
        self.save_card(view::image_name(year), paint, CARD_WORDS, cx);
    }

    pub(crate) fn render_story(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = &t.colors;
        if std::mem::take(&mut self.focus.focus_story) {
            window.focus(&self.focus.story_focus);
        }
        // The pill and the shelf move on each frame of the display, not only on each tick.
        // A story without its clock (the captures) does not move.
        if self.desk.story.clock.is_some() && self.advance_story(cx).is_some_and(|m| m.frames) {
            window.request_animation_frame();
        }
        let story = self
            .state
            .stats
            .story
            .clone()
            .expect("`render` calls this only while a story shows");
        // The button of this year on Stats takes the focus back when the story closes.
        let handles = crate::stats::screen::stats_focus(window, cx);
        handles.update(cx, |f, _| f.story_year = Some(story.year));
        let back = handles.read(cx).year.clone();
        let back_close = back.clone();
        let body = &t.text.body;
        let last = story.is_last();
        let stage = self.story_stage(t, &story, window, cx);
        let below = story_below(t, stage, last, cx);
        let toast = self.render_toast(t, window, cx);
        div()
            .id("story")
            .debug_selector(|| "story".into())
            .a11y(
                gpui::A11y::labeled(gpui::Role::Dialog, view::year_title(story.year))
                    .description(ryn_text::text!("stats-story-keys-space-pauses-spoken")),
            )
            .track_focus(&self.focus.story_focus)
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                let plain = !event.keystroke.modifiers.modified();
                match event.keystroke.key.as_str() {
                    "right" | "down" => this.turn_story(true, cx),
                    "left" | "up" => this.turn_story(false, cx),
                    "escape" => this.close_story_to(&back, window, cx),
                    "space" | "p" if plain => this.toggle_story_play(cx),
                    "m" if plain => this.toggle_story_music(cx),
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .bg(c(colors.well))
            .text_color(c(colors.ink))
            .font_family(body.family)
            .text_size(px(body.size))
            .line_height(px(body.line_height))
            .on_mouse_down(MouseButton::Left, |event: &MouseDownEvent, window, _| {
                if is_title_bar_double_click(f32::from(event.position.y), event.click_count) {
                    window.titlebar_double_click();
                }
            })
            .child(story_toolbar(t, story.year, back_close, cx))
            .child(below)
            .children(toast)
            // The live statuses of the window stay in the tree with their keys while the
            // story shows: if the story replaces the whole tree, Orca says "Library" again
            // as it closes.
            .child(self.render_screen_status())
            .into_any_element()
    }

    /// The stage of the story: the card between the buttons that turn it, and the controls
    /// over the card.
    fn story_stage(
        &mut self,
        t: &Theme,
        story: &view::StoryState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let count = story.count();
        let first = story.index == 0;
        let last = story.is_last();
        // The card is a live status with its words as one text: a screen reader hears them
        // when it shows and when the story turns. The texts of the card are hidden:
        // otherwise Orca reads each of them, and then the whole dialog again.
        // The story itself is a dialog with its title as its name and its keys as its
        // description.
        let card_h = card_height(f32::from(window.viewport_size().height));
        let fills: Vec<f32> = (0..count).map(|i| story.fill(i)).collect();
        // The controls show on each card. On the last card the story has stopped, but the
        // music plays on: only the music pill.
        let controls = story
            .card()
            .map(|card| self.story_controls(t, story, &card, last, window, cx));
        let less_motion = crate::a11y::less_motion(cx);
        let card = match story.card() {
            Some(card) => self
                .render_card(
                    t,
                    story.year,
                    &card,
                    story.index,
                    &fills,
                    card_h,
                    (story.play.shown, less_motion),
                    window,
                )
                .a11y(
                    gpui::A11y::new(gpui::Role::Status)
                        .label(view::story_card_spoken(
                            story.year,
                            &card,
                            story.index,
                            count,
                        ))
                        .live(gpui::Live::Polite),
                ),
            None => div()
                .w(px(CARD_W))
                .h(px(card_h))
                .a11y(gpui::A11y::new(gpui::Role::Status).live(gpui::Live::Polite)),
        };
        div()
            .mt(px(STAGE_TOP))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(40.))
            .child(
                story_turn(
                    t,
                    "story-previous",
                    Icon::ChevronLeft,
                    !first,
                    ryn_text::text!("stats-story-previous"),
                )
                .when(!first, |d| {
                    d.on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.turn_story(false, cx)),
                    )
                }),
            )
            .child(
                div()
                    .relative()
                    .flex_none()
                    .child(
                        div()
                            .id("story-card")
                            // A click on the card turns it, as Next card does, and a press
                            // holds the story until the pointer lets go. It is no control
                            // of its own: no Tab stop and no button without a name between
                            // Close and Next card. The card in it is a live status.
                            .a11y(gpui::A11y::new(gpui::Role::GenericContainer))
                            .no_tab()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseDownEvent, _, cx| this.press_story(cx)),
                            )
                            .on_mouse_up_out(
                                MouseButton::Left,
                                cx.listener(|this, _: &gpui::MouseUpEvent, _, cx| {
                                    this.release_story(false, cx)
                                }),
                            )
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.release_story(true, cx)
                            }))
                            .child(card),
                    )
                    .children(controls),
            )
            .child(
                story_turn(
                    t,
                    "story-next",
                    Icon::ChevronRight,
                    !last && count > 0,
                    ryn_text::text!("stats-story-next"),
                )
                .when(!last && count > 0, |d| {
                    d.on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.turn_story(true, cx)))
                }),
            )
    }

    /// The controls over the card (`.ctl`, `YearReview.dc.html`, `YearReviewPaused.dc.html`):
    /// play and pause, and the music pill. Each button is a Tab stop with a name and its key.
    /// They block the pointer, so that a click on them neither turns nor holds the card. On
    /// the last card, only the pill: the story has stopped, and the music plays on.
    fn story_controls(
        &self,
        t: &Theme,
        story: &view::StoryState,
        card: &StoryCard<'_>,
        last: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let ink = c(look(t, view::on_accent(story.index, card)).ink);
        let control = move |id: &'static str, glyph: Icon, name: &'static str, tip, key| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .a11y(gpui::A11y::labeled(gpui::Role::Button, name).shortcut(key))
                .size(px(CONTROL))
                .flex_none()
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(ink.opacity(0.14)))
                .tooltip(move |_, cx| cx.new(|_| ui::Tooltip(SharedString::from(tip))).into())
                .child(icon(glyph, 16., ink))
        };
        let playing = story.play.playing;
        let muted = theme::appearance(cx).story_muted;
        let play = if playing {
            control(
                "story-play",
                Icon::Pause,
                ryn_text::text!("stats-story-pause"),
                ryn_text::text!("stats-story-pause-tip"),
                ryn_text::text!("stats-story-key-play"),
            )
        } else {
            control(
                "story-play",
                Icon::Play,
                ryn_text::text!("stats-story-play"),
                ryn_text::text!("stats-story-play-tip"),
                ryn_text::text!("stats-story-key-play"),
            )
        };
        let music = if muted {
            control(
                "story-music",
                Icon::SoundOff,
                ryn_text::text!("stats-story-unmute"),
                ryn_text::text!("stats-story-unmute-tip"),
                ryn_text::text!("stats-story-key-mute"),
            )
        } else {
            control(
                "story-music",
                Icon::Sound,
                ryn_text::text!("stats-story-mute"),
                ryn_text::text!("stats-story-mute-tip"),
                ryn_text::text!("stats-story-key-mute"),
            )
        };
        let music = music
            .size(px(PILL_MUTE))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_story_music(cx)));
        let desk = &self.desk.story;
        let open = ryn_view::reader::turn::ease(desk.pill_open);
        let sounds = story.music(muted) == view::Music::Plays;
        // The pill grows to the width of its open content, so that it moves for the whole
        // time of the opening and of the closing: the bars, the song, the button of mute, and
        // the gaps and the padding between them.
        let family = t.text.body.family;
        let song_w = ui::text_width(
            window,
            ryn_text::text!("stats-story-song-title"),
            family,
            SONG_SIZE,
            600.,
        ) + SONG_DOT_ROOM
            + ui::text_width(
                window,
                ryn_text::text!("stats-story-song-artist"),
                family,
                SONG_SIZE,
                400.,
            );
        let open_w = (PILL_PAD_LEFT
            + PILL_BARS_W
            + PILL_GAP
            + song_w.ceil()
            + PILL_GAP
            + PILL_MUTE
            + PILL_PAD_RIGHT)
            .min(PILL_OPEN_MAX);
        let pill = div()
            .id("story-pill")
            .debug_selector(|| "story-pill".into())
            .a11y(gpui::A11y::labeled(
                gpui::Role::Group,
                ryn_text::text!("stats-story-song-spoken"),
            ))
            .h(px(CONTROL))
            .flex_none()
            .w(px(PILL_CLOSED + (open_w - PILL_CLOSED) * open))
            .overflow_hidden()
            .rounded_full()
            .bg(ink.opacity(0.16 + 0.08 * open))
            .flex()
            .items_center()
            .gap(px(PILL_GAP))
            .pl(px(PILL_PAD_LEFT))
            .pr(px(PILL_PAD_RIGHT))
            .on_hover(
                cx.listener(|this, hovered: &bool, _, cx| this.hover_story_pill(*hovered, cx)),
            )
            .child(pill_mark(ink, sounds, muted, open, desk.music_time))
            // The song in the ink of the card: the controls stand beside the card, not in
            // it, so they take no colour from it. The title is bold, as on the mockup.
            .child(
                div()
                    .debug_selector(|| "story-song".into())
                    .a11y_hidden()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(SONG_DOT_GAP))
                    .whitespace_nowrap()
                    .text_size(px(SONG_SIZE))
                    .line_height(px(16.))
                    .text_color(ink)
                    .opacity(open)
                    .child(
                        div()
                            .font_weight(FontWeight(600.))
                            .child(ryn_text::text!("stats-story-song-title")),
                    )
                    .child(div().size(px(SONG_DOT)).rounded_full().bg(ink.opacity(0.7)))
                    .child(
                        div()
                            .text_color(ink.opacity(0.85))
                            .child(ryn_text::text!("stats-story-song-artist")),
                    ),
            )
            .child(music.flex_none());
        div()
            .absolute()
            .top(px(CONTROLS_TOP))
            .right(px(CONTROLS_RIGHT))
            .flex()
            .items_center()
            .gap(px(4.))
            .occlude()
            .when(!last, |d| {
                d.child(play.on_click(
                    cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_story_play(cx)),
                ))
            })
            .child(pill)
    }

    /// One card (`.yc`), at least `height` high (`card_height`). `fills`: how full each
    /// segment of the bar is (`StoryState::fill`). `clock`: the time of the card
    /// (`StoryPlay::shown`) and "less motion", for the fades and the glide.
    #[allow(clippy::too_many_arguments)]
    fn render_card(
        &self,
        t: &Theme,
        year: i32,
        card: &StoryCard<'_>,
        index: usize,
        fills: &[f32],
        height: f32,
        clock: (Duration, bool),
        window: &Window,
    ) -> Div {
        let count = fills.len();
        let lk = look(t, view::on_accent(index, card));
        let segs = div()
            .flex()
            .flex_none()
            .mt(px(CARD_TOP))
            .gap(px(4.))
            .children(fills.iter().map(|&fill| {
                let ink = c(lk.ink);
                div()
                    .flex_1()
                    .flex_basis(px(0.))
                    .h(px(3.))
                    .rounded(px(2.))
                    .bg(ink.opacity(0.25))
                    .when(fill > 0.0, |d| {
                        d.child(
                            div()
                                .h_full()
                                .w(gpui::relative(fill))
                                .rounded(px(2.))
                                .bg(ink),
                        )
                    })
            }));
        let mut d = div()
            .debug_selector(|| "story-card-body".into())
            .w(px(CARD_W))
            .min_h(px(height))
            .flex_none()
            .rounded(px(20.))
            .shadow(crate::theme::shadows(t.sheet_shadow))
            .bg(c(lk.fill))
            .text_color(c(lk.ink))
            // The room at the top and at the bottom is a margin of the first and of the last
            // line, not a padding: in a scroll, the auto height of a column with a `flex_1`
            // spacer counts its padding twice, and a full card was up to 52 px too tall.
            .px(px(CARD_X))
            .flex()
            .flex_col()
            .gap(px(14.))
            .overflow_hidden()
            .child(segs);
        // The controls show on every card (`story_controls`): the kicker leaves them room.
        let words = |d: Div, words: Vec<Div>| {
            d.children(
                words
                    .into_iter()
                    .enumerate()
                    // The first word is the kicker (`.yc .kick`).
                    .map(|(i, w)| w.when(i == 0, |w| w.pr(px(KICKER_ROOM))))
                    // The card says its texts as one text (`view::story_card_spoken`).
                    .map(|w| w.a11y_hidden()),
            )
        };
        let (shown, less_motion) = clock;
        d = match card {
            StoryCard::Review(card) => {
                let text = view::card_text(year, card);
                words(d, self.card_words(t, lk, &text, Some(card)))
                    // The covers of a grid take the free room themselves (`grid_covers`).
                    .when(
                        !matches!(
                            view::card_visual(card),
                            Some(CardVisual::Summary(_) | CardVisual::Grid(_))
                        ),
                        |d| d.child(div().debug_selector(|| "story-card-room".into()).flex_1()),
                    )
                    .children(self.card_visual(t, lk, card).map(|v| v.a11y_hidden()))
            }
            StoryCard::Authors(authors) => {
                let text = view::authors_text(authors);
                words(d, self.card_words(t, lk, &text, None)).child(div().flex_1())
            }
            StoryCard::Framing(framing) => {
                d.child(framing_body(t, lk, *framing, shown, less_motion, window))
            }
            StoryCard::Shelf(shelf) => d.child(shelf_body(t, lk, shelf, shown, less_motion)),
        };
        d.child(
            div()
                .debug_selector(|| "story-card-place".into())
                .mb(px(CARD_BOTTOM))
                .a11y_hidden()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(c(lk.ink).opacity(0.7))
                .tnum()
                .child(view::card_place(index, count)),
        )
    }

    fn card_words(
        &self,
        t: &Theme,
        lk: Look,
        text: &CardText,
        card: Option<&ReviewCard>,
    ) -> Vec<Div> {
        let mut out = vec![
            div()
                .mt(px(12.))
                .text_size(px(crate::theme::KICKER.size))
                .line_height(px(crate::theme::KICKER.line_height))
                .font_weight(FontWeight(crate::theme::KICKER.weight))
                .text_color(if lk.on_accent {
                    c(lk.ink).opacity(0.8)
                } else {
                    c(lk.strong)
                })
                .child(crate::theme::KICKER.set(&text.kicker)),
        ];
        if let Some(big) = &text.big {
            out.push(
                div()
                    .font_family(crate::theme::NUMBER_FACE)
                    .tnum()
                    .text_size(px(84.))
                    .line_height(px(84.))
                    .font_weight(FontWeight(600.))
                    .text_color(c(lk.strong))
                    .child(big.clone()),
            );
        }
        let large = matches!(
            card,
            Some(ReviewCard::TopAuthor { .. } | ReviewCard::TopGenre { .. })
        );
        if matches!(card, Some(ReviewCard::MostHighlighted { .. })) {
            // "Words that stayed with you": the quote, large, in italics, smaller as it
            // grows (`quote_size`).
            let (size, line) = quote_size(&text.headline);
            out.push(
                div()
                    .mt(px(8.))
                    .font_family(crate::theme::BOOK_FACE)
                    .italic()
                    .text_size(px(size))
                    .line_height(px(line))
                    .child(text.headline.clone()),
            );
        } else {
            out.push(
                div()
                    .font_family(crate::theme::HEADLINE_FACE)
                    .font_weight(FontWeight(500.))
                    .text_size(px(if large { 44. } else { 34. }))
                    .line_height(px(if large { 50. } else { 40. }))
                    .child(text.headline.clone()),
            );
        }
        if let Some(line) = &text.line {
            out.push(
                div()
                    .text_size(px(15.))
                    .line_height(px(22.))
                    .text_color(lk.soft)
                    .child(line.clone()),
            );
        }
        if let Some(card @ ReviewCard::Summary { .. }) = card {
            out.push(self.summary_grid(t, card));
        }
        let _ = t;
        out
    }

    fn summary_grid(&self, t: &Theme, card: &ReviewCard) -> Div {
        let figures = view::summary_figures(card);
        let mut grid = div().flex().flex_col().gap(px(14.));
        for (r, pair) in figures.chunks(2).enumerate() {
            let mut row = div().flex().gap(px(18.));
            for (j, (value, label)) in pair.iter().enumerate() {
                let i = 2 * r + j;
                row = row.child(
                    div()
                        .flex_1()
                        .flex_basis(px(0.))
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .debug_selector(move || format!("story-figure-{i}"))
                                .face(crate::theme::TITLE_FACE, 22., 600.)
                                .line_height(px(28.))
                                .text_color(c(t.colors.accent_ink))
                                // A long top genre or author wraps at a word, not cut
                                // (`docs/information/reader.md`,
                                // "Cards of year in review").
                                .child(value.clone()),
                        )
                        .child(
                            div()
                                .debug_selector(move || format!("story-figure-label-{i}"))
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(c(t.colors.ink_2))
                                .child(*label),
                        ),
                );
            }
            if pair.len() == 1 {
                row = row.child(div().flex_1().flex_basis(px(0.)));
            }
            grid = grid.child(row);
        }
        grid
    }

    fn card_visual(&self, t: &Theme, lk: Look, card: &ReviewCard) -> Option<Div> {
        let colors = &t.colors;
        // The bars and their words in the colours of the card: since the framing cards,
        // the top genre and "When you read" can stand on the accent.
        let (bar, track, quiet) = if lk.on_accent {
            (c(lk.ink), c(lk.ink).opacity(0.22), lk.soft)
        } else {
            (c(colors.accent), c(colors.well), c(colors.ink_2))
        };
        Some(match view::card_visual(card)? {
            CardVisual::Covers(books) => covers_row(t, books, 96., 12.),
            CardVisual::FirstLast { first, last } => {
                let column = |b: CaptionedBook| {
                    div()
                        .w(px(160.))
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(book_cover(t, b.book, 96.))
                        .child(caption(lk, &b.title, b.line))
                };
                div()
                    .flex()
                    .items_end()
                    .gap(px(24.))
                    .child(column(first))
                    .child(column(last))
            }
            CardVisual::Genres(bars) => {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .children(bars.into_iter().map(|genre| {
                        let (bar, fill) = (genre, bar);
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(
                                div()
                                    .flex()
                                    .justify_between()
                                    .text_size(px(13.))
                                    .child(div().font_weight(FontWeight(700.)).child(bar.name))
                                    .child(div().text_color(quiet).child(bar.value)),
                            )
                            .child(
                                div().h(px(8.)).rounded(px(4.)).bg(track).child(
                                    div()
                                        .h_full()
                                        .rounded(px(4.))
                                        .bg(fill)
                                        .w(px((INNER * bar.share).round())),
                                ),
                            )
                    }))
            }
            CardVisual::LongestBook(b) => div()
                .flex()
                .items_end()
                .gap(px(12.))
                .child(book_cover(t, b.book, 150.))
                .child(caption(lk, &b.title, b.line)),
            CardVisual::FastestFinish(book) => covers_row(t, std::slice::from_ref(book), 150., 12.),
            CardVisual::Grid(books) => div()
                .flex_1()
                .flex()
                .flex_col()
                .child(card_grid_covers(t, books.into_iter().cloned().collect())),
            CardVisual::Streak { slots, filled } => {
                let size = ((INNER - 14. * 6.) / 15.).floor();
                let ink = c(lk.ink);
                let mut grid = div().flex().flex_col().gap(px(6.));
                for row in 0..slots / STREAK_ROW {
                    grid =
                        grid.child(div().flex().gap(px(6.)).children((0..STREAK_ROW).map(|i| {
                            let n = row * STREAK_ROW + i;
                            div().size(px(size)).rounded_full().bg(if n < filled {
                                ink
                            } else {
                                ink.opacity(0.22)
                            })
                        })));
                }
                grid
            }
            CardVisual::When {
                month_seconds,
                busiest_month,
                month_letters,
                by_hour,
                favourite_hour,
                hour_labels,
            } => {
                let label = |text: String| {
                    div()
                        .flex_1()
                        .flex_basis(px(0.))
                        .text_size(px(11.))
                        .line_height(px(14.))
                        .text_color(quiet)
                        .child(text)
                };
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(mini(bar, month_seconds, 110., 5., busiest_month, 0.03))
                            .child(
                                div().flex().gap(px(5.)).mt(px(4.)).children(
                                    month_letters
                                        .into_iter()
                                        .map(|m| label(m).flex().justify_center()),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(mini(bar, by_hour, 56., 3., favourite_hour, 0.04))
                            .child(
                                div()
                                    .flex()
                                    .mt(px(4.))
                                    .children(hour_labels.into_iter().map(label)),
                            ),
                    )
            }
            CardVisual::Words(sample) => {
                let ink = c(lk.ink);
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .children(sample.iter().map(|w| {
                        div()
                            .font_family(crate::theme::BOOK_FACE)
                            .text_size(px(18.))
                            .line_height(px(24.))
                            .debug_selector(|| "story-word".into())
                            .py(px(6.))
                            .px(px(12.))
                            .rounded(px(18.))
                            .border_1()
                            .border_color(ink)
                            .child(w.clone())
                    }))
            }
            CardVisual::Summary(covers) => div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(14.))
                .child(summary_covers(t, covers))
                .child(
                    div()
                        .debug_selector(|| "story-mark".into())
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(c(colors.ink_2))
                        .child(
                            div()
                                .size(px(20.))
                                .rounded(px(5.))
                                .bg(c(colors.accent))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon(Icon::Mark, 12., c(colors.on_accent))),
                        )
                        .child(ryn_text::text!("stats-story-app")),
                ),
        })
    }
}

/// A button that turns the story: Previous card or Next card.
fn story_turn(
    t: &Theme,
    id: &'static str,
    glyph: Icon,
    on: bool,
    name: &'static str,
) -> Stateful<Div> {
    let colors = &t.colors;
    div()
        .id(id)
        .debug_selector(move || id.into())
        .a11y(gpui::A11y::labeled(gpui::Role::Button, name).disabled(!on))
        .size(px(40.))
        .flex_none()
        .rounded_full()
        .border_1()
        .border_color(c(colors.ctrl_line))
        .bg(c(colors.ctrl))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(glyph, 16., c(colors.ink_2)))
        .when(!on, |d| d.opacity(0.42))
        .when(on, |d| d.cursor_pointer())
}

/// Under the toolbar: the stage, "Copy image" and "Save as image…" on the last card, and
/// the line of the keys. They scroll in a window too low for them
/// (`YearReviewSummaryLow.dc.html`).
fn story_below(
    t: &Theme,
    stage: Div,
    last: bool,
    cx: &mut Context<LibraryWindow>,
) -> Stateful<Div> {
    let colors = &t.colors;
    let mut below = div()
        .id("story-body")
        .debug_selector(|| "story-body".into())
        .flex_1()
        .min_h_0()
        .w_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .items_center()
        .pb(px(16.))
        .child(stage);
    if last {
        // "Copy image" and "Save as image…", 8 px apart (`YearReviewSummary.dc.html`).
        below = below.child(
            div()
                .flex()
                .flex_none()
                .gap(px(8.))
                .mt(px(18.))
                .child(
                    ui::button("story-copy", Kind::Normal)
                        .icon(Icon::Copy)
                        .label(ryn_text::text!("stats-story-copy-image"))
                        .build(t)
                        .debug_selector(|| "story-copy".into())
                        .flex_none()
                        .on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| this.copy_story_image(cx)),
                        ),
                )
                .child(
                    ui::button("story-save", Kind::Primary)
                        .icon(Icon::Download)
                        .label(ryn_text::text!("stats-story-save-as-image"))
                        .build(t)
                        .debug_selector(|| "story-save".into())
                        .flex_none()
                        .on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| this.save_story_image(cx)),
                        ),
                ),
        );
    }
    // The dialog has the keys as its description.
    below = below.child(
        div()
            .debug_selector(|| "story-keys".into())
            .a11y_hidden()
            .flex_none()
            .mt(px(18.))
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(c(colors.ink_2))
            .child(ryn_text::text!(
                "stats-story-arrows-move-space-pause-esc-close"
            )),
    );
    below
}

/// The toolbar of the story: the title, which the dialog has as its name, and Close.
fn story_toolbar(
    t: &Theme,
    year: i32,
    back_close: FocusHandle,
    cx: &mut Context<LibraryWindow>,
) -> Div {
    crate::chrome::drag_area(div())
        .relative()
        .w_full()
        .h(px(TOOLBAR_HEIGHT))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        // The dialog has the title as its name.
        .child(
            div()
                .a11y_hidden()
                .font_weight(FontWeight(600.))
                .child(view::year_title(year)),
        )
        .child(
            div().absolute().right(px(16.)).top(px(10.)).child(
                ui::button("story-close", Kind::Ghost)
                    .icon(Icon::Close)
                    .icon_px(14.)
                    .tooltip(ryn_text::text!("stats-story-close-esc"))
                    .build(t)
                    .a11y(
                        gpui::A11y::labeled(
                            gpui::Role::Button,
                            ryn_text::text!("stats-story-close"),
                        )
                        .shortcut(ryn_text::text!("stats-story-key-esc")),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.close_story_to(&back_close, window, cx)
                    })),
            ),
        )
}
