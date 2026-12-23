//! The book reader. It lays out the render tree that the backend gives, divides it into
//! pages, shows one or two pages, and turns pages with an animation. It holds no
//! business logic: the render tree, the highlights, and the reading position come from
//! the backend.

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Context, Div, EventEmitter, FocusHandle, Focusable, Hsla, KeyBinding,
    ListAlignment, ListState, MouseButton, MouseDownEvent, ObjectFit, RenderImage, ScrollDelta,
    ScrollHandle, ScrollWheelEvent, SharedString, Stateful, TouchPhase, Window, actions, div,
    image_cache, img, linear_color_stop, linear_gradient, prelude::*, px, retain_all,
};
use ryn_api::{
    ApiResult, Backend, BookId, HighlightColor, LibraryId, PageTheme, PageTurn, ReaderBook,
    ReaderFont, ReaderMargins, ReaderSettings, ReadingView, RenderChapter,
};

pub mod bar;
pub mod bars;
pub mod bookmarks;
pub mod canvas;
pub mod canvas_a11y;
pub mod contents;
mod continuous;
mod desk;
pub mod find;
pub mod flow;
pub mod full_screen;
mod go_to_page;
mod keyselect;
mod links;
mod listen;
pub mod lookup;
mod lookup_ops;
mod notes;
mod open;
mod pages;
mod paint;
mod pause;
mod place;
mod pointer;
pub mod popover;
pub mod print;
mod script_offer;
pub mod shapes;
pub mod sheet;
pub mod snapshot;
pub mod source;
pub mod text;

pub use desk::{ListenMenu, ReaderFindUi, ReaderNote, ReaderPanels, ReaderPointer, ReaderPopovers};
pub use pause::PLACE_PAUSE;
pub(crate) use place::pending_close;
pub use ryn_view::reader::TURN_BUTTONS_WIDTH;
pub use ryn_view::reader::geometry::{
    COMIC_FOOTER_HEIGHT, CONTENTS_WIDTH, FOOTER_HEIGHT, Geometry, TOOLBAR_HEIGHT, TWO_PAGE_WIDTH,
    geometry,
};
pub use ryn_view::reader::model::{HighlightPopover, SpreadRef};

use ryn_text::text;
use ryn_view::reader::geometry::{HEAD_HEIGHT, NUMBER_HEIGHT};
use ryn_view::reader::model::{LayoutKey, ReaderModel, ShownNumbers, Turn};
use ryn_view::reader::{curl, layout, selection, turn};

use crate::assets::{Icon, icon};
use crate::background;
use crate::fit::fit_text;
use crate::input::{InputEvent, TextInput};
use crate::theme::{self, Theme};
use crate::ui::{self, Kind, Size, TextStyled};
use canvas::{GpuiMeasure, PageCanvas, PageColors};
use curl::CurlStyle;
use desk::{ReaderPaint, ReaderTasks, ReaderToast};
use layout::{ChapterLayout, Measure, Need, Rect, Spaced, Spacing};
pub use lookup::{EntryDrawer, LookupContext, LookupPopover, POS_STYLE, WordMenu};
use ryn_view::reader::keyselect::KeyStep;
pub use selection::{MenuItem, MenuTarget};
use sheet::SheetCanvas;
use turn::{Direction, TurnFrame};

actions!(
    readwyn_reader,
    [
        NextPage,
        PreviousPage,
        NextPageByArrow,
        PreviousPageByArrow,
        CloseReader,
        FindInBook,
        FindNext,
        FindPrevious,
        BackToReading,
        LineUp,
        LineDown,
        StartOfBook,
        EndOfBook,
        ToggleBookmark,
        PlayPause,
        SelectNextCharacter,
        SelectPreviousCharacter,
        SelectNextWord,
        SelectPreviousWord,
        SelectNextLine,
        SelectPreviousLine,
        NextColour,
        PreviousColour,
        LeaveBar,
        LeaveNote,
        CaretNextWord,
        CaretPreviousWord,
        StartOfText,
        EndOfText,
        SelectLineStart,
        SelectLineEnd,
        LeaveFullScreen
    ]
);

// Not UI text: a key context.
pub const READER_CONTEXT: &str = "Reader";
/// The key context of the reader in full screen: Escape leaves full screen.
// Not UI text: a key context.
const FULL_SCREEN_CONTEXT: &str = "Reader full_screen";
/// The key context of the colour dots of a popover: a radio group, where the arrow keys
/// move through the colours.
// Not UI text: a key context.
pub const COLOURS_CONTEXT: &str = "Colours";
/// The key context of a row of tabs in the reader (the tabs of the contents panel): the arrow
/// keys choose a tab there and do not turn the page.
// Not UI text: a key context.
pub const TABS_CONTEXT: &str = "ReaderTabs";
/// The key context of the bars of the reader: the top bar, the footer, and the player
/// bar. Space presses the control of a bar that has the focus, and Escape gives the focus
/// back to the page.
// Not UI text: a key context.
pub const BAR_CONTEXT: &str = "ReaderBar";
/// The key context of a panel over the pages (the Text panel): its controls take the arrow
/// keys and Space, and the page under it does not turn.
// Not UI text: a key context.
pub const PANEL_CONTEXT: &str = "ReaderPanel";
/// The stable key of the node of what the reader says (`ReaderModel::say`); the number of
/// the message changes it.
const SAID_KEY: u64 = 0x7265_6164_6572_7361;

