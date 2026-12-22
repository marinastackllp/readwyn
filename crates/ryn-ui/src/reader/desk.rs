//! The state of the reader that only this desktop front end has: the pointer, the
//! note editor, the popovers, the panels, the find field, the tasks, and the paint
//! state. The plain state of the reader is in `ryn_view::reader::model`.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{Entity, ListState, RenderImage, ScrollHandle, Task};
use ryn_view::reader::layout::{Spaced, Spacing};

use super::bars::TrackBounds;
use super::bookmarks::ContentsTab;
use super::canvas::GpuiMeasure;
use super::lookup::{LookupMeasure, WordMenu};
use super::shapes::Shapes;
use super::snapshot::Pictures;
use super::text::TextRow;
use super::{FootnoteRef, Press, ReaderPanel, Sheets, SpreadRef};
use crate::images::RecentImages;
use crate::input::TextInput;

/// The press of the pointer on the pages, and the swipe and the scrub of the progress
/// track.
pub struct ReaderPointer {
    pub(super) press: Option<Press>,
    /// The number of the last press or right-click. A lookup that answers after a newer
    /// one opens nothing.
    pub(super) press_serial: u64,
    pub(super) swipe: ryn_view::reader::turn::Swipe,
    /// The share of the book (0 to 1) under a press or a drag on the progress track,
    /// until the release.
    pub(super) scrub: Option<f32>,
    pub(super) track_bounds: TrackBounds,
    /// The address of the link that leaves the book under the pointer, without a press.
    pub(super) hover_address: Option<String>,
}

/// The note editor of a highlight.
pub struct ReaderNote {
    /// The note editor of a highlight that a selection just became takes the keyboard
    /// focus at the next frame.
    pub(super) focus_note: bool,
    /// The popover of a highlight that a selection just became takes the keyboard focus
    /// at the next frame, on its colour (`popover_focus`).
    pub(super) focus_popover: bool,
    /// Escape closed a popover, a panel, a menu, or the find bar: the pages take the
    /// keyboard focus at the next frame. The closed element can hold the focus until
    /// then, so the frame of the close does not see that the pages lost it.
    pub(super) focus_pages: bool,
    /// The focus of the colour of the open popover.
    pub(super) popover_focus: gpui::FocusHandle,
    pub(super) note_input: Entity<TextInput>,
    /// The scroll of the note editor: it follows the caret.
    pub(super) note_scroll: ScrollHandle,
}

/// The popovers over the pages that only the desktop draws.
pub struct ReaderPopovers {
    /// The selection popover is open under the selection: the colours, "Add note",
    /// Copy, and Find in the book (`.hp`).
    pub selection_open: bool,
    pub word_menu: Option<WordMenu>,
    pub footnote: Option<String>,
    /// The reference of the footnote that the popover shows: its label, its target,
    /// and where the popover points.
    pub(super) footnote_ref: Option<FootnoteRef>,
    pub(super) footnote_scroll: ScrollHandle,
    /// The focus of the footnote dialog: its note, which a screen reader reads when the
    /// dialog opens.
    pub(super) footnote_focus: gpui::FocusHandle,
    pub(super) lookup_measure: Rc<LookupMeasure>,
    /// The menu of the player bar that is open: the speed or the voice.
    pub listen_menu: Option<ListenMenu>,
    /// The voice picker of the language of the book ("Voices…" of the voice menu and of
    /// the offer), with its subscription.
    pub voice_picker: Option<(
        Entity<crate::listen::picker::VoicePickerSheet>,
        gpui::Subscription,
    )>,
    /// The field "Page" of "Go to page…" while its popover is open.
    pub(super) go_to_page: Option<Entity<TextInput>>,
}

/// A menu of the player bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListenMenu {
    Speed,
    Voice,
}

