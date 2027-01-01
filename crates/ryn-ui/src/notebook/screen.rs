use std::ops::Range;
use std::path::PathBuf;

use gpui::{ElementId, uniform_list};

use ryn_api::{Annotation, ExportFormat, HighlightHits};
use ryn_view::book::BookTarget;
use ryn_view::notebook as view;
use ryn_view::notebook::actions;
use ryn_view::notebook::state::{ExportRequest, OpenBookStart, SearchApplied, open_place};
use ryn_view::state::NotebookView;

use crate::window::prelude::*;

pub(crate) const BOOKS_WIDTH: f32 = 268.0;
const BOOKS_MOST: f32 = 360.0;
/// The padding of the list and of the row, the cover, its gap, the right edge, and 1 px for the
/// rounding of a fitted text.
const BOOK_LINE_ROOM: f32 = 2.0 * 12.0 + 2.0 * 8.0 + 30.0 + 12.0 + 1.0 + 1.0;
const SEARCH_WIDTH: f32 = 240.0;
pub(crate) const TEXT_MAX: f32 = 660.0;

pub(crate) struct NotebookScreen {
    pub(crate) search: Entity<TextInput>,
    pub(crate) words_search: Entity<TextInput>,
    pub(crate) tabs: FocusHandle,
    pub(crate) word_focus: FocusHandle,
    pub(crate) word_target: Option<usize>,
    pub(crate) last_export: Option<PathBuf>,
    _subscriptions: Vec<Subscription>,
}

impl NotebookScreen {
    pub(crate) fn new(cx: &mut Context<LibraryWindow>) -> NotebookScreen {
        let search =
            cx.new(|cx| TextInput::new(ryn_text::text!("notebook-search-highlights"), cx).bare());
        let words_search =
            cx.new(|cx| TextInput::new(ryn_text::text!("notebook-search-words"), cx).bare());
        let subscriptions = vec![
            cx.subscribe(&search, |this, _, event: &InputEvent, cx| {
                let (InputEvent::Changed(text) | InputEvent::Submitted(text)) = event;
                this.search_highlights(text.clone(), cx);
            }),
            cx.subscribe(&words_search, |this, _, event: &InputEvent, cx| {
                let (InputEvent::Changed(text) | InputEvent::Submitted(text)) = event;
                this.state.notebook.words_query = text.clone();
                this.load_words(cx);
            }),
        ];
        NotebookScreen {
            search,
            words_search,
            tabs: cx.focus_handle(),
            word_focus: cx.focus_handle().tab_stop(true),
            word_target: None,
            last_export: None,
            _subscriptions: subscriptions,
        }
    }
}

