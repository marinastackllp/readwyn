//! The Details tab of the book (`BookDetails.dc.html`): your reading, the files on this
//! computer and on the devices, the facts of the edition, and the identifiers and sources.

use ryn_text::text;
use ryn_view::book as view;

use crate::window::prelude::*;

impl LibraryWindow {
    /// The Details tab (`BookDetails.dc.html`): your reading, the files, the edition,
    /// and the identifiers and sources.
    ///
    /// With `device_action_under`, "Remove from device" of a copy on a
    /// device stands under the value of its row.
    pub(super) fn render_details(
        &mut self,
        t: &Theme,
        detail: &BookDetail,
        device_action_under: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let can_save = self.state.can_save();
        let mut d = div()
            .debug_selector(|| "book-details".into())
            .flex()
            .flex_col();
        if can_save {
            d = self.details_your_reading(d, t, detail, cx);
        }
        d = d.child(heading(t, text!("book-files"), !can_save));
        d = self.details_files(d, t, detail, device_action_under, cx);
        let facts = self.edition_facts(t, detail, cx);
        d = d
            .child(heading(t, text!("book-about-edition"), false))
            .child(edition_list(t, facts));
        d = d.child(heading(t, text!("book-identifiers"), false));
        d = details_identifiers(d, t, detail, cx);
        self.details_sources(d, t, detail, cx)
    }

