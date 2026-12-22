//! The lookup popover of the reader (`ReaderLookup` in the design system) and the right-click
//! menu of text (`ReaderMenu`). The backend finds the readings and their entries; this
//! module only draws them.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use unicode_segmentation::UnicodeSegmentation;

use gpui::{
    AnyElement, Bounds, Context, Div, Font, FontStyle, FontWeight, Hsla, MouseButton, Pixels,
    ScrollHandle, SharedString, Stateful, StyledText, TextRun, Window, div, font, prelude::*, px,
};
use ryn_api::{Entry, PartOfSpeech, Phrase, Reading, Sense, Timestamp};
use ryn_text::text;
use ryn_view::download_line::DownloadLine;
use ryn_view::reader::layout::Rect;
use ryn_view::reader::lookup::{
    self as actions, Offer, OfferProgress, phrase_mark, sense_label, sense_mark, speaking_text,
    turn_on_more, with_stop,
};
use ryn_view::reader::selection::{MenuItem, MenuTarget};

use super::{ReaderView, color};
use crate::assets::{Icon, icon};
use crate::job_notice;
use crate::theme::{TextStyle, Theme, UI_FACE};
use crate::ui::{self, Kind, Size, TextStyled};
pub use ryn_view::reader::lookup::{LookupContext, LookupPopover};

/// The width of the popover (`.lk`).
pub const WIDTH: f32 = 370.0;
/// The height of the body before it scrolls (`.lk-b`).
const BODY_HEIGHT: f32 = 296.0;
/// The height of a popover before its first layout measured it.
const ESTIMATE: f32 = 420.0;
/// The space between the term and the popover.
const GAP: f32 = 8.0;
/// The popover starts this far left of the term.
const INSET: f32 = 18.0;
/// The width of the menu of a right click (`ReaderMenu.dc.html`).
pub const MENU_WIDTH: f32 = 270.0;
/// The element id of the button of the popover without a ready dictionary. While the app
/// gets the dictionary ready, and once it is ready, no button shows: the progress bar or
/// the title takes this id, and with it the focus handle of the button, so the focus stays
/// in the dialog and does not fall to the page behind it.
const OFFER_ID: &str = "lookup-download";
/// The most lines of the path of the settings in the foot of the look-up without a
/// dictionary. A path that is wider than the room beside Listen and the save button takes
/// a row of its own over them; there it wraps only if it is wider than the whole foot.
const SETTINGS_PATH_LINES: usize = 3;
/// The part of speech of an entry (`.lk-pos` of `ReaderLookup.dc.html`, `.pos` of
/// `NotebookWords.dc.html`): 11.5/16 600 in capitals, tracked 0.06 em, in `ink-2`.
pub const POS_STYLE: TextStyle = TextStyle {
    family: UI_FACE,
    size: 11.5,
    line_height: 16.0,
    weight: 600.0,
    tracking: 0.06,
    uppercase: true,
};

/// The right-click menu of text as the desktop shows it: the menu
/// ([`actions::WordMenu`]), where it opens, and the item under the keyboard.
#[derive(Debug, Clone, PartialEq)]
pub struct WordMenu {
    pub menu: actions::WordMenu,
    /// Where the menu opens: the pointer, in window coordinates.
    pub at: (f32, f32),
    /// The item under the keyboard, drawn as under the pointer: an index of
    /// [`actions::WordMenu::items`] without the hairlines.
    pub hovered: Option<usize>,
    /// True while the highlight that an item of the menu made is stored: the menu keeps the
    /// focus until the dialog of the highlight takes it, and its items do nothing.
    /// Otherwise the page takes the focus in between, and Orca reads its line, the place,
    /// and the selection that ended before the dialog. It is true too while the Look up
    /// dialog that an item opened is measured and does not show yet
    /// (`ReaderView::open_reading`).
    pub storing: bool,
}

impl WordMenu {
    /// The menu at `at`, with no item under the keyboard.
    pub fn new(menu: actions::WordMenu, at: (f32, f32)) -> WordMenu {
        WordMenu {
            menu,
            at,
            hovered: None,
            storing: false,
        }
    }

    pub fn marked(&self) -> Option<Range<u32>> {
        self.menu.marked()
    }
}

impl std::ops::Deref for WordMenu {
    type Target = actions::WordMenu;

    fn deref(&self) -> &actions::WordMenu {
        &self.menu
    }
}

/// The layout of the popover and the menu at their last frame, to place the popover
/// and for tests.
#[derive(Default)]
pub struct LookupMeasure {
    /// The popover, in window coordinates.
    pub bounds: Cell<Option<Bounds<Pixels>>>,
    /// The right-click menu, in window coordinates.
    pub menu_bounds: Cell<Option<Bounds<Pixels>>>,
    scroll: ScrollHandle,
    /// True for the measure of a popover that shows already and gets new content (the entry
    /// after the download): until the layout measured it, it is transparent but keeps its
    /// tab trap, so the focus goes from the old content to the new one without a frame on
    /// the page behind it. A new popover is invisible until then.
    again: bool,
}

impl LookupMeasure {
    /// The height that the popover needs with its whole body up to 296 px, from its last
    /// layout. The body may show shorter than that if there is no room.
    fn natural_height(&self) -> Option<f32> {
        let card = f32::from(self.bounds.get()?.size.height);
        let body = f32::from(self.scroll.bounds().size.height);
        Some(card - body + self.body_height())
    }

    /// The scroll of the body: 0 at the top, negative below.
    pub fn scroll_y(&self) -> f32 {
        f32::from(self.scroll.offset().y)
    }

    pub fn scroll_to_top(&self) {
        self.scroll.set_offset(gpui::point(px(0.), px(0.)));
    }

    pub fn scroll_to_end(&self) {
        self.scroll.scroll_to_bottom();
    }

