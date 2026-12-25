use std::sync::Arc;

use gpui::{Context, FocusHandle, Window};
use ryn_view::reader::click::ClickTarget;
use ryn_view::reader::layout::Page;
use ryn_view::reader::links::{PageLink, page_links};

use super::ReaderView;
use super::canvas::CanvasLink;

#[derive(Clone)]
pub(super) struct ShownLinks {
    pub(super) chapter: u32,
    pub(super) page: Arc<Page>,
    pub(super) origin: (f32, f32),
    pub(super) links: Vec<PageLink>,
    pub(super) first: usize,
}

#[derive(Default)]
pub(super) struct LinkStops {
    pub(super) handles: Vec<FocusHandle>,
    pub(super) shown: Vec<ShownLinks>,
    pub(super) pages: Vec<(u32, u32)>,
}

impl ReaderView {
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
            // A closed dialog gives the focus back to its old focus id: with a reused handle, that
            // is another link.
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

    pub(super) fn focused_link(&self, window: &Window) -> Option<(PageLink, (f32, f32))> {
        let stops = &self.paint.links;
        let n = stops.handles.iter().position(|h| h.is_focused(window))?;
        stops.shown.iter().find_map(|shown| {
            let link = shown.links.get(n.checked_sub(shown.first)?)?;
            Some((link.clone(), shown.origin))
        })
    }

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

    /// Not a key binding: a predicate tests the innermost context, so a key context of the links
    /// would stop the page keys while a link has the focus.
    pub fn press_link(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((link, origin)) = self.focused_link(window) else {
            return false;
        };
        match ClickTarget::of_link(&link, origin) {
            ClickTarget::Footnote { link, label, at } => {
                self.open_footnote(&link, label, Some(at), cx);
            }
            ClickTarget::Picture(picture) => self.open_picture(picture, cx),
            ClickTarget::Link(link) => {
                self.note.focus_pages = link.web.is_none();
                self.follow_link(&link, cx);
            }
            _ => {}
        }
        true
    }
}
