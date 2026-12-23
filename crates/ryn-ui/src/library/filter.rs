//! The row of controls of the library (`Library.dc.html`, `LibraryFilter.dc.html`): the
//! status, Filter, the sort, and the grid or the list. The Filter panel and the chips of
//! the filters are also here.

use crate::window::prelude::*;
use ryn_text::text;
use ryn_view::library::state::ShowingSpeech;

/// The width of the Filter panel (`.fp`).
const FILTER_PANEL_WIDTH: f32 = 360.0;
/// The room that the row of chips leaves at its right while the Filter panel is open: the
/// panel, less the 4 px that it stands past the row (`filter_panel_spot`), and a gap of
/// 12 px.
const CHIPS_BESIDE_PANEL: f32 = FILTER_PANEL_WIDTH - 4. + 12.;

/// The focus of "Show all N shelves" and "All N" of the Filter panel: the first shelf or
/// genre that the button showed takes it, because the focused button goes with its press
/// (`docs/ui/accessibility.md`, "The robots"). The window keeps them while the panel shows
/// (`Window::use_keyed_state`).
///
/// The chips of the Genre, Language, and Format panels are one tab stop for each panel, as
/// a radio group is: the chip under the cursor of the panel (its value) holds the focus of
/// the panel, and Left and Right move the cursor. With a tab stop for every chip, the
/// panels take about 20 presses of Tab (`docs/ui/accessibility.md`, "The robots").
///
/// The check boxes of the Shelf, Tag, and Author sections are one tab stop for each section
/// too ([`CheckList`]): the check box under the cursor of the section (its key) holds the
/// focus of the section, and Up and Down move the cursor. Each check box was a tab stop,
/// and the Language section was about 14 presses of Tab from the start of the panel.
#[derive(Clone)]
struct FilterMore {
    shelf: FocusHandle,
    genre: FocusHandle,
    language: FocusHandle,
    format: FocusHandle,
    tag: FocusHandle,
    author: FocusHandle,
    genre_at: Option<String>,
    language_at: Option<String>,
    format_at: Option<String>,
    shelf_at: Option<String>,
    tag_at: Option<String>,
    author_at: Option<String>,
}

/// A list of check boxes of the Filter panel ([`FilterMore`]).
#[derive(Clone, Copy)]
enum CheckList {
    Shelf,
    Tag,
    Author,
}

impl CheckList {
    fn at(self, more: &FilterMore) -> Option<&str> {
        match self {
            CheckList::Shelf => more.shelf_at.as_deref(),
            CheckList::Tag => more.tag_at.as_deref(),
            CheckList::Author => more.author_at.as_deref(),
        }
    }

    fn set_at(self, more: &mut FilterMore, key: Option<String>) {
        match self {
            CheckList::Shelf => more.shelf_at = key,
            CheckList::Tag => more.tag_at = key,
            CheckList::Author => more.author_at = key,
        }
    }

    /// The words of the first check box while it is checked: the checked values come first
    /// in their section, and the words say so. Otherwise a value that the reader checks
    /// moves to the top in silence (`docs/ui/accessibility.md`, "The robots").
    fn checked_first(self) -> String {
        let kind = match self {
            CheckList::Shelf => "shelf",
            CheckList::Tag => "tag",
            CheckList::Author => "author",
        };
        text!("library-filter-checked-first", kind = kind)
    }
}

/// A check box of a list of the Filter panel: its key in the list, its row, its name and
/// its books, whether it is on, and what it says before its place ("smart shelf").
struct ListCheck {
    key: String,
    row: Stateful<Div>,
    name: String,
    count: u32,
    on: bool,
    note: Option<String>,
}

/// The step of Up and Down in a list of check boxes.
fn check_step(event: &gpui::KeyDownEvent) -> Option<isize> {
    if event.keystroke.modifiers.modified() {
        return None;
    }
    match event.keystroke.key.as_str() {
        "down" => Some(1),
        "up" => Some(-1),
        _ => None,
    }
}

/// A panel of chips of the Filter panel ([`FilterMore`]).
#[derive(Clone, Copy)]
enum ChipPanel {
    Genre,
    Language,
    Format,
}

impl ChipPanel {
    fn focus(self, more: &FilterMore) -> &FocusHandle {
        match self {
            ChipPanel::Genre => &more.genre,
            ChipPanel::Language => &more.language,
            ChipPanel::Format => &more.format,
        }
    }

    fn at(self, more: &FilterMore) -> Option<&str> {
        match self {
            ChipPanel::Genre => more.genre_at.as_deref(),
            ChipPanel::Language => more.language_at.as_deref(),
            ChipPanel::Format => more.format_at.as_deref(),
        }
    }

    fn set_at(self, more: &mut FilterMore, value: Option<String>) {
        match self {
            ChipPanel::Genre => more.genre_at = value,
            ChipPanel::Language => more.language_at = value,
            ChipPanel::Format => more.format_at = value,
        }
    }
}

/// A chip of a panel of chips: the value of its facet, whether it is on, and the chip.
struct PanelChip {
    value: String,
    on: bool,
    chip: Stateful<Div>,
    /// Its name for a screen reader: "English, 18 books" ([`state::FacetChip::spoken`]).
    spoken: String,
}

/// The step of Left and Right in a panel of chips. Up and Down keep the move of the dialog
/// to the control before or after.
fn chip_step(event: &gpui::KeyDownEvent) -> Option<isize> {
    if event.keystroke.modifiers.modified() {
        return None;
    }
    match event.keystroke.key.as_str() {
        "right" => Some(1),
        "left" => Some(-1),
        _ => None,
    }
}

