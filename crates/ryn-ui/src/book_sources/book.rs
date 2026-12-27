use ryn_api::BookEntry;
use ryn_text::text;
use ryn_view::book_sources::{self as view, EntryAction, EntryState, NoticeAction, PageButton};

use super::tile::action_icon;
use crate::book::loading::{book_page, cover_column, main_column, page_cover};
use crate::book::screen::{PAD_BOTTOM, PAD_TOP, book_layout, description_text, text_is_long};
use crate::window::prelude::*;

const BAR_WIDTH: f32 = 200.;

impl LibraryWindow {
    pub(super) fn render_source_book(
        &mut self,
        t: &Theme,
        entry: &BookEntry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Each control of the grid is away, and the button of the page changes its action.
        let handles = &self.sources.handles;
        let gone = [
            &handles.notice,
            &handles.genre,
            &handles.download,
            &self.focus.books,
        ];
        if self.sources.focus.take().is_some() || gone.iter().any(|h| h.is_focused(window)) {
            window.focus(&handles.page_action);
        }
        let sources = &self.state.book_sources;
        let cover = sources.covers.shown(entry).map(|cover| cover.path.clone());
        if cover.is_none() {
            self.sources.drawn.push(entry.id.clone());
        }
        let layout = book_layout(
            f32::from(window.viewport_size().width),
            crate::a11y::larger_text(cx).is_on(),
        );
        let (cover_width, main_width) = layout.columns;
        let authors = view::entry_authors(entry);
        let words = (entry.title.as_str(), authors.as_str());
        let side = cover_column(cover_width).child(page_cover(
            t,
            cover.as_ref(),
            words,
            cover_width,
            &self.covers,
        ));
        let owned = matches!(self.state.entry_state(&entry.id), EntryState::Owned(_));
        let side = side.children(owned.then(|| {
            ui::live(t, &self.state.in_library_words(), 12.5)
                .debug_selector(|| "source-book-in-library".into())
                .line_height(px(17.))
        }));
        let head = source_book_head(t, entry, &authors);
        let (beside, over) = if layout.stacked {
            (Some(head), None)
        } else {
            (None, Some(head))
        };
        let main = main_column(layout)
            .children(over)
            .child(self.render_source_actions(t, entry, cx))
            .children(self.render_source_description(t, entry, main_width, window, cx))
            .children(self.render_source_genres(t, entry, cx));
        let spoken = ryn_view::format::book_spoken(&entry.title, &entry.authors, None, None);
        self.page(t)
            .debug_selector(|| "source-book".into())
            .child(
                div()
                    .id(SharedString::from(format!(
                        "source-book-spoken-{}",
                        entry.id
                    )))
                    .absolute()
                    .size_0()
                    .a11y(
                        gpui::A11y::new(gpui::Role::Status)
                            .label(spoken)
                            .live(gpui::Live::Polite),
                    ),
            )
            .child(self.render_source_book_toolbar(t, cx))
            .child(
                div()
                    .id("source-book-page")
                    .debug_selector(|| "source-book-page".into())
                    .track_scroll(&self.sources.book_scroll)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(layout.pad))
                    .pt(px(PAD_TOP))
                    .pb(px(PAD_BOTTOM))
                    .child(book_page(layout, side, beside, main)),
            )
            .into_any_element()
    }

    fn render_source_book_toolbar(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let name = self.state.book_sources.source_name().to_owned();
        ui::toolbar(t, false)
            .pl(px(20.))
            .child(
                ui::button("source-book-back", Kind::Ghost)
                    .icon(Icon::Back)
                    .icon_px(14.)
                    .label(name.clone())
                    .build(t)
                    .a11y(
                        gpui::A11y::labeled(gpui::Role::Button, name)
                            .shortcut(crate::keys::label("⌘[")),
                    )
                    .debug_selector(|| "source-book-back".into())
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.back_from_source(cx))),
            )
            .child(div().flex_1())
            .children(crate::chrome::bar_controls(
                t,
                self.chrome,
                crate::chrome::Set::All,
            ))
    }

    fn render_source_actions(&self, t: &Theme, entry: &BookEntry, cx: &mut Context<Self>) -> Div {
        let page = self.state.source_book_page(entry);
        let words = page.words.clone();
        let described = words.clone().filter(|_| page.described);
        let first = self
            .source_page_button(t, entry, page.button, described, cx)
            .track_focus(&self.sources.handles.page_action);
        let second = page
            .second
            .map(|button| self.source_page_button(t, entry, button, None, cx));
        let ink = if page.is_fault && page.second.is_none() && is_failed(page.button) {
            t.colors.negative
        } else {
            t.colors.ink_2
        };
        let words = words.map(|words| {
            let line = ui::sm(t)
                .debug_selector(|| "source-book-words".into())
                .tnum()
                .min_w_0()
                .text_color(c(ink))
                .child(words);
            // They are the description of the button.
            if page.described {
                line.a11y_hidden()
            } else {
                line
            }
        });
        let bar = page.share.map(|share| {
            let name = text!("book-sources-running-one", title = entry.title.as_str());
            ui::meter(t, share * 100., 4., name)
                .debug_selector(|| "source-book-bar".into())
                .w(px(BAR_WIDTH))
                .flex_none()
        });
        let words = match bar {
            Some(bar) => Some(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(bar)
                    .children(words),
            ),
            None => words,
        };
        div()
            .debug_selector(|| "source-book-actions".into())
            .mt(px(24.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(14.))
            .gap_y(px(8.))
            .child(first)
            .children(second)
            .children(words)
    }

    fn source_page_button(
        &self,
        t: &Theme,
        entry: &BookEntry,
        button: PageButton,
        described: Option<String>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let primary = button.is_primary();
        let kind = if primary { Kind::Primary } else { Kind::Normal };
        let name = match button {
            PageButton::Act(EntryAction::Skip) => "source-book-skip",
            _ => "source-book-action",
        };
        let mut shown = ui::button(name, kind).size(Size::Large);
        if let PageButton::Act(action) = button
            && let Some(glyph) = action_icon(action)
        {
            shown = shown.icon(glyph).icon_px(14.);
        }
        let spoken = button.spoken(entry);
        let mut a11y = gpui::A11y::labeled(gpui::Role::Button, spoken.clone());
        if let Some(words) = described {
            a11y = a11y.description(words);
        }
        let id = entry.id.clone();
        shown
            .label(button.label(entry))
            .spoken(spoken)
            .build(t)
            .a11y(a11y)
            .debug_selector(move || name.into())
            .when(!primary, |d| d.text_size(px(13.5)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                // The button can go away with the new state.
                this.sources.focus = Some(super::SourceFocus::PageAction);
                match button {
                    PageButton::Act(action) => this.act_on_entry(&id, action, cx),
                    PageButton::Stop => this.notice_action(NoticeAction::Stop, cx),
                    PageButton::Continue => this.notice_action(NoticeAction::Continue, cx),
                    PageButton::CancelDownload => {
                        this.notice_action(NoticeAction::CancelDownload, cx)
                    }
                }
            }))
    }

    fn render_source_description(
        &self,
        t: &Theme,
        entry: &BookEntry,
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let text = entry.description.trim();
        if text.is_empty() {
            return None;
        }
        let long = text_is_long(window, text, width);
        let open = self.sources.description_open;
        let more = long.then(|| {
            let more = ui::button("source-book-more", Kind::Link)
                .size(Size::Small)
                .label(if open {
                    text!("book-sources-less")
                } else {
                    text!("book-sources-more")
                })
                .build(t)
                .debug_selector(|| "source-book-more".into())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.sources.description_open = !this.sources.description_open;
                    cx.notify();
                }));
            div().flex().mt(px(4.)).ml(px(-6.)).child(more)
        });
        Some(
            div()
                .mt(px(28.))
                .flex()
                .flex_col()
                .child(description_text(text.to_owned(), open || !long))
                .children(more),
        )
    }

    fn render_source_genres(
        &self,
        t: &Theme,
        entry: &BookEntry,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if entry.genres.is_empty() {
            return None;
        }
        let title = text!("book-sources-genres");
        let chips = entry.genres.iter().enumerate().map(|(n, genre)| {
            let name = genre.clone();
            ui::round_chip(t, ("source-book-genre", n), genre, None, false)
                .max_w_full()
                .a11y(gpui::A11y::labeled(gpui::Role::Button, genre.clone()))
                .debug_selector(move || format!("source-book-genre {n}"))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.choose_source_genre(Some(name.clone()), cx)
                }))
        });
        Some(
            div()
                .mt(px(24.))
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(ui::h3(t, title).a11y_hidden())
                .child(
                    div()
                        .a11y(gpui::A11y::labeled(gpui::Role::Group, title))
                        .flex()
                        .flex_wrap()
                        .gap(px(8.))
                        .children(chips),
                ),
        )
    }
}

