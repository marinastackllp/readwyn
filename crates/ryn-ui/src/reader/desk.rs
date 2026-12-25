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

pub struct ReaderPointer {
    pub(super) press: Option<Press>,
    pub(super) press_serial: u64,
    pub(super) swipe: ryn_view::reader::turn::Swipe,
    pub(super) scrub: Option<f32>,
    pub(super) track_bounds: TrackBounds,
    pub(super) hover_address: Option<String>,
    /// The press is on the control of this card: if the card is open, the click closes it.
    pub(super) own_card: Option<OwnCard>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum OwnCard {
    Text,
    GoToPage,
}

pub struct ReaderNote {
    pub(super) focus_note: bool,
    pub(super) focus_popover: bool,
    /// The closed element can hold the focus until the next frame, so the frame of the close does
    /// not see that the pages lost it.
    pub(super) focus_pages: bool,
    pub(super) popover_focus: gpui::FocusHandle,
    pub(super) note_input: Entity<TextInput>,
    pub(super) note_scroll: ScrollHandle,
}

pub struct ReaderPopovers {
    pub selection_open: bool,
    pub word_menu: Option<WordMenu>,
    pub footnote: Option<String>,
    pub(super) footnote_ref: Option<FootnoteRef>,
    pub(super) footnote_scroll: ScrollHandle,
    pub(super) footnote_focus: gpui::FocusHandle,
    pub(super) lookup_measure: Rc<LookupMeasure>,
    pub listen_menu: Option<ListenMenu>,
    pub voice_picker: Option<(
        Entity<crate::listen::picker::VoicePickerSheet>,
        gpui::Subscription,
    )>,
    pub(super) go_to_page: Option<Entity<TextInput>>,
    pub picture: super::picture::PictureUi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListenMenu {
    Speed,
    Voice,
}

pub struct ReaderPanels {
    pub panel: Option<ReaderPanel>,
    pub turn_menu: bool,
    pub customize: bool,
    pub text_row: Option<TextRow>,
    pub(super) contents_open: HashSet<usize>,
    pub contents_tab: ContentsTab,
    pub(super) focus_contents: bool,
    pub(super) contents_tabs: gpui::FocusHandle,
    pub(super) contents_input: Entity<TextInput>,
    pub(super) contents_query: String,
    pub bookmark_hover: Option<String>,
    pub(super) bookmark_row_focus: Option<usize>,
    pub(super) bookmark_focus: gpui::FocusHandle,
    pub(super) focus_bookmark: bool,
    pub bookmark_removed: bool,
    pub(super) text_focus: [gpui::FocusHandle; super::text::CHOICES],
    pub(super) back_focus: gpui::FocusHandle,
    pub(super) size_focus: gpui::FocusHandle,
    pub(super) customize_focus: gpui::FocusHandle,
    pub(super) focus_text: Option<super::text::TextFocus>,
    pub highlights: super::contents::HighlightsPanel,
    pub(super) fonts_folder: Option<std::path::PathBuf>,
}

pub struct ReaderFindUi {
    pub(super) find_input: Entity<TextInput>,
    pub(super) focus_find: bool,
    pub list: ListState,
    pub(super) list_target: Option<usize>,
    /// The row at the top when the list last moved to a row. The height of the list comes from it,
    /// and stays while the list scrolls.
    pub(super) list_top: usize,
    pub(super) bar_middle: Rc<Cell<Option<f32>>>,
    pub(super) typing: Option<Task<()>>,
}

pub(super) struct ReaderToast {
    pub(super) hovered: bool,
    pub(super) focus: gpui::FocusHandle,
    pub(super) focused: bool,
    pub(super) hide: Option<Task<()>>,
}

pub(super) struct ReaderTasks {
    pub(super) counting: Option<Task<()>>,
    pub(super) load_retry: Option<Task<()>>,
    pub(super) settling: Option<Task<()>>,
    pub(super) edge_timer: Option<Task<()>>,
    pub(super) sheet_task: Option<(SpreadRef, SpreadRef, Task<()>)>,
    pub(super) offer_poll: Option<Task<()>>,
    pub(super) listen_poll: Option<Task<()>>,
    pub(super) shaping: Option<Task<()>>,
    pub(super) script_poll: Option<Task<()>>,
}

pub(super) struct ReaderPaint {
    pub(super) sheets: Option<Sheets>,
    pub(super) stale_pictures: Vec<Arc<RenderImage>>,
    pub(super) pictures: Arc<Pictures>,
    /// The family, the spacing, and the count of the changes of the fonts of the scripts that it
    /// measured with.
    pub(super) measure: Option<(&'static str, Spacing, u64, Rc<Spaced<GpuiMeasure>>)>,
    pub(super) images: Entity<RecentImages>,
    pub(super) shapes: Rc<RefCell<Shapes>>,
    pub(super) shaped_for: Option<(SpreadRef, Option<ryn_view::reader::model::LayoutKey>, u32)>,
    pub(super) next_asked: Option<u32>,
    pub(super) links: super::links::LinkStops,
    pub(super) chapter_text: Option<super::canvas_a11y::ChapterText>,
    pub(super) on_reach: Option<super::canvas_a11y::OnReach>,
    pub(super) offer_height: Rc<std::cell::Cell<Option<f32>>>,
}
