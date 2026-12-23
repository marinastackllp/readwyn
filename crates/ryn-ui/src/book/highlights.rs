//! The highlights of one book, by chapter (`.hlx`), in the Notebook and in the Highlights
//! tab of the book screen (`BookHighlights.dc.html`): the colour chips, then each chapter
//! title and its highlights. A highlight is a colour dot and its page, the text marked in
//! its colour in the reader face, and its note on `well` under it. Under the pointer, a
//! highlight is a filled card with its actions in the line of its dot. "Show context"
//! shows the text around the highlight in a card (`NotebookContext.dc.html`); "Add note"
//! and a click on the note edit the note in place (`NotebookEdit.dc.html`). The
//! highlights that this copy of the book does not have come last, under "Not found in
//! this copy".

use std::borrow::Cow;

use ryn_api::{ExportFormat, HighlightColor};
use ryn_view::notebook as view;
use ryn_view::reader::source::{Notice, UndoHighlight};

use crate::notebook::screen::TEXT_MAX;
use crate::window::prelude::*;

/// The highlight rows of one chapter: the title of the chapter, and for each row its index,
/// its highlight, and its item of the dialog.
type ChapterRows<'a> = (
    Option<String>,
    Vec<(usize, Cow<'a, Annotation>, &'a DialogItem)>,
);

/// The place of the row of a highlight: in the whole list, and in the list of its chapter
/// (`rows_list`), each from 1 with its count.
#[derive(Debug, Clone, Copy)]
struct RowPlace {
    drawn: (usize, usize),
    in_list: (usize, usize),
}

/// The height of the note editor (`.inp.area` of `NotebookEdit.dc.html`: `min-height:
/// 76px`), with its edge.
pub(crate) const NOTE_EDITOR_HEIGHT: f32 = 76.;

