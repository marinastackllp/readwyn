//! The Notebook (`Notebook.dc.html`, `NotebookWords.dc.html`): the toolbar with the
//! title, the views "Highlights" and "My Words", and the search; then the list of books
//! at the left and the highlights of one book (`highlights.rs`) or the words of My Words
//! (`words.rs`) at the right. A search narrows the books and the highlights to those
//! that hold the query.

use std::ops::Range;
use std::path::PathBuf;

use gpui::{ElementId, uniform_list};

use ryn_api::{Annotation, ExportFormat, HighlightHits};
use ryn_view::book::BookTarget;
use ryn_view::notebook as view;
use ryn_view::notebook::actions;
use ryn_view::notebook::state::{ExportRequest, OpenBookStart, SearchApplied, apply_open_at};
use ryn_view::state::NotebookView;

use crate::window::prelude::*;

/// The width of the book list (`.books`).
pub(crate) const BOOKS_WIDTH: f32 = 268.0;
/// The widest book list: a longer line under a title ends with "…".
const BOOKS_MOST: f32 = 360.0;
/// The width of the book list beside the line under a title (12 px, `book_item`): the
/// padding of the list and of the row, the cover, the gap after it, the right edge, and
/// 1 px for the rounding of a fitted text (`fit::paint_lines`).
const BOOK_LINE_ROOM: f32 = 2.0 * 12.0 + 2.0 * 8.0 + 30.0 + 12.0 + 1.0 + 1.0;
const SEARCH_WIDTH: f32 = 240.0;
/// The widest text of a highlight, a note, or a word (`.quote`, `.note`).
pub(crate) const TEXT_MAX: f32 = 660.0;

pub(crate) struct NotebookScreen {
    pub(crate) search: Entity<TextInput>,
    pub(crate) words_search: Entity<TextInput>,
    /// The focus of the views "Highlights" and "My Words": one tab stop, on the view that
    /// shows (`ui::roving`).
    pub(crate) tabs: FocusHandle,
    /// The focus of the word group that the focus went to after a remove
    /// (`word_target`).
    pub(crate) word_focus: FocusHandle,
    /// The word group that tracks `word_focus`, until the focus leaves it. The other
    /// groups are tab stops without a handle of their own.
    pub(crate) word_target: Option<usize>,
    /// The folder of the last export: the next chooser of an export opens there
    /// (`crate::start_folder`).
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
        let view = self.state.notebook.view;
        let books_width = self.notebook_books_width(t, window);
        let toolbar = self.render_notebook_toolbar(t, window, cx);
        let (count, section) = match view {
            NotebookView::Highlights => (
                self.notebook_row_count(),
                self.render_notebook_section(t, cx),
            ),
            NotebookView::Words => (self.word_row_count(), self.render_words(t, window, cx)),
        };
        // The list builds only the rows in view. Both views use the same list, so they
        // share one scroll position, which resets when the Notebook closes. Each row is
        // one line high: the list measures the first row and gives every row its height.
        let books = uniform_list(
            "notebook-book-list",
            count,
            cx.processor(move |this, range: Range<usize>, _, cx| match view {
                NotebookView::Highlights => this.notebook_rows(range, cx),
                NotebookView::Words => this.word_rows(range, cx),
            }),
        )
        .size_full()
        // The list counts its top and bottom padding twice: 6 px put the first row 12 px
        // under the top. 5 px and the 2 px under each row end the column 12 px under the
        // last row.
        .pt(px(6.))
        .px(px(12.))
        .pb(px(5.));
        // An empty My Words has no books column: the page takes the full width
        // (`NotebookWordsEmpty.dc.html`).
        let no_words = view == NotebookView::Words
            && self
                .state
                .notebook
                .words
                .as_ref()
                .is_some_and(|words| words.total == 0);
        self.page(t)
            .child(toolbar)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .when(!no_words, |row| {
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

    /// The toolbar (`.tb.line`): "Notebook", the two views with their counts, and the
    /// search of the view that shows.
    fn render_notebook_toolbar(
        &mut self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let view = self.state.notebook.view;
        let counts = self.state.notebook.counts.unwrap_or_default();
        let input = match view {
            NotebookView::Highlights => self.notebook.search.clone(),
            NotebookView::Words => self.notebook.words_search.clone(),
        };
        let focused = input.focus_handle(cx).is_focused(window);
        // The field is as wide as its placeholder, at least `SEARCH_WIDTH`: a translation
        // can be longer than English, and a cut hides what the field searches. In a narrow
        // toolbar the field shrinks, and the placeholder ends with "…".
        let search_width = SEARCH_WIDTH.max(ui::field_width_for(
            window,
            t,
            input.read(cx).placeholder(),
            None,
        ));
        // The two views are one tab stop: the arrow keys show the other view at once and
        // take the focus with them, so the tab that has the focus is the view that shows.
        let highlights = view == NotebookView::Highlights;
        let seg = ui::seg(t)
            .ml(px(8.))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if ui::choice_step(event).is_none() {
                    return;
                }
                let other = match this.state.notebook.view {
                    NotebookView::Highlights => NotebookView::Words,
                    NotebookView::Words => NotebookView::Highlights,
                };
                this.set_notebook_view(other, cx);
                window.focus(&this.notebook.tabs);
                cx.stop_propagation();
            }))
            .child(ui::roving(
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
                    // The tabs of the notebook do not shrink: with the caption buttons of
                    // Windows under Larger text (150 % and more), the field gives up its
                    // room down to the icon and a few letters.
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

    /// The width of the book list: [`BOOKS_WIDTH`], or wider for the widest line under a
    /// title, up to [`BOOKS_MOST`]. A translation of the counts can be longer than English
    /// ("14 ஹைலைட்டுகள் · 3 குறிப்புகள்"), and a cut there hides the count of the notes.
    pub(crate) fn notebook_books_width(&self, t: &Theme, window: &Window) -> f32 {
        let notebook = &self.state.notebook;
        let lines: Vec<String> = match notebook.view {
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

    /// The rows `range` of the books with highlights (`.books`), or with a search, of
    /// the books with hits.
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
            return ui::sm(t)
                .text_color(c(t.colors.ink_2))
                .child(view::no_book_text(self.state.library.loaded))
                .into_any_element();
        };
        let loaded = self.state.book.loaded_annotations(book.id);
        let (highlights, notes) = view::section_counts(&book, loaded);
        let export_menu = (self.desk.menu == Some(Menu::NotebookExport)).then(|| {
            // The menu has a name: otherwise Orca says only "menu" before the first format.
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

    /// Searches the highlights and notes of the library. An empty query shows every
    /// highlight again.
    pub fn search_highlights(&mut self, query: String, cx: &mut Context<Self>) {
        self.run_highlight_search(query, false, cx);
    }

    /// Runs the search whose hits show again, because the highlights can have changed. The
    /// user did not ask for it: if it fails, the old hits stay without a message.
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
                        view.state.notices.error(error.message);
                        return;
                    }
                };
                let notebook = &mut view.state.notebook;
                let applied = if again {
                    let current = notebook.book;
                    notebook.search.apply_hits_again(hits, query, turn, current)
                } else {
                    notebook.apply_hits(hits, query, turn)
                };
                let SearchApplied::Shown { select } = applied else {
                    return;
                };
                if !again {
                    view.desk.hovered_highlight = None;
                }
                match select {
                    // The reply comes in the background: a menu that opened meanwhile
                    // stays open.
                    Some(book) => view.show_notebook_book(book, cx),
                    None => cx.notify(),
                }
            },
        );
    }