    /// The section Your reading: the field of the progress with its button, the estimated
    /// page of the reading place (`ryn_view::book::page_of_line`, "~p. 196 of 880"), and the
    /// note of the progress.
    fn details_your_reading(
        &self,
        d: Div,
        t: &Theme,
        detail: &BookDetail,
        cx: &mut Context<Self>,
    ) -> Div {
        let page = view::page_of_line(detail);
        let progress = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                ui::inp(t, false, false)
                    .w(px(64.))
                    .h(px(30.))
                    .min_h(px(30.))
                    .child(div().flex_1().min_w_0().child(self.inputs.progress.clone())),
            )
            .child(div().text_color(c(t.colors.ink_2)).child("%"))
            .child(
                ui::small_button("save-progress", Kind::Normal, text!("book-set-progress"))
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_progress(cx))),
            )
            .when_some(page, |d, page| d.child(ui::sm(t).child(page)));
        let note = self.state.book_progress_note(detail);
        d.child(heading(t, text!("book-your-reading"), true))
            .child(ui::dl_row(t, text!("book-row-progress"), progress, None))
            .child(
                div()
                    .debug_selector(|| "book-progress-row".into())
                    .flex()
                    .gap(px(12.))
                    .pb(px(10.))
                    .border_b_1()
                    .border_color(c(t.colors.line))
                    .child(div().w(px(ui::DL_LABEL)).flex_none())
                    .child(ui::sm(t).flex_1().min_w_0().child(note)),
            )
    }

    /// The rows of the section Files: the files on this computer, the copies on the
    /// devices, and the note under them.
    fn details_files(
        &self,
        mut d: Div,
        t: &Theme,
        detail: &BookDetail,
        device_action_under: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let row = &detail.row;
        let can_save = self.state.can_save();
        let remote = self.state.server.connection.shows_another_mac();
        let files = view::file_lines(detail);
        let devices = self.state.book.device_files_of(row.id).to_vec();
        let first_device = files.len();
        let count = first_device + devices.len();
        let all_files = files.clone();
        for (index, file) in files.into_iter().enumerate() {
            let path = file.path.clone();
            let value = file_value(t, &file, 2);
            // The button names its file: otherwise the buttons of two files say the same
            // words one after the other (`docs/ui/accessibility.md`, "The robots").
            let spoken = view::file_show_spoken(&file, &all_files);
            let action = (!remote).then(|| {
                ui::button(("show-file", index), Kind::Normal)
                    .size(Size::Small)
                    .label(text!("book-file-show-in-finder"))
                    .build(t)
                    .a11y(gpui::A11y::labeled(gpui::Role::Button, spoken))
                    .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.reveal_path(&path)))
                    .into_any_element()
            });
            let line = ui::dl_row(t, file.label, value, action);
            d = d.child(if index + 1 == count { last(line) } else { line });
        }
        for (index, file) in devices.into_iter().enumerate() {
            let line = view::device_line(&file);
            let spoken = view::device_remove_spoken(&row.title, &file);
            let action = can_save.then(|| {
                ui::button(("remove-from-device", index), Kind::Danger)
                    .size(Size::Small)
                    .label(text!("book-remove-from-device"))
                    .build(t)
                    .a11y(gpui::A11y::labeled(gpui::Role::Button, spoken))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.ask_remove_from_device(file.clone(), false, window, cx)
                    }))
                    .into_any_element()
            });
            let row = if device_action_under {
                // Without room beside the value, the button stands under it.
                let value = div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(8.))
                    .child(
                        file_value(t, &line, 1)
                            .debug_selector(move || format!("book-device-value {index}")),
                    )
                    .children(action);
                ui::dl_row(t, line.label, value, None)
            } else {
                ui::dl_row(
                    t,
                    line.label,
                    file_value(t, &line, 1)
                        .debug_selector(move || format!("book-device-value {index}")),
                    action,
                )
            }
            .debug_selector(move || format!("book-device-row {index}"));
            d = d.child(if first_device + index + 1 == count {
                last(row)
            } else {
                row
            });
        }
        // "Show in Finder" shows the copy in the library folder, not the file that the
        // reader added.
        d.child(
            ui::sm(t)
                .debug_selector(|| "book-files-note".into())
                .mt(px(8.))
                .child(text!("book-files-note")),
        )
    }

    /// The rows of About this edition, in their order: the publisher, the date, the
    /// series, the language, the pages, the reading direction or the words, the genres,
    /// the tags, and the section in the 3D library.
    fn edition_facts(&self, t: &Theme, detail: &BookDetail, cx: &mut Context<Self>) -> Vec<Fact> {
        let admin = self.state.is_admin();
        let mut facts: Vec<Fact> = Vec::new();
        let mut fact = |label: &'static str, value: Div, spoken: String| {
            facts.push(Fact {
                label,
                value,
                spoken,
                action: None,
                selector: None,
            })
        };
        let publisher = view::or_not_set(detail.publisher.clone());
        let published = view::or_not_set(
            detail
                .pubdate
                .as_deref()
                .map(ryn_api::details::pubdate_text),
        );
        let label = text!("book-row-publisher");
        fact(
            label,
            div().child(publisher.clone()),
            view::fact_spoken(label, &publisher, None),
        );
        let label = text!("book-row-published");
        fact(
            label,
            div().child(published.clone()),
            view::fact_spoken(label, &published, None),
        );
        if let Some(series) = view::series_line(detail) {
            let label = text!("book-row-series");
            fact(
                label,
                div().child(series.clone()),
                view::fact_spoken(label, &series, None),
            );
        }
        let (language, language_note) = view::noted_or_not_set(view::language_line(detail));
        let label = text!("book-row-language");
        fact(
            label,
            noted(t, "book-language", language.clone(), language_note.clone()),
            view::fact_spoken(label, &language, language_note.as_deref()),
        );
        let (pages, pages_note) = view::noted_or_not_set(view::pages_line(detail));
        let label = text!("book-row-pages");
        fact(
            label,
            noted(t, "book-pages", pages.clone(), pages_note.clone()),
            // "~" is said as "tilde": the note says that the count is an estimate.
            view::fact_spoken(label, pages.trim_start_matches('~'), pages_note.as_deref()),
        );
        // A comic has no words: the reading direction takes the row of the word count.
        let direction = view::direction_line(detail);
        if let Some((direction, note)) = &direction {
            let label = text!("book-row-reading");
            fact(
                label,
                noted(t, "book-reading", direction.clone(), note.clone()),
                view::fact_spoken(label, direction, note.as_deref()),
            );
        }
        if direction.is_some() {
            if let Some(last) = facts.last_mut() {
                last.selector = Some("book-direction");
            }
        } else {
            let (words, words_note) = view::noted_or_not_set(view::words_line(detail));
            let label = text!("book-row-words");
            let spoken = view::fact_spoken(label, &words, words_note.as_deref());
            let count_again = admin.then(|| {
                ui::small_button("count-again", Kind::Normal, text!("book-count-again"))
                    .build(t)
                    .a11y(gpui::A11y::new(gpui::Role::Button).description(spoken.clone()))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.count_words(cx)))
                    .into_any_element()
            });
            facts.push(Fact {
                label,
                value: noted(t, "book-words", words, words_note),
                spoken,
                action: count_again,
                selector: None,
            });
        }
        facts.push(genres_fact(t, detail));
        let label = text!("book-row-tags");
        facts.push(Fact {
            label,
            value: tokens(t, &detail.tags),
            spoken: view::fact_spoken(label, &view::names_spoken(&detail.tags), None),
            action: None,
            selector: None,
        });
        facts.push(self.section_fact(t, detail, cx));
        facts
    }

    /// The row of the section in the 3D library. "Change…" opens the section menu of the
    /// edit details sheet, which needs the Admin level. It says what it changes and the
    /// section now: "Change…" alone said neither.
    fn section_fact(&self, t: &Theme, detail: &BookDetail, cx: &mut Context<Self>) -> Fact {
        let (section, section_note) = view::section_line(detail);
        let label = text!("book-row-section");
        let spoken = view::fact_spoken(label, &section, section_note.as_deref());
        let change = self.state.is_admin().then(|| {
            ui::small_button("section-change", Kind::Normal, text!("book-section-change"))
                .build(t)
                .a11y(
                    gpui::A11y::labeled(gpui::Role::Button, view::section_change_spoken())
                        .description(spoken.clone()),
                )
                .debug_selector(|| "book-section-change".into())
                .track_focus(&self.book.section_change_focus)
                .on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.change_section(window, cx)),
                )
                .into_any_element()
        });
        Fact {
            label,
            value: noted(t, "book-section", section, section_note),
            spoken,
            action: change,
            selector: Some("book-section-row"),
        }
    }

    /// The last rows: where the details came from, with "Fetch again", and since when the
    /// book is in the library.
    fn details_sources(
        &self,
        d: Div,
        t: &Theme,
        detail: &BookDetail,
        cx: &mut Context<Self>,
    ) -> Div {
        let (fetched, fetched_note) = view::fetched_line(detail);
        let fetch =
            self.state.is_admin().then(|| {
                ui::small_button("fetch-again", Kind::Normal, view::fetch_label(detail))
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.fetch_into_edit(window, cx)
                    }))
                    .into_any_element()
            });
        let (since, how) = view::origin_line(detail);
        d.child(ui::dl_row(
            t,
            text!("book-row-details-from"),
            noted(t, "book-fetched", fetched, fetched_note),
            fetch,
        ))
        .child(last(
            ui::dl_row(
                t,
                text!("book-row-in-library"),
                noted(t, "book-in-library", since, how),
                None,
            )
            .debug_selector(|| "book-details-end".into()),
        ))
    }
}