impl LibraryWindow {
    pub(crate) fn render_notebook(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.open_unstored_notes(window, cx);
        let view = self.state.notebook_view();
        let books_width = self.notebook_books_width(t, window);
        let toolbar = self.render_notebook_toolbar(t, window, cx);
        let (count, section) = match view {
            NotebookView::Highlights => (
                self.notebook_row_count(),
                self.render_notebook_section(t, cx),
            ),
            NotebookView::Words => (self.word_row_count(), self.render_words(t, window, cx)),
        };
        let books = uniform_list(
            "notebook-book-list",
            count,
            cx.processor(move |this, range: Range<usize>, _, cx| match view {
                NotebookView::Highlights => this.notebook_rows(range, cx),
                NotebookView::Words => this.word_rows(range, cx),
            }),
        )
        .size_full()
        // The list counts its top and bottom padding twice: 6 px draw 12 px at the top, and 5 px
        // with the 2 px under each row draw 12 px at the bottom.
        .pt(px(6.))
        .px(px(12.))
        .pb(px(5.));
        let no_words = view == NotebookView::Words
            && self
                .state
                .notebook
                .words
                .as_ref()
                .is_some_and(|words| words.total == 0);
        let not_loaded = count == 0
            && match view {
                NotebookView::Highlights => {
                    matches!(self.state.notebook_books_load(), view::BooksLoad::Failed(_))
                }
                NotebookView::Words => self.state.notebook.words_failed.is_some(),
            };
        self.page(t)
            .child(toolbar)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .when(!no_words && !not_loaded, |row| {
                        row.child(
                            div()
                                .id("notebook-books")
                                .debug_selector(|| "notebook-books".into())
                                .w(px(books_width))
                                .flex_none()
                                .h_full()
                                .border_r_1()
                                .border_color(c(t.colors.line))
                                .child(books),
                        )
                    })
                    .child(
                        div()
                            .id("notebook-page")
                            .debug_selector(|| "notebook-page".into())
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .px(px(32.))
                            .pt(px(if view == NotebookView::Words {
                                20.
                            } else {
                                24.
                            }))
                            .pb(px(40.))
                            .child(
                                div()
                                    .debug_selector(|| "notebook-column".into())
                                    .flex()
                                    .flex_col()
                                    .child(section),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn render_notebook_toolbar(
        &mut self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let view = self.state.notebook_view();
        let counts = self.state.notebook.counts.unwrap_or_default();
        let input = match view {
            NotebookView::Highlights => self.notebook.search.clone(),
            NotebookView::Words => self.notebook.words_search.clone(),
        };
        let focused = input.focus_handle(cx).is_focused(window);
        let search_width = SEARCH_WIDTH.max(ui::field_width_for(
            window,
            t,
            input.read(cx).placeholder(),
            None,
        ));
        let highlights = view == NotebookView::Highlights;
        let seg = ui::seg(t)
            .ml(px(8.))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if ui::choice_step(event).is_none() {
                    return;
                }
                if !this.state.shows_highlights() {
                    return;
                }
                let other = match this.state.notebook_view() {
                    NotebookView::Highlights => NotebookView::Words,
                    NotebookView::Words => NotebookView::Highlights,
                };
                this.set_notebook_view(other, cx);
                window.focus(&this.notebook.tabs);
                cx.stop_propagation();
            }))
            .when(self.state.shows_highlights(), |seg| {
                seg.child(ui::roving(
                    ui::tab(
                        t,
                        "notebook-highlights",
                        ryn_text::text!("notebook-tab-highlights"),
                        Some(counts.highlights),
                        highlights,
                    )
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.set_notebook_view(NotebookView::Highlights, cx)
                    })),
                    highlights,
                    &self.notebook.tabs,
                ))
            })
            .child(ui::roving(
                ui::tab(
                    t,
                    "notebook-words",
                    ryn_text::text!("notebook-tab-words"),
                    Some(counts.words),
                    !highlights,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.set_notebook_view(NotebookView::Words, cx)
                })),
                !highlights,
                &self.notebook.tabs,
            ));
        ui::toolbar(t, true)
            .debug_selector(|| "notebook-header".into())
            .child(ui::h1(t, ryn_text::text!("notebook-title")))
            .child(seg)
            .child(div().flex_1())
            .child(
                ui::field(t, focused)
                    .debug_selector(|| "notebook-search".into())
                    .flex_shrink()
                    // So small for the caption buttons of Windows under Larger text (150 % and
                    // more): the tabs do not shrink, so the field gives up its room.
                    .min_w(px(96.))
                    .w(px(search_width))
                    .child(icon(Icon::Search, 14., c(t.colors.icon)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(c(t.colors.ink))
                            .child(input),
                    ),
            )
            .children(crate::chrome::bar_controls(
                t,
                self.chrome,
                crate::chrome::Set::All,
            ))
    }

    fn notebook_row_count(&self) -> usize {
        self.state.notebook.book_row_count()
    }

    pub(crate) fn notebook_books_width(&self, t: &Theme, window: &Window) -> f32 {
        let notebook = &self.state.notebook;
        let lines: Vec<String> = match self.state.notebook_view() {
            NotebookView::Highlights => (0..self.notebook_row_count())
                .filter_map(|index| notebook.book_row(index).map(|row| row.line))
                .collect(),
            NotebookView::Words => notebook.words.as_ref().map_or_else(Vec::new, |words| {
                std::iter::once(view::all_words_line(words.total))
                    .chain(words.books.iter().map(|b| view::words_book_line(b.words)))
                    .collect()
            }),
        };
        let widest = ui::widest_text(window, lines, t.text.body.family, 12., 400.).ceil();
        (widest + BOOK_LINE_ROOM).clamp(BOOKS_WIDTH, BOOKS_MOST)
    }

    fn notebook_rows(&mut self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let t = theme::active(cx);
        let current = self.state.notebook.book;
        let mut rows = Vec::with_capacity(range.len());
        for index in range {
            let Some(row) = self.state.notebook.book_row(index) else {
                break;
            };
            let id = row.id;
            let cover = ui::cover_in(t, row.thumb, 30., true, &self.covers);
            let item = book_item(
                t,
                ("notebook-book", id.0 as usize),
                cover,
                row.title,
                &row.line,
                current == Some(id),
            )
            .debug_selector(move || format!("notebook-book {}", id.0))
            .on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| this.select_notebook_book(id, cx)),
            );
            rows.push(list_row(item));
        }
        rows
    }

    fn render_notebook_section(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        if let Some(text) = self.state.notebook.no_hits() {
            return ui::sm(t)
                .text_color(c(t.colors.ink_2))
                .child(text)
                .into_any_element();
        }
        let current = self
            .state
            .notebook
            .book
            .and_then(|id| self.state.notebook.books.iter().find(|r| r.id == id))
            .cloned();
        let Some(book) = current else {
            let load = self.state.notebook_books_load().clone();
            let text = view::no_book_text(&load);
            if let view::BooksLoad::Failed(reason) = load {
                return not_loaded(t, text, reason, cx, |this, cx| this.load_notebook_books(cx));
            }
            return ui::sm(t)
                .text_color(c(t.colors.ink_2))
                .child(text)
                .into_any_element();
        };
        let loaded = self.state.book.loaded_annotations(book.id);
        let (highlights, notes) = view::section_counts(&book, loaded);
        let export_menu = (self.desk.menu == Some(Menu::NotebookExport)).then(|| {
            let mut m = ui::menu(t, "notebook-export")
                .a11y(gpui::A11y::labeled(
                    gpui::Role::Menu,
                    ryn_text::text!("notebook-export"),
                ))
                .w(px(200.));
            for (index, format) in ExportFormat::ALL.into_iter().enumerate() {
                m = m.child(
                    ui::menu_command(t, ("export-format", index), &format!("{}…", format.label()))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.export_notebook_book(format, cx)
                        })),
                );
            }
            m.into_any_element()
        });
        let export = ui::button("notebook-export-button", Kind::Normal)
            .label(ryn_text::text!("notebook-export"))
            .caret()
            .pressed(export_menu.is_some())
            .build(t)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.toggle_menu(Menu::NotebookExport, cx)
            }));
        let book_id = book.id;
        let head = div()
            .debug_selector(|| "notebook-head".into())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .flex_shrink()
                    .child(
                        div()
                            .face(theme::HEADLINE_FACE, 26., 500.)
                            .line_height(px(32.))
                            .text_color(c(t.colors.ink))
                            .child(book.title.clone()),
                    )
                    .child(
                        ui::sm(t)
                            .text_color(c(t.colors.ink_2))
                            .child(view::header_line(&book.authors, highlights, notes)),
                    ),
            )
            .child(div().flex_1())
            .child(
                ui::button("copy-all-annotations", Kind::Normal)
                    .label(ryn_text::text!("notebook-copy-all-highlights"))
                    .build(t)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.copy_all_annotations(cx)),
                    ),
            )
            .child(self.anchor(export, export_menu, 38., true))
            .child(
                ui::button("notebook-open-book", Kind::Normal)
                    .label(ryn_text::text!("notebook-open-book"))
                    .build(t)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.open_book_at(book_id, None, cx)
                    })),
            );
        div()
            .flex()
            .flex_col()
            .child(head)
            .child(self.render_highlights(t, cx))
            .into_any_element()
    }

    pub fn set_notebook_query(&mut self, text: &str, cx: &mut Context<Self>) {
        self.notebook
            .search
            .update(cx, |input, cx| input.set_text(text, cx));
        self.search_highlights(text.to_owned(), cx);
    }

    pub fn search_highlights(&mut self, query: String, cx: &mut Context<Self>) {
        self.run_highlight_search(query, false, cx);
    }

    /// The user did not ask for this search: if it fails, the old hits stay without a message.
    pub(crate) fn search_highlights_again(&mut self, cx: &mut Context<Self>) {
        let field = self.notebook.search.read(cx).text();
        let hits = &self.state.notebook.search.hits;
        // Another text in the field has a search of its own, which this one would end.
        if hits.as_ref().is_some_and(|(query, _)| *query == field) {
            self.run_highlight_search(field, true, cx);
        }
    }

    fn run_highlight_search(&mut self, query: String, again: bool, cx: &mut Context<Self>) {
        let Some(turn) = self.state.notebook.search.begin(&query) else {
            self.desk.hovered_highlight = None;
            cx.notify();
            return;
        };
        let Some(library) = self.library() else {
            return;
        };
        let asked = query.clone();
        self.call_result(
            None,
            cx,
            move |backend| actions::search_highlights(backend, &library, &asked),
            move |view, result: ApiResult<Vec<HighlightHits>>, cx| {
                let hits = match result {
                    Ok(hits) => hits,
                    Err(_) if again => return,
                    Err(error) => {
                        view.state.notices.failure(error, |reason| {
                            ryn_text::text!("reader-highlights-not-loaded-spoken", reason = reason)
                        });
                        return;
                    }
                };
                let applied = view.state.notebook.apply_hits(hits, query, turn);
                let SearchApplied::Shown { select } = applied else {
                    return;
                };
                if !again {
                    view.desk.hovered_highlight = None;
                }
                match select {
                    Some(book) => view.show_notebook_book(book, cx),
                    None => cx.notify(),
                }
            },
        );
    }

    pub(crate) fn toast_reveal(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let (seq, path) = self.desk.exported.as_ref()?;
        if *seq != self.desk.message_seq {
            return None;
        }
        let path = path.clone();
        Some(
            ui::button("toast-reveal", Kind::Normal)
                .size(Size::Small)
                .label(ryn_text::text!("notebook-show-in-folder"))
                .build(t)
                .debug_selector(|| "toast-reveal".into())
                .flex_none()
                .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    cx.reveal_path(&path)
                })),
        )
    }

    pub fn export_notebook_book(&mut self, format: ExportFormat, cx: &mut Context<Self>) {
        self.desk.menu = None;
        let Some(request) = self.state.notebook_export_request(format) else {
            return;
        };
        self.export_highlights_with(request, cx);
    }

    pub(crate) fn export_highlights_with(
        &mut self,
        request: ExportRequest,
        cx: &mut Context<Self>,
    ) {
        self.desk.menu = None;
        // No busy status: it would say "Exporting the highlights" before a file is chosen.
        self.call(
            None,
            |reason| ryn_text::text!("notebook-not-exported", reason = reason),
            cx,
            move |backend| actions::export_notebook_book(backend, &request),
            |this, export, cx| {
                let last = this.notebook.last_export.clone();
                let opens = |view: &mut Self, folder: &std::path::Path, cx: &mut Context<Self>| {
                    view.say_in_highlights(super::export::chooser_opens(folder), cx);
                };
                super::export::save_export(
                    export,
                    last,
                    cx,
                    opens,
                    |view, saved, cx| match saved {
                        Ok(saved) => {
                            view.notebook.last_export = saved.folder;
                            view.info(ryn_view::notebook::exported_text(&saved.path), cx);
                            view.desk.exported = Some((view.desk.message_seq, saved.path));
                            view.say_in_highlights(saved.said, cx);
                        }
                        Err(message) => view.error(message, cx),
                    },
                );
            },
        );
    }

    pub fn open_book_at(&mut self, book: BookId, at: Option<Annotation>, cx: &mut Context<Self>) {
        let (library, private) = match self.state.begin_open_book_at(book) {
            OpenBookStart::NoLibrary => return,
            OpenBookStart::Away => {
                cx.notify();
                return;
            }
            OpenBookStart::Open { library, private } => (library, private),
        };
        self.stop_word_speech(cx);
        let target = BookTarget {
            library: library.clone(),
            book,
        };
        let seq = self.state.book.opens.ask(target.clone());
        let read = crate::shared::store_orders(cx).reader.begin_read();
        let asked = at.clone();
        self.call(
            Some(Step::of(
                ryn_text::text!("notebook-opening-book"),
                self.state.place_of(&target.library),
                target.book,
            )),
            |reason| ryn_text::text!("book-not-opened", reason = reason),
            cx,
            move |backend| actions::open_book_at(backend, &library, book, asked.as_ref()),
            move |view, (book, settings, placed), cx| {
                if !view.takes_open(seq, &target, cx) {
                    return;
                }
                let settings = crate::shared::settings_of_open(&read, settings, cx);
                let place = open_place(&book, at.as_ref(), &placed);
                let backend = view.backend.clone();
                let private = view.state.apply_prepared_reader(private);
                let reader = cx.new(|cx| {
                    ReaderView::new_at(backend, target.library, book, place, settings, private, cx)
                });
                view.show_reader(reader, cx);
            },
        );
    }
}