/// The key bindings of the reader. A key binding of a screen wins over the key listener of
/// an element in it, so the page keys exclude the context `Menu`
/// (`Reader && !TextInput && !Menu && …`): the arrow keys then move through an open menu. A
/// predicate of a key binding tests the innermost key context: `Reader && Colours` never
/// matches, because `Reader` and `Colours` are two contexts, so the colour keys of the
/// reader name only `Colours` ([`COLOURS_CONTEXT`]). The comic reader excludes `Menu` too.
pub fn bindings() -> Vec<KeyBinding> {
    // The page keys do not apply while a text field in the reader (the note editor) or a
    // menu has the focus: there, Space and the arrow keys edit the text or move through
    // the items. In a row of tabs (`TABS_CONTEXT`), the arrow keys choose a tab, and Space
    // presses the tab. In the colour dots of a popover, the arrow keys pick a colour. A
    // predicate tests the innermost context, so the colour keys name only `Colours`.
    // Not UI text: a predicate of key contexts.
    let pages = Some("Reader && !TextInput && !Menu && !ReaderTabs && !ReaderPanel");
    // Space and Shift-Space turn the page, except on a control of a bar: there Space
    // presses the control, as on every other button.
    // Not UI text: a predicate of key contexts.
    let space = Some("Reader && !TextInput && !Menu && !ReaderTabs && !ReaderBar && !ReaderPanel");
    let colours = Some(COLOURS_CONTEXT);
    // → and ← turn the page. On Linux they keep the caret of the screen reader where it is
    // (`ReaderView::arrow_turn`): Orca says one character for the caret move after these
    // keys, a stray letter after each turn. On macOS they move the caret to the start of
    // the spread, as the other page keys do, and the menu Go shows → for Next Page.
    let (right, left) = if bars::FOCUS_SAYS_ITS_DESCRIPTION {
        (
            crate::keys::binding("right", NextPageByArrow, pages),
            crate::keys::binding("left", PreviousPageByArrow, pages),
        )
    } else {
        (
            crate::keys::binding("right", NextPage, pages),
            crate::keys::binding("left", PreviousPage, pages),
        )
    };
    vec![
        crate::keys::binding("right", NextColour, colours),
        crate::keys::binding("down", NextColour, colours),
        crate::keys::binding("left", PreviousColour, colours),
        crate::keys::binding("up", PreviousColour, colours),
        right,
        crate::keys::binding("space", NextPage, space),
        crate::keys::binding("pagedown", NextPage, pages),
        left,
        crate::keys::binding("shift-space", PreviousPage, space),
        crate::keys::binding("pageup", PreviousPage, pages),
        crate::keys::binding("up", LineUp, pages),
        crate::keys::binding("down", LineDown, pages),
        // ⌥← and ⌥→ (Ctrl+← and Ctrl+→ on Linux) move the caret of the screen reader by
        // a word, as in a text.
        crate::keys::binding("alt-right", CaretNextWord, pages),
        crate::keys::binding("alt-left", CaretPreviousWord, pages),
        // Home and End: the start and the end of the line of the caret of the screen reader
        // in the view Pages, the start and the end of the book in the view Scroll. With
        // Shift they select to the start or the end of the line.
        crate::keys::binding("home", StartOfBook, pages),
        crate::keys::binding("end", EndOfBook, pages),
        crate::keys::binding("shift-home", SelectLineStart, pages),
        crate::keys::binding("shift-end", SelectLineEnd, pages),
        // ⌘↑ and ⌘↓ (Ctrl+Home and Ctrl+End on Linux), the keys of the start and the end
        // of a document, in both views: Home and End move only the column of the view Scroll.
        crate::keys::binding("cmd-up", StartOfText, pages),
        crate::keys::binding("cmd-down", EndOfText, pages),
        crate::keys::binding("escape", CloseReader, Some(READER_CONTEXT)),
        // In full screen, Escape on the page leaves full screen; the book stays open.
        crate::keys::binding("escape", LeaveFullScreen, Some("Reader && full_screen")),
        // Escape in the note editor drops the typed text. `CloseReader` stores it: the menu
        // has that action too.
        crate::keys::binding("escape", LeaveNote, Some("Reader && note_editor")),
        // Escape on a control of a bar closes what is open, else gives the focus back to
        // the page: only Escape on the page closes the book.
        crate::keys::binding("escape", LeaveBar, Some(BAR_CONTEXT)),
        crate::keys::binding("cmd-f", FindInBook, Some(READER_CONTEXT)),
        crate::keys::binding("cmd-g", FindNext, Some(READER_CONTEXT)),
        crate::keys::binding("cmd-shift-g", FindPrevious, Some(READER_CONTEXT)),
        crate::keys::binding("cmd-[", BackToReading, Some(READER_CONTEXT)),
        crate::keys::binding("cmd-d", ToggleBookmark, Some(READER_CONTEXT)),
        crate::keys::binding(
            contents::SHOW_HIGHLIGHTS_KEY,
            contents::ShowHighlights,
            Some(READER_CONTEXT),
        ),
        // Edit › Copy: the action of a text field, so that a focused field takes it first.
        crate::keys::binding("cmd-c", crate::input::Copy, pages),
        // Shift+→ and Shift+← select one character, as in a text, not a word.
        crate::keys::binding("shift-right", SelectNextCharacter, pages),
        crate::keys::binding("shift-left", SelectPreviousCharacter, pages),
        crate::keys::binding("shift-down", SelectNextLine, pages),
        crate::keys::binding("shift-up", SelectPreviousLine, pages),
        // ⌥⇧→ and ⌥⇧← (Ctrl+Shift+→ and Ctrl+Shift+← on Linux), the keys that select by a
        // word in a text, select by a word too.
        crate::keys::binding("alt-shift-right", SelectNextWord, pages),
        crate::keys::binding("alt-shift-left", SelectPreviousWord, pages),
        // While the player bar shows, Space pauses and goes on (`ReaderListening.dc.html`).
        // It comes after the page keys: the later binding wins. On a control of a bar or of
        // a panel over the pages (the Text panel, Look up, the Highlight dialog), Space
        // presses the control.
        crate::keys::binding(
            "space",
            PlayPause,
            Some("Reader && listening && !TextInput && !ReaderBar && !ReaderPanel"),
        ),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
}

/// A press held this long, and moved less than [`DRAG_DISTANCE`], looks up the word under
/// the pointer.
pub const HOLD: Duration = Duration::from_millis(300);
/// A press that moves this far is a drag: it selects.
pub const DRAG_DISTANCE: f32 = 4.0;

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub page: theme::Rgba,
    /// Around the pages.
    pub chrome: theme::Rgba,
    pub text: theme::Rgba,
    pub muted: theme::Rgba,
    /// A link of the book: the colour `accent-ink` of the page.
    pub link: theme::Rgba,
    pub rule: theme::Rgba,
    pub spine: theme::Rgba,
    pub selection: theme::Rgba,
    pub dark: bool,
}

/// The reader colours of a theme: `reader-page`, `reader-ground`, `reader-ink`,
/// `reader-ink-2`, `accent-ink` for links, and `spine`. The selection is `sel`.
pub fn palette(theme: &Theme) -> Palette {
    let c = &theme.colors;
    Palette {
        page: c.reader_page,
        chrome: c.reader_ground,
        text: c.reader_ink,
        muted: c.reader_ink_2,
        link: c.accent_ink,
        rule: c.line,
        spine: c.spine,
        selection: c.sel,
        dark: theme.dark,
    }
}