impl LibraryWindow {
    /// The row of controls (`.body` first row): the status, then Filter, the sort, and
    /// the grid or the list.
    pub(crate) fn render_filter_bar(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        // The library of a device that cannot be reached: all books, or only the books
        // available offline (`LibraryOffline.dc.html`), with their counts, in place of the status
        // tabs, Filter, the sort, and the grid or list.
        if self.state.unreachable() {
            let (all, offline) = self.state.library.offline_tab_counts();
            let only = self.state.library.extras.only_offline;
            let tabs = ui::seg(t)
                .debug_selector(|| "offline-tabs".into())
                .child(
                    ui::tab(
                        t,
                        "offline-all",
                        text!("library-offline-all"),
                        Some(all),
                        !only,
                    )
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.set_only_offline(false, cx)),
                    ),
                )
                .child(
                    ui::tab(
                        t,
                        "offline-only",
                        text!("library-offline-only"),
                        Some(offline),
                        only,
                    )
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.set_only_offline(true, cx)),
                    ),
                );
            return div().flex().items_center().gap(px(10.)).child(tabs);
        }
        if let Some(query) = &self.state.library.query.filter.text {
            // `LibrarySearch.dc.html`: the line alone; the controls come back when the
            // search ends.
            let books = self.state.visible_books() as u32;
            let line = ryn_view::library::search_line(books, query);
            // A search that matches no book says so; otherwise the results go empty in
            // silence after a removal (`docs/ui/accessibility.md`, "The robots"). The line
            // waits for the books of its letters, and each line is a node of its own.
            let none = books == 0
                && self.state.library.loaded
                && self.state.library.rows_answer_search()
                && self.desk.search_settled();
            let words = ui::sm(t).text_color(c(t.colors.ink_2));
            let words = if none {
                // The hidden status tab still narrows the search: the status names it, and
                // the books that match in All.
                let spoken = ryn_view::library::search_none_spoken(
                    &line,
                    self.state.library.chosen_status_tab(),
                    self.state.library.status_tab_count(None),
                );
                words.child(
                    div()
                        .id(("search-none", super::words_key(&spoken)))
                        .a11y(
                            gpui::A11y::new(gpui::Role::Status)
                                .label(spoken)
                                .live(gpui::Live::Polite),
                        )
                        .child(div().a11y_hidden().child(line)),
                )
            } else {
                words.child(line)
            };
            return div()
                .flex()
                .items_center()
                .debug_selector(|| "search-line".into())
                .child(words);
        }
        // The tabs wrap inside their control when the row is narrower than they are
        // (`LibraryLarger200.dc.html`).
        // The tabs are one tab stop: the arrow keys choose the tab after or before at once.
        let shown: Vec<_> = state::status_tabs()
            .into_iter()
            .enumerate()
            .filter(|(_, (_, status))| self.state.library.status_tab_shows(*status))
            .collect();
        let statuses: Vec<_> = shown.iter().map(|(_, (_, status))| *status).collect();
        let mut tabs = ui::seg(t)
            .max_w_full()
            .debug_selector(|| "status-tabs".into())
            .a11y(gpui::A11y::labeled(
                gpui::Role::TabList,
                text!("library-status-tabs"),
            ))
            .on_key_down(
                cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                    // Home and End show the first and the last tab, as on the page of a book.
                    let now = statuses
                        .iter()
                        .position(|s| this.state.library.status_tab_on(*s))
                        .unwrap_or(0);
                    let Some(next) = ui::choice_move(event, now, statuses.len()) else {
                        return;
                    };
                    this.set_status_tab(statuses[next], cx);
                    window.focus(&this.focus.status_tabs);
                    cx.stop_propagation();
                }),
            );
        let filtered = !self.state.library.filter_chips().is_empty();
        for (index, (label, status)) in shown {
            let on = self.state.library.status_tab_on(status);
            let count = self.state.library.status_tab_shown_count(status);
            // The tab says what its count counts: "All 1 page tab" sounds like a page
            // (`docs/ui/accessibility.md`, "The robots").
            let spoken = ryn_view::library::status_tab_spoken(label, count, filtered);
            tabs = tabs.child(ui::roving(
                ui::tab(t, ("status-tab", index), label, count, on)
                    .a11y(gpui::A11y::labeled(gpui::Role::Tab, spoken).selected(on))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_status_tab(status, cx)
                    })),
                on,
                &self.focus.status_tabs,
            ));
        }
        let tabs = self.over_filter_panel(tabs, cx);
        self.filter_bar_with(t, tabs, window, cx)
    }

    fn filter_bar_with(
        &mut self,
        t: &Theme,
        lead: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        // Right after an add, the line says how the new books show, beside the controls,
        // which stay (`LibraryAdded.dc.html`).
        let added_line = self.state.just_added().is_some().then(|| {
            ui::sm(t)
                .flex_none()
                .debug_selector(|| "added-line".into())
                .text_color(c(t.colors.ink_2))
                .child(text!("library-sorted-default"))
        });
        let menu = self.desk.menu;
        let filters = self.state.filter_count();
        let filter = ui::button("filter", Kind::Normal)
            .icon(Icon::Filter)
            .label(text!("library-filter"))
            .badge(filters)
            .on(filters > 0)
            .menu_open(menu == Some(Menu::Filter))
            .build(t)
            // The badge is a count of filters: "Filter 1" says a bare number. The
            // description names what the panel holds: the shelves and the smart shelves are
            // only there (`docs/ui/accessibility.md`, "The robots").
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    ryn_view::library::filter_button_spoken(filters),
                )
                .description(text!("library-filter-description"))
                .expanded(menu == Some(Menu::Filter)),
            )
            .debug_selector(|| "filter-button".into())
            .on_click(
                cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::Filter, cx)),
            );
        let filter_menu = (menu == Some(Menu::Filter)).then(|| self.filter_menu(t, window, cx));
        let sort = ui::button("sort", Kind::Normal)
            .label(text!(
                "library-sort-button",
                key = self.state.library.query.sort.label()
            ))
            .caret()
            .menu_open(menu == Some(Menu::Sort))
            .build(t)
            // Its menu also holds Group series: the description says so.
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    text!(
                        "library-sort-button",
                        key = self.state.library.query.sort.label()
                    ),
                )
                .description(text!("library-sort-description"))
                .expanded(menu == Some(Menu::Sort)),
            )
            .debug_selector(|| "sort-button".into())
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::Sort, cx)));
        let sort_menu = (menu == Some(Menu::Sort)).then(|| self.sort_menu(t, cx));
        let layout = self.state.library.layout;
        // Grid and List are one tab stop: the arrow keys choose the other layout at once.
        // The tab list holds only the two tabs: "Enter the library" sits in the same drawn
        // control, but beside the list. Otherwise Where Am I says "Grid page tab, 1 of 3"
        // for two tabs (`docs/ui/accessibility.md`, "The robots").
        let layouts = div()
            .flex()
            .flex_none()
            .gap(px(2.))
            .a11y(gpui::A11y::labeled(
                gpui::Role::TabList,
                text!("library-layout-tabs"),
            ))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if ui::choice_step(event).is_none() {
                    return;
                }
                let other = match this.state.library.layout {
                    Layout::Grid => Layout::List,
                    _ => Layout::Grid,
                };
                this.set_layout(other, cx);
                window.focus(&this.focus.layout_tabs);
                cx.stop_propagation();
            }))
            .child(ui::roving(
                ui::tab_icon(
                    t,
                    "layout-grid",
                    Icon::Grid,
                    text!("library-layout-grid"),
                    layout == Layout::Grid,
                )
                .debug_selector(|| "layout-grid".into())
                .tooltip(|_, cx| {
                    cx.new(|_| ui::Tooltip(text!("library-layout-grid").into()))
                        .into()
                })
                .on_click(
                    cx.listener(|this, _: &ClickEvent, _, cx| this.set_layout(Layout::Grid, cx)),
                ),
                layout == Layout::Grid,
                &self.focus.layout_tabs,
            ))
            .child(ui::roving(
                ui::tab_icon(
                    t,
                    "layout-list",
                    Icon::List,
                    text!("library-layout-list"),
                    layout == Layout::List,
                )
                .debug_selector(|| "layout-list".into())
                .tooltip(|_, cx| {
                    cx.new(|_| ui::Tooltip(text!("library-layout-list").into()))
                        .into()
                })
                .on_click(
                    cx.listener(|this, _: &ClickEvent, _, cx| this.set_layout(Layout::List, cx)),
                ),
                layout == Layout::List,
                &self.focus.layout_tabs,
            ));
        let view = ui::seg(t)
            .a11y(gpui::A11y::new(gpui::Role::GenericContainer))
            .child(layouts)
            // A system without the 3D library has no button (`docs/platforms/linux.md`, "The 3D
            // library").
            .children(crate::library3d::AVAILABLE.then(|| self.enter_button(t, cx)));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(10.))
            .child(lead)
            .child(div().flex_1())
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_none()
                    .ml_auto()
                    .items_center()
                    .gap(px(10.))
                    .children(added_line)
                    .child(filter)
                    // Over an open Filter panel, a press on Sort or a view closes the
                    // panel and presses the button (`over_filter_panel`).
                    .child(self.over_filter_panel(self.anchor(sort, sort_menu, 38., true), cx))
                    .child(self.over_filter_panel(view, cx))
                    .children(filter_menu.map(filter_panel_spot)),
            )
    }

    /// The Filter panel (`LibraryFilterGenre.dc.html`, `.menu.fp`): its head with "Clear
    /// all", then Shelf, Genre, Tag, Author, Series, Language, Format, and the books on
    /// the device. A section without values does not show. Format shows only if the library
    /// has two kinds of book or a format filter is on (`shows_format_filter`), and the
    /// books on the device only while a device is connected.
    fn filter_menu(&self, t: &Theme, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let colors = &t.colors;
        let on = self.state.filter_count();
        let panels = window.use_keyed_state("filter-more-focus", cx, |_, cx| FilterMore {
            shelf: cx.focus_handle(),
            genre: cx.focus_handle(),
            language: cx.focus_handle(),
            format: cx.focus_handle(),
            tag: cx.focus_handle(),
            author: cx.focus_handle(),
            genre_at: None,
            language_at: None,
            format_at: None,
            shelf_at: None,
            tag_at: None,
            author_at: None,
        });
        let mut head = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .pt(px(10.))
            .pb(px(8.))
            .px(px(14.))
            .border_b_1()
            .border_color(c(colors.line))
            .child(
                div()
                    .font_weight(FontWeight(600.))
                    .child(text!("library-filter-title")),
            );
        if on > 0 {
            head = head
                .child(
                    ui::sm(t)
                        .text_color(c(colors.ink_2))
                        .child(ryn_view::library::filters_on(on)),
                )
                .child(div().flex_1())
                .child(self.clear_all_button(t, "filter-clear-all", false, cx));
        }
        let mut sections = div()
            .id("filter-sections")
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_y_scroll();
        let mut first = true;
        // Each section is a group named by its heading, so that "Science fiction 2" and
        // "English 18" say the section that holds them, also on Where Am I
        // (`docs/ui/accessibility.md`, "The robots").
        let mut section = |body: Div, name: Option<&str>| {
            let d = filter_section(t, !first)
                .when_some(name, |d, name| {
                    d.a11y(gpui::A11y::labeled(gpui::Role::Group, name.to_owned()))
                })
                .child(body);
            first = false;
            d
        };
        if let Some(shelves) = self.filter_shelves(t, &panels, cx) {
            sections = sections.child(section(shelves, Some(text!("library-filter-shelf"))));
        }
        if let Some(genres) = self.filter_genres(t, &panels, cx) {
            sections = sections.child(section(genres, Some(text!("library-filter-genre"))));
        }
        if let Some(tags) = self.filter_tags(t, &panels, window, cx) {
            sections = sections.child(section(tags, Some(text!("library-filter-tag"))));
        }
        if let Some(authors) = self.filter_authors(t, &panels, window, cx) {
            sections = sections.child(section(authors, Some(text!("library-filter-author"))));
        }
        if let Some(series) = self.filter_series(t, cx) {
            sections = sections.child(section(series, Some(text!("library-filter-series"))));
        }
        if let Some(languages) = self.filter_languages(t, &panels, cx) {
            sections = sections.child(section(languages, Some(text!("library-filter-language"))));
        }
        if let Some(formats) = self.filter_formats(t, &panels, cx) {
            sections = sections.child(section(formats, Some(text!("library-filter-format"))));
        }
        if let Some(device) = self.filter_device(t, cx) {
            sections = sections.child(section(device, None));
        }
        ui::menu(t, "filter-menu")
            // A panel of check boxes, chips, and a search: "menu" makes a screen reader
            // expect menu items (`docs/ui/accessibility.md`, "The robots").
            .a11y(gpui::A11y::labeled(
                gpui::Role::Dialog,
                text!("library-filter-title"),
            ))
            .debug_selector(|| "filter-menu".into())
            .w(px(FILTER_PANEL_WIDTH))
            .max_h(px(620.))
            .child(head)
            .child(sections)
            .into_any_element()
    }

    /// "Clear all": every value of the Filter panel goes; the status tab stays. With
    /// `to_books`, the books take the focus: "Clear all" of the chips goes away with the
    /// chips, and the focus would fall to the search at the top of the window
    /// (`docs/ui/accessibility.md`, "The robots").
    fn clear_all_button(
        &self,
        t: &Theme,
        id: &'static str,
        to_books: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        ui::button(id, Kind::Link)
            .size(Size::Small)
            .label(text!("library-clear-all"))
            .build(t)
            .debug_selector(move || id.to_owned())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.state.clear_panel_filters();
                if to_books {
                    this.desk.book_cursor = None;
                    this.book.focus_books = true;
                }
                this.refresh(cx);
            }))
    }

    /// The Shelf section (`LibraryFilterSmartShelf.dc.html`): a checkbox for each shelf and
    /// smart shelf (with its mark), and "Show all N shelves", which counts both kinds
    /// (`LibraryState::filter_shelf_rows`). The level Read and up also gets "New smart
    /// shelf" in the heading, and the pencil of each shelf: a smart shelf opens "Edit smart
    /// shelf", and a shelf by hand opens "Edit shelf". Without a shelf yet, the section then
    /// shows without values (`LibraryFilterNoShelves.dc.html`).
    fn filter_shelves(
        &self,
        t: &Theme,
        panels: &Entity<FilterMore>,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let (rows, more) = self.state.library.filter_shelf_rows();
        let can_edit = self.state.can_edit_smart_shelves();
        if rows.is_empty() && !can_edit {
            return None;
        }
        // The first control of the section holds `filter_first`: the panel opens on it, as
        // the trap of the panel prefers a focus handle of the app to its first tab stop.
        // The search of the tags took the focus before. Without "New smart shelf", the
        // shelves are the first control.
        let first = &self.focus.filter_first;
        let list_focus = if can_edit {
            panels.read(cx).shelf.clone()
        } else {
            first.clone()
        };
        let new_shelf = can_edit.then(|| {
            div()
                .debug_selector(|| "filter-new-smart-shelf".into())
                .mr(px(-6.))
                .child(
                    ui::button("filter-new-smart-shelf", Kind::Link)
                        .size(Size::Small)
                        .icon(Icon::Plus)
                        .label(text!("library-new-smart-shelf"))
                        .build(t)
                        .track_focus(first)
                        .on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| this.new_smart_shelf(cx)),
                        ),
                )
        });
        let mut d = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(filter_heading(t, text!("library-filter-shelf"), None).children(new_shelf));
        let items: Vec<ListCheck> = rows
            .into_iter()
            .map(|row| {
                let on = self.state.library.facet_active(row.kind, row.value);
                let (row_div, note) = match row.kind {
                    FacetKind::SmartShelf => (
                        self.filter_smart_shelf(t, row, can_edit, cx),
                        Some(text!("library-filter-smart-shelf").to_owned()),
                    ),
                    // A shelf by hand with its pencil, to rename or delete it.
                    FacetKind::Shelf if can_edit => (self.filter_hand_shelf(t, row, cx), None),
                    _ => (
                        self.filter_option(
                            t,
                            row.kind,
                            row.value,
                            row.name.to_owned(),
                            row.count,
                            cx,
                        ),
                        None,
                    ),
                };
                ListCheck {
                    key: shelf_key(row.kind, row.value),
                    row: row_div,
                    name: row.name.to_owned(),
                    count: row.count,
                    on,
                    note,
                }
            })
            .collect();
        if !items.is_empty() {
            d = d.child(self.check_list(CheckList::Shelf, panels, &list_focus, items, cx));
        }
        if let Some(more) = more {
            // After "Show all N shelves", the first shelf that it showed takes the focus of
            // the section.
            let panels = panels.clone();
            d = d.child(
                div().flex().ml(px(-6.)).child(
                    ui::button("filter-all-shelves", Kind::Link)
                        .size(Size::Small)
                        .label(more)
                        .build(t)
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            let shown = this.state.library.filter_shelves_shown();
                            this.state.library.filter_panel.all_shelves = true;
                            let (rows, _) = this.state.library.filter_shelf_rows();
                            let key = rows.get(shown).map(|row| shelf_key(row.kind, row.value));
                            panels.update(cx, |more, _| more.shelf_at = key);
                            window.focus(&list_focus);
                            cx.notify();
                        })),
                ),
            );
        }
        Some(d)
    }

    /// The check boxes of a section of the Filter panel as one tab stop ([`FilterMore`]):
    /// the check box under the cursor of the section holds `focus`, Up and Down move the
    /// cursor, and each check box says its place. The first also says the keys, and the
    /// first while it is checked says that the checked values come first. Up on the first
    /// and Down on the last move to the control before or after, as in the rest of the
    /// panel.
    fn check_list(
        &self,
        list: CheckList,
        panels: &Entity<FilterMore>,
        focus: &FocusHandle,
        items: Vec<ListCheck>,
        cx: &mut Context<Self>,
    ) -> Div {
        let keys: Vec<String> = items.iter().map(|item| item.key.clone()).collect();
        let at = list
            .at(panels.read(cx))
            .and_then(|at| keys.iter().position(|k| k == at))
            .unwrap_or(0);
        let count = keys.len();
        let mut rows = div().flex().flex_col().gap(px(2.));
        for (index, item) in items.into_iter().enumerate() {
            let mut notes: Vec<String> = item.note.into_iter().collect();
            if index == 0 && item.on {
                notes.push(list.checked_first());
            }
            notes.push(if index == 0 && count > 1 {
                text!("library-filter-check-first", count = count)
            } else {
                text!(
                    "library-filter-chip-place",
                    index = index + 1,
                    count = count
                )
            });
            let description = notes
                .into_iter()
                .reduce(|all, note| {
                    text!("library-book-facts-and", facts = all, fact = note.as_str())
                })
                .unwrap_or_default();
            let key = item.key;
            let cursor = panels.clone();
            let row = item
                .row
                .a11y(filter_option_a11y(&item.name, item.count, item.on).description(description))
                // A press moves the cursor of the section to the check box.
                .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                    let key = key.clone();
                    cursor.update(cx, |more, _| list.set_at(more, Some(key)));
                }));
            rows = rows.child(ui::roving(row, index == at, focus));
        }
        let panels = panels.clone();
        let focus = focus.clone();
        rows.on_key_down(
            cx.listener(move |_, event: &gpui::KeyDownEvent, window, cx| {
                if keys.is_empty() || !focus.is_focused(window) {
                    return;
                }
                let Some(step) = check_step(event) else {
                    return;
                };
                let now = list
                    .at(panels.read(cx))
                    .and_then(|at| keys.iter().position(|k| k == at))
                    .unwrap_or(0);
                let next = now as isize + step;
                // Past the ends, the panel moves to the control before or after.
                let Some(key) = usize::try_from(next).ok().and_then(|n| keys.get(n)) else {
                    return;
                };
                let key = key.clone();
                panels.update(cx, |more, _| list.set_at(more, Some(key)));
                window.focus(&focus);
                cx.notify();
                cx.stop_propagation();
            }),
        )
    }

    /// The Genre section: a chip for each primary genre, with its books, and "All 14".
    /// One genre at a time, as a top genre of Stats sets it.
    fn filter_genres(
        &self,
        t: &Theme,
        panels: &Entity<FilterMore>,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let (genres, more) = self.state.library.filter_genre_rows();
        if genres.is_empty() {
            return None;
        }
        let items = genres
            .into_iter()
            .map(|chip| {
                let value = chip.value.clone();
                let on = self
                    .state
                    .library
                    .facet_active(FacetKind::Genre, &chip.value);
                let press = value.clone();
                PanelChip {
                    chip: ui::round_chip(
                        t,
                        SharedString::from(format!("genre-{}", chip.value)),
                        &chip.label,
                        None,
                        on,
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.toggle_facet(FacetKind::Genre, &press, cx)
                        },
                    )),
                    value,
                    on,
                    spoken: chip.spoken,
                }
            })
            .collect();
        let mut chips = self
            .chip_panel(ChipPanel::Genre, panels, items, cx)
            .items_center();
        if let Some(more) = more {
            // After "All N", the first genre that it showed takes the focus of the panel.
            let genre = panels.read(cx).genre.clone();
            let panels = panels.clone();
            chips = chips.child(
                ui::button("filter-all-genres", Kind::Link)
                    .size(Size::Small)
                    .label(more)
                    .build(t)
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.state.library.filter_panel.all_genres = true;
                        let (genres, _) = this.state.library.filter_genre_rows();
                        let first = genres.get(state::FILTER_GENRES).map(|g| g.value.clone());
                        panels.update(cx, |more, _| more.genre_at = first);
                        window.focus(&genre);
                        cx.notify();
                    })),
            );
        }
        Some(
            div()
                .debug_selector(|| "filter-genres".into())
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(filter_heading(t, text!("library-filter-genre"), None))
                .child(chips),
        )
    }

    fn filter_tags(
        &self,
        t: &Theme,
        panels: &Entity<FilterMore>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if self.state.library.facets.tags.is_empty() {
            return None;
        }
        let colors = &t.colors;
        let rows = self.state.library.filter_tag_rows();
        let name = find_name(
            text!("window-find-tag-placeholder"),
            &self.state.library.filter_panel.tag_find,
            rows.len(),
            self.state.library.facets.tags.len(),
            |find, shown, total| {
                text!(
                    "library-filter-find-tag-cut",
                    find = find,
                    shown = shown,
                    total = total
                )
            },
        );
        self.inputs
            .tag_find
            .update(cx, |input, _| input.set_a11y_label(name));
        let focused = self.inputs.tag_find.focus_handle(cx).is_focused(window);
        let find = ui::field(t, focused)
            .h(px(28.))
            .mb(px(4.))
            .child(icon(Icon::Search, 13., c(colors.icon)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(12.5))
                    .child(self.inputs.tag_find.clone()),
            );
        let mut d = div()
            .debug_selector(|| "filter-tags".into())
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(filter_heading(t, text!("library-filter-tag"), None))
            .child(find);
        if rows.is_empty() {
            d = d.child(
                ui::sm(t)
                    .text_color(c(colors.ink_2))
                    .py(px(5.))
                    .child(text!("library-filter-no-tag")),
            );
        }
        let items: Vec<ListCheck> = rows
            .into_iter()
            .map(|value| self.list_check(t, FacetKind::Tag, value, cx))
            .collect();
        if !items.is_empty() {
            let focus = panels.read(cx).tag.clone();
            d = d.child(self.check_list(CheckList::Tag, panels, &focus, items, cx));
        }
        if let Some(more) = self.state.library.filter_tags_more() {
            d = d.child(ui::sm(t).text_color(c(colors.ink_2)).child(more));
        }
        Some(d)
    }

    /// A check box of the Tag or the Author section ([`Self::check_list`]).
    fn list_check(
        &self,
        t: &Theme,
        kind: FacetKind,
        value: &ryn_api::FacetValue,
        cx: &mut Context<Self>,
    ) -> ListCheck {
        ListCheck {
            key: value.value.clone(),
            row: self.filter_option(t, kind, &value.value, value.value.clone(), value.count, cx),
            name: value.value.clone(),
            count: value.count,
            on: self.state.library.facet_active(kind, &value.value),
            note: None,
        }
    }

    fn filter_authors(
        &self,
        t: &Theme,
        panels: &Entity<FilterMore>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if self.state.library.facets.authors.is_empty() {
            return None;
        }
        let colors = &t.colors;
        let rows = self.state.library.filter_author_rows();
        let name = find_name(
            text!("window-find-author-placeholder"),
            &self.state.library.filter_panel.author_find,
            rows.len(),
            self.state.library.facets.authors.len(),
            |find, shown, total| {
                text!(
                    "library-filter-find-author-cut",
                    find = find,
                    shown = shown,
                    total = total
                )
            },
        );
        self.inputs
            .author_find
            .update(cx, |input, _| input.set_a11y_label(name));
        let focused = self.inputs.author_find.focus_handle(cx).is_focused(window);
        let find = ui::field(t, focused)
            .h(px(28.))
            .mb(px(4.))
            .child(icon(Icon::Search, 13., c(colors.icon)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(12.5))
                    .child(self.inputs.author_find.clone()),
            );
        let mut d = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(filter_heading(t, text!("library-filter-author"), None))
            .child(find);
        if rows.is_empty() {
            d = d.child(
                ui::sm(t)
                    .text_color(c(colors.ink_2))
                    .py(px(5.))
                    .child(text!("library-filter-no-author")),
            );
        }
        let items: Vec<ListCheck> = rows
            .into_iter()
            .map(|value| self.list_check(t, FacetKind::Author, value, cx))
            .collect();
        if !items.is_empty() {
            let focus = panels.read(cx).author.clone();
            d = d.child(self.check_list(CheckList::Author, panels, &focus, items, cx));
        }
        if let Some(more) = self.state.library.filter_authors_more() {
            d = d.child(
                ui::sm(t)
                    .debug_selector(|| "filter-authors-more".into())
                    .pt(px(2.))
                    .text_color(c(colors.ink_2))
                    .child(more),
            );
        }
        Some(d)
    }

    /// The Series section: one choice, in a select with "Any series" first
    /// (`LibraryState::choose_series`).
    fn filter_series(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let series = &self.state.library.facets.series;
        if series.is_empty() {
            return None;
        }
        let colors = &t.colors;
        let chosen = self.state.library.query.filter.series.clone();
        let note = if chosen.is_some() {
            text!("library-filter-one-chosen")
        } else {
            text!("library-filter-none-chosen")
        };
        let open = self.state.library.filter_panel.series_open;
        // `inp sel sm` with `min-height: 28px`: `.inp` sets `font: inherit` after `.sm`, so
        // the select has the text of the panel (13.5 px on 20 px lines) and the padding of
        // `.inp`: 32 px high (`LibraryFilter.dc.html`).
        let select = div()
            .id("filter-series")
            .debug_selector(|| "filter-series".into())
            .flex()
            .items_center()
            .gap(px(8.))
            .min_h(px(28.))
            .px(px(10.))
            .py(px(5.))
            .rounded(px(8.))
            .border_1()
            .border_color(c(colors.ctrl_line))
            .bg(c(colors.ctrl))
            .text_size(px(13.5))
            .line_height(px(20.))
            .cursor_pointer()
            .child(
                div().flex_1().min_w_0().child(crate::fit::fit_text(
                    chosen
                        .clone()
                        .unwrap_or_else(|| text!("library-filter-any-series").into()),
                    1,
                )),
            )
            // The `.chev` of the board (`caret.svg`), turned up while the list is open.
            .child(icon(
                if open { Icon::ChevronUp } else { Icon::Caret },
                12.,
                c(colors.icon),
            ))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.state.library.filter_panel.series_open =
                    !this.state.library.filter_panel.series_open;
                cx.notify();
            }));
        let mut d = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(filter_heading(
                t,
                text!("library-filter-series"),
                Some(note),
            ))
            .child(select);
        if open {
            let mut list = div().flex().flex_col().pt(px(4.));
            list = list.child(
                filter_row(t, "series-any")
                    .a11y(
                        gpui::A11y::labeled(
                            gpui::Role::RadioButton,
                            text!("library-filter-any-series"),
                        )
                        .toggled(chosen.is_none()),
                    )
                    .child(ui::radio(t, chosen.is_none()).a11y_hidden())
                    .child(text!("library-filter-any-series"))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.state.library.choose_series(None);
                        this.refresh(cx);
                    })),
            );
            for value in series {
                let text = value.value.clone();
                let on = chosen.as_deref() == Some(value.value.as_str());
                list = list.child(
                    filter_row(t, SharedString::from(format!("series-{}", value.value)))
                        .a11y(
                            gpui::A11y::labeled(
                                gpui::Role::RadioButton,
                                text!(
                                    "library-filter-option-spoken",
                                    name = value.value.as_str(),
                                    books = state::books_text(value.count.into())
                                ),
                            )
                            .toggled(on),
                        )
                        .child(ui::radio(t, on).a11y_hidden())
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(crate::fit::fit_text(value.value.clone(), 1)),
                        )
                        .child(filter_count(t, &value.value, value.count))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.state.library.choose_series(Some(&text));
                            this.refresh(cx);
                        })),
                );
            }
            d = d.child(list);
        }
        Some(d)
    }

    fn filter_languages(
        &self,
        t: &Theme,
        panels: &Entity<FilterMore>,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let languages = self.state.library.filter_language_rows();
        if languages.is_empty() {
            return None;
        }
        let items = languages
            .into_iter()
            .map(|chip| {
                let code = chip.value.clone();
                let on = self
                    .state
                    .library
                    .facet_active(FacetKind::Language, &chip.value);
                PanelChip {
                    chip: ui::round_chip(
                        t,
                        SharedString::from(format!("language-{}", chip.value)),
                        &chip.label,
                        None,
                        on,
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.toggle_facet(FacetKind::Language, &code, cx)
                        },
                    )),
                    value: chip.value,
                    on,
                    spoken: chip.spoken,
                }
            })
            .collect();
        let chips = self.chip_panel(ChipPanel::Language, panels, items, cx);
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(filter_heading(t, text!("library-filter-language"), None))
                .child(chips),
        )
    }

    fn filter_formats(
        &self,
        t: &Theme,
        panels: &Entity<FilterMore>,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if !self.state.library.shows_format_filter() {
            return None;
        }
        let items = self
            .state
            .library
            .filter_format_rows()
            .into_iter()
            .map(|(kind, chip)| {
                let value = kind.value();
                let on = self.state.library.facet_active(FacetKind::Format, value);
                PanelChip {
                    chip: ui::round_chip(
                        t,
                        SharedString::from(format!("format-{value}")),
                        &chip.label,
                        None,
                        on,
                    )
                    .debug_selector(move || format!("filter-format-{value}"))
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.toggle_facet(FacetKind::Format, value, cx)
                        },
                    )),
                    value: value.to_owned(),
                    on,
                    spoken: chip.spoken,
                }
            })
            .collect();
        let chips = self.chip_panel(ChipPanel::Format, panels, items, cx);
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(filter_heading(t, text!("library-filter-format"), None))
                .child(chips),
        )
    }

    /// The chips of a panel of the Filter panel as one tab stop ([`FilterMore`]): the chip
    /// under the cursor of the panel holds the focus of the panel, Left and Right move the
    /// cursor, and each chip says its place. The first chip also says the keys.
    fn chip_panel(
        &self,
        panel: ChipPanel,
        panels: &Entity<FilterMore>,
        items: Vec<PanelChip>,
        cx: &mut Context<Self>,
    ) -> Div {
        let values: Vec<String> = items.iter().map(|item| item.value.clone()).collect();
        let (focus, at) = {
            let more = panels.read(cx);
            let at = panel
                .at(more)
                .and_then(|at| values.iter().position(|v| v == at))
                .unwrap_or(0);
            (panel.focus(more).clone(), at)
        };
        let count = values.len();
        let mut chips = div().flex().flex_wrap().gap(px(6.));
        for (index, item) in items.into_iter().enumerate() {
            let place = if index == 0 && count > 1 {
                text!("library-filter-chip-first", count = count)
            } else {
                text!(
                    "library-filter-chip-place",
                    index = index + 1,
                    count = count
                )
            };
            let value = item.value;
            let cursor = panels.clone();
            let chip = item
                .chip
                .a11y(
                    gpui::A11y::labeled(gpui::Role::Button, item.spoken)
                        .toggled(item.on)
                        .description(place),
                )
                // A press moves the cursor of the panel to the chip.
                .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                    let value = value.clone();
                    cursor.update(cx, |more, _| panel.set_at(more, Some(value)));
                }));
            chips = chips.child(ui::roving(chip, index == at, &focus));
        }
        let panels = panels.clone();
        chips.on_key_down(
            cx.listener(move |_, event: &gpui::KeyDownEvent, window, cx| {
                if values.is_empty() || !focus.is_focused(window) {
                    return;
                }
                let Some(step) = chip_step(event) else {
                    return;
                };
                let now = panel
                    .at(panels.read(cx))
                    .and_then(|at| values.iter().position(|v| v == at))
                    .unwrap_or(0);
                let next = (now as isize + step).rem_euclid(values.len() as isize) as usize;
                let value = values.get(next).cloned();
                panels.update(cx, |more, _| panel.set_at(more, value));
                window.focus(&focus);
                cx.notify();
                cx.stop_propagation();
            }),
        )
    }

    fn filter_device(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let (line, books) = self.state.sync.only_on_device_row()?;
        Some(
            div().child(
                filter_row(t, "only-on-device")
                    .h_auto()
                    .py(px(4.))
                    .child(ui::switch(
                        t,
                        "only-on-device-switch",
                        self.state.sync.only_on_device,
                    ))
                    .child(
                        div().flex().flex_col().child(line).child(
                            ui::sm(t)
                                .text_color(c(t.colors.ink_2))
                                .child(state::books_text(books)),
                        ),
                    )
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_only_on_device(cx)),
                    ),
            ),
        )
    }

    /// A checkbox row of the Filter panel (`.fo`): the check, the value, its books. Its
    /// list gives it its node for a screen reader ([`Self::check_list`]).
    fn filter_option(
        &self,
        t: &Theme,
        kind: FacetKind,
        value: &str,
        shown: String,
        count: u32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let on = self.state.library.facet_active(kind, value);
        let text = value.to_owned();
        filter_row(t, SharedString::from(shelf_key(kind, value)))
            .child(ui::check(t, if on { ui::Check::On } else { ui::Check::Off }).a11y_hidden())
            // A name ends with "…" where its room ends: `truncate` measured another
            // width than it drew on Windows and cut the last letter of a long name
            // ("García Márquez") without "…" (`docs/ui/gpui.md`, "Truncation").
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(crate::fit::fit_text(shown, 1)),
            )
            .child(filter_count(t, value, count))
            .on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_facet(kind, &text, cx)),
            )
    }

    /// A shelf by hand with its pencil (`LibraryFilter.dc.html`): the pencil opens the
    /// sheet with its name, to rename or delete it (`LibraryShelfEdit.dc.html`).
    fn filter_hand_shelf(
        &self,
        t: &Theme,
        row: state::ShelfRow<'_>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let on = self.state.library.facet_active(row.kind, row.value);
        let shelf = row.value.to_owned();
        let edited = shelf.clone();
        let pencil = crate::smart::sheet::plain_icon(
            t,
            SharedString::from(format!("shelf-edit-{shelf}")),
            Icon::Edit,
            24.,
        )
        // The pencil says what it does: a second button of the name of the shelf said
        // nothing (as the pencil of a smart shelf).
        .a11y(gpui::A11y::labeled(
            gpui::Role::Button,
            text!("smart-title-shelf"),
        ))
        .debug_selector({
            let selector = format!("shelf-pencil {shelf}");
            move || selector.clone()
        })
        .mr(px(-6.))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            cx.stop_propagation();
            this.edit_hand_shelf(&edited, cx);
        }));
        // Its list gives it its node for a screen reader ([`Self::check_list`]).
        filter_row(t, SharedString::from(shelf_key(FacetKind::Shelf, &shelf)))
            .child(ui::check(t, if on { ui::Check::On } else { ui::Check::Off }).a11y_hidden())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(crate::fit::fit_text(row.name.to_owned(), 1)),
            )
            .child(pencil)
            .child(
                div()
                    .flex_none()
                    .min_w(px(24.))
                    .flex()
                    .justify_end()
                    .child(filter_count(t, row.value, row.count)),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.toggle_facet(FacetKind::Shelf, &shelf, cx)
            }))
    }

    fn filter_smart_shelf(
        &self,
        t: &Theme,
        row: state::ShelfRow<'_>,
        can_edit: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let on = self.state.library.facet_active(row.kind, row.value);
        let id = row.value.to_owned();
        let shelf = self
            .state
            .library
            .facets
            .smart_shelves
            .iter()
            .find(|s| s.id == row.value)
            .cloned();
        // The pencil says what it edits: Orca reads a pencil without a name as a second
        // button of the name of the shelf (`docs/ui/accessibility.md`, "The robots").
        let edit = text!("library-edit-smart-shelf", name = row.name);
        let pencil = can_edit.then(|| {
            crate::smart::sheet::plain_icon(
                t,
                SharedString::from(format!("smart-edit-{id}")),
                Icon::Edit,
                24.,
            )
            .a11y(gpui::A11y::labeled(gpui::Role::Button, edit))
            .debug_selector({
                let selector = format!("smart-pencil {id}");
                move || selector.clone()
            })
            .mr(px(-6.))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                if let Some(shelf) = &shelf {
                    this.edit_smart_shelf(shelf, cx);
                }
            }))
        });
        // The check box says that the shelf is a smart shelf, as its icon shows (its note
        // in `filter_shelves`), not what a plain shelf says (`docs/ui/accessibility.md`, "The
        // robots").
        filter_row(t, SharedString::from(shelf_key(FacetKind::SmartShelf, &id)))
            .child(ui::check(t, if on { ui::Check::On } else { ui::Check::Off }).a11y_hidden())
            .child(
                div()
                    .flex_none()
                    .mr(px(-4.))
                    .child(icon(Icon::Smart, 13., c(t.colors.icon))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(crate::fit::fit_text(row.name.to_owned(), 1)),
            )
            .children(pencil)
            .child(
                div()
                    .flex_none()
                    .min_w(px(24.))
                    .flex()
                    .justify_end()
                    .child(filter_count(t, row.value, row.count)),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.toggle_facet(FacetKind::SmartShelf, &id, cx)
            }))
    }

    /// The row under the controls while filters are on (`LibraryFilter.dc.html`):
    /// "Showing 4 of 412 books:" (the books that show and the books of the library), a chip
    /// for each filter, which a click removes, and "Clear all".
    pub(crate) fn render_filter_chips(&mut self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let chips = self.state.shown_filters();
        if chips.is_empty() {
            self.state.library.forget_showing();
            return None;
        }
        let colors = &t.colors;
        // A screen reader hears how many books show after each change of the filters: each
        // line is a node of its own, so a new count is spoken as it shows
        // (`docs/ui/accessibility.md`, "The robots"). The text in it is not spoken again. The
        // line names the filters after its colon: "Showing 2 of 21 books:" alone ends as if
        // words were missing.
        let line = self.state.showing_line();
        let labels: Vec<String> = chips
            .iter()
            .map(|chip| match chip {
                state::ShownFilter::Facet(chip) => chip.spoken.clone(),
                state::ShownFilter::OnDevice(label) => label.clone(),
            })
            .collect();
        // The words of the line name the chosen status tab too, which also narrows the
        // books. The key leaves the tab out: the tab says its own count, and a change of
        // the tab alone does not say the line again (`LibraryState::showing_speech`).
        let key = ryn_view::library::showing_spoken(&line, &labels);
        let spoken = ryn_view::library::showing_spoken_in_tab(
            &line,
            self.state.library.chosen_status_tab(),
            &labels,
        );
        // The line is said once the rows answer the filters: before, it says the count of
        // the old rows, and a new smart shelf by its ID ("Shelf: 0d144b43-…"). Words that a
        // screen reader said are not live when the line shows again: after the page of a
        // book, a menu, a sheet, or a letter of the search, the line is a new node, and
        // Orca would say the same words again before the focused control
        // (`docs/ui/accessibility.md`, "The robots"). While the rows wait for a new status
        // tab, a live line stays as it was: otherwise it leaves the tree and comes back as
        // a new node with the same words, and Orca says them again after each arrow key on
        // the tabs.
        let speech = if self.state.library.rows_answer_filters() {
            self.state.library.showing_speech(&key, &spoken)
        } else if self.state.library.showing_live().is_some() {
            ShowingSpeech::Saying
        } else {
            ShowingSpeech::Said
        };
        if speech == ShowingSpeech::New {
            let heard = key.clone();
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(ryn_view::library::state::SHOWING_SAID)
                    .await;
                this.update(cx, |view, cx| {
                    view.state.library.showing_heard(&heard);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        // A live line keeps the key and the words that it showed with: a live node whose
        // name changes is said again.
        let live = match speech {
            ShowingSpeech::Said => None,
            _ => self
                .state
                .library
                .showing_live()
                .map(|said| (said.key.clone(), said.words.clone())),
        };
        let fresh = live.is_some();
        let node_key = live.as_ref().map_or(key.as_str(), |(key, _)| key.as_str());
        let node_key = super::words_key(node_key);
        let showing = match &live {
            Some((_, words)) => gpui::A11y::new(gpui::Role::Status)
                .label(words.clone())
                .live(gpui::Live::Polite),
            None => gpui::A11y::new(gpui::Role::GenericContainer).live(gpui::Live::Off),
        };
        // While the Filter panel is open, the chips wrap before it: the panel stands over
        // the right end of the row (`filter_panel_spot`).
        let panel_open = self.desk.menu == Some(Menu::Filter);
        let mut row = div()
            .debug_selector(|| "filter-chips".into())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .when(panel_open, |d| d.pr(px(CHIPS_BESIDE_PANEL)))
            .child(
                div()
                    // A line that waited is a new node once it is said.
                    .id((
                        if fresh {
                            "filter-showing"
                        } else {
                            "filter-showing-wait"
                        },
                        node_key,
                    ))
                    .a11y(showing)
                    .child(
                        ui::sm(t)
                            .a11y(
                                gpui::A11y::new(gpui::Role::GenericContainer).live(gpui::Live::Off),
                            )
                            .text_color(c(colors.ink_2))
                            .child(line),
                    ),
            );
        let close = || {
            div()
                .mr(px(-4.))
                .opacity(0.7)
                .child(icon(Icon::Close, 12., c(colors.accent_ink)))
        };
        // A chip takes its filter away: it is a button that says so, not a toggle that is
        // on. Flat review read a stray "pressed" after the line.
        let chip_a11y = |label: &str| {
            gpui::A11y::labeled(gpui::Role::Button, label.to_owned())
                .description(text!("library-filter-chip-description"))
        };
        // A chip goes with its filter: the books take the focus, not the search at the top
        // of the window (`docs/ui/accessibility.md`, "The robots").
        let to_books = |this: &mut Self| {
            this.desk.book_cursor = None;
            this.book.focus_books = true;
        };
        for (index, chip) in chips.into_iter().enumerate() {
            let shown = match chip {
                state::ShownFilter::Facet(chip) => {
                    let (kind, value) = (chip.kind, chip.value.clone());
                    let press = cx.listener(move |this, _: &ClickEvent, _, cx| {
                        to_books(this);
                        this.toggle_facet(kind, &value, cx)
                    });
                    ui::round_chip(t, ("filter-chip", index), &chip.label, None, true)
                        .a11y(chip_a11y(&chip.spoken))
                        .on_click(press)
                }
                state::ShownFilter::OnDevice(label) => {
                    let press = cx.listener(move |this, _: &ClickEvent, _, cx| {
                        to_books(this);
                        this.toggle_only_on_device(cx)
                    });
                    ui::round_chip(t, "filter-chip-device", &label, None, true)
                        .a11y(chip_a11y(&label))
                        .on_click(press)
                }
            };
            row = row.child(shown.child(close()));
        }
        Some(row.child(self.clear_all_button(t, "chips-clear-all", true, cx)))
    }

    /// The sort (`.menu` "Sort by"), then the direction.
    fn sort_menu(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut menu = ui::menu(t, "sort-menu")
            .debug_selector(|| "sort-menu".into())
            .w(px(240.))
            .child(ui::menu_heading(t, text!("library-sort-by")));
        let query = &self.state.library.query;
        for key in state::SORT_KEYS {
            let on = query.sort == key;
            menu = menu.child(
                ui::menu_item(
                    t,
                    SharedString::from(format!("sort-{key:?}")),
                    key.label(),
                    on,
                )
                // Each sort is a choice of one: a screen reader hears which is on.
                .a11y(gpui::A11y::new(gpui::Role::MenuItemRadio).toggled(on))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.sort_by(key, cx))),
            );
        }
        menu = menu.child(ui::menu_rule(t));
        for (label, descending) in state::sort_order_rows(query.sort) {
            let id = if descending {
                "sort-descending"
            } else {
                "sort-ascending"
            };
            let on = query.descending == descending;
            menu = menu.child(
                ui::menu_item(t, id, label, on)
                    .a11y(gpui::A11y::new(gpui::Role::MenuItemRadio).toggled(on))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_descending(descending, cx)
                    })),
            );
        }
        let group = self.state.appearance.group_series;
        menu.child(ui::menu_rule(t))
            .child(
                ui::menu_switch(
                    t,
                    "group-series",
                    text!("library-group-series"),
                    text!("library-group-series-line"),
                    group,
                )
                // The switch names itself from its two lines with a pause between them:
                // "Group series, One tile for each series" (`ui::menu_switch`).
                .on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_group_series(!group, cx)
                    }),
                ),
            )
            .into_any_element()
    }
}