pub(crate) fn page_message(t: &Theme, title: &'static str, text: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .mt(px(72.))
        .mx_auto()
        .max_w(px(380.))
        .child(
            div()
                .face(t.text.body.family, 16., 600.)
                .line_height(px(20.8))
                .text_center()
                .text_color(c(t.colors.ink))
                .child(title),
        )
        .child(
            div()
                .mt(px(6.))
                .text_size(px(13.5))
                .line_height(px(20.))
                .text_center()
                .text_color(c(t.colors.ink_2))
                .child(text),
        )
}

pub(crate) fn not_loaded(
    t: &Theme,
    title: &'static str,
    reason: String,
    cx: &mut Context<LibraryWindow>,
    load: fn(&mut LibraryWindow, &mut Context<LibraryWindow>),
) -> AnyElement {
    let again = ui::button("notebook-try-again", Kind::Normal)
        .size(Size::Small)
        .label(ryn_text::text!("notebook-try-again"))
        .build(t)
        .mt(px(14.))
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            window.focus(&this.notebook.tabs);
            load(this, cx);
        }));
    page_message(t, title, reason)
        .child(again)
        .into_any_element()
}

pub(crate) fn list_row(item: Stateful<Div>) -> AnyElement {
    div()
        .w_full()
        .pb(px(2.))
        .child(item.w_full())
        .into_any_element()
}