/// The theme of the reader: the app theme, or for the page theme Light, Sepia, or Dark
/// the theme of that colour with the app's accent. The whole reader takes it: the
/// ground, the sheet, the bars, and the popovers, so the bars read on the ground.
pub fn reader_theme(page: PageTheme, app: &'static Theme) -> &'static Theme {
    match page {
        PageTheme::App => app,
        PageTheme::Light => Theme::of(false, app.accent),
        PageTheme::Sepia => Theme::sepia(app.accent),
        PageTheme::Dark => Theme::of(true, app.accent),
        PageTheme::HighContrast => Theme::high_contrast(app.dark, app.accent),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaderPanel {
    Contents,
    Settings,
}

#[derive(Debug, Clone, Copy)]
struct Press {
    at: gpui::Point<gpui::Pixels>,
    offset: Option<u32>,
    /// The character under the pointer, if it is on a word: a hold looks it up.
    character: Option<u32>,
    /// The number of the press, so the hold timer knows that its press goes on.
    serial: u64,
    moved: bool,
    /// The pointer at the last move of the button.
    pointer: gpui::Point<gpui::Pixels>,
    /// The press closed a popover. A drag still selects; a click does nothing else.
    dismissed: bool,
    /// The hold looked up the word: the release does nothing else.
    held: bool,
}

/// What the close of a book stores, until the window or the reader takes it.
pub type PendingClose = Arc<parking_lot::Mutex<Option<ryn_view::reader::place::BookClose>>>;

pub enum ReaderEvent {
    AddFile(LibraryId),
    /// The book closed. The window takes what the close stores and runs it
    /// ([`ryn_view::reader::place::finish_close`]); if it does not, the reader runs it.
    Closed(PendingClose),
}

const COUNT_PAUSE: Duration = Duration::from_millis(4);
/// The time without a move after which the column of the view Scroll is at rest. The first
/// frame at rest on a new page stores the position and asks for the time left, as a new
/// spread does (`ReaderModel::settle`). A move inside a page stores nothing. A jump
/// stores its place at once, and the close stores the exact place. Private reading stores
/// nothing (`ReaderModel::save_position_request`).
const COLUMN_REST: Duration = Duration::from_millis(400);
/// The pictures that the view Scroll keeps decoded: a view and the views next to it, not
/// every image of the book. The view Pages keeps every image until the book closes.
const COLUMN_IMAGES: usize = 24;

pub struct ReaderView {
    backend: Arc<dyn Backend>,
    /// The state of the reader that every front end shares: the book, the pages, the
    /// place, the marks, and the find bar.
    pub model: ReaderModel,
    focus: FocusHandle,
    /// The app theme of the last render.
    theme: &'static Theme,
    pub pointer: ReaderPointer,
    pub note: ReaderNote,
    pub popovers: ReaderPopovers,
    pub panels: ReaderPanels,
    pub find_ui: ReaderFindUi,
    toast: ReaderToast,
    tasks: ReaderTasks,
    paint: ReaderPaint,
    /// The pause of the place of the page for a screen reader (`pause`).
    pause: pause::PlacePause,
    /// The fonts of the scripts, for the offer of a font (`ReaderScriptOffer.dc.html`).
    languages: ryn_view::languages::LanguagesState,
    /// Full screen: the bars hide (`full_screen`).
    pub full_screen: full_screen::FullScreenUi,
}

#[derive(Debug, Clone, PartialEq)]
struct FootnoteRef {
    /// The text of the reference: "1", "*".
    label: String,
    /// The note in the book: "Go to the note" shows it.
    chapter: u32,
    offset: u32,
    /// The box of the reference, in window coordinates.
    at: Option<Rect>,
}

pub(super) struct ShownPage {
    pub chapter: u32,
    pub page: Arc<layout::Page>,
    pub left: f32,
    pub top: f32,
    /// Under this line of the window the next page of the column starts.
    pub bottom: f32,
}

/// The pictures of the sheet that a curl turn moves.
struct Sheets {
    from: SpreadRef,
    to: SpreadRef,
    front: Arc<RenderImage>,
    back: Arc<RenderImage>,
}

/// The pictures of a curl turn's sheet, ready to paint on any thread.
struct SheetJob {
    from: SpreadRef,
    to: SpreadRef,
    look: snapshot::PageLook,
    front: (snapshot::OwnedArt, snapshot::Side),
    back: (snapshot::OwnedArt, snapshot::Side),
    pictures: Arc<snapshot::Pictures>,
}

impl SheetJob {
    fn paint(self) -> Sheets {
        let picture = |(art, side): &(snapshot::OwnedArt, snapshot::Side)| {
            snapshot::paint(&art.art(), &self.look, *side, &self.pictures).into_image()
        };
        Sheets {
            from: self.from,
            to: self.to,
            front: picture(&self.front),
            back: picture(&self.back),
        }
    }
}

impl EventEmitter<ReaderEvent> for ReaderView {}

impl Focusable for ReaderView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

fn color(value: theme::Rgba) -> Hsla {
    theme::color(value)
}

impl ReaderView {
    pub fn new(
        backend: Arc<dyn Backend>,
        library: LibraryId,
        book: ReaderBook,
        settings: ReaderSettings,
        cx: &mut Context<Self>,
    ) -> ReaderView {
        Self::new_as(backend, library, book, settings, false, cx)
    }

    /// [`Self::new`], that reads privately if `private` is true.
    pub fn new_as(
        backend: Arc<dyn Backend>,
        library: LibraryId,
        book: ReaderBook,
        settings: ReaderSettings,
        private: bool,
        cx: &mut Context<Self>,
    ) -> ReaderView {
        Self::with_first_chapter(backend, library, book, None, settings, private, cx)
    }

    /// [`Self::new_as`] with the chapter that the open of the book read with it
    /// ([`ryn_view::reader::open::FirstChapter`]): the reader does not read that chapter
    /// again.
    pub fn with_first_chapter(
        backend: Arc<dyn Backend>,
        library: LibraryId,
        book: ReaderBook,
        first: Option<ryn_view::reader::open::FirstChapter>,
        settings: ReaderSettings,
        private: bool,
        cx: &mut Context<Self>,
    ) -> ReaderView {
        let mut model =
            ReaderModel::open(source::Source::Library(library), book, settings, private);
        if let Some(first) = first {
            model.keep_first_chapter(first);
        }
        Self::with_model(backend, model, cx)
    }

    /// The reader of a book file outside every library: it reads privately, and its bar
    /// offers the add.
    pub fn for_file(
        backend: Arc<dyn Backend>,
        file: source::OutsideFile,
        book: ReaderBook,
        settings: ReaderSettings,
        cx: &mut Context<Self>,
    ) -> ReaderView {
        Self::with_model(backend, ReaderModel::for_file(file, book, settings), cx)
    }

    fn with_model(
        backend: Arc<dyn Backend>,
        mut model: ReaderModel,
        cx: &mut Context<Self>,
    ) -> ReaderView {
        model.marks.unsaved = crate::shared::unsaved_notes(cx);
        // The window focuses the reader when it shows it.
        let focus = cx.focus_handle();
        let chapter = model.place.spread.chapter;
        let note_scroll = ScrollHandle::new();
        let highlights_tab = model.has_highlights_tab();
        let mut view = ReaderView {
            backend,
            model,
            focus,
            theme: theme::Theme::default_theme(),
            paint: ReaderPaint {
                column_images: crate::images::RecentImages::with_keep(cx, COLUMN_IMAGES),
                sheets: None,
                stale_pictures: Vec::new(),
                pictures: Arc::new(snapshot::Pictures::default()),
                measure: None,
                shapes: Rc::default(),
                shaped_for: None,
                next_asked: None,
                links: Default::default(),
                chapter_text: None,
                on_reach: None,
                offer_height: Rc::default(),
            },
            pointer: ReaderPointer {
                press: None,
                press_serial: 0,
                swipe: turn::Swipe::default(),
                scrub: None,
                track_bounds: Rc::default(),
                hover_address: None,
            },
            popovers: ReaderPopovers {
                selection_open: false,
                word_menu: None,
                footnote: None,
                footnote_ref: None,
                footnote_scroll: ScrollHandle::new(),
                footnote_focus: cx.focus_handle().tab_stop(true),
                lookup_measure: Rc::default(),
                listen_menu: None,
                voice_picker: None,
                go_to_page: None,
            },
            note: ReaderNote {
                focus_note: false,
                focus_popover: false,
                focus_pages: false,
                popover_focus: cx.focus_handle().tab_stop(true),
                note_input: cx.new(|cx| {
                    TextInput::multiline(text!("reader-note-placeholder"), cx)
                        .bare()
                        .min_height(popover::NOTE_INPUT_MIN)
                        .reveal_in(note_scroll.clone())
                }),
                note_scroll,
            },
            find_ui: ReaderFindUi {
                find_input: cx
                    .new(|cx| TextInput::new(text!("reader-find-placeholder"), cx).bare()),
                focus_find: false,
                list: ListState::new(0, ListAlignment::Top, px(find::OVERDRAW)),
                list_target: None,
                list_top: 0,
                bar_middle: Rc::default(),
                typing: None,
            },
            panels: ReaderPanels {
                panel: None,
                turn_menu: false,
                customize: false,
                text_row: None,
                contents_open: HashSet::new(),
                contents_tab: bookmarks::ContentsTab::default(),
                focus_contents: false,
                contents_tabs: cx.focus_handle(),
                // The contents panel opens with the focus in this field, after the tabs.
                // Orca says no description of a panel: the field says where the tabs are.
                contents_input: cx.new(|cx| {
                    TextInput::new(text!("reader-contents-placeholder"), cx)
                        .bare()
                        .passes_arrows()
                        .a11y_description(contents::panel_spoken(highlights_tab))
                }),
                contents_query: String::new(),
                text_focus: std::array::from_fn(|_| cx.focus_handle()),
                back_focus: cx.focus_handle(),
                size_focus: cx.focus_handle(),
                customize_focus: cx.focus_handle(),
                focus_text: None,
                bookmark_hover: None,
                bookmark_row_focus: None,
                bookmark_focus: cx.focus_handle(),
                focus_bookmark: false,
                bookmark_removed: false,
                highlights: contents::HighlightsPanel::new(cx),
                fonts_folder: None,
            },
            toast: ReaderToast {
                hovered: false,
                focus: cx.focus_handle(),
                focused: false,
                hide: None,
            },
            tasks: ReaderTasks {
                counting: None,
                settling: None,
                edge_timer: None,
                sheet_task: None,
                offer_poll: None,
                listen_poll: None,
                shaping: None,
                script_poll: None,
            },
            languages: ryn_view::languages::LanguagesState::default(),
            pause: pause::PlacePause::default(),
            full_screen: full_screen::FullScreenUi::default(),
        };
        cx.subscribe(
            &view.panels.contents_input,
            |view, _, event: &InputEvent, cx| {
                if let InputEvent::Changed(text) = event {
                    view.panels.contents_query = text.clone();
                    view.say_contents_filter();
                    cx.notify();
                }
            },
        )
        .detach();
        cx.subscribe(
            &view.find_ui.find_input,
            |view, _, event: &InputEvent, cx| match event {
                InputEvent::Changed(text) => view.find_changed(text, cx),
                InputEvent::Submitted(_) => view.step_match(true, cx),
            },
        )
        .detach();
        cx.subscribe(&view.note.note_input, |view, _, event: &InputEvent, cx| {
            if let InputEvent::Submitted(_) = event {
                view.save_note(cx);
            }
        })
        .detach();
        // A screen reader hears the keys of the page once, when the book opens: the keys
        // that read, turn, and select need no guess.
        view.say_keys();
        view.load_chapter(chapter, cx);
        view.load_dictionaries(cx);
        view.load_script_fonts(cx);
        view
    }

    fn call<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        self.call_quietly(cx, work, move |view, value, cx| {
            done(view, value, cx);
            true
        });
    }

    /// Runs `work` on a background thread, then `done` on the main thread. The reader
    /// draws again if `done` returns true, or if `work` fails: the footer shows the
    /// error.
    fn call_quietly<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) -> bool + 'static,
    ) {
        self.call_result(cx, work, move |view, result, cx| match result {
            Ok(value) => done(view, value, cx),
            Err(error) => {
                view.model
                    .doc
                    .notices
                    .show(ryn_view::reader::source::Notice::failure(error.message));
                true
            }
        });
    }

    /// Runs `work` on a background thread, then `done` with its result on the main thread.
    /// The reader draws again if `done` returns true. `done` shows an error itself.
    fn call_result<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, ApiResult<T>, &mut Context<Self>) -> bool + 'static,
    ) {
        background::run(&self.backend, cx, work, |view, result, cx| {
            if done(view, result, cx) {
                cx.notify();
            }
        })
        .detach();
    }

    /// The room of the bars above and under the pages: the top bar and the footer, or in
    /// full screen the ground of `ReaderFullScreen.dc.html`. The top of the room of the pages
    /// in the window is the first.
    pub fn bars_room(&self) -> (f32, f32) {
        if self.full_screen.on() {
            (full_screen::GROUND_TOP, full_screen::GROUND_BOTTOM)
        } else {
            (TOOLBAR_HEIGHT, FOOTER_HEIGHT)
        }
    }

    /// The page geometry of the reader in `window`: the room between the top bar and the
    /// footer ([`Self::bars_room`]), and under the text the room of the offer of a voice
    /// ([`Self::with_offer_room`]).
    fn area_geometry(&self, window: &Window) -> Geometry {
        let viewport = window.viewport_size();
        let (top, bottom) = self.bars_room();
        let geometry = geometry(
            f32::from(viewport.width),
            f32::from(viewport.height) - top - bottom,
            &self.model.doc.settings.for_page(self.model.doc.zoom),
            self.panels.panel == Some(ReaderPanel::Contents),
        );
        self.with_offer_room(geometry, f32::from(viewport.height))
    }

    /// The text size of the page: the chosen size, or the theme's reader size.
    pub fn font_size(&self) -> f32 {
        self.model.doc.settings.size()
    }

    /// The text size that the screen shows (`ReaderSettings::screen_size`): the size
    /// stepper and ⌘+ step from it.
    pub fn screen_font_size(&self) -> f32 {
        self.model.doc.settings.screen_size(self.model.doc.zoom)
    }

    /// The text size of the layout of the page: the chosen size on the screen, or the
    /// default that Larger text makes bigger (`ReaderSettings::page_size`).
    pub fn page_font_size(&self) -> f32 {
        self.model.doc.settings.page_size(self.model.doc.zoom)
    }

    /// The line height as a multiple of the text size.
    pub fn line_spacing(&self) -> f32 {
        self.model.doc.settings.line_spacing.factor()
    }

    pub fn family(&self) -> &'static str {
        crate::fonts::family_of(self.model.doc.settings.font)
    }

    /// Says the keys of the page to a screen reader (`ReaderModel::say`): F1, and the
    /// opening of the book.
    pub fn say_keys(&mut self) {
        // The keys of the start and the end of the book, and Tab to the links of the page.
        let (start, end) = if cfg!(target_os = "macos") {
            ("⌘↑".to_owned(), "⌘↓".to_owned())
        } else {
            (
                crate::keys::linux_label("⌘Home"),
                crate::keys::linux_label("⌘End"),
            )
        };
        // The key that selects the next word: ⌥⇧→ on macOS, Ctrl+Shift+→ on Linux, where
        // Ctrl takes the place of ⌥ for the word keys (`crate::keys::LINUX_KEYS`).
        let word = if cfg!(target_os = "macos") {
            "⌥⇧→".to_owned()
        } else {
            crate::keys::linux_label("⌘⇧→")
        };
        // ⇧⌘H opens the tab Highlights of the contents panel, which only a book of a library
        // has (`ReaderModel::has_highlights_tab`): the selector of the message.
        let tab = if self.model.has_highlights_tab() {
            "highlights"
        } else {
            "none"
        };
        self.model.say(text!(
            "reader-keys-spoken",
            word = word.as_str(),
            start = start.as_str(),
            end = end.as_str(),
            page = crate::keys::label(go_to_page::SHORTCUT).as_str(),
            menu = crate::keys::label("⇧F10").as_str(),
            toolbar = crate::keys::label("⇧Tab").as_str(),
            tab = tab,
            highlights = crate::keys::label("⇧⌘H").as_str()
        ));
    }

    /// The theme that the reader draws with: the app theme, or that of its page colour.
    pub fn theme(&self) -> &'static Theme {
        self.theme
    }

    pub fn spacing(&self) -> Spacing {
        Spacing {
            letter: self.model.doc.settings.letter_spacing.letter_em(),
            word: self.model.doc.settings.word_spacing.word_em(),
        }
    }
}