impl LibraryWindow {
    pub(crate) fn render_highlights(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let notebook = self.state.screen == Screen::Notebook;
        // On the book screen, the tab starts 18 px under the tabs: the colour chips, or
        // the line of a tab without them (`BookHighlights.dc.html`).
        let (Some(dialog), Some(shown)) = (&self.annotations, &self.state.book.highlights) else {
            return ui::sm(t)
                .when(!notebook, |d| d.mt(px(18.)))
                .child(ryn_text::text!("book-highlights-loading"))
                .into_any_element();
        };
        let book = shown.book;
        // After a save, a live status says it: the editor itself is gone.
        let said = dialog.said.clone().map(|(turn, said)| {
            div()
                .id(("highlights-said", turn))
                .absolute()
                .size_0()
                .a11y(
                    gpui::A11y::new(gpui::Role::Status)
                        .label(said)
                        .live(gpui::Live::Polite),
                )
        });
        let mut list = div()
            .id("annotations-list")
            .debug_selector(|| "annotations-list".into())
            .key_context(DIALOG_CONTEXT)
            .track_focus(&dialog.focus)
            .on_action(cx.listener(|this, _: &CloseDialog, window, cx| {
                if this.state.screen == Screen::Book {
                    this.close_annotations(window, cx)
                }
            }))
            .flex()
            .flex_col()
            .children(said);
        if dialog.items.is_empty() {
            return list
                .when(!notebook, |d| d.mt(px(18.)))
                .child(ui::sm(t).child(ryn_text::text!("book-no-highlights")))
                .into_any_element();
        }
        // The search narrows the list; the chips count what the search leaves.
        let sections = ryn_view::book::highlight_sections(
            &shown.annotations,
            notebook.then_some((&self.state.notebook.search, book)),
            &self.state.notebook,
        );
        let chosen = self.state.notebook.color;
        let mut chips = div()
            .debug_selector(|| "highlight-chips".into())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .mt(px(18.));
        for (colour, label) in view::colour_chips(&sections.searched) {
            chips = chips.child(
                ui::round_chip(
                    t,
                    ("colour", colour.map_or(9, |c| c as usize)),
                    &label,
                    colour.map(|c| t.colors.swatch(c)),
                    chosen == colour,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.state.notebook.color = colour;
                    this.desk.hovered_highlight = None;
                    cx.notify();
                })),
            );
        }
        if !notebook {
            // Export saves the highlights of the book as the Export of the Notebook does
            // (`BookHighlightsExport.dc.html`). Its menu names the count and the file of
            // each format.
            let export_open = self.desk.menu == Some(Menu::NotebookExport);
            let count = shown.annotations.len();
            let export_menu = export_open.then(|| self.highlights_export_menu(t, book, count, cx));
            // The button says its count, as its menu does ("Export 14 highlights"), and
            // whether its menu is open.
            let label = ryn_text::text!("notebook-export");
            let export = ui::small_button("highlights-export-button", Kind::Normal, label)
                .caret()
                .pressed(export_open)
                .menu_open(export_open)
                .build(t)
                .a11y(
                    gpui::A11y::labeled(
                        gpui::Role::Button,
                        ryn_view::book::highlights::export_heading(count),
                    )
                    .expanded(export_open),
                )
                .debug_selector(|| "highlights-export-button".into())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.toggle_menu(Menu::NotebookExport, cx)
                }));
            chips = chips
                .child(div().flex_1())
                .child(
                    ui::small_button(
                        "copy-all-annotations",
                        Kind::Normal,
                        ryn_text::text!("book-copy-all"),
                    )
                    .build(t)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.copy_all_annotations(cx)),
                    ),
                )
                .child(self.anchor(export, export_menu, 34., false))
                .child(
                    ui::small_button(
                        "open-in-notebook",
                        Kind::Normal,
                        ryn_text::text!("book-open-in-notebook"),
                    )
                    .build(t)
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, window, cx| {
                            this.open_in_notebook(book, window, cx)
                        },
                    )),
                );
        }
        list = list.child(chips);
        // The page of a highlight is the page that the reader showed it on, while the
        // reader knows it, also from an earlier session; else the estimate of the core.
        let pages = self.state.library.current.as_ref().and_then(|library| {
            let target = ryn_view::book::BookTarget {
                library: library.clone(),
                book,
            };
            ryn_view::book::highlights::book_layout_pages(
                library,
                book,
                self.state.book.page_starts_of(&target),
            )
        });
        let total = sections.total();
        // The rows of each chapter are a list of their own, under the title of the chapter:
        // Orca counts the place of a row from the nodes of its parent. If the rows share
        // their parent with the chips, the buttons, and the chapter titles, the only
        // highlight is "34 of 34" (`docs/ui/accessibility.md`, "The robots").
        let mut chapters: Vec<ChapterRows<'_>> = Vec::new();
        for placed in sections.placed {
            let index = placed.index;
            let (Some(annotation), Some(item)) =
                (shown.annotations.get(index), dialog.items.get(index))
            else {
                continue;
            };
            let annotation =
                ryn_view::book::highlights::with_reader_page(annotation, pages.as_ref());
            if placed.chapter.is_some() || chapters.is_empty() {
                chapters.push((placed.chapter, Vec::new()));
            }
            if let Some((_, rows)) = chapters.last_mut() {
                rows.push((index, annotation, item));
            }
        }
        let mut drawn = 0;
        for (title, rows) in chapters {
            if let (Some(title), Some((index, _, _))) = (title, rows.first()) {
                let index = *index;
                list = list.child(
                    chapter(t, &title).debug_selector(move || format!("chapter-label {index}")),
                );
            }
            let count = rows.len();
            let mut items = rows_list();
            for (at, (index, annotation, item)) in rows.into_iter().enumerate() {
                drawn += 1;
                items = items.child(self.render_highlight(
                    t,
                    index,
                    &annotation,
                    item,
                    notebook,
                    RowPlace {
                        drawn: (drawn, total),
                        in_list: (at + 1, count),
                    },
                    cx,
                ));
            }
            list = list.child(items);
        }
        let unplaced: Vec<(usize, &Annotation, &DialogItem)> = sections
            .unplaced
            .into_iter()
            .filter_map(|index| {
                Some((
                    index,
                    shown.annotations.get(index)?,
                    dialog.items.get(index)?,
                ))
            })
            .collect();
        if let Some((_, first, _)) = unplaced.first() {
            list = list
                .child(
                    chapter(t, ryn_text::text!("book-not-in-copy"))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .h(px(20.))
                                .px(px(8.))
                                .rounded(px(10.))
                                .bg(c(t.colors.well))
                                .border_1()
                                .border_color(c(t.colors.line))
                                .text_size(px(11.))
                                .font_weight(FontWeight(500.))
                                .child(unplaced.len().to_string()),
                        ),
                )
                .child(
                    ui::sm(t)
                        .max_w(px(TEXT_MAX))
                        .mb(px(4.))
                        .child(view::unplaced_text(&first.source)),
                );
            let count = unplaced.len();
            let mut items = rows_list();
            for (at, (index, annotation, item)) in unplaced.into_iter().enumerate() {
                drawn += 1;
                items = items.child(self.render_highlight(
                    t,
                    index,
                    annotation,
                    item,
                    notebook,
                    RowPlace {
                        drawn: (drawn, total),
                        in_list: (at + 1, count),
                    },
                    cx,
                ));
            }
            list = list.child(items);
        }
        list.into_any_element()
    }

    /// The id of the highlight that shows after highlight `index` in the list, else of the
    /// one before it: the focus goes there once `index` is deleted.
    pub(crate) fn highlight_beside(&self, index: usize) -> Option<String> {
        let order = self.highlight_order();
        let at = order.iter().position(|i| *i == index)?;
        let beside = order
            .get(at + 1)
            .or_else(|| at.checked_sub(1).and_then(|before| order.get(before)))?;
        let shown = self.state.book.highlights.as_ref()?;
        Some(shown.annotations.get(*beside)?.id.clone())
    }

    /// The indexes of the highlights in the order of the list that shows: the placed
    /// highlights by chapter, then those that this copy does not have.
    pub(crate) fn highlight_order(&self) -> Vec<usize> {
        let Some(shown) = self.state.book.highlights.as_ref() else {
            return Vec::new();
        };
        let notebook = self.state.screen == Screen::Notebook;
        let sections = ryn_view::book::highlight_sections(
            &shown.annotations,
            notebook.then_some((&self.state.notebook.search, shown.book)),
            &self.state.notebook,
        );
        sections
            .placed
            .iter()
            .map(|placed| placed.index)
            .chain(sections.unplaced.iter().copied())
            .collect()
    }

    /// True if the row of the highlight `index` itself has the focus, not one of its
    /// actions or its note editor.
    fn highlight_row_focused(&self, index: usize, window: &Window) -> bool {
        self.annotations
            .as_ref()
            .and_then(|dialog| dialog.items.get(index))
            .is_some_and(|item| item.row.is_focused(window))
    }

    /// A key on the row of the highlight `index`. ↓ and ↑ move to the next and the
    /// previous highlight of the list, so a reader does not tab through the actions of
    /// each one. Return gives the focus to the first action of the highlight.
    fn highlight_row_key(
        &mut self,
        index: usize,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.highlight_row_focused(index, window) || event.keystroke.modifiers.modified() {
            return;
        }
        match event.keystroke.key.as_str() {
            "down" => self.focus_highlight_step(index, 1, window, cx),
            "up" => self.focus_highlight_step(index, -1, window, cx),
            "enter" => window.focus_next(),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// The key of a context menu (Menu, Shift-F10) on a highlight. On the row, the focus
    /// goes to the first action of the highlight; in an action, the key does nothing. The
    /// key does not open the menu of the book, which has no action of the highlight
    /// (`docs/ui/accessibility.md`, "The robots").
    fn highlight_menu_key(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.highlight_row_focused(index, window) {
            window.focus_next();
            cx.notify();
        }
    }

    /// Gives the focus to the row `step` places from the highlight `index` in the list. At
    /// the start and the end of the list, the focus stays.
    fn focus_highlight_step(
        &mut self,
        index: usize,
        step: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let order = self.highlight_order();
        let target = order
            .iter()
            .position(|i| *i == index)
            .and_then(|at| at.checked_add_signed(step))
            .and_then(|at| order.get(at));
        let row = target
            .and_then(|to| self.annotations.as_ref()?.items.get(*to))
            .map(|item| item.row.clone());
        if let Some(row) = row {
            window.focus(&row);
            cx.notify();
        }
    }

    /// One highlight (`.hlx`): the line of its dot, then its text and note, its context
    /// card, or its note editor. `place` is its place in the whole list and in the list of
    /// its chapter.
    #[allow(clippy::too_many_arguments)]
    fn render_highlight(
        &self,
        t: &Theme,
        index: usize,
        annotation: &Annotation,
        item: &DialogItem,
        notebook: bool,
        place: RowPlace,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (drawn, total) = place.drawn;
        let last = drawn == total;
        let editing = item.editing.is_some();
        let context_open = item.context.is_some();
        let hovered = (self.desk.hovered_highlight == Some(index)
            || self.desk.focused_highlight == Some(index))
            && !editing
            && !context_open;
        let unplaced = annotation.is_unplaced();
        let colors = &t.colors;
        let page = annotation.page.as_ref().map(ryn_api::PageNumber::label);
        let mut meta = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .min_h(px(28.))
            .child(
                div()
                    .flex_none()
                    .size(px(9.))
                    .rounded_full()
                    .bg(c(colors.swatch(annotation.color))),
            );
        // The row says its page in words (`view::spoken_page`): a screen reader read the
        // drawn "~p. 1" as signs, so the drawn page is hidden from it.
        if !notebook && let Some(page) = &page {
            meta = meta.child(ui::sm(t).tnum().a11y_hidden().child(page.clone()));
        }
        let label = if editing {
            Some((
                ryn_text::text!("book-editing-note").to_owned(),
                FontWeight(600.),
                colors.ink,
            ))
        } else if context_open {
            Some((
                ryn_text::text!("book-in-context").to_owned(),
                FontWeight(400.),
                colors.ink_2,
            ))
        } else if unplaced {
            Some((
                ryn_view::book::highlights::unplaced_label(&annotation.source),
                FontWeight(400.),
                colors.ink_2,
            ))
        } else {
            None
        };
        if let Some((text, weight, ink)) = label {
            meta = meta.child(ui::sm(t).font_weight(weight).text_color(c(ink)).child(text));
        }
        let space = div().flex_1();
        let actions = hovered || context_open;
        if actions {
            meta = meta
                .child(space)
                .children(self.highlight_actions(t, index, annotation, item, cx));
        } else if !editing {
            // At rest the actions are clear and out of the flow of the line, so the row
            // draws as without them, but Shift-Tab from the row after reaches them, as
            // Tab does from the row. The focus in them shows them. They end at the right
            // of the space, before the page link of the Notebook: a click goes to each
            // control under it, and a screen reader presses a control as a click at its
            // middle. Over the page link, the press "Show in book" also deleted the
            // highlight.
            let mut space = space.relative();
            space.style().align_self = Some(gpui::AlignItems::Stretch);
            meta = meta.child(
                space.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .opacity(0.)
                        .children(self.highlight_actions(t, index, annotation, item, cx)),
                ),
            );
        } else {
            meta = meta.child(space);
        }
        // In the Notebook, the page of a highlight that the book shows is a link to it at
        // all times, with the tooltip "Show in book" (`Notebook.dc.html`): the actions
        // show only under the pointer or the focus.
        let in_book = self.highlight_book().filter(|_| annotation.shows_in_book());
        if notebook && let Some(page) = page {
            meta = match in_book {
                Some(book) => {
                    let at = annotation.clone();
                    meta.child(
                        ui::small_button(("page-in-book", index), Kind::Link, &page)
                            .tooltip(ryn_text::text!("book-show-in-book"))
                            .build(t)
                            .tnum()
                            .debug_selector(move || format!("page-in-book {index}"))
                            .flex_none()
                            .when(actions, |d| d.ml(px(6.)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.open_book_at(book, Some(at.clone()), cx)
                            })),
                    )
                }
                // The row says its page to a screen reader.
                None => meta.child(
                    ui::sm(t)
                        .tnum()
                        .a11y_hidden()
                        .when(actions, |d| d.ml(px(6.)))
                        .whitespace_nowrap()
                        .child(page),
                ),
            };
        }
        // Tab reaches the row: its actions show while the focus is in it, as under the
        // pointer. A screen reader hears the text, then the colour, the page, and the note,
        // and the place of the highlight in the list. The focus comes back to the row after
        // its note editor closes (`DialogItem::row`). ↓ and ↑ move between the rows;
        // Return and the key of a context menu go to the actions (`highlight_row_key`).
        // The first row of the list also says these keys. The row gives its place in the
        // list of its chapter, as Orca counts it.
        let (at, count) = place.in_list;
        let mut row = div()
            .id(("highlight", index))
            .track_focus(&item.row)
            .a11y(
                gpui::A11y::labeled(gpui::Role::ListItem, annotation.text.clone())
                    .description(if notebook {
                        ryn_view::book::highlights::row_description(annotation, drawn, total)
                    } else {
                        ryn_view::book::highlights::book_row_description(annotation, drawn, total)
                    })
                    .position(at, count),
            )
            .on_focus_within(cx.listener(move |this, focused: &bool, _, cx| {
                this.focus_highlight_row(index, *focused, cx)
            }))
            .on_key_down(
                cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                    this.highlight_row_key(index, event, window, cx)
                }),
            )
            .on_action(
                cx.listener(move |this, _: &crate::menus::BookMenu, window, cx| {
                    this.highlight_menu_key(index, window, cx)
                }),
            )
            .debug_selector(move || format!("highlight {index}"))
            .flex()
            .flex_col()
            .gap(px(10.))
            .py(px(16.))
            .child(meta);
        row = match (&item.editing, &item.context) {
            (Some(editor), _) => row
                .child(quote(t, item).debug_selector(move || format!("quote {index}")))
                .child(self.note_editor(t, index, &editor.input, cx)),
            (None, Some(context)) => row.child(context_card(t, item, context)),
            (None, None) => row
                .child(quote(t, item).debug_selector(move || format!("quote {index}")))
                .children(item.note.clone().map(|note| {
                    note_box(t, note)
                        .id(("edit-note", index))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            this.edit_annotation(index, window, cx)
                        }))
                })),
        };
        // At rest, a hairline over the highlight (and under the last one). Under the
        // pointer, a filled card that reaches 16 px past the column (`.hlx.hv`).
        let row = if hovered {
            row.mx(px(-16.))
                .px(px(16.))
                .rounded(px(10.))
                .border_t_1()
                .border_color(gpui::transparent_black())
                .bg(c(colors.hover))
        } else {
            row.border_t_1()
                .border_color(c(colors.line))
                .when(last, |d| d.border_b_1())
        };
        row.on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
            this.hover_highlight_row(index, *hovered, cx)
        }))
    }

    /// The keyboard focus goes into the row `index` (`on`) or leaves it.
    fn focus_highlight_row(&mut self, index: usize, on: bool, cx: &mut Context<Self>) {
        let now = if on {
            Some(index)
        } else if self.desk.focused_highlight == Some(index) {
            None
        } else {
            self.desk.focused_highlight
        };
        if now != self.desk.focused_highlight {
            self.desk.focused_highlight = now;
            cx.notify();
        }
    }

    /// The pointer goes into the row `index` (`on`) or leaves it.
    fn hover_highlight_row(&mut self, index: usize, on: bool, cx: &mut Context<Self>) {
        let now = if on {
            Some(index)
        } else if self.desk.hovered_highlight == Some(index) {
            None
        } else {
            self.desk.hovered_highlight
        };
        if now != self.desk.hovered_highlight {
            self.desk.hovered_highlight = now;
            cx.notify();
        }
    }

    fn highlight_actions(
        &self,
        t: &Theme,
        index: usize,
        annotation: &Annotation,
        item: &DialogItem,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        // Each action names its highlight for a screen reader: "Copy: “The log book lay
        // open on…”". The label shows only "Copy".
        let named = |action: &str| {
            gpui::A11y::labeled(
                gpui::Role::Button,
                view::highlight_action_name(action, &annotation.text),
            )
        };
        let copy = ryn_api::notebook::annotation_copy_text(annotation);
        let copy = ui::small_button(
            ("copy-annotation", index),
            Kind::Normal,
            ryn_text::text!("book-copy"),
        )
        .build(t)
        .a11y(named(ryn_text::text!("book-copy")))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.copy_text(copy.clone(), cx)));
        if item.context.is_some() {
            return vec![
                ui::small_button(
                    ("toggle-context", index),
                    Kind::Normal,
                    ryn_text::text!("book-hide-context"),
                )
                .build(t)
                .a11y(named(ryn_text::text!("book-hide-context")))
                .on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_context(index, cx)),
                )
                .into_any_element(),
                copy.into_any_element(),
            ];
        }
        let note_label = if annotation.note.is_some() {
            ryn_text::text!("book-edit-note")
        } else {
            ryn_text::text!("book-add-note")
        };
        let mut acts = vec![
            copy.into_any_element(),
            ui::small_button(("edit-annotation", index), Kind::Normal, note_label)
                .build(t)
                .a11y(named(note_label))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.edit_annotation(index, window, cx)
                }))
                .into_any_element(),
        ];
        // On the page of a book, the colour of a highlight changes in its row
        // (`BookHighlightsColour.dc.html`), not only in the reader. The button says the
        // colour, and its menu opens on it.
        if self.state.screen != Screen::Notebook {
            let open = self.desk.menu == Some(Menu::HighlightColour(index));
            let label = ryn_view::book::highlights::colour_label(annotation.color);
            let button = ui::small_button(("highlight-colour", index), Kind::Normal, &label)
                .caret()
                .pressed(open)
                .menu_open(open)
                .build(t)
                .a11y(named(label.as_str()).expanded(open))
                .debug_selector(move || format!("highlight-colour {index}"))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.toggle_menu(Menu::HighlightColour(index), cx)
                }));
            let menu = open.then(|| self.highlight_colour_menu(t, index, annotation.color, cx));
            acts.push(self.anchor(button, menu, 34., false).into_any_element());
        }
        if annotation.context.is_some() {
            acts.push(
                ui::small_button(
                    ("toggle-context", index),
                    Kind::Normal,
                    ryn_text::text!("book-show-context"),
                )
                .build(t)
                .a11y(named(ryn_text::text!("book-show-context")))
                .on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_context(index, cx)),
                )
                .into_any_element(),
            );
        }
        if annotation.shows_in_book()
            && let Some(book) = self.highlight_book()
        {
            let at = annotation.clone();
            acts.push(
                ui::small_button(
                    ("show-in-book", index),
                    Kind::Normal,
                    ryn_text::text!("book-show-in-book"),
                )
                .build(t)
                .a11y(named(ryn_text::text!("book-show-in-book")))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.open_book_at(book, Some(at.clone()), cx)
                }))
                .into_any_element(),
            );
        }
        acts.push(
            ui::button(("delete-annotation", index), Kind::Normal)
                .size(Size::Small)
                .icon(Icon::Trash)
                .icon_px(14.)
                .tooltip(ryn_text::text!("book-delete-highlight"))
                .build(t)
                // A highlight with a note says that the note goes too.
                .a11y(named(if annotation.note.is_some() {
                    ryn_text::text!("book-delete-highlight-and-note")
                } else {
                    ryn_text::text!("book-delete-highlight")
                }))
                .debug_selector(move || format!("delete-annotation {index}"))
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    if !ui::repeats(event) {
                        this.delete_annotation_in(index, window, cx)
                    }
                }))
                .into_any_element(),
        );
        acts
    }

    /// The Export menu of the Highlights tab (`BookHighlightsExport.dc.html`): its heading
    /// and name "Export 14 highlights", then each format with the name of its file.
    fn highlights_export_menu(
        &self,
        t: &Theme,
        book: BookId,
        count: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let heading = ryn_view::book::highlights::export_heading(count);
        let detail = self
            .state
            .book
            .detail
            .as_ref()
            .filter(|detail| detail.row.id == book);
        let mut menu = ui::menu(t, "highlights-export")
            .a11y(gpui::A11y::labeled(gpui::Role::Menu, heading.clone()))
            .debug_selector(|| "highlights-export-menu".into())
            .min_w(px(260.))
            .child(ui::menu_heading(t, &heading));
        for (at, format) in ExportFormat::ALL.into_iter().enumerate() {
            let mut item = ui::menu_action(
                ("highlights-export-format", at),
                Icon::File,
                ryn_view::book::highlights::export_item(format),
            );
            if let Some(detail) = detail {
                item =
                    item.second_line(ryn_view::book::highlights::export_file_name(detail, format));
            }
            menu = menu.child(item.build(t).on_click(cx.listener(
                move |this, _: &ClickEvent, _, cx| this.export_book_highlights(book, format, cx),
            )));
        }
        menu.into_any_element()
    }

    /// Exports every highlight of `book` in `format`, also while a colour chip narrows the
    /// list, as "Copy all" does: the Export of the Notebook.
    pub(crate) fn export_book_highlights(
        &mut self,
        book: BookId,
        format: ExportFormat,
        cx: &mut Context<Self>,
    ) {
        self.desk.menu = None;
        let Some(request) =
            ryn_view::book::highlights::export_request(self.library(), book, format)
        else {
            cx.notify();
            return;
        };
        self.export_highlights_with(request, cx);
    }

    /// The colour menu of the highlight `index` (`BookHighlightsColour.dc.html`): the four
    /// colours as radio items with their dot. It opens on `current`.
    fn highlight_colour_menu(
        &self,
        t: &Theme,
        index: usize,
        current: HighlightColor,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let heading = ryn_text::text!("notebook-colour-menu");
        let mut menu = ui::menu(t, ("highlight-colour-menu", index))
            .a11y(gpui::A11y::labeled(gpui::Role::Menu, heading))
            .debug_selector(move || format!("highlight-colour-menu {index}"))
            .w(px(200.))
            .child(ui::menu_heading(t, heading));
        for (at, colour) in HighlightColor::ALL.into_iter().enumerate() {
            let dot = div()
                .flex_none()
                .mx(px(4.))
                .size(px(8.))
                .rounded_full()
                .bg(c(t.colors.swatch(colour)));
            menu = menu.child(
                ui::menu_row_lines(
                    t,
                    ("highlight-colour-item", at),
                    dot,
                    colour.label(),
                    None,
                    colour == current,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_highlight_colour(index, colour, cx)
                })),
            );
        }
        menu.into_any_element()
    }

    /// Gives the highlight `index` the colour `colour`, and says it once it is stored ("The
    /// highlight is now Pink"). The menu closes, and the focus goes back to the colour
    /// button. The same colour stores nothing.
    pub fn set_highlight_colour(
        &mut self,
        index: usize,
        colour: HighlightColor,
        cx: &mut Context<Self>,
    ) {
        self.desk.menu = None;
        cx.notify();
        let edit = self
            .state
            .book
            .highlights
            .as_ref()
            .and_then(|shown| shown.annotations.get(index))
            .and_then(|annotation| ryn_view::book::highlights::colour_edit(annotation, colour));
        let (Some(edit), Some(target)) = (edit, self.state.highlight_target()) else {
            return;
        };
        let said = ryn_view::book::highlights::colour_saved(colour);
        self.call(
            None,
            cx,
            move |backend| ryn_view::book::actions::save_annotation(backend, &target, edit),
            move |view, (), cx| {
                view.say_in_highlights(said, cx);
                view.reload_annotations(cx)
            },
        );
    }

    /// The note editor in place (`.inp.area.focus`), then the hint, Cancel, and Save note.
    fn note_editor(
        &self,
        t: &Theme,
        index: usize,
        editor: &Entity<TextInput>,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            // Escape in the editor, or on Cancel or Save note, closes the editor without a
            // save, and the focus goes back to the row. On the book screen it does not
            // close the whole list.
            .on_action(cx.listener(move |this, _: &CloseDialog, window, cx| {
                this.cancel_annotation_edit(index, window, cx)
            }))
            .max_w(px(TEXT_MAX))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                // A block, not the flex row of `.inp`: see `note_box`.
                ui::inp(t, false, true)
                    .debug_selector(move || format!("note-editor {index}"))
                    .block()
                    .min_h(px(NOTE_EDITOR_HEIGHT))
                    .text_size(px(13.5))
                    .line_height(px(21.))
                    .child(editor.clone()),
            )
            .child(
                // The hint, then Cancel and Save note at the right (`NotebookEdit.dc.html`).
                // A long hint wraps beside the buttons, and the buttons stay together.
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(11.5))
                            .line_height(px(16.))
                            .text_color(c(t.colors.ink_2))
                            .child(ryn_text::text!(
                                "book-note-keys",
                                // Not UI text: a key that crate::keys::label words.
                                save = crate::keys::label_in_text("Return"),
                                new_line = crate::keys::label_in_text("⇧Return")
                            )),
                    )
                    .child(
                        ui::small_button(
                            ("cancel-annotation", index),
                            Kind::Normal,
                            ryn_text::text!("book-cancel"),
                        )
                        .build(t)
                        .flex_none()
                        .debug_selector(move || format!("cancel-annotation {index}"))
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, window, cx| {
                                this.cancel_annotation_edit(index, window, cx)
                            },
                        )),
                    )
                    .child(
                        ui::small_button(
                            ("save-annotation", index),
                            Kind::Primary,
                            ryn_text::text!("book-save-note"),
                        )
                        .build(t)
                        .flex_none()
                        .debug_selector(move || format!("save-annotation {index}"))
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, window, cx| {
                                this.save_annotation(index, window, cx)
                            },
                        )),
                    ),
            )
    }

    /// "Open in Notebook": the Notebook shows the highlights of `book`, and the focus goes
    /// to its view "Highlights". The button that had the focus is gone, and the focus fell
    /// to the window: Tab then started at the top of the sidebar.
    pub fn open_in_notebook(&mut self, book: BookId, window: &mut Window, cx: &mut Context<Self>) {
        self.state.open_in_notebook(book);
        self.go(Screen::Notebook, cx);
        self.select_notebook_book(book, cx);
        window.focus(&self.notebook.tabs);
    }

    /// "Open in Notebook" of the tab Highlights of the reader
    /// (`crate::reader::contents::OpenInNotebook`, `ReaderHighlights.dc.html`): the book
    /// closes, and the Notebook shows its highlights, with the focus on its view
    /// "Highlights", as "Open in Notebook" of the page of a book does.
    pub(crate) fn notebook_from_reader(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(reader) = self.reader.clone() else {
            return;
        };
        let Some(book) = reader
            .read(cx)
            .model
            .highlight_target()
            .map(|target| target.book)
        else {
            return;
        };
        reader.update(cx, |reader, cx| reader.close_book(cx));
        self.open_in_notebook(book, window, cx);
    }

    /// Undo of the toast after a delete: the highlight comes back as it was. If that fails,
    /// the toast says why and keeps Undo, as the toast of the reader does. An Undo that waits
    /// shows after the reply, so that the busy line does not hide its toast.
    pub fn undo_delete(&mut self, cx: &mut Context<Self>) {
        let Some(undo) = self.state.book.take_undo() else {
            return;
        };
        self.drop_message(cx);
        let restore = undo.clone();
        self.call_result(
            Some(ryn_text::text!("book-restoring-highlight")),
            cx,
            move |backend| {
                ryn_view::book::actions::undo_delete(backend, &restore.target, &restore.annotation)
            },
            move |view, result, cx| match result {
                Ok(()) => {
                    view.reload_annotations(cx);
                    view.show_waiting_undo(cx);
                }
                Err(error) => view.show_undo(undo, Some(error.message), cx),
            },
        );
    }

    /// The reader closed, or another reader took its place: the window offers each Undo that
    /// its toasts had, the newest first.
    pub(crate) fn take_reader_undos(
        &mut self,
        reader: &Entity<ReaderView>,
        cx: &mut Context<Self>,
    ) {
        let mut undos = reader.update(cx, |reader, _| reader.model.doc.notices.take_undos());
        let newest = undos.pop();
        for notice in undos {
            if let Some(undo) = notice.undo {
                let error = notice.error.then_some(notice.text);
                self.state.book.keep_undo(undo.delete, error);
            }
        }
        if let Some(notice) = newest
            && let Some(undo) = notice.undo
        {
            if notice.error || notice.after_error {
                self.show_undo(undo.delete, notice.error.then_some(notice.text), cx);
            } else {
                self.annotation_deleted(undo.delete.target, undo.delete.annotation, cx);
            }
        }
    }

    /// An Undo that the user pressed in a reader ended after that reader closed. If it failed,
    /// the reader that shows now offers it again, else the window. A comic has no Undo in its
    /// toast: it says the error, and the window offers the Undo when the comic closes.
    pub(crate) fn undo_ended_after_close(
        &mut self,
        undo: Box<UndoHighlight>,
        error: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, cx| {
                reader.undo_ended(undo.clone(), error.map(str::to_owned), cx)
            });
            if error.is_some() {
                return;
            }
        }
        let Some(error) = error else {
            self.reload_annotations(cx);
            return;
        };
        if let Some(comic) = &self.comic {
            comic.update(cx, |comic, cx| {
                comic.show_notice(Notice::failure(error), cx)
            });
        }
        self.show_undo(undo.delete, Some(error.to_owned()), cx);
    }

    /// The Undo of the toast after a delete (`.toast .btn`), while that toast shows.
    pub(crate) fn toast_undo(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        if !self.state.undo_offered(self.desk.message_seq) {
            return None;
        }
        Some(
            undo_button(t).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.undo_delete(cx)
            })),
        )
    }
}