pub(crate) fn book_item(
    t: &Theme,
    id: impl Into<ElementId>,
    cover: Div,
    title: &str,
    line: &str,
    on: bool,
) -> Stateful<Div> {
    let hover = t.colors.hover;
    div()
        .id(id)
        .a11y(gpui::A11y::new(gpui::Role::Button).toggled(on))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(12.))
        .p(px(8.))
        .rounded(px(10.))
        .cursor_pointer()
        .when(on, |d| d.bg(c(t.colors.accent_wash)))
        .when(!on, move |d| d.hover(move |s| s.bg(c(hover))))
        .child(cover)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_size(px(13.5))
                        .line_height(px(18.))
                        .font_weight(FontWeight(if on { 600. } else { 500. }))
                        .text_color(c(if on {
                            t.colors.accent_ink
                        } else {
                            t.colors.ink
                        }))
                        .child(crate::fit::fit_text(title.to_owned(), 1)),
                )
                // The rows of the list have one height (`uniform_list`): a longer line ends with
                // "…".
                .child(
                    div()
                        .debug_selector(|| "book-item-line".into())
                        .min_w_0()
                        .overflow_hidden()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(c(t.colors.ink_2))
                        .child(crate::fit::fit_text(line.to_owned(), 1)),
                ),
        )
}