/// A section of the Filter panel (`.fsec`): 12 px by 14 px in, a line above it after the
/// first.
fn filter_section(t: &Theme, line: bool) -> Div {
    let d = div().flex().flex_col().py(px(12.)).px(px(14.));
    if line {
        d.border_t_1().border_color(c(t.colors.line))
    } else {
        d
    }
}

/// The heading of a Filter section (`.fsec .h`): 12 px 600 in `ink-2`, a note on the
/// right.
fn filter_heading(t: &Theme, title: &str, note: Option<&str>) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .pb(px(4.))
        .text_size(px(12.))
        .line_height(px(20.))
        .font_weight(FontWeight(600.))
        .text_color(c(t.colors.ink_2))
        .child(title.to_owned())
        .children(note.map(|n| div().font_weight(FontWeight(400.)).child(n.to_owned())))
}

/// A row of the Filter panel (`.fo`): 30 px, 6 px in, radius 6, `hover` under the
/// pointer.
fn filter_row(t: &Theme, id: impl Into<gpui::ElementId>) -> Stateful<Div> {
    let hover = t.colors.hover;
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(10.))
        .h(px(30.))
        .px(px(6.))
        .mx(px(-6.))
        .rounded(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(c(hover)))
}

/// The key of a row of the Shelf, the Tag, or the Author section: its kind and its value.
/// It is also the element id of the row.
fn shelf_key(kind: FacetKind, value: &str) -> String {
    format!("{kind:?}-{value}")
}