/// The button Undo of the toast after a delete of a highlight: in the window
/// (`NotebookEdit.dc.html`) and in the reader (`ReaderHighlightDeleted.dc.html`).
pub(crate) fn undo_button(t: &Theme) -> Stateful<Div> {
    ui::small_button("undo-delete", Kind::Normal, ryn_text::text!("book-undo"))
        .build(t)
        .debug_selector(|| "undo-delete".into())
}

/// A chapter title (`.chap`): 12.5/17 600 in `ink-2`, 22 px over it and 6 px under it.
/// A long title wraps.
/// The list of the rows of the highlights of one chapter, for a screen reader: it holds
/// only the rows. It draws nothing of its own.
fn rows_list() -> Div {
    div()
        .flex()
        .flex_col()
        .a11y(gpui::A11y::new(gpui::Role::List))
}

fn chapter(t: &Theme, text: &str) -> Div {
    div()
        .pt(px(22.))
        .pb(px(6.))
        .text_size(px(12.5))
        .line_height(px(17.))
        .font_weight(FontWeight(600.))
        .text_color(c(t.colors.ink_2))
        .child(text.to_owned())
}

/// The highlighted text (`.quote`): Literata 17/29 in `reader-ink`, marked in its colour.
fn quote(t: &Theme, item: &DialogItem) -> Div {
    div()
        .max_w(px(TEXT_MAX))
        .font_family(t.text.reader.family)
        .text_size(px(17.))
        .line_height(px(29.))
        .text_color(c(t.colors.reader_ink))
        .child(item.quote.clone())
}