    /// "Show in Finder" in the toast of an export: it shows the saved file in the file
    /// manager of the system (`NotebookExported.dc.html`). Another message has none.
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
                    // A click on the button does not dismiss the toast.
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

    /// Exports the highlights of the book of `request`: the Notebook, and the Export menu of
    /// the Highlights tab of a book (`BookHighlightsExport.dc.html`).
    pub(crate) fn export_highlights_with(
        &mut self,
        request: ExportRequest,
        cx: &mut Context<Self>,
    ) {
        self.desk.menu = None;
        // No busy status: it would say "Exporting the highlights" before the file chooser
        // and before a file is chosen. The chooser and the save say each step.
        self.call(
            None,
            cx,
            move |backend| actions::export_notebook_book(backend, &request),
            |this, export, cx| {
                // The chooser opens in a folder that exists, and a screen reader hears that
                // folder before the chooser shows.
                let folder = crate::start_folder::chooser_start_folder(
                    crate::start_folder::Chooser::Export,
                    this.notebook.last_export.as_deref(),
                );
                this.say_in_highlights(super::export::chooser_opens(&folder), cx);
                super::export::save_export(export, &folder, cx, |view, saved, cx| match saved {
                    Ok(saved) => {
                        view.notebook.last_export = saved.folder;
                        view.info(ryn_view::notebook::exported_text(&saved.path), cx);
                        // The toast of this export shows the file in the file manager.
                        view.desk.exported = Some((view.desk.message_seq, saved.path));
                        view.say_in_highlights(saved.said, cx);
                    }
                    Err(message) => view.error(message, cx),
                });
            },
        );
    }

    /// Opens `book` in the reader: at the annotation `at` ("Show in book"), which the reader
    /// places by its anchor, else where the user stopped. Opening at a highlight does not
    /// move the saved reading position until the user turns a page.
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
        let asked = at.clone();
        self.call(
            Some(ryn_text::text!("notebook-opening-book")),
            cx,
            move |backend| actions::open_book_at(backend, &library, book, asked.as_ref()),
            move |view, (mut book, settings, placed), cx| {
                if !view.takes_open(seq, &target, cx) {
                    return;
                }
                apply_open_at(&mut book, at.as_ref(), &placed);
                let backend = view.backend.clone();
                let private = view.state.apply_prepared_reader(private);
                let reader = cx.new(|cx| {
                    ReaderView::new_as(backend, target.library, book, settings, private, cx)
                });
                view.show_reader(reader, cx);
            },
        );
    }
}

/// A row of the book list: `item` at the full width of the list, and the gap of 2 px
/// under it. The gap takes no hover and no click.
pub(crate) fn list_row(item: Stateful<Div>) -> AnyElement {
    div()
        .w_full()
        .pb(px(2.))
        .child(item.w_full())
        .into_any_element()
}

/// A book in the list (`.bk`): its cover or icon, its title, and a line under it. The book
/// that shows is on `accent-wash`, its title 600 in `accent-ink`. For a screen reader the
/// row is a toggle button that is pressed while its book shows: the fill alone does not say
/// which book Copy all and Export cover.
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
                // The rows of the list have one height (`uniform_list`): a line longer
                // than the row (a translation) ends with "…".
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