/// The heading of a section of the Details tab.
fn heading(t: &Theme, text: &str, first: bool) -> Div {
    ui::h3(t, text)
        .mt(px(if first { 24. } else { 28. }))
        .pb(px(6.))
}

/// A value and its note: "since 3 May 2026 · imported from calibre, book 12". If the
/// line has no room for both, the note wraps under the value. The separator dot
/// stays on the line of the value, so that no line starts with it (`docs/ui/text.md`,
/// "Line breaks"): "since 3 May 2026 ·" / "imported from calibre, book 12". Its
/// no-break space keeps the gap before the note. The dot is hidden from a screen
/// reader, which reads the value and the note.
fn noted(t: &Theme, id: &'static str, value: String, note: Option<String>) -> Div {
    let has_note = note.is_some();
    div()
        .tnum()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_y(px(4.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(
                    div()
                        .debug_selector(move || format!("{id}-value"))
                        .child(value),
                )
                .when(has_note, |d| {
                    // Not UI text: the separator dot of a line.
                    d.child(
                        ui::sm(t)
                            .debug_selector(move || format!("{id}-dot"))
                            .a11y_hidden()
                            .flex_none()
                            .child("·\u{a0}"),
                    )
                }),
        )
        .when_some(note, |d, note| {
            d.child(
                ui::sm(t)
                    .debug_selector(move || format!("{id}-note"))
                    .child(note),
            )
        })
}

/// The last row of a section: its line under it.
fn last(d: Div) -> Div {
    d.border_b_1()
}

/// The value of a row of a file: its format, its name, and its note.
fn file_value(t: &Theme, file: &view::FileLine, lines: usize) -> Div {
    div()
        .flex()
        .items_center()
        .min_w_0()
        .child(ui::format_badge(t, &file.format))
        // A long name of a file wraps onto a second line, then ends with "…"; the
        // name of a device keeps the one line of its row and ends with "…". GPUI
        // would cut a truncated name without "…" (`docs/ui/gpui.md`).
        .child(
            div()
                .min_w_0()
                .child(crate::fit::fit_text(file.name.clone(), lines)),
        )
        .child(ui::sm(t).flex_none().ml(px(4.)).child(file.note.clone()))
}

/// The names of a row as tokens, or "None".
fn tokens(t: &Theme, names: &[String]) -> Div {
    if names.is_empty() {
        return div()
            .text_color(c(t.colors.ink_2))
            .child(text!("book-none"));
    }
    div()
        .flex()
        .flex_wrap()
        .gap(px(6.))
        .children(names.iter().map(|n| ui::tok(t, n).pr(px(8.))))
}

/// The row of the genres. Without a stored genre, the row names the genre that the tags
/// give: the Filter menu and the row "In the 3D library" show it
/// (`BookDetailsGenreFromTags.dc.html`).
fn genres_fact(t: &Theme, detail: &BookDetail) -> Fact {
    let label = text!("book-row-genres");
    let (value, spoken) = match view::genres_note(detail) {
        Some(note) => {
            let spoken = view::fact_spoken(label, text!("book-none"), Some(&note));
            let value = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(4.))
                .child(
                    div()
                        .text_color(c(t.colors.ink_2))
                        .child(text!("book-none")),
                )
                .child(
                    ui::sm(t)
                        .text_color(c(t.colors.ink_2))
                        .child(format!("· {note}")),
                );
            (value, spoken)
        }
        None => (
            tokens(t, &detail.genres),
            view::fact_spoken(label, &view::names_spoken(&detail.genres), None),
        ),
    };
    Fact {
        label,
        value,
        spoken,
        action: None,
        selector: None,
    }
}