    /// The height of the whole body up to 296 px, from the last layout.
    fn body_height(&self) -> f32 {
        let body = f32::from(self.scroll.bounds().size.height);
        let content = body + f32::from(self.scroll.max_offset().height);
        content.min(BODY_HEIGHT)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub left: f32,
    pub top: f32,
    /// The most height of the body before it scrolls.
    pub body: f32,
}

/// Where the popover goes: 8 px under the term, or above it if there is no room under
/// it. If there is room on neither side, it goes on the side with more room and its body
/// is shorter. `term` is the first and the last line of the term in window coordinates;
/// `height` is the popover with its whole body, and `body` the height of that body. The
/// popover stays between `top_limit` and `bottom_limit`.
pub fn placement(
    term: (Rect, Rect),
    height: f32,
    body: f32,
    window_width: f32,
    top_limit: f32,
    bottom_limit: f32,
) -> Placement {
    let (first, last) = term;
    let left = (first.x - INSET).clamp(8.0, (window_width - WIDTH - 8.0).max(8.0));
    let below = last.y + last.height + GAP;
    let above = first.y - GAP;
    let (room_below, room_above) = (bottom_limit - below, above - top_limit);
    let (top, short) = if height <= room_below {
        (below, 0.0)
    } else if height <= room_above {
        (above - height, 0.0)
    } else if room_below >= room_above {
        (below, height - room_below)
    } else {
        (top_limit, height - room_above)
    };
    Placement {
        left,
        top,
        body: (body.min(BODY_HEIGHT) - short).max(60.0),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Piece {
    Plain,
    /// A grammar or register label: the slanted body face in `ink-2`.
    Label,
    /// A term or a word in bold: semibold in `ink`.
    Strong,
}

struct Run {
    text: String,
    font: Font,
    color: Hsla,
}

const TEXT_WIDTH: f32 = WIDTH - 2.0 * 18.0;
/// The number column of a sense and the gap after it (`.lk-s`).
const NUMBER_COLUMN: f32 = 12.0;
const NUMBER_GAP: f32 = 8.0;
const NUMBER_WIDTH: f32 = NUMBER_COLUMN + NUMBER_GAP;
const SUB_INDENT: f32 = 22.0;

/// Draws the parts of a dictionary entry (`.lk-pos`, `.lk-s`, `.lk-ex`, `.lk-sec`) in
/// a column: for the lookup popover, and for an open word group of the notebook.
pub struct EntryDrawer<'a> {
    pub theme: &'a Theme,
    /// The reader face: the pronunciation, the parent headword, and the examples.
    pub family: &'static str,
    pub width: f32,
    /// The top margin of a part of speech that starts its block: 12 px in the popover,
    /// 6 px in the notebook.
    pub lead_pos: f32,
}

impl EntryDrawer<'_> {
    /// The part of speech, a section title (`.lk-pos`).
    pub fn pos(&self, text: &str) -> Div {
        self.pos_at(text, 12.0)
    }

    /// A part of speech that starts its block: the entry or a section.
    fn lead_pos(&self, text: &str) -> Div {
        self.pos_at(text, self.lead_pos)
    }

    fn pos_at(&self, text: &str, top: f32) -> Div {
        let style = POS_STYLE;
        div()
            .font_family(style.family)
            .text_size(px(style.size))
            .font_weight(FontWeight(style.weight))
            .line_height(px(16.))
            .mt(px(top))
            .mb(px(6.))
            .text_color(color(self.theme.colors.ink_2))
            .child(style.set(text))
    }

    fn run(&self, text: impl Into<String>, piece: Piece, plain: Hsla) -> Run {
        let t = self.theme;
        let body = t.text.body;
        let (family, weight, color) = match piece {
            Piece::Plain => (body.family, body.weight, plain),
            Piece::Label => (t.text.oblique, body.weight, color(t.colors.ink_2)),
            Piece::Strong => (body.family, 600.0, color(t.colors.ink)),
        };
        let mut face = font(family);
        face.weight = FontWeight(weight);
        Run {
            text: text.into(),
            font: face,
            color,
        }
    }

    /// A paragraph of runs at `size`, in lines no wider than `width`; the first line is
    /// `indent` narrower and starts `indent` in. The lines break as a browser breaks
    /// them: at the last space where the shaped line (with kerning) still fits. GPUI's
    /// own wrapping adds up the advances of single characters, without kerning, and
    /// breaks some lines one word early.
    fn paragraph(&self, window: &Window, runs: &[Run], size: f32, width: f32, indent: f32) -> Div {
        let text: String = runs.iter().map(|r| r.text.as_str()).collect();
        let mut bounds = Vec::new();
        let mut at = 0;
        for run in runs {
            bounds.push((at..at + run.text.len(), run));
            at += run.text.len();
        }
        let text_runs = |range: &Range<usize>| -> Vec<TextRun> {
            bounds
                .iter()
                .filter_map(|(b, run)| {
                    let start = b.start.max(range.start);
                    let end = b.end.min(range.end);
                    (start < end).then(|| TextRun {
                        len: end - start,
                        font: run.font.clone(),
                        color: run.color,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    })
                })
                .collect()
        };
        let fits = |range: &Range<usize>, limit: f32| {
            let line = window.text_system().layout_line(
                &text[range.clone()],
                px(size),
                &text_runs(range),
                None,
            );
            f32::from(line.width) <= limit
        };
        let lines = wrap_ranges(&text, width - indent, width, &mut |range, limit| {
            fits(&range, limit)
        });
        div()
            .flex()
            .flex_col()
            .children(lines.iter().enumerate().map(|(n, range)| {
                div()
                    .whitespace_nowrap()
                    .when(n == 0 && indent > 0.0, |d| d.pl(px(indent)))
                    .child(
                        StyledText::new(text[range.clone()].to_owned()).with_runs(text_runs(range)),
                    )
            }))
    }

    /// One sense (`.lk-s`): its number or a bullet, its labels, its text, and its
    /// example.
    fn sense(
        &self,
        window: &Window,
        sense: &Sense,
        extra_label: Option<&str>,
        sub: bool,
        width: f32,
    ) -> Div {
        let t = self.theme;
        let mark: Option<SharedString> = sense_mark(sub, sense.number).map(Into::into);
        let label = sense_label(extra_label, sense.label.as_deref());
        let width = width
            - if sub { SUB_INDENT } else { 0.0 }
            - if mark.is_some() { NUMBER_WIDTH } else { 0.0 };
        let ink = color(t.colors.ink);
        let mut runs = Vec::new();
        if let Some(label) = label {
            runs.push(self.run(format!("{label} "), Piece::Label, ink));
        }
        runs.push(self.run(with_stop(&sense.text), Piece::Plain, ink));
        let example = sense.example.clone().map(|example| {
            let mut face = font(crate::fonts::italic_14(self.family));
            face.style = FontStyle::Italic;
            let run = Run {
                text: example,
                font: face,
                color: color(t.colors.ink_2),
            };
            div()
                .mt(px(2.))
                .text_size(px(14.))
                .line_height(px(20.))
                .child(self.paragraph(window, &[run], 14.0, width, 0.0))
        });
        div()
            .flex()
            .gap(px(NUMBER_GAP))
            .mb(px(8.))
            .when(sub, |d| d.ml(px(SUB_INDENT)))
            .children(mark.map(|mark| {
                ui::number(t, 13.5)
                    .debug_selector(|| "sense-number".into())
                    .w(px(NUMBER_COLUMN))
                    .flex_none()
                    .whitespace_nowrap()
                    .font_weight(FontWeight(600.))
                    .line_height(px(20.))
                    .text_color(color(t.colors.ink_2))
                    .child(mark)
            }))
            .child(
                div()
                    .debug_selector(|| "sense-text".into())
                    .flex_1()
                    .min_w_0()
                    .child(self.paragraph(window, &runs, 13.5, width, 0.0))
                    .children(example),
            )
    }

    /// The parts of speech and their senses. The label of a part of speech ("[with
    /// object]") shows before its first sense.
    fn parts(&self, window: &Window, parts: &[PartOfSpeech], lead: bool) -> Vec<Div> {
        let mut rows = Vec::new();
        for part in parts {
            if !part.name.is_empty() {
                rows.push(if lead && rows.is_empty() {
                    self.lead_pos(&part.name)
                } else {
                    self.pos(&part.name)
                });
            }
            for (n, sense) in part.senses.iter().enumerate() {
                let extra = if n == 0 { part.label.as_deref() } else { None };
                rows.push(self.sense(window, sense, extra, false, self.width));
                for sub in &sense.subsenses {
                    rows.push(self.sense(window, sub, None, true, self.width));
                }
            }
        }
        rows
    }

    /// A section after a hairline (`.lk-sec`).
    fn section(&self) -> Div {
        let t = self.theme;
        div()
            .mt(px(12.))
            .pt(px(2.))
            .border_t(px(t.shape.border))
            .border_color(color(t.colors.line))
    }

    /// Quiet text: 12.5 px in `ink-2`, its first line `indent` in.
    pub fn quiet(&self, window: &Window, text: &str, indent: f32) -> Div {
        let run = self.run(text, Piece::Plain, color(self.theme.colors.ink_2));
        div()
            .text_size(px(12.5))
            .line_height(px(18.))
            .child(self.paragraph(window, &[run], 12.5, self.width, indent))
    }

    fn phrase(&self, window: &Window, phrase: &Phrase) -> Div {
        let ink = color(self.theme.colors.ink);
        let mut runs = vec![self.run(phrase.term.clone(), Piece::Strong, ink)];
        let senses =
            phrase.parts.iter().flat_map(|p| &p.senses).flat_map(|s| {
                std::iter::once((s, false)).chain(s.subsenses.iter().map(|s| (s, true)))
            });
        for (sense, sub) in senses {
            runs.push(self.run(phrase_mark(sub, sense.number), Piece::Plain, ink));
            if let Some(label) = &sense.label {
                runs.push(self.run(format!("{label} "), Piece::Label, ink));
            }
            runs.push(self.run(with_stop(&sense.text), Piece::Plain, ink));
        }
        div()
            .mb(px(8.))
            .child(self.paragraph(window, &runs, 13.5, self.width, 0.0))
    }

    /// The pronunciation, in the reader face.
    pub fn pron(&self, pronunciation: String) -> Div {
        div()
            .font_family(self.family)
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(color(self.theme.colors.ink_2))
            .child(pronunciation)
    }

    /// The width of `text` in the label style (`.lk-pos`), as it is set.
    pub fn label_width(&self, window: &Window, text: &str) -> f32 {
        let style = POS_STYLE;
        let set = style.set(text);
        let mut face = font(style.family);
        face.weight = FontWeight(style.weight);
        let line = window.text_system().layout_line(
            &set,
            px(style.size),
            &[TextRun {
                len: set.len(),
                font: face,
                color: color(self.theme.colors.ink_2),
                background_color: None,
                underline: None,
                strikethrough: None,
            }],
            None,
        );
        f32::from(line.width)
    }

    /// `text` in the body face at `size` in `ink`, on at most `max` lines of `width`; the
    /// first line starts `indent` in. If the text goes on, the last line ends with "…"
    /// (`-webkit-line-clamp`).
    pub fn clamped(
        &self,
        window: &Window,
        text: &str,
        size: f32,
        width: f32,
        indent: f32,
        max: usize,
    ) -> Div {
        let run = self.run(text, Piece::Plain, color(self.theme.colors.ink));
        let runs = |line: &str| {
            vec![TextRun {
                len: line.len(),
                font: run.font.clone(),
                color: run.color,
                background_color: None,
                underline: None,
                strikethrough: None,
            }]
        };
        let width_of = |line: &str| {
            f32::from(
                window
                    .text_system()
                    .layout_line(line, px(size), &runs(line), None)
                    .width,
            )
        };
        let lines = clamp_lines(text, width - indent, width, max, &mut |line| width_of(line));
        div()
            .flex()
            .flex_col()
            .children(lines.into_iter().enumerate().map(|(n, line)| {
                let runs = runs(&line);
                div()
                    .whitespace_nowrap()
                    .when(n == 0 && indent > 0.0, |d| d.pl(px(indent)))
                    .child(StyledText::new(line).with_runs(runs))
            }))
    }

    pub fn sections(&self, window: &Window, entry: &Entry) -> Vec<Div> {
        let t = self.theme;
        let mut body = self.parts(window, &entry.parts, true);
        if let Some(parent) = &entry.parent {
            body.push(
                self.section()
                    .child(
                        div()
                            .mt(px(10.))
                            .font_family(self.family)
                            .text_size(px(19.))
                            .line_height(px(26.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(t.colors.ink))
                            .child(parent.headword.clone()),
                    )
                    .children(parent.pronunciation.clone().map(|p| self.pron(p)))
                    .children(self.parts(window, &parent.parts, false)),
            );
        }
        if !entry.phrases.is_empty() {
            body.push(
                self.section()
                    .child(self.lead_pos(text!("reader-lookup-phrases")))
                    .children(entry.phrases.iter().map(|p| self.phrase(window, p))),
            );
        }
        if let Some(derivatives) = actions::derivatives_text(entry) {
            body.push(
                self.section()
                    .child(self.lead_pos(text!("reader-lookup-derivatives")))
                    .child(self.quiet(window, &derivatives, 0.0)),
            );
        }
        if let Some(origin) = actions::entry_origin(entry) {
            body.push(
                self.section()
                    .child(self.lead_pos(text!("reader-lookup-origin")))
                    .child(self.quiet(window, &origin, 0.0)),
            );
        }
        body
    }
}

impl ReaderView {
    fn entry_drawer(&self) -> EntryDrawer<'static> {
        EntryDrawer {
            theme: self.theme,
            family: self.family(),
            width: TEXT_WIDTH,
            lead_pos: 12.0,
        }
    }

    /// The body of an entry (`.lk-b`): its senses, then the parent entry, the phrases,
    /// the derivatives, and the origin.
    fn lookup_body(
        &self,
        window: &Window,
        entry: &Entry,
        reading: usize,
        height: f32,
    ) -> Stateful<Div> {
        // For a screen reader the entry is one text in reading order. Otherwise its drawn
        // lines are loose texts that Orca orders by their place, without the lines below
        // the scroll.
        div()
            .id(("lookup-body", reading))
            .a11y(gpui::A11y::labeled(
                gpui::Role::Label,
                actions::spoken_entry(entry),
            ))
            .max_h(px(height))
            .overflow_y_scroll()
            .track_scroll(&self.popovers.lookup_measure.scroll)
            .px(px(18.))
            .pb(px(14.))
            .children(
                self.entry_drawer()
                    .sections(window, entry)
                    .into_iter()
                    .map(|section| section.a11y_hidden()),
            )
    }

    /// The picker of the dictionaries: the source with a caret. It shows if
    /// more than one dictionary is available.
    fn lookup_picker(&self, source: &str, open: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let hover = t.colors.hover;
        let ink = if open { t.colors.ink } else { t.colors.ink_2 };
        div()
            .id("lookup-pick")
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(4.))
            .h(px(28.))
            .px(px(8.))
            .rounded(px(t.shape.control))
            .text_size(px(12.5))
            .text_color(color(ink))
            .cursor_pointer()
            .when(open, |d| d.bg(color(hover)))
            .hover(move |s| s.bg(color(hover)))
            // A long name ends with "…": the save button keeps its place.
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .child(crate::fit::fit_text(source.to_owned(), 1)),
            )
            .child(div().flex_none().child(icon(Icon::Caret, 10., color(ink))))
            .on_click(cx.listener(|view, _, _, cx| view.toggle_dictionaries(cx)))
    }

    /// The save button of My Words: "Save to My Words" as a small button, or "In My
    /// Words" with a filled bookmark if the term is saved. A click saves or removes the
    /// term. The change of the label is the only feedback: no toast.
    fn lookup_save(&self, saved: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let (mark, label) = if saved {
            (Icon::BookmarkFilled, text!("reader-lookup-saved"))
        } else {
            (Icon::Bookmark, text!("reader-lookup-save"))
        };
        let mut button = ui::button("lookup-save", Kind::Normal)
            .size(Size::Small)
            .icon(mark)
            .label(label)
            .on(saved);
        if saved {
            button = button.tooltip(text!("reader-lookup-unsave-tip"));
        }
        // A toggle button with its state: a new name alone is heard without a role. Its
        // name stays "Save to My Words", and the state says the change: a new name and a
        // live status would say the same change two more times.
        button
            .build(t)
            .debug_selector(|| "lookup-save".into())
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, text!("reader-lookup-save")).toggled(saved),
            )
            .flex_none()
            .ml_auto()
            .on_click(cx.listener(|view, _, _, cx| view.toggle_saved_word(cx)))
    }

    /// The body of the popover while no dictionary is ready: the title, the line, and the
    /// button of the download (`LinuxReaderLookup.dc.html`).
    fn no_dictionary_body(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let view = self
            .model
            .no_dictionary(ryn_api::system::NAME, Timestamp::now());
        // While no button shows, the progress bar holds the focus, else the title.
        let bar_holds = view.waiting && view.line.as_ref().is_some_and(DownloadLine::is_progress);
        let title_holds = view.waiting && !bar_holds;
        let progress = view.progress.clone().unwrap_or_default();
        let line = view.line.as_ref().map(|line| {
            job_notice::download_line(t, line, |percent, text| {
                // The bar says what goes on: the download, or the index after it.
                let meter = ui::meter(t, percent, 4., progress.clone());
                let meter = if bar_holds {
                    meter
                        .id(OFFER_ID)
                        .focusable()
                        .tab_stop(true)
                        .into_any_element()
                } else {
                    meter.into_any_element()
                };
                // The text takes the room after the bar and wraps there: a text in a flex
                // row does not shrink below its one line (`docs/ui/gpui.md`, "Text in a
                // flex row").
                ui::sm(t)
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().w(px(120.)).flex_none().child(meter))
                    .child(div().flex_1().min_w_0().child(text.to_owned()))
            })
        });
        let spoken = view.spoken_label().unwrap_or_default();
        let button = view
            .offer
            .clone()
            .zip(view.label())
            .map(|((offer, name), label)| {
                let kind = if offer == Offer::Stop {
                    Kind::Normal
                } else {
                    Kind::Primary
                };
                // The button keeps its id and the focus as its label changes: Orca says
                // its new name, which says what it does ("Stop downloading Open English WordNet").
                div().flex().child(
                    ui::button(OFFER_ID, kind)
                        .size(Size::Small)
                        .label(label)
                        .build(t)
                        .debug_selector(|| "lookup-download".into())
                        .a11y(gpui::A11y::labeled(gpui::Role::Button, spoken))
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.act_on_offer(offer, name.clone(), cx)
                        })),
                )
            });
        let title = div()
            .font_weight(FontWeight::MEDIUM)
            .child(view.title.clone());
        let title = if title_holds {
            title
                .id(OFFER_ID)
                .focusable()
                .tab_stop(true)
                .a11y(gpui::A11y::labeled(gpui::Role::Label, view.title.clone()))
                .into_any_element()
        } else {
            title.into_any_element()
        };
        div()
            .debug_selector(|| "lookup-no-dictionary".into())
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(16.))
            .pt(px(2.))
            .pb(px(10.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(title)
                    .children(line),
            )
            .children(button)
    }

    /// The button of the popover without a ready dictionary: it starts, stops, or tries
    /// the download again, the same download as Settings › Reading › Look up.
    pub fn act_on_offer(&mut self, offer: Offer, name: String, cx: &mut Context<Self>) {
        let acted = name.clone();
        self.call(
            cx,
            move |backend| actions::act_on_offer(backend, offer, &name),
            move |view, (), cx| {
                view.model.offer_acted(offer, &acted);
                view.load_dictionaries(cx);
                cx.notify();
            },
        );
    }

    /// Follows the download that the popover offers: every 0.5 s while it goes on, the
    /// popover shows its progress. When the dictionary is ready, the popover looks the
    /// word up again.
    pub(super) fn follow_offer(&mut self, cx: &mut Context<Self>) {
        match self.model.offer_progress() {
            OfferProgress::Idle => self.tasks.offer_poll = None,
            OfferProgress::Ready => {
                self.tasks.offer_poll = None;
                self.look_up_again(cx);
            }
            OfferProgress::Busy => self.poll_offer(cx),
        }
    }

    /// Starts the poll of the download that the popover offers, unless it runs.
    fn poll_offer(&mut self, cx: &mut Context<Self>) {
        if self.tasks.offer_poll.is_none() {
            self.tasks.offer_poll = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(500))
                        .await;
                    let polling = this.update(cx, |view, cx| {
                        let polling = view.tasks.offer_poll.is_some();
                        if polling {
                            view.load_dictionaries(cx);
                        }
                        polling
                    });
                    if !matches!(polling, Ok(true)) {
                        break;
                    }
                }
            }));
        }
    }

    fn look_up_again(&mut self, cx: &mut Context<Self>) {
        let Some(popover) = &self.model.marks.lookup else {
            return;
        };
        let context = popover.context.clone();
        let asked = context.clone();
        self.call(
            cx,
            move |backend| actions::look_up(backend, &asked),
            move |view, found, cx| view.show_looked_up_again(found, context, cx),
        );
    }

    /// Shows the reply `found` of the new lookup of `context` in the popover that offered the
    /// download: its entry. The popover keeps its tab trap while the layout measures it
    /// again (`LookupMeasure::again`), and its new trap gives the focus to its first control.
    /// A live status says the entry: the focus moves inside the same dialog, from a node that
    /// goes in that frame, and Orca 46 then says no ancestor of the new focus, so it would
    /// not read the entry of the dialog.
    pub fn show_looked_up_again(
        &mut self,
        found: Option<ryn_api::Lookup>,
        context: LookupContext,
        cx: &mut Context<Self>,
    ) {
        if self.model.marks.apply_look_up_again(found, context) {
            self.popovers.lookup_measure = Rc::new(LookupMeasure {
                again: true,
                ..LookupMeasure::default()
            });
            let entry = self
                .model
                .marks
                .lookup
                .as_ref()
                .and_then(|p| p.lookup.readings.get(p.reading))
                .and_then(|r| r.entry.as_ref())
                .map(actions::spoken_entry);
            if let Some(entry) = entry {
                self.model.say(entry);
            }
            cx.notify();
        }
    }

    /// The lookup popover (`.lk`), placed under the term or above it. `term` is the
    /// first and the last line of the term in window coordinates.
    pub(super) fn render_lookup(
        &self,
        term: Option<(Rect, Rect)>,
        viewport: gpui::Size<gpui::Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let popover = self.model.marks.lookup.as_ref()?;
        let term = term?;
        let reading = popover.lookup.readings.get(popover.reading)?;
        let t = self.theme;
        // No dictionary is ready (`LinuxReaderLookup.dc.html`): the word, the offer of the
        // download, and no tabs.
        let none = popover.lookup.no_dictionary();
        let headword = popover.headword()?;
        let head = self.lookup_head(popover, reading, headword, none, window, cx);
        let width = f32::from(viewport.width);
        let height = f32::from(viewport.height);
        let measure = &self.popovers.lookup_measure;
        let (natural, body) = match measure.natural_height() {
            Some(natural) => (natural, measure.body_height()),
            None => (ESTIMATE, BODY_HEIGHT),
        };
        let place = placement(term, natural, body, width, 8.0, height - 8.0);
        let body = self.lookup_entry(reading, popover.reading, none, place.body, window, cx);
        let picker = popover.lookup.sources.len() > 1;
        let foot = self.lookup_foot(popover, reading, none, picker, cx);
        let sources_menu = self.lookup_sources_menu(popover, picker, cx);
        // The card of an entry is another tab trap than the card of the download (its id):
        // when the entry comes after the download, the new trap gives the focus to its first
        // control, and the focus does not stay on the gone button of the download.
        let card = div()
            .id(("lookup-card", usize::from(!none)))
            .debug_selector(|| "lookup-card".into())
            // For a screen reader a dialog with the word that it looks up. It is a trap, so
            // it takes the focus when it opens, and gives it back to the page when it
            // closes.
            .a11y(gpui::A11y::labeled(
                gpui::Role::Dialog,
                ryn_view::reader::selection::look_up_label(&reading.text),
            ))
            .tab_trap()
            // Space presses its buttons, and no key of the page acts on the page behind it:
            // Space on "Save to My Words" does not turn the page.
            .key_context(super::PANEL_CONTEXT)
            .occlude()
            .w(px(WIDTH))
            .flex()
            .flex_col()
            .rounded(px(t.shape.card))
            .bg(color(t.colors.panel))
            .text_color(color(t.colors.ink))
            .shadow(crate::theme::shadows(t.popover_shadow))
            .edge(t.sheet_edge)
            .font_family(t.text.body.family)
            .text_size(px(13.5))
            .line_height(px(20.25))
            .font_weight(FontWeight(t.text.body.weight))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .child(head)
            .child(body)
            .child(foot)
            .children(sources_menu);
        let measure = self.popovers.lookup_measure.clone();
        // Until a layout measured the popover, its place comes from an estimate: the
        // popover lays out but does not show, so it never shows in the wrong place. A
        // popover that gets new content is transparent then: it keeps its tab trap and the
        // focus in it (`LookupMeasure::again`).
        let measured = self.popovers.lookup_measure.natural_height().is_some();
        let again = self.popovers.lookup_measure.again;
        Some(
            div()
                .absolute()
                .left(px(place.left))
                .top(px(place.top))
                .when(!measured && again, |d| d.opacity(0.))
                .when(!measured && !again, |d| d.invisible())
                .on_children_prepainted(move |bounds, window, _| {
                    // A new height places the popover again. The window ignores a
                    // refresh while it draws, so the next frame asks for it.
                    let before = measure.natural_height();
                    measure.bounds.set(bounds.first().copied());
                    let after = measure.natural_height();
                    if before.zip(after).is_none_or(|(b, a)| (b - a).abs() > 0.5) {
                        window.on_next_frame(|window, _| window.refresh());
                    }
                })
                .child(card)
                .into_any_element(),
        )
    }

    /// The head of the lookup popover: the readings as tabs, the headword, the
    /// pronunciation with the speak button, and the form that the reader looked up. A
    /// reading without an entry has no speak button.
    fn lookup_head(
        &self,
        popover: &LookupPopover,
        reading: &Reading,
        headword: String,
        none: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let drawer = self.entry_drawer();
        let t = self.theme;
        let ink_2 = color(t.colors.ink_2);
        // The readings as a segmented control as wide as the popover (`.seg` in
        // `ReaderLookup`).
        let tabs = popover.has_tabs().then(|| {
            let mut seg = ui::seg(t).w_full().flex_nowrap();
            for (i, r) in popover.lookup.readings.iter().enumerate() {
                seg = seg.child(
                    ui::tab(t, ("lookup-tab", i), &r.text, None, i == popover.reading)
                        .flex_1()
                        .min_w_0()
                        .justify_center()
                        .on_click(cx.listener(move |view, _, _, cx| view.choose_reading(i, cx))),
                );
            }
            div().pt(px(10.)).px(px(12.)).flex().child(seg)
        });
        // "Looked up wadded" if the headword is another form and there are no tabs.
        let from = popover.looked_up_from().map(|text| {
            div()
                .mt(px(2.))
                .text_size(px(12.5))
                .line_height(px(18.75))
                .child(drawer.paragraph(
                    window,
                    &[
                        drawer.run(text!("reader-lookup-looked-up"), Piece::Plain, ink_2),
                        drawer.run(text, Piece::Strong, ink_2),
                    ],
                    12.5,
                    TEXT_WIDTH,
                    0.0,
                ))
        });
        let speaking = popover.speaking.then(|| {
            div()
                .debug_selector(|| "lookup-speaking".into())
                .flex_none()
                .text_size(px(11.5))
                .line_height(px(16.))
                .text_color(ink_2)
                .child(speaking_text(self.model.doc.voice.as_deref()))
        });
        let word = div()
            .debug_selector(|| "lookup-word".into())
            .font_family(crate::theme::ty::PROSE.family)
            .text_size(px(23.))
            .line_height(px(30.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(color(t.colors.ink))
            .child(headword);
        let say = || {
            ui::say(t, "lookup-say", popover.speaking)
                .debug_selector(|| "lookup-say".into())
                .on_click(cx.listener(|view, _, _, cx| view.toggle_speech(cx)))
        };
        let row = || div().flex().items_center().gap(px(6.));
        let rows: Vec<Div> = match &reading.entry {
            None => vec![word],
            // The speak button follows the pronunciation, on a line of its own. The 24 px
            // button stands 2 px out of the 20 px line above and below.
            Some(entry) if entry.pronunciation.is_some() => vec![
                word,
                row()
                    .h(px(20.))
                    .children(entry.pronunciation.clone().map(|p| drawer.pron(p)))
                    .child(say())
                    .children(speaking),
            ],
            // Without a pronunciation (a phrase), the button follows the headword on its
            // line (`ReaderLookup.dc.html`). A long headword wraps beside the button, and
            // the words of the speech then take a line of their own.
            Some(_) => vec![
                row()
                    .flex_wrap()
                    .child(row().max_w_full().child(word.min_w_0()).child(say()))
                    .children(speaking),
            ],
        };
        div().flex().flex_col().children(tabs).child(
            div()
                .flex()
                .flex_col()
                .pt(px(14.))
                // `.lk-b` of the popover without a dictionary: 16 px at the sides.
                .px(px(if none { 16. } else { 18. }))
                .pb(px(6.))
                .children(rows)
                .children(from),
        )
    }

    /// The body of the lookup popover: the entry, the offer of a dictionary, or the words
    /// of no entry.
    fn lookup_entry(
        &self,
        reading: &Reading,
        index: usize,
        none: bool,
        place_body: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let drawer = self.entry_drawer();
        let ink_2 = color(self.theme.colors.ink_2);
        match &reading.entry {
            Some(entry) => self
                .lookup_body(window, entry, index, place_body)
                .into_any_element(),
            None if none => self.no_dictionary_body(cx).into_any_element(),
            None => div()
                .px(px(18.))
                .pt(px(2.))
                .pb(px(16.))
                // The paragraphs inherit the 1.5 em first-line indent of the page's
                // paragraphs in the design system (`.prose p`).
                .child(
                    drawer
                        .paragraph(
                            window,
                            &[drawer.run(text!("reader-lookup-no-entry"), Piece::Plain, ink_2)],
                            13.5,
                            TEXT_WIDTH,
                            1.5 * 13.5,
                        )
                        .mb(px(6.)),
                )
                // On macOS, where to turn on more dictionaries of the system.
                .children(
                    turn_on_more(ryn_api::system::MAC)
                        .map(|line| drawer.quiet(window, line, 1.5 * 12.5).mb(px(6.))),
                )
                .into_any_element(),
        }
    }

    /// The foot of the lookup popover: the credit of the dictionary, the source or the
    /// picker of the dictionaries, Listen, and the save button.
    fn lookup_foot(
        &self,
        popover: &LookupPopover,
        reading: &Reading,
        none: bool,
        picker: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let ink_2 = color(t.colors.ink_2);
        let source: AnyElement = if none {
            // One line, in the size of the credit (`LinuxReaderLookup.dc.html`): beside
            // Listen and the save button, or in a row of its own over them if it is wider
            // than the room beside them ("A long path" of `LinuxLookupDownload.dc.html`).
            // A path wider than the whole foot wraps after a step: a cut after the first
            // step hides where the dictionaries are ("அமைப்புகள் ›…"). "…" only if it still
            // does not fit.
            div()
                .debug_selector(|| "lookup-foot-source".into())
                .min_w_0()
                .overflow_hidden()
                .text_size(px(11.5))
                .line_height(px(16.))
                .text_color(ink_2)
                .child(crate::fit::fit_text(
                    ryn_api::text_units::steps_after_words(text!("reader-lookup-settings-path")),
                    SETTINGS_PATH_LINES,
                ))
                .into_any_element()
        } else if picker {
            self.lookup_picker(&popover.lookup.source, popover.picking, cx)
                .into_any_element()
        } else {
            div()
                .debug_selector(|| "lookup-foot-source".into())
                .min_w_0()
                .overflow_hidden()
                .text_size(px(12.5))
                .text_color(ink_2)
                .child(crate::fit::fit_text(popover.lookup.source.clone(), 1))
                .into_any_element()
        };
        let save = popover
            .can_save(self.model.doc.private)
            .then(|| self.lookup_save(reading.saved, cx));
        // The picker starts 8 px into the left padding, and the save button ends 8 px into
        // the right padding (`margin-left: -8px`, `margin-right: -8px`): the padding gives
        // the room, as GPUI ignores a negative margin at the edge of the row.
        // An entry of a dictionary whose licence asks for a credit (Open English WordNet) shows
        // it over the row of the foot.
        let credit = reading
            .entry
            .as_ref()
            .and_then(|entry| self.model.doc.credits.get(&entry.source))
            .cloned()
            .map(|text| {
                div()
                    .debug_selector(|| "lookup-credit".into())
                    .pt(px(8.))
                    .px(px(16.))
                    .text_size(px(11.5))
                    .line_height(px(16.))
                    .text_color(ink_2)
                    .child(text)
            });
        div()
            .flex()
            .flex_col()
            .border_t(px(t.shape.border))
            .border_color(color(t.colors.line))
            .children(credit)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_x(px(8.))
                    .min_h(px(44.))
                    .pl(px(if picker { 10. } else { 16. }))
                    .pr(px(if save.is_some() { 10. } else { 16. }))
                    // The text takes the free room of the row, so only the 8 px gap of
                    // `.lk-f` separates it from Listen: a spacer of its own would add a
                    // second gap, and cut "Settings › Reading › Look up" in a wider face
                    // (`LinuxLookupDownload.dc.html`).
                    // Without a dictionary, the path starts at the width of its one line
                    // (`.lk-path`), and the row wraps (`.lk-f`): a path that does not fit
                    // beside Listen and the save button takes the first row, 4 px over
                    // them, whatever the language and the face. One row keeps its 44 px.
                    .when(none, |row| row.flex_wrap().gap_y(px(4.)).py(px(8.)))
                    .child(
                        div()
                            .map(|column| {
                                if none {
                                    column.flex_auto()
                                } else {
                                    column.flex_1()
                                }
                            })
                            .min_w_0()
                            .flex()
                            .items_center()
                            .child(source),
                    )
                    // Listen and the save button stay together at the right of the foot
                    // (`.lk-act`), also on a row of their own.
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(px(8.))
                            .ml_auto()
                            // Listen from here: the voice reads from the looked-up word
                            // (`ReaderLookup.dc.html`).
                            .child(
                                ui::button("lookup-listen", Kind::Ghost)
                                    .size(ui::Size::Small)
                                    .icon(Icon::Headphones)
                                    .tooltip(text!("reader-lookup-listen-tip"))
                                    .build(t)
                                    .debug_selector(|| "lookup-listen".into())
                                    .on_click(
                                        cx.listener(|view, _, _, cx| view.listen_from_lookup(cx)),
                                    ),
                            )
                            .children(save),
                    ),
            )
    }

    /// The menu of the dictionaries, over the foot (`.lk .menu`): the dictionary of the
    /// lookup first, then the others in the order.
    fn lookup_sources_menu(
        &self,
        popover: &LookupPopover,
        picker: bool,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let t = self.theme;
        (picker && popover.picking).then(|| {
            let mut menu = ui::menu(t, "lookup-sources")
                .absolute()
                .left(px(8.))
                .bottom(px(40.))
                .w(px(300.));
            for (i, name) in popover.lookup.sources.iter().enumerate() {
                let picked = name.clone();
                menu = menu.child(
                    ui::menu_item(
                        t,
                        ("lookup-source", i),
                        name,
                        *name == popover.lookup.source,
                    )
                    .on_click(
                        cx.listener(move |view, _, _, cx| view.pick_dictionary(picked.clone(), cx)),
                    ),
                );
            }
            menu
        })
    }

    pub(super) fn render_word_menu(
        &self,
        viewport: gpui::Size<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let menu = self.popovers.word_menu.as_ref()?;
        if menu.storing
            && self.model.marks.lookup.is_some()
            && self.popovers.lookup_measure.natural_height().is_some()
        {
            // The Look up dialog that an item opened shows in this frame and takes the
            // focus: the menu goes in the same frame, so the page never has the focus
            // between them (`ReaderView::open_reading`).
            let this = cx.entity().downgrade();
            cx.defer(move |cx| {
                this.update(cx, |view, cx| {
                    if view.popovers.word_menu.as_ref().is_some_and(|m| m.storing)
                        && view.model.marks.lookup.is_some()
                    {
                        view.popovers.word_menu = None;
                        cx.notify();
                    }
                })
                .ok();
            });
            return None;
        }
        let t = self.theme;
        let (x, y) = menu.at;
        let text = self
            .model
            .acted_text(menu.target.range(), self.text_chapter())
            .unwrap_or_default();
        // The menu of a highlight says its colour and its note: nothing else on the page or
        // in the menu says them.
        let highlight = match &menu.target {
            MenuTarget::Highlight { id, .. } => {
                self.model.pages.placed_highlight(self.text_chapter(), id)
            }
            MenuTarget::Selection(_) => None,
        };
        let colour = highlight.map(|h| h.color);
        let note = highlight.and_then(|h| h.note.as_deref());
        let on_highlight = colour.is_some();
        // The name of the menu quotes the text as the page speaks it: a formula is its
        // words, in the menu as on the page, not "d=3.57h".
        let spoken_text = self
            .model
            .spoken_acted_text(menu.target.range(), self.text_chapter())
            .unwrap_or_default();
        let spoken_menu =
            ryn_view::reader::selection::spoken_menu(&menu.target, &spoken_text, colour, note);
        let lines = menu.items();
        let mut index = 0;
        let mut rows = 0.0;
        let mut rules = 0.0;
        let mut children: Vec<AnyElement> = Vec::new();
        for line in lines {
            let Some(item) = line else {
                rules += 1.0;
                children.push(ui::menu_rule(t).into_any_element());
                continue;
            };
            let action = match item {
                MenuItem::LookUp(i) => ui::menu_action(
                    ("look-up", i),
                    Icon::Book,
                    ryn_view::reader::selection::look_up_label(&menu.lookup.readings[i].text),
                ),
                MenuItem::Highlight => ui::menu_action(
                    "menu-highlight",
                    Icon::Highlight,
                    text!("reader-menu-highlight"),
                )
                .swatch(t.colors.swatch(self.model.marks.new_color)),
                MenuItem::AddNote => {
                    ui::menu_action("menu-add-note", Icon::Note, text!("reader-menu-add-note"))
                }
                MenuItem::EditNote => {
                    ui::menu_action("menu-edit-note", Icon::Note, text!("reader-menu-edit-note"))
                }
                MenuItem::Copy => {
                    ui::menu_action("menu-copy", Icon::Copy, text!("reader-menu-copy")).kbd("⌘C")
                }
                MenuItem::Find => ui::menu_action(
                    "menu-find",
                    Icon::Search,
                    ryn_view::reader::selection::find_label(&text),
                ),
                MenuItem::DeleteHighlight => ui::menu_action(
                    "menu-delete",
                    Icon::Trash,
                    text!("reader-menu-delete-highlight"),
                )
                .danger(),
            };
            let built = action.hovered(menu.hovered == Some(index)).build(t);
            // "Look up" acts on the word under the start of the selection, not on the
            // selection: a screen reader hears "the word", so that "Look up “It”" does not
            // sound like an item for the selection "It".
            let built = match item {
                MenuItem::LookUp(i) => built.a11y(gpui::A11y::labeled(
                    gpui::Role::MenuItem,
                    text!(
                        "reader-menu-look-up-spoken",
                        word = menu.lookup.readings[i].text.as_str()
                    ),
                )),
                // On a highlight, the dialog of its note also has its colour: the item says
                // so.
                MenuItem::AddNote | MenuItem::EditNote if on_highlight => {
                    built.a11y(gpui::A11y::labeled(
                        gpui::Role::MenuItem,
                        if item == MenuItem::AddNote {
                            text!("reader-menu-add-note-colour-spoken")
                        } else {
                            text!("reader-menu-edit-note-colour-spoken")
                        },
                    ))
                }
                _ => built,
            };
            children.push(
                built
                    .on_click(cx.listener(move |view, _, window, cx| {
                        view.choose_menu_item(item, window, cx)
                    }))
                    .into_any_element(),
            );
            index += 1;
            rows += 1.0;
        }
        let width = f32::from(viewport.width);
        let height = f32::from(viewport.height);
        let left = x.min(width - MENU_WIDTH - 8.0).max(8.0);
        let top = y
            .min(height - (12.0 + 34.0 * rows + 13.0 * rules) - 8.0)
            .max(8.0);
        let measure = self.popovers.lookup_measure.clone();
        Some(
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .on_children_prepainted(move |bounds, _, _| {
                    measure.menu_bounds.set(bounds.first().copied());
                })
                .child(
                    ui::menu(t, "word-menu")
                        .debug_selector(|| "word-menu".into())
                        // The menu says the words that it acts on, so that a screen reader
                        // knows the target of its items.
                        .a11y(gpui::A11y::labeled(gpui::Role::Menu, spoken_menu))
                        .w(px(MENU_WIDTH))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
                        .children(children),
                )
                .into_any_element(),
        )
    }
}

