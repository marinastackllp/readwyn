//! The links of the pages from the keyboard: each link of the pages that show is a tab
//! stop, in reading order, and Return follows it as a click does
//! (`docs/ui/accessibility.md`, "Links and footnotes"). The links come from
//! `ryn_view::reader::links`.
//!
//! The Tab order of the reader is the controls of the top bar, then the page (the document
//! of the pages that show), then the links of those pages, in reading order, then the page
//! number of the footer ("p. 1 of 30", "Go to page"). The links go in reading order: the
//! left page before the right page, and in the view Scroll the pages of the column that
//! show. A link is a stop while its first line shows (`PageCanvas` makes it a stop with
//! `Window::insert_tab_stop`). While a page turns, no link is a stop.

use std::sync::Arc;

use gpui::{Context, FocusHandle, Window};
use ryn_view::reader::click::ClickTarget;
use ryn_view::reader::layout::Page;
use ryn_view::reader::links::{PageLink, page_links};

use super::ReaderView;
use super::canvas::CanvasLink;

/// The links of one page that shows.
#[derive(Clone)]
pub(super) struct ShownLinks {
    pub(super) chapter: u32,
    pub(super) page: Arc<Page>,
    /// The place of the text column of the page in the window.
    pub(super) origin: (f32, f32),
    pub(super) links: Vec<PageLink>,
    /// The index of the focus handle of the first link of the page.
    pub(super) first: usize,
}

/// The tab stops of the links of the pages that show, and their focus handles. The
/// handles stay from frame to frame: link `n` of the pages has handle `n`.
#[derive(Default)]
pub(super) struct LinkStops {
    pub(super) handles: Vec<FocusHandle>,
    pub(super) shown: Vec<ShownLinks>,
    /// The pages of `shown`: a new spread takes the focus from its link to the page.
    pub(super) pages: Vec<(u32, u32)>,
}

impl ReaderView {
    /// The links of the pages that show, in reading order. While the page turns, no link
    /// is a stop.
    fn shown_links(&self) -> Vec<ShownLinks> {
        if self.model.place.turn.is_some() {
            return Vec::new();
        }
        let mut first = 0;
        self.shown_pages()
            .into_iter()
            .map(|shown| {
                let links = page_links(&shown.page);
                let at = first;
                first += links.len();
                ShownLinks {
                    chapter: shown.chapter,
                    page: shown.page,
                    origin: (shown.left, shown.top),
                    links,
                    first: at,
                }
            })
            .collect()
    }

    /// Finds the links of the pages that show, before they paint, and gives each a focus
    /// handle. A link that has the focus gives it to the page when the pages change or
    /// start to turn. New pages get new focus handles: the window never gives the focus back
    /// to a link of the pages before, for example when a footnote dialog closes after "Go to
    /// the note". When a tab trap closes, the window gives the focus back to the focus id
    /// that it had before, if the new frame has that id (`Window::settle_traps`). An id that
    /// names another element in the new frame takes the focus: a reused handle would give
    /// the focus to another link.
    pub(super) fn prepare_link_stops(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.shown_links();
        let pages: Vec<(u32, u32)> = shown.iter().map(|s| (s.chapter, s.page.start)).collect();
        let count: usize = shown.iter().map(|s| s.links.len()).sum();
        let focused = self
            .paint
            .links
            .handles
            .iter()
            .position(|h| h.is_focused(window));
        if pages != self.paint.links.pages {
            // New pages get new handles: the window never gives the focus back to a link
            // of the pages before (the focus that a closed footnote dialog had).
            self.paint.links.handles.clear();
            if focused.is_some() {
                window.focus(&self.focus);
            }
        } else if focused.is_some_and(|n| n >= count) {
            window.focus(&self.focus);
        }
        while self.paint.links.handles.len() < count {
            self.paint
                .links
                .handles
                .push(cx.focus_handle().tab_stop(true));
        }
        self.paint.links.shown = shown;
        self.paint.links.pages = pages;
    }

    /// The links of `page` of `chapter` for its canvas, each with its focus handle if the
    /// page shows.
    pub(super) fn canvas_links(&self, chapter: u32, page: &Arc<Page>) -> Vec<CanvasLink> {
        let stops = &self.paint.links;
        match stops
            .shown
            .iter()
            .find(|s| s.chapter == chapter && Arc::ptr_eq(&s.page, page))
        {
            Some(shown) => shown
                .links
                .iter()
                .enumerate()
                .map(|(n, link)| CanvasLink {
                    link: link.clone(),
                    focus: stops.handles.get(shown.first + n).cloned(),
                })
                .collect(),
            None => page_links(page)
                .into_iter()
                .map(|link| CanvasLink { link, focus: None })
                .collect(),
        }
    }

    /// The link that has the focus, and the place of the text column of its page.
    pub(super) fn focused_link(&self, window: &Window) -> Option<(PageLink, (f32, f32))> {
        let stops = &self.paint.links;
        let n = stops.handles.iter().position(|h| h.is_focused(window))?;
        stops.shown.iter().find_map(|shown| {
            let link = shown.links.get(n.checked_sub(shown.first)?)?;
            Some((link.clone(), shown.origin))
        })
    }

    /// Puts the focus on link `n` of the pages that show, with its ring, as Tab does. It
    /// returns false if the pages have no such link (the captures, `tools/readwyn-vm
    /// capture`).
    pub fn focus_link(&mut self, n: usize, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let count: usize = self.paint.links.shown.iter().map(|s| s.links.len()).sum();
        let Some(handle) = self.paint.links.handles.get(n).filter(|_| n < count) else {
            return false;
        };
        window.focus(handle);
        window.set_focus_visible(true);
        cx.notify();
        true
    }

    /// Return on the link that has the focus: a footnote reference opens its note as a
    /// dialog, a link that leaves the book opens its address and keeps the focus and the
    /// page, and another link goes to its target, with the focus on the page: Return does
    /// what a click does (`ClickTarget::of_link`). It returns false if no link has the focus.
    ///
    /// Return on a link is a key listener of the reader, not a binding. The canvas of a page sets
    /// no key context for its links: a predicate of a key binding tests the innermost context, so
    /// with a context of the links the page keys (`Reader && !TextInput && !Menu && …`, `bindings`)
    /// would not match while a link has the focus. So the page keys (the arrows, Space, Page Up,
    /// and Page Down) still turn the page while a link has the focus.
    pub fn press_link(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((link, origin)) = self.focused_link(window) else {
            return false;
        };
        match ClickTarget::of_link(&link, origin) {
            ClickTarget::Footnote { link, label, at } => {
                self.open_footnote(&link, label, Some(at), cx);
            }
            ClickTarget::Link(link) => {
                // A link that leaves the book keeps the focus: the page stays.
                self.note.focus_pages = link.web.is_none();
                self.follow_link(&link, cx);
            }
            _ => {}
        }
        true
    }
}
