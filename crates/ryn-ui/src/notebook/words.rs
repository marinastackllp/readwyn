use gpui::AnyElement;
use ryn_api::{SavedWord, WordGroup};
use ryn_view::notebook as view;

use crate::notebook::screen::{book_item, list_row};
use crate::reader::EntryDrawer;
use crate::window::prelude::*;

const WORD_MAX: f32 = 640.0;

impl LibraryWindow {
    pub(crate) fn word_row_count(&self) -> usize {
        self.state
            .notebook
            .words
            .as_ref()
            .map_or(0, |w| w.books.len() + 1)
    }

    pub(crate) fn word_rows(
        &mut self,
        range: std::ops::Range<usize>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(words) = self.state.notebook.words.as_ref() else {
            return Vec::new();
        };
        let t = theme::active(cx);
        let current = self.state.notebook.words_book.as_ref();
        let mut items = Vec::with_capacity(range.len());
        for row in range {
            let item = if row == 0 {
                let all = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(px(30.))
                    .h(px(45.))
                    .rounded(px(2.))
                    .bg(c(t.colors.well))
                    .child(icon(Icon::Library, 14., c(t.colors.ink_2)));
                book_item(
                    t,
                    "word-book-all",
                    all,
                    ryn_text::text!("notebook-all-books"),
                    &view::all_words_line(words.total),
                    current.is_none(),
                )
                .on_click(
                    cx.listener(|this, _: &ClickEvent, _, cx| this.select_words_book(None, cx)),
                )
            } else {
                let index = row - 1;
                let Some(info) = words.books.get(index) else {
                    break;
                };
                let book = info.book.clone();
                book_item(
                    t,
                    ("word-book", index),
                    ui::cover_in(t, info.thumb_path.as_ref(), 30., true, &self.covers),
                    &info.title,
                    &view::words_book_line(info.words),
                    current == Some(&info.book),
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.select_words_book(Some(book.clone()), cx)
                }))
            };
            items.push(list_row(item));
        }
        items
    }

    pub(crate) fn render_words(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(words) = self.state.notebook.words.clone() else {
            return ui::sm(t)
                .child(ryn_text::text!("notebook-words-loading"))
                .into_any_element();
        };
        // Each remove is a new node, so a screen reader says each one.
        let said = self.state.notebook.words_said.clone().map(|(turn, said)| {
            div().id(("words-said", turn)).absolute().size_0().a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(said)
                    .live(gpui::Live::Polite),
            )
        });
        if words.total == 0 {
            let sync = state::sync_place(&self.state) == state::SyncPlace::Shown;
            let help = if sync {
                ryn_view::sync::directions_whole_message(ryn_text::text!(
                    "notebook-no-words-help-sync"
                ))
            } else {
                ryn_text::text!("notebook-no-words-help")
            };
            let go_to_sync = sync.then(|| {
                ui::button("words-go-to-sync", Kind::Normal)
                    .size(Size::Small)
                    .label(ryn_text::text!("notebook-go-to-sync"))
                    .build(t)
                    .debug_selector(|| "words-go-to-sync".into())
                    .mt(px(14.))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.open_place(Screen::Sync, window, cx)
                    }))
            });
            return div()
                .children(said)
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
                        .text_color(c(t.colors.ink))
                        .child(ryn_text::text!("notebook-no-words-yet")),
                )
                .child(
                    div()
                        .mt(px(6.))
                        .text_size(px(13.5))
                        .line_height(px(20.))
                        .text_center()
                        .text_color(c(t.colors.ink_2))
                        .child(help),
                )
                .children(go_to_sync)
                .into_any_element();
        }
        let viewport = f32::from(window.viewport_size().width);
        let books = self.notebook_books_width(t, window);
        let room = viewport - crate::window::sidebar_width(viewport) - books - 64.;
        let width = room.clamp(200., WORD_MAX);
        let copy = ryn_api::words::words_copy_text(&words.groups);
        let head = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .pb(px(10.))
            .child(
                ui::sm(t)
                    .debug_selector(|| "words-count".into())
                    .flex_1()
                    .min_w_0()
                    .child(ryn_text::text!("notebook-words-order")),
            )
            .child(
                ui::button("copy-all-words", Kind::Normal)
                    .size(Size::Small)
                    .label(ryn_text::text!("notebook-copy-all-words"))
                    .build(t)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.copy_text(copy.clone(), cx)
                    })),
            );
        let mut list = div().flex().flex_col().child(head);
        if words.groups.is_empty() {
            list = list.child(
                ui::sm(t)
                    .pt(px(16.))
                    .border_t_1()
                    .border_color(c(t.colors.line))
                    .child(view::no_words_text(&self.state.notebook.words_query)),
            );
        }
        // Without a list of its own, Orca counts the place of a group from all the nodes of the
        // parent ("17 of 18").
        let count = words.groups.len();
        let mut groups = div()
            .flex()
            .flex_col()
            .a11y(gpui::A11y::new(gpui::Role::List).plain());
        for (index, group) in words.groups.iter().enumerate() {
            groups = groups.child(self.word_group(t, window, index, group, width, count, cx));
        }
        list.child(groups).children(said).into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn word_group(
        &self,
        t: &Theme,
        window: &mut Window,
        index: usize,
        group: &WordGroup,
        width: f32,
        count: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = &t.colors;
        let last = index + 1 == count;
        let hovered =
            self.desk.hovered_word == Some(index) || self.desk.focused_word == Some(index);
        let entry = group.entry.as_ref();
        let open = entry.is_some() && self.state.notebook.word_group_open(&group.headword);
        let drawer = EntryDrawer {
            theme: t,
            family: t.text.reader.family,
            width,
            lead_pos: 6.0,
        };
        let mut head = div()
            .debug_selector(move || format!("word-head {index}"))
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .debug_selector(move || format!("word-headword {index}"))
                    .min_w_0()
                    .font_family(t.text.reader.family)
                    .text_size(px(21.))
                    .line_height(px(28.))
                    .font_weight(FontWeight(500.))
                    .text_color(c(colors.ink))
                    .child(group.headword.clone()),
            )
            .children(entry.and_then(|e| e.pronunciation.as_deref()).map(|p| {
                div()
                    .flex_shrink()
                    .min_w_0()
                    .font_family(t.text.reader.family)
                    .text_size(px(13.5))
                    .line_height(px(20.))
                    .text_color(c(colors.ink_2))
                    .child(state::pronunciation_text(p))
            }));
        if open {
            head = head.child(
                ui::say(t, ("word-say", index), self.word_speaks(&group.headword)).on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        this.toggle_word_speech(index, cx)
                    }),
                ),
            );
        }
        head = head.child(div().flex_1());
        // "Remove" is in the tree also at rest, so that Shift-Tab from the next group reaches it.
        let terms = group.terms.len();
        let removes = self.state.can_save();
        let remove = removes.then(|| {
            ui::button(("remove-words", index), Kind::Normal)
                .size(Size::Small)
                .label(state::remove_words_label(terms))
                .build(t)
                .a11y(gpui::A11y::labeled(
                    gpui::Role::Button,
                    view::state::remove_words_name(&group.headword, terms),
                ))
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    // The first click of a double click removed its group: the second one must not
                    // remove the group that took its place.
                    if ui::repeats(event) {
                        cx.stop_propagation();
                        return;
                    }
                    if this.desk.hovered_word != Some(index)
                        && this.desk.focused_word != Some(index)
                    {
                        return;
                    }
                    cx.stop_propagation();
                    this.remove_word_group_in(index, window, cx)
                }))
        });
        head = head.children(remove.map(|remove| {
            if hovered {
                remove
            } else {
                remove.absolute().top_0().right_0().opacity(0.)
            }
        }));
        if entry.is_some() {
            head = head.child(div().flex_none().child(icon(
                if open {
                    Icon::TwistyOpen
                } else {
                    Icon::ChevronRight
                },
                12.,
                c(colors.icon),
            )));
        }
        let mut item = div().flex().flex_col().gap(px(6.)).child(head);
        match entry {
            None => {
                item = item.child(ui::sm(t).child(self.state.notebook.no_entry_text()));
            }
            Some(entry) if open => {
                item = item.child(
                    div()
                        .max_w(px(width))
                        .py(px(4.))
                        .text_size(px(13.5))
                        .line_height(px(20.25))
                        .text_color(c(colors.ink))
                        .children(drawer.sections(window, entry))
                        .child(
                            ui::sm(t)
                                .mt(px(8.))
                                .pt(px(8.))
                                .border_t_1()
                                .border_color(c(colors.line))
                                .child(entry.source.clone()),
                        ),
                );
            }
            Some(entry) => {
                if let Some((pos, sense)) = state::first_sense(entry) {
                    let indent = if pos.is_empty() {
                        0.0
                    } else {
                        drawer.label_width(window, &pos) + 6.0
                    };
                    let label = crate::reader::POS_STYLE;
                    item = item.child(
                        div()
                            .relative()
                            .max_w(px(width))
                            .text_size(px(13.5))
                            .line_height(px(20.))
                            .text_color(c(colors.ink))
                            .child(drawer.clamped(window, &sense, 13.5, width, indent, 2))
                            .when(!pos.is_empty(), |d| {
                                d.child(
                                    div()
                                        .absolute()
                                        .left_0()
                                        .top(px(2.))
                                        .type_style(&label)
                                        .line_height(px(16.))
                                        .text_color(c(colors.ink_2))
                                        .whitespace_nowrap()
                                        .child(label.set(&pos)),
                                )
                            }),
                    );
                }
            }
        }
        item = item.children(group.terms.iter().map(|term| word_term(t, term, width)));
        // The id comes from the headword, not the index: after a remove, the group that takes the
        // place is a new node, and a screen reader says it.
        let mut a11y = gpui::A11y::labeled(gpui::Role::ListItem, group.headword.clone())
            .position(index + 1, count);
        let sense = entry.and_then(state::first_sense).map(|(_, sense)| sense);
        if entry.is_some() {
            a11y = a11y.expanded(open);
        }
        let terms = removes.then_some(terms);
        if let Some(said) = view::state::word_group_description(sense.as_deref(), terms) {
            a11y = a11y.description(said);
        }
        let target = self.notebook.word_target == Some(index);
        let row = div()
            .id(gpui::ElementId::NamedChild(
                Box::new(gpui::ElementId::from("word-group")),
                ryn_api::word_key(&group.headword).into(),
            ))
            .tab_control()
            .a11y(a11y)
            .when(target, |row| row.track_focus(&self.notebook.word_focus))
            .on_key_down(
                cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                    this.word_group_key(index, count, event, window, cx)
                }),
            )
            .on_focus_within(cx.listener(move |this, on: &bool, _, cx| {
                if !*on && this.notebook.word_target == Some(index) {
                    this.notebook.word_target = None;
                    cx.notify();
                }
                let now = if *on {
                    Some(index)
                } else if this.desk.focused_word == Some(index) {
                    None
                } else {
                    this.desk.focused_word
                };
                if now != this.desk.focused_word {
                    this.desk.focused_word = now;
                    cx.notify();
                }
            }))
            // A block row gives the item only its own text width beside an open entry. A flex
            // column stretches it.
            .flex()
            .flex_col()
            .py(px(16.))
            .child(item);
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
        let headword = group.headword.clone();
        row.when(entry.is_some(), |row| {
            row.cursor_pointer().on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.toggle_word_group(&headword, cx)
                }),
            )
        })
        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
            this.hover_word_group(index, *hovered, cx)
        }))
    }

    fn word_group_key(
        &mut self,
        index: usize,
        count: usize,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let next = match event.keystroke.key.as_str() {
            "down" => Some(index + 1).filter(|next| *next < count),
            "up" => index.checked_sub(1),
            _ => return,
        };
        cx.stop_propagation();
        let Some(next) = next else {
            return;
        };
        self.notebook.word_target = Some(next);
        window.focus(&self.notebook.word_focus);
        cx.notify();
    }

    fn hover_word_group(&mut self, index: usize, on: bool, cx: &mut Context<Self>) {
        let now = if on {
            Some(index)
        } else if self.desk.hovered_word == Some(index) {
            None
        } else {
            self.desk.hovered_word
        };
        if now != self.desk.hovered_word {
            self.desk.hovered_word = now;
            cx.notify();
        }
    }
}