/// The lines of `text` as byte ranges: the first no wider than `first`, the others no
/// wider than `limit`. A line breaks at the last space where it still fits, or next to a
/// Chinese or Japanese character (`ryn_text::line_break`), or else between graphemes:
/// text without spaces, such as a long URL, never runs past the limit. `fits` tells if a
/// range fits a limit, as it is shaped.
fn wrap_ranges(
    text: &str,
    first: f32,
    limit: f32,
    fits: &mut dyn FnMut(Range<usize>, f32) -> bool,
) -> Vec<Range<usize>> {
    let mut lines: Vec<Range<usize>> = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let limit = if lines.is_empty() { first } else { limit };
        if fits(start..text.len(), limit) {
            lines.push(start..text.len());
            break;
        }
        let rest = &text[start..];
        let next = crate::fit::wrap_end(rest, &mut |end| {
            fits(start..start + rest[..end].trim_end().len(), limit)
        });
        lines.push(start..start + rest[..next].trim_end().len());
        start += next;
        start += text[start..].len() - text[start..].trim_start_matches(' ').len();
    }
    lines
}

/// `text` on at most `max` lines, the first no wider than `first` and the others no
/// wider than `limit`. If the text goes on, the last line ends with "…" after its last
/// whole word, or between graphemes if it has one word (`-webkit-line-clamp`).
fn clamp_lines(
    text: &str,
    first: f32,
    limit: f32,
    max: usize,
    width_of: &mut dyn FnMut(&str) -> f32,
) -> Vec<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let ranges = wrap_ranges(&text, first, limit, &mut |range, limit| {
        width_of(&text[range]) <= limit
    });
    let mut lines: Vec<String> = ranges
        .iter()
        .take(max)
        .map(|r| text[r.clone()].to_owned())
        .collect();
    if ranges.len() > max
        && let Some(last) = lines.last_mut()
    {
        let limit = if max == 1 { first } else { limit };
        loop {
            let ended = format!("{last}…");
            if width_of(&ended) <= limit || last.graphemes(true).count() <= 1 {
                *last = ended;
                break;
            }
            match last.rfind(' ') {
                Some(cut) => last.truncate(cut),
                None => {
                    let cut = last
                        .grapheme_indices(true)
                        .next_back()
                        .map_or(0, |(i, _)| i);
                    last.truncate(cut);
                }
            }
        }
    }
    lines
}

#[cfg(test)]
#[path = "lookup_tests.rs"]
mod tests;