/// The side panels of the reader: Contents and the Text panel.
pub struct ReaderPanels {
    pub panel: Option<ReaderPanel>,
    pub turn_menu: bool,
    /// The Text panel shows its second level, with this row open.
    pub customize: bool,
    pub text_row: Option<TextRow>,
    /// The entries of the contents panel whose entries under them show.
    pub(super) contents_open: HashSet<usize>,
    /// The tab of the contents panel. It stays while the book is open.
    pub contents_tab: ContentsTab,
    /// The contents panel that the keyboard just opened takes the keyboard focus at the
    /// next frame: its field "Find a chapter", or its tabs on the tab Bookmarks.
    pub(super) focus_contents: bool,
    /// The focus of the chosen tab of the contents panel: the tabs are one tab stop, and
    /// the arrow keys choose the other tab.
    pub(super) contents_tabs: gpui::FocusHandle,
    /// The field "Find a chapter" of the contents panel, and its text.
    pub(super) contents_input: Entity<TextInput>,
    pub(super) contents_query: String,
    /// The bookmark under the pointer in the list: its row shows the remove button.
    pub bookmark_hover: Option<String>,
    /// After a removal from the list: the row that takes the focus (the bookmark after
    /// the removed one), with `bookmark_focus`. The tabs take it when no bookmark is left.
    pub(super) bookmark_row_focus: Option<usize>,
    /// The focus of the row of `bookmark_row_focus`.
    pub(super) bookmark_focus: gpui::FocusHandle,
    /// A removal from the list ended: the row or the tabs take the focus at the next frame.
    pub(super) focus_bookmark: bool,
    /// A removal from the list ended: a live status says so, until the tab or the panel
    /// changes.
    pub bookmark_removed: bool,
    /// The focus of the chosen item of each choice of the Text panel (`text::Choice`): a
    /// choice is one tab stop, and the arrow keys choose in it (`ui::roving`).
    pub(super) text_focus: [gpui::FocusHandle; super::text::CHOICES],
    /// The focus of the button "Text" of the second level of the Text panel, and of the
    /// row "Customize" of the first level.
    pub(super) back_focus: gpui::FocusHandle,
    /// The focus of the button "Smaller text", the first control of the Text panel.
    pub(super) size_focus: gpui::FocusHandle,
    pub(super) customize_focus: gpui::FocusHandle,
    /// The level of the Text panel changed: the focus goes to the first control of the new
    /// level at the next frame. The control that had the focus is gone, and without this
    /// the focus falls to the page behind the panel.
    pub(super) focus_text: Option<super::text::TextFocus>,
    /// The tab Highlights of the contents panel (`contents::HighlightsPanel`).
    pub highlights: super::contents::HighlightsPanel,
    /// The folder of the last font files that the chooser gave: the next chooser of font
    /// files opens there (`crate::start_folder`).
    pub(super) fonts_folder: Option<std::path::PathBuf>,
}

/// The find field and the scroll of its result list.
pub struct ReaderFindUi {
    pub(super) find_input: Entity<TextInput>,
    pub(super) focus_find: bool,
    /// The rows of the result list, each as high as its one or two lines.
    pub list: ListState,
    /// The row that the list opens on: the next frame, which can measure the rows, scrolls
    /// the list to it (`find::top_row`).
    pub(super) list_target: Option<usize>,
    /// The row at the top of the list when it last moved to a row. The list is as high as
    /// the whole rows from it that fit (`find::rows_height`), and keeps that height while
    /// it scrolls.
    pub(super) list_top: usize,
    /// The middle of the find bar as it last drew, in window coordinates: the list stands
    /// under it (`find::list_left`).
    pub(super) bar_middle: Rc<Cell<Option<f32>>>,
    /// The wait after the last change of the query: while it runs, the live status of the
    /// find bar keeps its words (`Find::update_status`).
    pub(super) typing: Option<Task<()>>,
}