fn word_term(t: &Theme, term: &SavedWord, width: f32) -> Div {
    // Margins, not a gap: GPUI misplaces the gap of a row aligned by baseline.
    let selector = term.term.clone();
    let mut line = div()
        .debug_selector(move || format!("word-term {selector}"))
        .flex()
        .items_baseline()
        .min_w_0()
        .max_w(px(width))
        .text_size(px(12.5))
        .line_height(px(20.))
        .text_color(c(t.colors.ink_2))
        // Each box is a flex row: in a block box of a row aligned by baseline, the text gets no
        // width and shows "…" alone.
        .child(
            div()
                .flex()
                .min_w_0()
                .font_weight(FontWeight(500.))
                .text_color(c(t.colors.ink))
                .overflow_hidden()
                .child(crate::fit::fit_text(term.term.clone(), 1)),
        );
    if let Some(title) = &term.book_title {
        line = line.child(
            div()
                .flex()
                .min_w_0()
                .ml(px(6.))
                .overflow_hidden()
                .child(crate::fit::fit_text(view::term_book_line(title), 1)),
        );
    }
    let date_of = term.term.clone();
    line.child(
        ui::number_meta(t, 12.5)
            .debug_selector(move || format!("word-date {date_of}"))
            .flex_none()
            .ml_auto()
            .pl(px(12.))
            .whitespace_nowrap()
            .child(state::word_date(term.saved_at, ryn_api::Timestamp::now())),
    )
}