/// A note (`.note`): the note icon and the text, 10 px by 12 px in, on `well`. The box
/// is a block with the icon placed in its left padding: a text in a flex row can get no
/// width, and then wraps at every letter (`TextInput`).
fn note_box(t: &Theme, note: Entity<TextInput>) -> Div {
    div()
        .relative()
        .max_w(px(TEXT_MAX))
        .pl(px(12. + 14. + 10.))
        .pr(px(12.))
        .py(px(10.))
        .rounded(px(10.))
        .bg(c(t.colors.well))
        .font_family(t.text.body.family)
        .text_size(px(13.5))
        .line_height(px(20.))
        .text_color(c(t.colors.ink))
        .child(div().absolute().left(px(12.)).top(px(13.)).child(icon(
            Icon::Note,
            14.,
            c(t.colors.icon),
        )))
        .child(note)
}

/// The context card (`.ctx`): the text around the highlight in Literata 15.5/26 in
/// `ink-2`, the highlight marked in `reader-ink`, the note right under the highlight,
/// the rest of the context, and the footnotes under a hairline. The card replaces the
/// highlight and its note, so no text shows twice.
fn context_card(t: &Theme, item: &DialogItem, context: &ContextView) -> Div {
    let colors = &t.colors;
    let footnotes = (!context.footnotes.is_empty()).then(|| {
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .pt(px(10.))
            .border_t_1()
            .border_color(c(colors.line))
            .font_family(t.text.body.family)
            .text_size(px(12.5))
            .line_height(px(18.))
            .children(context.footnotes.iter().map(|note| {
                div().child(
                    gpui::StyledText::new(format!("{} {}", note.label, note.text)).with_highlights(
                        [(
                            0..note.label.len(),
                            gpui::HighlightStyle {
                                font_weight: Some(FontWeight(600.)),
                                ..Default::default()
                            },
                        )],
                    ),
                )
            }))
    });
    div()
        .debug_selector(|| "highlight-context".into())
        .max_w(px(TEXT_MAX))
        .px(px(18.))
        .py(px(16.))
        .rounded(px(12.))
        .border_1()
        .border_color(c(colors.line))
        .flex()
        .flex_col()
        .gap(px(12.))
        .font_family(t.text.reader.family)
        .text_size(px(15.5))
        .line_height(px(26.))
        .text_color(c(colors.ink_2))
        // Each paragraph is a block that fills the card: a multi-line `TextInput` as a flex
        // item can get no width and wrap at each letter (`docs/ui/gpui.md`, "Text in a flex
        // row").
        .child(
            div()
                .debug_selector(|| "highlight-context-lead".into())
                .w_full()
                .child(context.lead.clone()),
        )
        .children(item.note.clone().map(|note| note_box(t, note)))
        .children(context.rest.clone().map(|rest| div().w_full().child(rest)))
        .children(footnotes)
}