/// The toast of the reader (`source::toast`): what holds it on the screen.
pub(super) struct ReaderToast {
    /// The pointer is on the toast.
    pub(super) hovered: bool,
    /// The focus of the toast, and whether it held the focus in the last frame.
    pub(super) focus: gpui::FocusHandle,
    pub(super) focused: bool,
    /// The end of a toast that goes by itself (`ReaderView::hide_notice_later`).
    pub(super) hide: Option<Task<()>>,
}

/// The tasks of the reader. They end when the view drops.
pub(super) struct ReaderTasks {
    /// The counting of the pages of the whole book, while it runs: a slice of layout
    /// every few milliseconds, outside the frames (`paginate_slice`). It ends when the
    /// view drops.
    pub(super) counting: Option<Task<()>>,
    /// The view Scroll: the wait for the column to come to rest. While it runs, the place
    /// is not stored, and the counting of the pages waits.
    pub(super) settling: Option<Task<()>>,
    pub(super) edge_timer: Option<Task<()>>,
    /// The page pictures of a curl turn while they paint: the turn's spreads and the task.
    pub(super) sheet_task: Option<(SpreadRef, SpreadRef, Task<()>)>,
    /// The check of the progress of that download while the popover shows it.
    pub(super) offer_poll: Option<Task<()>>,
    /// The check of the state of listening while it goes on, or of the download of the
    /// voice that the offer of listening started.
    pub(super) listen_poll: Option<Task<()>>,
    /// The shaping of the spreads next to the one that shows (`super::shapes`), between
    /// frames.
    pub(super) shaping: Option<Task<()>>,
    /// The next load of the fonts of the scripts while a font downloads.
    pub(super) script_poll: Option<Task<()>>,
}

/// What the reader keeps to paint: the page pictures and the measure of the text.
pub(super) struct ReaderPaint {
    /// The page pictures of the curl turn in progress.
    pub(super) sheets: Option<Sheets>,
    /// Page pictures to remove from GPUI's sprite atlas.
    pub(super) stale_pictures: Vec<Arc<RenderImage>>,
    /// The book's pictures, decoded for the page pictures of the curl turns.
    pub(super) pictures: Arc<Pictures>,
    /// The text measure of the reader font. It keeps the widths of the words, so each
    /// word of a book is measured once.
    /// The measure of the reader font, with its family, its spacing, and the count of the
    /// changes of the fonts of the scripts that it measured with.
    pub(super) measure: Option<(&'static str, Spacing, u64, Rc<Spaced<GpuiMeasure>>)>,
    /// The view Scroll: the book's pictures near the view. It keeps the last few, so that
    /// a long book of pictures does not stay in memory as the column passes it.
    pub(super) column_images: Entity<RecentImages>,
    /// The shapes of the lines of the spread and of the spreads next to it.
    pub(super) shapes: Rc<RefCell<Shapes>>,
    /// The spread whose neighbours have their shapes, with the layout and the colours of
    /// that time: another one shapes the neighbours again.
    pub(super) shaped_for: Option<(SpreadRef, Option<ryn_view::reader::model::LayoutKey>, u32)>,
    /// The chapter of the next spread whose load the shaping asked for. If that chapter
    /// did not arrive, the shaping does not ask again for the same spread.
    pub(super) next_asked: Option<u32>,
    /// The links of the pages that show, and the focus handles that make them tab stops.
    pub(super) links: super::links::LinkStops,
    /// The document of the chapter for a screen reader, while one reads the window
    /// (`super::continuous`).
    pub(super) chapter_text: Option<super::canvas_a11y::ChapterText>,
    /// What the reader does when a screen reader reaches a place of the chapter.
    pub(super) on_reach: Option<super::canvas_a11y::OnReach>,
    /// The height of the offer of a voice at its last layout: the pages keep a room under
    /// their text as tall as the offer needs (`ReaderView::with_offer_room`).
    pub(super) offer_height: Rc<std::cell::Cell<Option<f32>>>,
}