/// A checkbox row of the Filter panel for a screen reader: the value and its books,
/// "Poetry, 3 books", and whether it is on. The row is the checkbox, so each row is one
/// stop with one name (`docs/ui/accessibility.md`, "The robots").
fn filter_option_a11y(name: &str, count: u32, on: bool) -> gpui::A11y {
    gpui::A11y::labeled(
        gpui::Role::CheckBox,
        text!(
            "library-filter-option-spoken",
            name = name,
            books = state::books_text(count.into())
        ),
    )
    .toggled(on)
}

/// The name of the find field of the Author or the Tag section for a screen reader: its
/// placeholder (`find`), and while the section shows only some of the values (`shown` of
/// `total`, with no text in the field), that it does and that the field finds the others
/// (`cut`), as "Show all" does for the Shelf section (`docs/ui/accessibility.md`, "The
/// robots").
fn find_name(
    find: &str,
    text: &str,
    shown: usize,
    total: usize,
    cut: impl FnOnce(&str, usize, usize) -> String,
) -> String {
    if text.trim().is_empty() && shown < total {
        cut(find, shown, total)
    } else {
        find.to_owned()
    }
}

/// The books of a Filter row (`.fo .n`): 12 px in `ink-2`, on the right.
fn filter_count(t: &Theme, value: &str, count: u32) -> Div {
    // Not UI text: a selector of the tests.
    let selector = format!("filter-count {value}");
    div()
        .debug_selector(move || selector.clone())
        .ml_auto()
        .flex_none()
        .text_size(px(12.))
        .text_color(c(t.colors.ink_2))
        .tnum()
        .child(state::grouped(count.into()))
}

/// The place of the Filter panel (`.fp`): 34 px under the top of the row of controls,
/// and 4 px past its right end, that is 24 px from the right of the window.
fn filter_panel_spot(menu: AnyElement) -> Div {
    div().absolute().top(px(34.)).right(px(-4.)).size_0().child(
        deferred(
            anchored()
                .anchor(Corner::TopRight)
                .snap_to_window_with_margin(px(8.))
                .child(menu),
        )
        .with_priority(2),
    )
}