impl Render for ReaderView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.start_frame(window, cx);
        self.take_focus(window, cx);
        self.theme = reader_theme(
            crate::a11y::page_colour(&self.model.doc.settings, cx),
            theme::active(cx),
        );
        let t = self.theme;
        let palette = palette(t);
        let viewport = window.viewport_size();
        let area_width = f32::from(viewport.width);
        let geometry = self.prepare_geometry(window, cx);
        self.prepare_sheets(geometry, window, cx);
        let frame = self.turn_frame(geometry, window, cx);
        self.settle_place(geometry, cx);

        // After the end of a turn: the first page of the spread that this frame draws
        // gives the document of the chapter. A stale spread would give none, and the
        // focus of the screen reader would leave the page for a frame.
        self.prepare_chapter_text(geometry, window, cx);
        let measure = self.page_measure(window);
        self.schedule_shaping(window, cx);
        let curling = frame.is_some_and(|(turn, _, _)| CurlStyle::of(turn.kind).is_some());
        let layers = self.render_layers(frame, curling, geometry, &measure, window);
        self.close_lost_bar(geometry, &measure, cx);
        let anchor = self.popover_anchor(&measure);
        let note_focused = self.note.note_input.focus_handle(cx).is_focused(window);
        let popover = self.render_popover(anchor, viewport, note_focused, window, cx);
        let term = self.lookup_term(&measure);
        let lookup = self.render_lookup(term, viewport, window, cx);
        let word_menu = self.render_word_menu(viewport, cx);
        self.model.pages.shown = self.shown_numbers();
        // The footer shows the address of a link that leaves the book while it has the
        // focus or the pointer.
        self.model.place.link_address = self
            .focused_link(window)
            .and_then(|(link, _)| link.target.web)
            .or_else(|| self.pointer.hover_address.clone());
        self.start_counting(window, cx);
        // The live status of the find bar says a result once the typing pauses.
        let typing = self.find_ui.typing.is_some();
        if let Some(find) = &mut self.model.find {
            find.update_status(typing);
        }
        let top = self.render_top_bar(window, cx);
        let place = self.footer_place(window);
        let bottom = self.render_footer(place, cx);
        let bars = self.full_screen.place_bars(self.theme, top, bottom, true);
        let turn_buttons = self.render_turn_buttons(geometry, cx);
        let find_results = self.render_find_results(area_width, window, cx);
        let drag_listener = self.drag_listener(cx);
        let context = self.key_context();
        // VoiceOver does not say a change of the selection of a document: on macOS a live
        // status says the words of the selection of the keyboard. Orca says the selection
        // of the page itself.
        let spoken_selection = cfg!(target_os = "macos")
            .then(|| self.model.spoken_key_selection())
            .flatten()
            .map(|words| {
                div().a11y(
                    gpui::A11y::new(gpui::Role::Status)
                        .label(words)
                        .live(gpui::Live::Polite),
                )
            });
        // What the reader says without a move of the focus (`ReaderModel::say`): a live
        // status that draws nothing. A new message is a node of its own.
        let said = self.model.said.words.clone().map(|words| {
            div().a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(words)
                    .live(gpui::Live::Polite)
                    .key(SAID_KEY ^ self.model.said.serial),
            )
        });
        // A screen reader reads the window: Up, Down, Home, and End of the view Pages move
        // its caret on the page (`ReaderView::caret_key`, `ReaderView::home_or_end`).
        let reads = window.a11y_collecting();
        let reader = div()
            .key_context(context)
            // The reader holds its focus, but is not the tab stop: the canvas of the page is
            // (`canvas::PageCanvas`, after the top bar). `Window::insert_tab_stop` marks the
            // shared handle as a tab stop, and a clone of the handle takes that mark: without
            // `tab_stop(false)`, the reader was a stop before the top bar, Tab came round to
            // it from the footer, and the top bar was out of reach.
            .track_focus(&self.focus.clone().tab_stop(false));
        let reader = self
            .with_reader_keys(reader, reads, cx)
            .children(spoken_selection)
            .children(said);
        let reader = self
            .with_reader_actions(reader, reads, cx)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(color(palette.chrome))
            .text_color(color(palette.text))
            // The chrome of the reader (the bars, the offer of a voice) is in the UI face,
            // as the library window: a text without a face of its own would take the face
            // of the system, which can lack the weight 600 of a title.
            .font_family(t.text.body.family)
            .child(drag_listener)
            .children(bars.top_room)
            .child(self.render_area(geometry, curling, layers, turn_buttons, cx))
            .children(bars.bottom_room)
            .children(bars.top)
            .children(bars.bottom)
            .children(self.render_player(window, cx))
            .children(self.render_script_offer(cx))
            .children(self.render_panel(window, cx))
            .children(find_results)
            .children(self.render_footnote(viewport, cx))
            .children(popover)
            .children(lookup)
            .children(word_menu)
            .children(self.render_voice_picker(cx))
            .children(self.render_notice(window, cx))
            .children(
                self.full_screen
                    .state
                    .pointer_hidden()
                    .then(full_screen::hidden_pointer),
            );
        // The book's pictures are cached with the reader, so they go when it closes. GPUI's
        // app-wide image cache keeps every image, in memory and on the GPU, for good.
        image_cache(retain_all("reader-pictures"))
            .size_full()
            .child(reader)
    }
}

