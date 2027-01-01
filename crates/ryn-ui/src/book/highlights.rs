use ryn_view::failure::already_said;
use std::borrow::Cow;

use ryn_api::{ExportFormat, HighlightColor};
use ryn_view::book::{BookTarget, deleted_highlight_text};
use ryn_view::notebook as view;
use ryn_view::reader::source::{DeletedHighlight, UndoHighlight};

use crate::notebook::screen::TEXT_MAX;
use crate::reader::DRAG_DISTANCE;
use crate::window::prelude::*;

type ChapterRows<'a> = (
    Option<String>,
    Vec<(usize, Cow<'a, Annotation>, &'a DialogItem)>,
);

#[derive(Debug, Clone, Copy)]
struct RowPlace {
    drawn: (usize, usize),
    in_list: (usize, usize),
}

pub(crate) const NOTE_EDITOR_HEIGHT: f32 = 76.;

impl LibraryWindow {
    pub(crate) fn render_highlights(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let notebook = self.state.screen == Screen::Notebook;
        let (Some(dialog), Some(shown)) = (&self.annotations, self.state.shown_highlights()) else {
            return ui::sm(t)
                .when(!notebook, |d| d.mt(px(18.)))
                .child(ryn_text::text!("book-highlights-loading"))
                .into_any_element();
        };
        let book = shown.book;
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
        let sections = ryn_view::book::highlight_sections(
            &shown.annotations,
            notebook.then_some((&self.state.notebook.search, book)),
            &self.state.notebook,
        );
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
                    sections.color == colour,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.state.notebook.color = colour;
                    this.desk.hovered_highlight = None;
                    cx.notify();
                })),
            );
        }
        if !notebook {
            let export_open = self.desk.menu == Some(Menu::NotebookExport);
            let count = shown.annotations.len();
            let export_menu = export_open.then(|| self.highlights_export_menu(t, book, count, cx));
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
        let pages = self.state.highlight_pages(book);
        let total = sections.total();
        // The rows of each chapter are a list of their own: Orca counts the place of a row from the
        // nodes of its parent. With the chips and the titles in it, the only highlight is "34 of
        // 34".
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

    pub(crate) fn highlight_beside(&self, index: usize) -> Option<String> {
        let order = self.highlight_order();
        let at = order.iter().position(|i| *i == index)?;
        let beside = order
            .get(at + 1)
            .or_else(|| at.checked_sub(1).and_then(|before| order.get(before)))?;
        let shown = self.state.shown_highlights()?;
        Some(shown.annotations.get(*beside)?.id.clone())
    }

    pub(crate) fn highlight_order(&self) -> Vec<usize> {
        let Some(shown) = self.state.shown_highlights() else {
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

    fn highlight_row_focused(&self, index: usize, window: &Window) -> bool {
        self.annotations
            .as_ref()
            .and_then(|dialog| dialog.items.get(index))
            .is_some_and(|item| item.row.is_focused(window))
    }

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

    fn highlight_menu_key(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.highlight_row_focused(index, window) {
            window.focus_next();
            cx.notify();
        }
    }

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
            // At rest the actions are clear and out of the flow, so Shift-Tab from the next row
            // reaches them.
            // They must not cover the page link of the Notebook: a screen reader presses a control
            // as a click at its middle, and the click goes to each control under it. The press
            // "Show in book" would also delete the highlight.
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
                    note_box(t, note.clone())
                        .id(("edit-note", index))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                            let selected = note.read(cx).selected_text().is_some();
                            if !(selected && dragged(event)) {
                                this.edit_annotation(index, window, cx)
                            }
                        }))
                })),
        };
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

    pub(crate) fn export_book_highlights(
        &mut self,
        book: BookId,
        format: ExportFormat,
        cx: &mut Context<Self>,
    ) {
        self.desk.menu = None;
        let Some(request) = self.state.export_request(book, format) else {
            cx.notify();
            return;
        };
        self.export_highlights_with(request, cx);
    }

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

    pub fn set_highlight_colour(
        &mut self,
        index: usize,
        colour: HighlightColor,
        cx: &mut Context<Self>,
    ) {
        self.desk.menu = None;
        cx.notify();
        let Some(target) = self.state.highlight_target() else {
            return;
        };
        let picked = crate::shared::picked_colours(cx);
        let edit = self
            .state
            .book
            .highlights
            .as_ref()
            .and_then(|shown| shown.annotations.get(index))
            .and_then(|annotation| {
                let last = picked.last(&target, &annotation.id);
                ryn_view::book::highlights::colour_edit(annotation, last, colour)
            });
        let Some(edit) = edit else {
            return;
        };
        let said = ryn_view::book::highlights::colour_saved(colour);
        let stores = open_stores(cx);
        let step = Step::quiet(
            "highlight-colour",
            self.state.place_of(&target.library),
            (target.book, &edit.id),
        );
        let store = ryn_view::book::actions::begin_highlight_edit(&stores, &picked, target, edit);
        self.store_before_quit(step, already_said, cx, store, move |view, _, cx| {
            view.say_in_highlights(said, cx);
            view.reload_annotations(cx)
        });
    }

    fn note_editor(
        &self,
        t: &Theme,
        index: usize,
        editor: &Entity<TextInput>,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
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

    pub fn open_in_notebook(&mut self, book: BookId, window: &mut Window, cx: &mut Context<Self>) {
        self.state.open_in_notebook(book);
        self.notebook
            .search
            .update(cx, |input, cx| input.set_text("", cx));
        self.go(Screen::Notebook, cx);
        self.select_notebook_book(book, cx);
        window.focus(&self.notebook.tabs);
    }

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

    pub fn undo_delete(&mut self, cx: &mut Context<Self>) {
        let Some(undo) = self.state.undos.take_delete() else {
            return;
        };
        self.drop_message_for_undo(cx);
        let store = ryn_view::book::actions::begin_undo_delete(&open_stores(cx), undo.clone());
        self.store_result_before_quit(
            Step::of(
                ryn_text::text!("book-restoring-highlight"),
                self.state.place_of(&undo.target.library),
                (undo.target.book, &undo.annotation.id),
            ),
            cx,
            store,
            move |view, result, cx| match result {
                Ok(()) => {
                    view.highlights_changed(&undo.target, cx);
                    view.show_waiting_undo(cx);
                }
                Err(error) => view.show_undo(undo.into(), Some(error.message), cx),
            },
        );
    }

    /// An earlier load can hold the old highlights. The book list of the Notebook loads too: a book
    /// whose last highlight was deleted left it, and then the Notebook never loads its highlights.
    pub(crate) fn highlights_changed(&mut self, target: &BookTarget, cx: &mut Context<Self>) {
        if self.library().as_ref() != Some(&target.library) {
            return;
        }
        let book = target.book;
        if self.highlight_book() == Some(book) {
            self.reload_annotations(cx);
        } else {
            if self.state.notebook.book == Some(book) {
                self.show_notebook_book(book, cx);
            }
            if self.state.book.is_selected(book) {
                self.load_detail(book, cx);
            }
        }
        if self.state.screen == Screen::Notebook {
            self.load_notebook_books(cx);
        }
    }

    pub(crate) fn highlight_stored_after_close(
        &mut self,
        target: &BookTarget,
        cx: &mut Context<Self>,
    ) {
        self.highlights_changed(target, cx);
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, cx| {
                reader.highlight_stored_after_close(target, cx)
            });
        }
    }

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
                self.state.undos.keep(undo.delete, error);
            }
        }
        if let Some(notice) = newest
            && let Some(undo) = notice.undo
        {
            if notice.error || notice.after_error {
                self.show_undo(undo.delete.into(), notice.error.then_some(notice.text), cx);
            } else {
                self.annotation_deleted(undo.delete.target, undo.delete.annotation, cx);
            }
        }
    }

    pub(crate) fn delete_ended_after_close(
        &mut self,
        deleted: &Result<Box<DeletedHighlight>, String>,
        cx: &mut Context<Self>,
    ) {
        let (target, undo) = match deleted {
            Ok(deleted) => (&deleted.target, deleted.undo.clone()),
            Err(error) => return self.say(error.clone(), true, cx),
        };
        self.highlights_changed(target, cx);
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, cx| reader.delete_ended(deleted.clone(), cx));
            return;
        }
        match undo {
            Some(undo) if self.comic.is_none() => {
                self.annotation_deleted(undo.target, undo.annotation, cx)
            }
            undo => {
                let deleted = undo.as_ref().map(|undo| &undo.annotation);
                self.say(deleted_highlight_text(deleted).to_owned(), false, cx);
                if let Some(undo) = undo {
                    self.state.undos.keep(undo, None);
                }
            }
        }
    }

    /// A comic has no Undo in its toast: it says the error, and the window offers the Undo when the
    /// comic closes.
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
            self.highlights_changed(&undo.delete.target, cx);
            return;
        };
        if let Some(comic) = &self.comic {
            comic.update(cx, |comic, cx| {
                comic.state.notices.show_failure_of_window(error);
                cx.notify();
            });
        }
        self.show_undo(undo.delete.into(), Some(error.to_owned()), cx);
    }

    pub(crate) fn delete_toast_undo(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        undo_button(t).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            cx.stop_propagation();
            this.leave_toast(None, window, cx);
            this.undo_delete(cx)
        }))
    }
}

pub(crate) fn undo_button(t: &Theme) -> Stateful<Div> {
    ui::small_button("undo-delete", Kind::Normal, ryn_text::text!("book-undo"))
        .build(t)
        .debug_selector(|| "undo-delete".into())
}

fn dragged(event: &ClickEvent) -> bool {
    match event {
        ClickEvent::Mouse(mouse) => {
            (mouse.up.position - mouse.down.position).magnitude() >= f64::from(DRAG_DISTANCE)
        }
        ClickEvent::Keyboard(_) => false,
    }
}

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

fn quote(t: &Theme, item: &DialogItem) -> Div {
    div()
        .max_w(px(TEXT_MAX))
        .font_family(t.text.reader.family)
        .text_size(px(17.))
        .line_height(px(29.))
        .text_color(c(t.colors.reader_ink))
        .child(item.quote.clone())
}

/// A block with the icon in its left padding: a multi-line `TextInput` in a flex row can get no
/// width, and then wraps at every letter.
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
        // Each text is in a block that fills the card: see `note_box`.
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
