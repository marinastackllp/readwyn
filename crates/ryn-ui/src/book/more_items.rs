use ryn_api::BookRow;
use ryn_text::text;
use ryn_view::book::{self as view, MoreAction};

use super::screen::{AfterFocus, InPlace, MENU_MARGIN, status_dot};
use super::submenus::MoreSub;
use crate::edit::sheet::EditStart;
use crate::window::prelude::*;

#[derive(Clone, Copy)]
struct MoreClose {
    pointer: bool,
    place: Option<InPlace>,
    book: BookId,
}

impl MoreClose {
    fn run(self, this: &mut LibraryWindow) {
        if self.pointer
            && let Some(place) = self.place
        {
            this.book.in_place = Some((self.book, place));
        }
        this.desk.menu = None;
        this.book.more_sub.close();
    }
}

impl LibraryWindow {
    pub(crate) fn more_items(
        &self,
        t: &Theme,
        detail: &BookDetail,
        mut m: Stateful<Div>,
        actions: Vec<MoreAction>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let row = &detail.row;
        let place = self.menu_place();
        let in_place = place.is_some();
        let close = MoreClose {
            pointer: self.pointer_menu(),
            place,
            book: row.id,
        };
        let open_sub = self.book.more_sub.open();
        m = m.child(
            self.more_pointer_canvas(cx)
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
        );
        // The open submenu stays outside the part that scrolls, so that its edges do not cut it.
        let menu = m.max_h(px((self.book.window_height - 2. * MENU_MARGIN).max(0.)));
        let mut m = div()
            .id("more-items")
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_y_scroll();
        for action in actions {
            m = match action {
                MoreAction::Rule => m.child(ui::menu_rule(t)),
                MoreAction::ReadPrivately => m.child(self.read_privately_item(t, close, cx)),
                MoreAction::Listen => m.child(self.listen_item(t, detail, close, cx)),
                MoreAction::Status => m.child(self.more_sub_item(t, row, MoreSub::Status, cx)),
                MoreAction::Shelves => m.child(self.more_sub_item(t, row, MoreSub::Shelves, cx)),
                MoreAction::Rating => m.child(self.more_sub_item(t, row, MoreSub::Rating, cx)),
                MoreAction::SetProgress => m.child(self.set_progress_item(t, row, close, cx)),
                MoreAction::Highlights => m.child(self.highlights_item(t, detail, close, cx)),
                MoreAction::ShareReview => {
                    m.child(self.share_review_item(t, detail, close, in_place, cx))
                }
                MoreAction::AvailableOffline => {
                    m.child(self.available_offline_item(t, detail, close, cx))
                }
                MoreAction::EditDetails => m.child(self.edit_details_item(t, close, in_place, cx)),
                MoreAction::FetchMetadata => {
                    m.child(self.fetch_metadata_item(t, close, in_place, cx))
                }
                MoreAction::CountWords => m.child(self.count_words_item(t, close, cx)),
                MoreAction::Split => m.child(self.split_item(t, close, in_place, cx)),
                MoreAction::CreateAudiobook => {
                    match self.create_audiobook_item(t, row.id, in_place, cx) {
                        Some(item) => m.child(item),
                        None => m,
                    }
                }
                MoreAction::MergeWithOthers => m.child(self.merge_item(t, cx)),
                MoreAction::SendToDevice => {
                    m.child(self.send_to_device_item(t, detail, close, in_place, cx))
                }
                MoreAction::RemoveFromDevice => {
                    match self.remove_from_device_item(t, row, close, in_place, cx) {
                        Some(item) => m.child(item),
                        None => m,
                    }
                }
                MoreAction::SendProgress => {
                    m.children(self.send_progress_items(t, detail, close, in_place, cx))
                }
                MoreAction::ShowInFinder => m.child(self.show_in_finder_item(t, close, cx)),
                MoreAction::OpenFile => m.child(self.open_file_item(t, detail, close, cx)),
                MoreAction::Remove => m.child(self.remove_item(t, close, in_place, cx)),
            };
        }
        let mut m = menu.child(m);
        // The open submenu comes last, so that the arrow keys and Tab stay in it: the items before
        // it leave the tab order while it is open.
        if let Some(sub) = open_sub
            && let Some(submenu) = self.more_submenu(t, detail, sub, cx)
        {
            m = m.child(submenu);
        }
        m
    }