impl ReaderView {
    /// The start of a frame: the zoom, the reduced motion, and the start or the end of full
    /// screen.
    fn start_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model.doc.zoom = window.zoom();
        self.model.doc.less_motion = crate::a11y::less_motion(cx);
        let held = self.full_screen_holds(window, cx);
        let dark = reader_theme(
            crate::a11y::page_colour(&self.model.doc.settings, cx),
            theme::active(cx),
        )
        .dark;
        match self
            .full_screen
            .frame(window, held, dark, cx, |view| &mut view.full_screen)
        {
            full_screen::Frame::Started => self.model.say(full_screen::spoken_start()),
            full_screen::Frame::Ended => self.model.say(text!("reader-full-screen-left")),
            full_screen::Frame::Same => {}
        }
    }

    /// The keyboard focus of the frame.
    fn take_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The pages keep the keyboard focus, except while the note editor is open. A field
        // that opens with the focus gets it here, in the frame that first draws it: the
        // check of the pages below sees only the elements of the last frame, and would take
        // the focus of a new field back to the pages (for example on the first ⌘F).
        let text_focus = self
            .panels
            .focus_text
            .take()
            .filter(|_| self.panels.panel == Some(ReaderPanel::Settings));
        if let Some(to) = text_focus {
            // The level of the Text panel changed: its first control takes the focus.
            window.focus(match to {
                text::TextFocus::Back => &self.panels.back_focus,
                text::TextFocus::Customize => &self.panels.customize_focus,
            });
        } else if std::mem::take(&mut self.find_ui.focus_find) && self.model.find.is_some() {
            window.focus(&self.find_ui.find_input.focus_handle(cx));
        } else if std::mem::take(&mut self.panels.focus_contents)
            && self.panels.panel == Some(ReaderPanel::Contents)
        {
            self.focus_contents_panel(window, cx);
        } else if std::mem::take(&mut self.panels.focus_bookmark)
            && self.panels.panel == Some(ReaderPanel::Contents)
        {
            // After a removal: the next bookmark, else the tabs, not the window.
            if self.panels.bookmark_row_focus.is_some() {
                window.focus(&self.panels.bookmark_focus);
            } else {
                window.focus(&self.panels.contents_tabs);
            }
        } else if std::mem::take(&mut self.note.focus_note)
            && self.model.marks.popover.as_ref().is_some_and(|p| p.editing)
        {
            window.focus(&self.note.note_input.focus_handle(cx));
        } else if std::mem::take(&mut self.note.focus_popover) && self.model.marks.popover.is_some()
        {
            window.focus(&self.note.popover_focus);
        } else if self.model.marks.popover.is_none()
            && (std::mem::take(&mut self.note.focus_pages)
                || !(self.focus.contains_focused(window, cx)
                    || self.find_field_focused(window, cx)))
        {
            // `contains_focused` reads the last frame: the field of a find bar that opens
            // in this frame is not in it yet, so the field is named on its own.
            window.focus(&self.focus);
        }
    }

    /// The geometry of the page area, the chapters that it needs, and their layouts. A new
    /// layout follows the place after a pause.
    fn prepare_geometry(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Geometry {
        let geometry = self.area_geometry(window);
        self.model.pages.geometry = Some(geometry);
        self.load_chapter(self.model.place.spread.chapter, cx);
        if geometry.scroll {
            for chapter in self.model.column_loads() {
                self.load_chapter(chapter, cx);
            }
        }
        let key_before = self.model.pages.layout_key;
        let per_before = self.model.pages.spread_pages;
        self.update_layouts(window, geometry);
        // The page that takes the focus with a new layout says its place after a pause
        // (`pause`), so that it is said once. A new count of the pages of a spread is a new
        // layout too: the contents panel keeps the column of the page.
        let relaid = (key_before.is_some() && self.model.pages.layout_key != key_before)
            || (per_before.is_some()
                && self.model.pages.spread_pages.is_some()
                && self.model.pages.spread_pages != per_before);
        self.follow_place_pause(relaid, window, cx);
        self.prepare_link_stops(window, cx);
        geometry
    }

    /// A curl turn starts once the pictures of its sheet are painted. The pictures of a
    /// turn that ended go.
    fn prepare_sheets(&mut self, geometry: Geometry, window: &mut Window, cx: &mut Context<Self>) {
        match self.model.place.turn {
            Some(turn) if CurlStyle::of(turn.kind).is_some() => {
                if !self.sheets_ready(&turn) {
                    if let Some(old) = self.paint.sheets.take() {
                        self.paint.stale_pictures.extend([old.front, old.back]);
                    }
                    self.start_sheets(&turn, geometry, window, cx);
                    // The turn has not started: it starts when the pictures arrive.
                    if let Some(turn) = &mut self.model.place.turn {
                        turn.started = Instant::now();
                    }
                }
            }
            _ => {
                if let Some(old) = self.paint.sheets.take() {
                    self.paint.stale_pictures.extend([old.front, old.back]);
                }
            }
        }
        for picture in self.paint.stale_pictures.drain(..) {
            window.drop_image(picture).ok();
        }
    }

    /// The frame of the turn of this frame, with its turn and its progress, or `None`. A
    /// turn at its end finishes.
    fn turn_frame(
        &mut self,
        geometry: Geometry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<(Turn, f32, TurnFrame)> {
        let mut frame = None;
        if let Some(turn) = self.model.place.turn {
            let elapsed = turn.started.elapsed().as_secs_f32();
            let t = self.model.place.frozen_turn.unwrap_or_else(|| {
                if turn.duration.is_zero() {
                    1.0
                } else {
                    elapsed / turn.duration.as_secs_f32()
                }
            });
            if t >= 1.0 && self.model.place.frozen_turn.is_none() {
                self.finish_turn(cx);
            } else {
                frame = Some((
                    turn,
                    t,
                    turn::frame(
                        turn.kind,
                        turn.direction,
                        turn::ease(t),
                        geometry.spread_width(),
                    ),
                ));
                window.request_animation_frame();
            }
        }
        frame
    }

    /// Save the position once the place is known (after opening or a jump). The view
    /// Scroll does this when the column is at rest on a new page.
    fn settle_place(&mut self, geometry: Geometry, cx: &mut Context<Self>) {
        if self.model.place.turn.is_none()
            && self.model.place.target.is_none()
            && self.tasks.settling.is_none()
        {
            self.settle_back();
            if self.model.settle(geometry.scroll) {
                self.save_position(cx);
                self.update_time_left(cx);
            }
        }
    }

    /// The layers of the pages: a curl, a turn, the column of the view Scroll, or the
    /// spread.
    fn render_layers(
        &self,
        frame: Option<(Turn, f32, TurnFrame)>,
        curling: bool,
        geometry: Geometry,
        measure: &Spaced<GpuiMeasure>,
        window: &mut Window,
    ) -> Vec<AnyElement> {
        match frame {
            Some((turn, t, frame)) => match (curling, &self.paint.sheets) {
                (true, Some(sheets)) => self.render_curl(&turn, sheets, t, geometry, measure),
                // The pictures are not painted yet: the turn has not started.
                (true, None) => vec![self.render_spread(turn.from, geometry, measure)],
                (false, _) => self.render_turn(&turn, frame, geometry, measure),
            },
            None if geometry.scroll => vec![self.render_column(geometry, measure, window)],
            None => vec![self.render_spread(self.model.place.spread, geometry, measure)],
        }
    }

    /// A drag on the pages goes on over the bars, over a panel, and outside the window.
    fn drag_listener(&self, cx: &mut Context<Self>) -> gpui::Canvas<()> {
        let this = cx.entity().downgrade();
        gpui::canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, window, cx| {
                    if phase != gpui::DispatchPhase::Capture {
                        return;
                    }
                    this.update(cx, |view, cx| {
                        view.full_screen.pointer(
                            f32::from(event.position.y),
                            window,
                            (TOOLBAR_HEIGHT, FOOTER_HEIGHT),
                            cx,
                            |view| &mut view.full_screen,
                        );
                        match event.pressed_button {
                            Some(MouseButton::Left) => view.mouse_move(event.position, window, cx),
                            _ => {
                                view.tasks.edge_timer = None;
                                view.hover(event.position, cx);
                            }
                        }
                    })
                    .ok();
                });
            },
        )
        .absolute()
        .size_full()
    }

    /// The key context of the reader. "listening": Space pauses while the player bar shows.
    /// "full_screen": Escape leaves full screen. "note_editor": Escape drops the typed text.
    fn key_context(&self) -> gpui::KeyContext {
        let context = match (self.model.listen.bar_shows(), self.full_screen.on()) {
            // Not UI text: a key context.
            (true, true) => "Reader listening full_screen",
            // Not UI text: a key context.
            (true, false) => "Reader listening",
            (false, true) => FULL_SCREEN_CONTEXT,
            (false, false) => READER_CONTEXT,
        };
        // Not UI text: an error for developers: each context above is valid.
        let mut context = gpui::KeyContext::parse(context).expect("a key context");
        if self.model.marks.popover.as_ref().is_some_and(|p| p.editing) {
            // Not UI text: a key context.
            context.add("note_editor");
        }
        context
    }

    /// The keys of the reader on its root: the end of the quiet place of Say All, Return on
    /// a link, and F1.
    fn with_reader_keys(&self, reader: Div, reads: bool, cx: &mut Context<Self>) -> Div {
        reader
            // A key ends the quiet place of Say All, a bare modifier that goes down too
            // (`end_quiet_place`). A modifier that goes up ends nothing: VoiceOver reads on
            // after its keys go up.
            .capture_key_down(
                cx.listener(|view, _: &gpui::KeyDownEvent, _, cx| view.end_quiet_place(cx)),
            )
            .on_modifiers_changed(cx.listener(
                |view, event: &gpui::ModifiersChangedEvent, _, cx| {
                    if event.modifiers.modified() {
                        view.end_quiet_place(cx)
                    }
                },
            ))
            // Return on a link of the page that has the focus follows it. F1 says the keys
            // of the page: how to read, turn, and select. It is a key of the reader alone,
            // not a command of a menu.
            .on_key_down(cx.listener(|view, event: &gpui::KeyDownEvent, window, cx| {
                let stroke = &event.keystroke;
                if stroke.modifiers.modified() {
                    return;
                }
                // Not UI text: the name of a key.
                if stroke.key == "f1" {
                    view.say_keys();
                    cx.notify();
                    cx.stop_propagation();
                } else if stroke.key == "enter" && view.press_link(window, cx) {
                    cx.stop_propagation();
                }
            }))
            // On Linux and Windows, F1 opens the window "Keyboard shortcuts"
            // (`crate::shortcuts`): while a screen reader reads the window, it says the keys
            // of the page in its place, as on macOS.
            .on_action(
                cx.listener(move |view, _: &crate::shortcuts::OpenShortcuts, _, cx| {
                    if reads {
                        view.say_keys();
                        cx.notify();
                    } else {
                        cx.propagate();
                    }
                }),
            )
    }

    /// The actions of the reader on its root, and the drag of the progress track.
    fn with_reader_actions(&self, reader: Div, reads: bool, cx: &mut Context<Self>) -> Div {
        reader
            .on_action(cx.listener(|view, _: &NextPage, _, cx| view.next_page(cx)))
            .on_action(cx.listener(|view, _: &PlayPause, _, cx| view.play_pause(cx)))
            .on_action(cx.listener(|view, _: &PreviousPage, _, cx| view.previous_page(cx)))
            .on_action(cx.listener(|view, _: &NextPageByArrow, _, cx| {
                view.arrow_turn(Direction::Forward, cx)
            }))
            .on_action(cx.listener(|view, _: &PreviousPageByArrow, _, cx| {
                view.arrow_turn(Direction::Backward, cx)
            }))
            .on_action(cx.listener(|view, _: &crate::menus::TextBigger, _, cx| {
                view.step_text_size(false, cx)
            }))
            .on_action(cx.listener(|view, _: &crate::menus::TextSmaller, _, cx| {
                view.step_text_size(true, cx)
            }))
            .on_action(
                cx.listener(|view, _: &crate::menus::TextDefaultSize, _, cx| {
                    view.default_text_size(cx)
                }),
            )
            .on_action(cx.listener(|view, _: &crate::menus::GoToPage, window, cx| {
                view.open_go_to_page(window, cx)
            }))
            .on_action(cx.listener(|view, _: &crate::menus::GoBack, _, cx| view.back(cx)))
            .on_action(cx.listener(|view, _: &SelectNextCharacter, _, cx| {
                view.select_by_key(KeyStep::NextCharacter, cx)
            }))
            .on_action(cx.listener(|view, _: &SelectPreviousCharacter, _, cx| {
                view.select_by_key(KeyStep::PreviousCharacter, cx)
            }))
            .on_action(cx.listener(|view, _: &SelectNextWord, _, cx| {
                view.select_by_key(KeyStep::NextWord, cx)
            }))
            .on_action(cx.listener(|view, _: &SelectPreviousWord, _, cx| {
                view.select_by_key(KeyStep::PreviousWord, cx)
            }))
            .on_action(cx.listener(|view, _: &SelectNextLine, _, cx| {
                view.select_by_key(KeyStep::NextLine, cx)
            }))
            .on_action(cx.listener(|view, _: &SelectPreviousLine, _, cx| {
                view.select_by_key(KeyStep::PreviousLine, cx)
            }))
            // The menu key opens the menu of the selection only on the page (or a link of
            // it): on a control of a bar (for example Listen), it would open a menu of the
            // text that the user does not look at. There the key does nothing.
            .on_action(cx.listener(|view, _: &crate::menus::BookMenu, window, cx| {
                if view.focus.is_focused(window) || view.focused_link(window).is_some() {
                    view.open_selection_menu(window, cx)
                }
            }))
            .on_action(cx.listener(|view, _: &crate::ui::CloseMenu, _, cx| {
                view.dismiss(cx);
            }))
            .on_action(cx.listener(|view, _: &CloseReader, _, cx| view.close(cx)))
            .on_action(
                cx.listener(|view, _: &crate::menus::ToggleFullScreen, window, cx| {
                    view.toggle_full_screen(window, cx)
                }),
            )
            .on_action(cx.listener(|view, _: &LeaveFullScreen, window, cx| {
                view.leave_full_screen(window, cx)
            }))
            .on_action(cx.listener(|view, _: &LeaveBar, _, cx| view.leave_bar(cx)))
            .on_action(cx.listener(|view, _: &LeaveNote, _, cx| view.leave_note(cx)))
            .on_action(cx.listener(|view, _: &FindInBook, window, cx| view.open_find(window, cx)))
            .on_action(cx.listener(|view, _: &FindNext, _, cx| view.step_match(true, cx)))
            .on_action(cx.listener(|view, _: &FindPrevious, _, cx| view.step_match(false, cx)))
            .on_action(cx.listener(|view, _: &BackToReading, _, cx| view.go_back(cx)))
            .on_action(cx.listener(|view, _: &ToggleBookmark, _, cx| view.toggle_bookmark(cx)))
            .on_action(
                cx.listener(|view, _: &contents::ShowHighlights, _, cx| view.toggle_highlights(cx)),
            )
            .on_action(cx.listener(|view, _: &crate::input::Copy, _, cx| view.copy_selection(cx)))
            // Up and Down move the column of the view Scroll, and the caret of a screen
            // reader in the view Pages (`ReaderView::caret_key`). Without a screen reader the
            // view Pages has no handler, so Go › Line Down and Line Up are off there.
            .when(self.model.scrolls() || reads, |d| {
                d.on_action(
                    cx.listener(|view, _: &LineUp, _, cx| {
                        view.caret_key(KeyStep::PreviousLine, cx)
                    }),
                )
                .on_action(
                    cx.listener(|view, _: &LineDown, _, cx| view.caret_key(KeyStep::NextLine, cx)),
                )
            })
            .on_action(
                cx.listener(|view, _: &CaretNextWord, _, cx| view.caret_key(KeyStep::NextWord, cx)),
            )
            .on_action(cx.listener(|view, _: &CaretPreviousWord, _, cx| {
                view.caret_key(KeyStep::PreviousWord, cx)
            }))
            // Home and End show the first and the last spread of the book. While a screen
            // reader reads the view Pages, they move its caret on its line, as in a document.
            .on_action(cx.listener(move |view, _: &StartOfBook, _, cx| {
                if reads {
                    view.home_or_end(false, cx)
                } else {
                    view.go_to_end_of_book(false, cx)
                }
            }))
            .on_action(cx.listener(move |view, _: &EndOfBook, _, cx| {
                if reads {
                    view.home_or_end(true, cx)
                } else {
                    view.go_to_end_of_book(true, cx)
                }
            }))
            .on_action(cx.listener(|view, _: &SelectLineStart, _, cx| {
                view.select_by_key(KeyStep::LineStart, cx)
            }))
            .on_action(cx.listener(|view, _: &SelectLineEnd, _, cx| {
                view.select_by_key(KeyStep::LineEnd, cx)
            }))
            .on_action(
                cx.listener(|view, _: &StartOfText, _, cx| view.go_to_end_of_text(false, cx)),
            )
            .on_action(cx.listener(|view, _: &EndOfText, _, cx| view.go_to_end_of_text(true, cx)))
            // A drag of the progress track goes on over the whole window.
            .on_mouse_move(cx.listener(|view, event: &gpui::MouseMoveEvent, _, cx| {
                if view.pointer.scrub.is_some() && event.pressed_button == Some(MouseButton::Left) {
                    view.scrub_to(event.position, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|view, _: &gpui::MouseUpEvent, _, cx| view.end_scrub(cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|view, _: &gpui::MouseUpEvent, _, cx| view.end_scrub(cx)),
            )
    }

    /// The page area: the spread with its card, its layers, and its edge, the scroll bar,
    /// and the turn buttons.
    fn render_area(
        &self,
        geometry: Geometry,
        curling: bool,
        layers: Vec<AnyElement>,
        turn_buttons: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let palette = palette(t);
        let left = geometry.left;
        div()
            .id("reader-area")
            .relative()
            .flex_1()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, event: &MouseDownEvent, window, cx| {
                    if let Some(find) = &mut view.model.find {
                        find.list_open = false;
                    }
                    if event.modifiers.control {
                        view.secondary_down(event.position, window, cx)
                    } else {
                        view.mouse_down(event.position, window, cx)
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|view, event: &MouseDownEvent, window, cx| {
                    view.secondary_down(event.position, window, cx)
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|view, event: &gpui::MouseUpEvent, window, cx| {
                    view.release(event.position, event.click_count, window, cx)
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|view, event: &gpui::MouseUpEvent, window, cx| {
                    view.release(event.position, event.click_count, window, cx)
                }),
            )
            .on_scroll_wheel(
                cx.listener(|view, event: &ScrollWheelEvent, _, cx| view.scroll(event, cx)),
            )
            // The spread: one card of `reader-page` with the theme's radius, edge,
            // and shadow.
            .child(
                div()
                    .debug_selector(|| "reader-spread".into())
                    .absolute()
                    .left(px(left))
                    .top_0()
                    .w(px(geometry.spread_width()))
                    .h(px(geometry.view_height))
                    .when(!geometry.scroll, |d| d.rounded(px(t.spread_radius)))
                    .bg(color(palette.page))
                    .shadow(theme::shadows(t.spread_shadow)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(left))
                    .top_0()
                    .w(px(geometry.spread_width()))
                    .h(px(geometry.view_height))
                    // A curling sheet may rise past the edges of the page.
                    .when(!curling, |d| d.overflow_hidden())
                    .children(layers),
            )
            .children(t.spread_edge.map(|edge| {
                div()
                    .absolute()
                    .left(px(left - edge.width))
                    .top(px(-edge.width))
                    .w(px(geometry.spread_width() + 2. * edge.width))
                    .h(px(geometry.view_height + 2. * edge.width))
                    .border(px(edge.width))
                    .border_color(color(edge.color))
            }))
            .children(self.render_scroll_bar(geometry))
            .children(turn_buttons)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenRequest {
    pub library: LibraryId,
    pub book: BookId,
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
