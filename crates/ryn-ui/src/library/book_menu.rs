use gpui::{Modifiers, Pixels, Point, point};
use ryn_text::text;
use ryn_view::library::book_menu::{BookMenuItem, BookMenuOf};
use ryn_view::state::PrimaryAction;

use crate::window::prelude::*;

const WIDTH: f32 = 260.;

/// On macOS, a Control-click is the secondary click.
pub(crate) fn control_click(modifiers: Modifiers) -> bool {
    cfg!(target_os = "macos") && modifiers.control
}

impl LibraryWindow {
    pub(crate) fn book_menu_at(&mut self, book: BookId, at: Point<Pixels>, cx: &mut Context<Self>) {
        let spot = MenuSpot::Pointer(
            f32::from(at.x).round() as i32,
            f32::from(at.y).round() as i32,
        );
        self.open_book_menu(book, spot, cx);
    }

    pub fn open_book_menu(&mut self, book: BookId, spot: MenuSpot, cx: &mut Context<Self>) {
        self.desk.hovered_book = None;
        if self.state.screen == Screen::Library {
            self.desk.book_cursor = Some(book);
        }
        match self.state.book_menu_of(book) {
            BookMenuOf::Away => self.book_not_available(book, cx),
            BookMenuOf::Selection => {
                self.desk.menu = Some(Menu::Library(LibraryMenu::Selection, spot));
                cx.notify();
            }
            BookMenuOf::Book(book) => {
                self.leave_highlights_of_other(book, cx);
                self.book.more_sub.close();
                self.desk.menu = Some(Menu::Library(LibraryMenu::Book, spot));
                self.load_detail(book, cx);
                cx.notify();
            }
        }
    }

    pub(crate) fn open_menu_book(&self) -> Option<BookId> {
        match self.desk.menu {
            Some(Menu::Library(LibraryMenu::Book, _)) => self.state.book.picked,
            _ => self.book_menu_in_place().map(|(book, _)| book),
        }
    }

    pub(crate) fn read_privately(&mut self, cx: &mut Context<Self>) {
        let menu = self.open_menu_book();
        let Some(book) = self.state.read_privately_book(menu) else {
            return;
        };
        let other = self.state.book.selected != Some(book);
        if other && self.state.book_away(book) {
            self.book_not_available(book, cx);
            return;
        }
        self.close_more(cx);
        if menu.is_some() {
            self.book.in_place = None;
        }
        if other {
            self.state.hold_book_menu(book);
            self.leave_highlights_of_other(book, cx);
            self.load_detail(book, cx);
        }
        self.open_reader_as(true, cx);
    }

    pub(crate) fn render_library_menu(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let Some(Menu::Library(kind, MenuSpot::Pointer(x, y))) = self.desk.menu else {
            return None;
        };
        let menu = self.library_menu(t, kind, cx)?;
        Some(
            deferred(
                anchored()
                    .position(point(px(x as f32), px(y as f32)))
                    .child(menu),
            )
            .with_priority(2)
            .into_any_element(),
        )
    }

    pub(crate) fn library_menu_at_book(
        &self,
        t: &Theme,
        book: BookId,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let Some(Menu::Library(kind, MenuSpot::Book(at))) = self.desk.menu else {
            return None;
        };
        if at != book {
            return None;
        }
        let menu = self.library_menu(t, kind, cx)?;
        Some(
            div()
                .absolute()
                .size_0()
                .child(deferred(anchored().child(menu)).with_priority(2)),
        )
    }

    fn library_menu(
        &self,
        t: &Theme,
        kind: LibraryMenu,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !matches!(self.state.screen, Screen::Library | Screen::Series) {
            return None;
        }
        if kind == LibraryMenu::Selection {
            return Some(self.selection_more_menu(t, cx).into_any_element());
        }
        let detail = self
            .state
            .book
            .detail
            .as_ref()
            .filter(|d| self.state.book.picked == Some(d.row.id))?;
        Some(match kind {
            LibraryMenu::Shelves => self.shelves_menu(t, detail, cx),
            _ => self.book_menu_items(t, detail, cx),
        })
    }

    fn book_menu_items(
        &self,
        t: &Theme,
        detail: &BookDetail,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let book = detail.row.id;
        let title = ryn_view::book::short_title(&detail.row.title);
        let mut menu = ui::menu(t, "library-book-menu")
            .a11y(gpui::A11y::labeled(
                gpui::Role::Menu,
                text!("book-more-menu-spoken", title = title),
            ))
            .debug_selector(|| "library-book-menu".into())
            .min_w(px(WIDTH));
        let mut more = Vec::new();
        for item in self.state.book_menu_items(detail) {
            match item {
                BookMenuItem::Open => {
                    menu = menu.child(
                        ui::menu_action("book-menu-open", Icon::Book, text!("library-menu-open"))
                            .build(t)
                            .debug_selector(|| "book-menu-open".into())
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.desk.menu = None;
                                this.select_book(book, cx)
                            })),
                    );
                }
                BookMenuItem::Primary(action) => {
                    let private = action == PrimaryAction::ReadPrivately;
                    let glyph = if private { Icon::EyeOff } else { Icon::Play };
                    menu = menu.child(
                        ui::menu_action("book-menu-read", glyph, action.label())
                            .build(t)
                            .debug_selector(|| "book-menu-read".into())
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.desk.menu = None;
                                this.open_reader_as(private, cx)
                            })),
                    );
                }
                BookMenuItem::More(action) => more.push(action),
            }
        }
        self.more_items(t, detail, menu, more, cx)
            .into_any_element()
    }
}