fn is_failed(button: PageButton) -> bool {
    button == PageButton::Act(EntryAction::TryAgain)
}

fn source_book_head(t: &Theme, entry: &BookEntry, authors: &str) -> Div {
    let grey = |top: f32| ui::sm(t).mt(px(top)).text_color(c(t.colors.ink_2));
    let facts = view::entry_facts(entry);
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .child(
            div()
                .debug_selector(|| "source-book-title".into())
                .mt(px(4.))
                .type_style(&theme::ty::BOOK_TITLE)
                .text_color(c(t.colors.ink))
                .child(entry.title.clone()),
        )
        .children(entry.subtitle.as_ref().map(|subtitle| {
            div()
                .debug_selector(|| "source-book-subtitle".into())
                .mt(px(6.))
                .font_family(theme::BOOK_FACE)
                .text_size(px(18.))
                .line_height(px(26.))
                .text_color(c(t.colors.ink_2))
                .child(subtitle.clone())
        }))
        .when(!authors.is_empty(), |d| {
            d.child(
                div()
                    .debug_selector(|| "source-book-authors".into())
                    .mt(px(6.))
                    .text_size(px(16.))
                    .line_height(px(22.))
                    .font_weight(FontWeight(500.))
                    .child(authors.to_owned()),
            )
        })
        .children(view::entry_translators(entry).map(|line| grey(6.).child(line)))
        .when(!facts.is_empty(), |d| {
            d.child(
                grey(2.)
                    .debug_selector(|| "source-book-facts".into())
                    .tnum()
                    .child(facts),
            )
        })
}