/// The list of About this edition. The rows are a list for a screen reader. A row without
/// a button is a tab stop whose name is its label and its value in one ("Genres:
/// Classics, Fiction"), with its drawn texts hidden. A row with a button is no tab stop:
/// its button says the row (`docs/ui/accessibility.md`, "The robots").
fn edition_list(t: &Theme, facts: Vec<Fact>) -> Div {
    let count = facts.len();
    let mut edition = div()
        .flex()
        .flex_col()
        .a11y(gpui::A11y::labeled(gpui::Role::List, text!("book-about-edition")).plain());
    for (index, fact) in facts.into_iter().enumerate() {
        let item = gpui::A11y::new(gpui::Role::ListItem)
            .position(index + 1, count)
            .plain();
        let element = match fact.action {
            // The button says the row: the drawn value is hidden.
            Some(action) => {
                let mut line =
                    ui::dl_row(t, fact.label, fact.value.a11y_hidden(), Some(action)).a11y(item);
                if index + 1 == count {
                    line = last(line);
                }
                if let Some(selector) = fact.selector {
                    line = line.debug_selector(move || selector.into());
                }
                line.into_any_element()
            }
            None => {
                let mut line = ui::dl_row(t, fact.label, fact.value, None).a11y_hidden();
                if index + 1 == count {
                    line = last(line);
                }
                if let Some(selector) = fact.selector {
                    line = line.debug_selector(move || selector.into());
                }
                div()
                    .id(("book-fact", index))
                    .tab_control()
                    .a11y(item.label(fact.spoken))
                    .child(line)
                    .into_any_element()
            }
        };
        edition = edition.child(element);
    }
    edition
}

/// The rows of the identifiers, each with its button: open the link, or copy the value.
fn details_identifiers(
    mut d: Div,
    t: &Theme,
    detail: &BookDetail,
    cx: &mut Context<LibraryWindow>,
) -> Div {
    for (index, line) in view::identifier_lines(detail).into_iter().enumerate() {
        let action = match line.link.clone() {
            Some(url) => ui::button(("identifier-open", index), Kind::Ghost)
                .size(Size::Small)
                .label(line.action.clone())
                .build(t)
                .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&url))),
            None => {
                let value = line.value.clone();
                let copy = text!("book-copy-identifier", label = line.label.as_str());
                ui::button(("identifier-copy", index), Kind::Ghost)
                    .size(Size::Small)
                    .label(line.action.clone())
                    .tooltip(copy.clone())
                    .build(t)
                    .a11y(gpui::A11y::labeled(gpui::Role::Button, copy))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.copy_text(value.clone(), cx)
                    }))
            }
        };
        d = d.child(ui::dl_row(
            t,
            &line.label,
            div().child(line.value),
            Some(action.into_any_element()),
        ));
    }
    d
}

/// A row of About this edition on the Details tab ([`LibraryWindow::render_details`]):
/// its label, its drawn value, its words for a screen reader, its button, and its selector
/// for the tests.
struct Fact {
    label: &'static str,
    value: Div,
    spoken: String,
    action: Option<AnyElement>,
    selector: Option<&'static str>,
}