    fn read_privately_item(
        &self,
        t: &Theme,
        close: MoreClose,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.more_action("read-privately", Icon::EyeOff, text!("book-read-privately"))
            .kbd("⌥⌘R")
            .build(t)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                close.run(this);
                this.book.in_place = None;
                this.open_reader_as(true, cx)
            }))
    }

    fn listen_item(
        &self,
        t: &Theme,
        detail: &BookDetail,
        close: MoreClose,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let mut item = self.more_action("listen", Icon::Headphones, text!("book-menu-listen"));
        let voice = ryn_view::listen::model::listen_item_line(
            detail.narrated,
            self.state.book.audiobook_of(detail.row.id),
        );
        if let Some((shown, _)) = &voice {
            item = item.second_line(shown.clone());
        }
        let mut item = item.build(t);
        if let Some((_, spoken)) = voice {
            item = item.a11y(gpui::A11y::labeled(gpui::Role::MenuItem, spoken));
        }
        item.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            close.run(this);
            this.book.in_place = None;
            this.open_reader_to_listen(None, cx)
        }))
    }

    fn more_sub_item(
        &self,
        t: &Theme,
        row: &BookRow,
        sub: MoreSub,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let open = self.book.more_sub.open() == Some(sub);
        let sub_keys = text!("book-menu-submenu-keys");
        match sub {
            MoreSub::Status => {
                let dot = row.status.map_or(t.colors.ctrl_line, |s| status_dot(t, s));
                let label = view::status_button(row.status);
                self.more_parent(t, sub, ui::MenuLead::Dot(dot), &label, sub_keys, open, cx)
            }
            MoreSub::Shelves => self.more_parent(
                t,
                sub,
                ui::MenuLead::Icon(Icon::Library),
                text!("book-add-to-shelf"),
                sub_keys,
                open,
                cx,
            ),
            MoreSub::Rating => self.more_parent(
                t,
                sub,
                ui::MenuLead::Icon(Icon::StarOutline),
                &view::rating_item(row.rating),
                sub_keys,
                open,
                cx,
            ),
        }
    }

    fn set_progress_item(
        &self,
        t: &Theme,
        row: &BookRow,
        close: MoreClose,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.more_action(
            "set-progress",
            Icon::Progress,
            text!("book-menu-set-progress"),
        )
        .second_line(view::progress_item_line(row.percent_read))
        .build(t)
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            close.run(this);
            if !this.open_page_of_menu(AfterFocus::Progress, cx) {
                this.keep_held_page();
                this.set_book_tab(BookTab::Details, window, cx);
                this.focus_progress_later(window, cx);
            }
        }))
    }

    fn highlights_item(
        &self,
        t: &Theme,
        detail: &BookDetail,
        close: MoreClose,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.more_action(
            "highlights-item",
            Icon::Notebook,
            text!("book-menu-highlights"),
        )
        .second_line(view::highlights_item_line(detail))
        .build(t)
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            close.run(this);
            if !this.open_page_of_menu(AfterFocus::Highlights, cx) {
                this.keep_held_page();
                this.set_book_tab(BookTab::Highlights, window, cx);
            }
        }))
    }

    fn share_review_item(
        &self,
        t: &Theme,
        detail: &BookDetail,
        close: MoreClose,
        in_place: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let detail = detail.clone();
        self.more_action(
            "share-review-item",
            Icon::Upload,
            text!("book-menu-share-review"),
        )
        .build(t)
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            close.run(this);
            this.open_review_share(&detail, in_place, window, cx)
        }))
    }

    fn available_offline_item(
        &self,
        t: &Theme,
        detail: &BookDetail,
        close: MoreClose,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let offline = self.state.library.offline.contains(&detail.row.id);
        self.more_action(
            "available-offline",
            Icon::Download,
            text!("book-available-offline"),
        )
        .second_line(view::offline_line(offline, detail))
        .chosen(offline)
        .build(t)
        .a11y(
            gpui::A11y::labeled(
                gpui::Role::MenuItemCheckBox,
                text!("book-available-offline"),
            )
            .toggled(offline)
            .description(view::offline_line(offline, detail)),
        )
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            close.run(this);
            this.set_available_offline(!offline, cx)
        }))
    }

    fn edit_details_item(
        &self,
        t: &Theme,
        close: MoreClose,
        in_place: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.more_action(
            "edit-details-item",
            Icon::Edit,
            text!("book-edit-details-menu"),
        )
        .kbd("⌘E")
        .build(t)
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            if in_place && let Some(detail) = this.state.book.detail.clone() {
                close.run(this);
                this.open_edit_of_page(&detail, EditStart::Fields, window, cx);
            } else {
                this.open_edit(window, cx)
            }
        }))
    }

    fn fetch_metadata_item(
        &self,
        t: &Theme,
        close: MoreClose,
        in_place: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.more_action("fetch", Icon::Fetch, text!("book-fetch-metadata"))
            .second_line(text!("book-fetch-metadata-line"))
            .build(t)
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                if in_place && let Some(detail) = this.state.book.detail.clone() {
                    close.run(this);
                    this.open_edit_of_page(&detail, EditStart::Metadata, window, cx);
                } else {
                    this.fetch_into_edit(window, cx)
                }
            }))
    }

    fn count_words_item(
        &self,
        t: &Theme,
        close: MoreClose,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.more_action("count", Icon::Lines, text!("book-count-words"))
            .build(t)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                close.run(this);
                this.count_words(cx)
            }))
    }

    fn split_item(
        &self,
        t: &Theme,
        close: MoreClose,
        in_place: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.more_action("split-book", Icon::Split, text!("book-split"))
            .second_line(text!("book-split-line"))
            .build(t)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                close.run(this);
                this.book.split_in_place = in_place;
                this.open_split(cx)
            }))
    }

    fn merge_item(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        self.more_action(
            "merge-with-others",
            Icon::Merge,
            text!("book-merge-with-others"),
        )
        .build(t)
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.merge_with_others(cx)))
    }

    fn send_to_device_item(
        &self,
        t: &Theme,
        detail: &BookDetail,
        close: MoreClose,
        in_place: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let book = detail.row.id;
        self.more_action(
            "send",
            Icon::Send,
            view::send_label(self.state.sync.on_device(book)),
        )
        .second_line(view::device_short_name(self.state.sync.device()))
        .build(t)
        .debug_selector(|| "send-to-device-item".into())
        .a11y(
            gpui::A11y::labeled(
                gpui::Role::MenuItem,
                view::send_label(self.state.sync.on_device(book)),
            )
            .description(view::send_description(
                self.state.sync.device(),
                self.state.sync.shown_options(),
                detail,
            )),
        )
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            close.run(this);
            if this.state.sync.on_device(book) {
                this.ask_send_again(in_place, window, cx)
            } else {
                this.send_to_device(cx)
            }
        }))
    }

    fn remove_from_device_item(
        &self,
        t: &Theme,
        row: &BookRow,
        close: MoreClose,
        in_place: bool,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let file = self.state.book_device_file(row.id)?.clone();
        Some(
            self.more_action(
                "remove-from-device",
                Icon::DeviceOut,
                text!("book-remove-from-device"),
            )
            .second_line(view::remove_from_device_line(&file.device_name))
            .build(t)
            .debug_selector(|| "remove-from-device-item".into())
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                close.run(this);
                this.ask_remove_from_device(file.clone(), in_place, window, cx)
            })),
        )
    }

    fn send_progress_items(
        &self,
        t: &Theme,
        detail: &BookDetail,
        close: MoreClose,
        in_place: bool,
        cx: &mut Context<Self>,
    ) -> Vec<Stateful<Div>> {
        let mut items = Vec::new();
        for (n, item) in self
            .state
            .book_progress_items(detail)
            .into_iter()
            .enumerate()
        {
            let service = item.service.clone();
            let enabled = item.enabled;
            items.push(
                self.more_action(("send-progress", n), Icon::Upload, item.label)
                    .second_line(item.line)
                    .disabled(!enabled)
                    .build(t)
                    .debug_selector(move || format!("send-progress {n}"))
                    .when(enabled, |d| {
                        d.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            close.run(this);
                            this.book.alert_in_place = in_place;
                            if this.state.ask_send_progress(&service) {
                                window.focus(&this.book.alert_focus);
                            }
                            cx.notify();
                        }))
                    }),
            );
        }
        items
    }

    fn show_in_finder_item(
        &self,
        t: &Theme,
        close: MoreClose,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.more_action("show-in-finder", Icon::Folder, text!("book-show-in-finder"))
            .build(t)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                close.run(this);
                this.reveal_book_file(cx)
            }))
    }

    fn open_file_item(
        &self,
        t: &Theme,
        detail: &BookDetail,
        close: MoreClose,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let file = view::shown_file(detail);
        let app = file.and_then(|f| super::default_app::name(&f.path));
        self.more_action(
            "open-file",
            Icon::OpenExternal,
            view::open_in_label(app.as_deref()),
        )
        .second_line(view::default_app_line(file))
        .build(t)
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            close.run(this);
            this.open_book(cx)
        }))
    }

    fn remove_item(
        &self,
        t: &Theme,
        close: MoreClose,
        in_place: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.more_action("remove", Icon::Trash, text!("book-remove-menu"))
            .danger()
            .build(t)
            .debug_selector(|| "remove-item".into())
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                close.run(this);
                this.book.alert_in_place = in_place;
                this.state.book.ask_removal();
                window.focus(&this.book.alert_focus);
                cx.notify();
            }))
    }
}
