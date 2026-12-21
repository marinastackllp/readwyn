//! The submenus of "More actions" (`BookMenu.dc.html`): Status, Add to shelf, and Your
//! rating. A submenu opens on a rest of the pointer on its item, on a press, and on Right
//! ([`ui::SubmenuPointer`], `docs/ui/components.md`, "ui::menu"): `impl LibraryWindow`
//! methods.

use gpui::{Bounds, ElementId, Pixels, Point};
use ryn_text::text;
use ryn_view::book as view;

use super::screen::STATUS_MENU_WIDE;
use crate::window::prelude::*;

/// A submenu of "More actions" (`BookMenu.dc.html`): the statuses, the shelves
/// (`BookMenuShelf.dc.html`), or the ratings (`BookMenuRating.dc.html`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MoreSub {
    Status,
    Shelves,
    Rating,
}

impl MoreSub {
    const ALL: [MoreSub; 3] = [MoreSub::Status, MoreSub::Shelves, MoreSub::Rating];

    fn index(self) -> usize {
        match self {
            MoreSub::Status => 0,
            MoreSub::Shelves => 1,
            MoreSub::Rating => 2,
        }
    }

    /// The width of the submenu (`BookStatusReread.dc.html`, `BookMenuShelf.dc.html`,
    /// `BookMenuRating.dc.html`). A longer item (a translation) makes the submenu wider.
    pub(crate) fn width(self) -> f32 {
        match self {
            MoreSub::Status => STATUS_MENU_WIDE,
            MoreSub::Shelves => 240.,
            MoreSub::Rating => 220.,
        }
    }
}

/// Where the last frame drew "More actions", its items that open a submenu, and the open
/// submenu, and the width of the window: a submenu opens beside its item, at the right of
/// the menu if it has room there, else at the left. The pointer finds its place in them
/// ([`MoreGeometry::place`]).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct MoreGeometry {
    menu: Option<Bounds<Pixels>>,
    items: [Option<Bounds<Pixels>>; 3],
    submenu: Option<Bounds<Pixels>>,
    viewport: f32,
}

impl MoreGeometry {
    /// Where `at` is: in the open submenu, on an item that opens a submenu, on another
    /// place of the menu, or outside both.
    fn place(&self, at: Point<Pixels>) -> ui::MenuPlace<MoreSub> {
        if self.submenu.is_some_and(|b| b.contains(&at)) {
            return ui::MenuPlace::Submenu;
        }
        if !self.menu.is_some_and(|b| b.contains(&at)) {
            return ui::MenuPlace::Outside;
        }
        MoreSub::ALL
            .into_iter()
            .find(|sub| self.items[sub.index()].is_some_and(|b| b.contains(&at)))
            .map_or(ui::MenuPlace::Item, ui::MenuPlace::Parent)
    }
}

/// The gap between a menu and its submenu.
const SUBMENU_GAP: f32 = 4.;
/// The width of the five stars of a choice of the rating submenu
/// (`BookMenuRating.dc.html`).
const RATING_STARS_WIDTH: f32 = 72.;

impl LibraryWindow {
    /// The place of "More actions" in the frame, and the moves of the pointer while it
    /// shows: the first child of the menu. Each move of the pointer, also outside the menu,
    /// goes to [`ui::SubmenuPointer::moved`].
    pub(crate) fn more_pointer_canvas(&self, cx: &mut Context<Self>) -> gpui::Canvas<()> {
        let geometry = self.book.more_geometry.clone();
        let this = cx.entity().downgrade();
        gpui::canvas(
            move |bounds, window, _| {
                // The items and the submenu draw their places after the menu, in this frame.
                geometry.set(MoreGeometry {
                    menu: Some(bounds),
                    items: [None; 3],
                    submenu: None,
                    viewport: f32::from(window.viewport_size().width),
                });
            },
            move |_, _, window, _| {
                window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, window, cx| {
                    if phase == gpui::DispatchPhase::Capture {
                        let _ = this
                            .update(cx, |this, cx| this.more_pointer(event.position, window, cx));
                    }
                });
            },
        )
    }

    /// A move of the pointer while "More actions" shows: a rest that ends opens or closes a
    /// submenu ([`ui::SubmenuPointer`]). The submenu of the shelves stays while its field of
    /// a new shelf has the focus.
    fn more_pointer(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let geometry = self.book.more_geometry.get();
        let held = self.book.more_sub.open() == Some(MoreSub::Shelves)
            && self.inputs.shelf_name.focus_handle(cx).is_focused(window);
        let moved = self
            .book
            .more_sub
            .moved(at, geometry.place(at), geometry.submenu, held);
        if let Some(rest) = moved.rest {
            self.book.more_rest = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(rest.wait).await;
                let _ = this.update(cx, |this, cx| {
                    if this.book.more_sub.rested(rest.token) {
                        cx.notify();
                    }
                });
            });
        }
        if moved.changed {
            cx.notify();
        }
    }

    /// Where the last frame drew the item of "More actions" that opens the submenu `name`
    /// ("status", "shelves", or "rating"): the captures move the pointer to it.
    pub fn more_item_bounds(&self, name: &str) -> Option<Bounds<Pixels>> {
        let sub = match name {
            "status" => MoreSub::Status,
            "shelves" => MoreSub::Shelves,
            "rating" => MoreSub::Rating,
            _ => return None,
        };
        self.book.more_geometry.get().items[sub.index()]
    }

    /// Where the last frame drew the open submenu of "More actions".
    pub fn more_submenu_bounds(&self) -> Option<Bounds<Pixels>> {
        self.book.more_geometry.get().submenu
    }

    /// An action of "More actions": while the pointer passes over it toward an open
    /// submenu, it takes no highlight ([`ui::SubmenuPointer::aiming`]).
    pub(crate) fn more_action(
        &self,
        id: impl Into<ElementId>,
        glyph: Icon,
        label: impl Into<SharedString>,
    ) -> ui::MenuAction {
        ui::menu_action(id, glyph, label).passing(self.book.more_sub.aiming())
    }

    /// An item of "More actions" that opens a submenu: a rest of the pointer, a press, or
    /// Right opens it, and a press keeps it open. It keeps where it is drawn, so that its
    /// submenu opens beside it ([`MoreGeometry`]).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn more_parent(
        &self,
        t: &Theme,
        sub: MoreSub,
        lead: ui::MenuLead,
        label: &str,
        keys: &str,
        open: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let geometry = self.book.more_geometry.clone();
        let id = match sub {
            MoreSub::Status => "more-status",
            MoreSub::Shelves => "more-shelves",
            MoreSub::Rating => "more-rating",
        };
        let passing = self.book.more_sub.aiming();
        ui::menu_parent(t, id, lead, label, keys, open, passing)
            .debug_selector(move || id.into())
            .relative()
            .child(
                gpui::canvas(
                    move |bounds, _, _| {
                        let mut now = geometry.get();
                        now.items[sub.index()] = Some(bounds);
                        geometry.set(now);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "right" && !event.keystroke.modifiers.modified() {
                    this.book.more_sub.press(sub);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.book.more_sub.press(sub);
                cx.notify();
            }))
    }

    /// The open submenu of "More actions", beside the menu: at its right if the window has
    /// room there, else at its left, with its top at the top of its item. `None` before the
    /// frame that drew the menu. It keeps where it is drawn, for the safe triangle.
    pub(crate) fn more_submenu(
        &self,
        t: &Theme,
        detail: &BookDetail,
        sub: MoreSub,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let geometry = self.book.more_geometry.get();
        let menu = geometry.menu?;
        let item = geometry.items[sub.index()]?;
        let right = f32::from(menu.right()) + SUBMENU_GAP + sub.width() + 8. <= geometry.viewport;
        let (corner, x) = if right {
            (Corner::TopLeft, menu.right() + px(SUBMENU_GAP))
        } else {
            (Corner::TopRight, menu.left() - px(SUBMENU_GAP))
        };
        let list = match sub {
            MoreSub::Status => self.status_menu(t, detail, "more-status-menu", true, cx),
            MoreSub::Shelves => self.shelves_list(t, detail, true, cx),
            MoreSub::Rating => self.rating_submenu(t, detail, cx),
        };
        let shared = self.book.more_geometry.clone();
        let place = gpui::canvas(
            move |bounds, _, _| {
                let mut now = shared.get();
                now.submenu = Some(bounds);
                shared.set(now);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        Some(
            anchored()
                .position(gpui::point(x, item.top() - px(5.)))
                .anchor(corner)
                .snap_to_window_with_margin(px(8.))
                .child(div().relative().child(list).child(place))
                .into_any_element(),
        )
    }

    /// The rating submenu (`BookMenuRating.dc.html`): the whole ratings from 5 stars to 1
    /// star, and "Clear rating". It opens on the rating of the book, else on 5 stars. A
    /// choice sets the rating, closes the menus, and says the rating. Quarter and half
    /// stars stay on the Review tab: a rating with a part of a star checks no choice.
    fn rating_submenu(
        &self,
        t: &Theme,
        detail: &BookDetail,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let row = &detail.row;
        let first = view::rating_first_choice(row.rating);
        let mut menu = ui::submenu(
            t,
            "more-rating-menu",
            &text!(
                "book-menu-rating-spoken",
                title = view::short_title(&row.title)
            ),
            self.book.more_sub.focused(),
        )
        .debug_selector(|| "more-rating-menu".into())
        .min_w(px(MoreSub::Rating.width()))
        .on_action(cx.listener(|this, _: &crate::ui::CloseMenu, _, cx| this.close_more_sub(cx)))
        .child(ui::menu_heading(t, text!("book-menu-rating-heading")));
        for (index, choice) in view::rating_choices(row.rating).into_iter().enumerate() {
            let rating = choice.rating();
            // Five stars, the filled ones and the grey ones, in a box of one width: the
            // words of the choices line up (`BookMenuRating.dc.html`).
            let stars = ui::stars_text(t, Some(rating), 13.)
                .w(px(RATING_STARS_WIDTH))
                .debug_selector(move || format!("rating-stars {index}"))
                .a11y_hidden();
            let mut item = ui::menu_row(
                t,
                ("rating-choice", index),
                stars,
                &choice.label,
                None,
                None,
                false,
            )
            .a11y(
                gpui::A11y::labeled(gpui::Role::MenuItemRadio, choice.label.clone())
                    .toggled(choice.chosen),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.close_more(cx);
                this.say_on_page(view::rating_item(Some(rating)));
                this.set_rating(Some(rating), cx)
            }));
            if choice.chosen {
                item = item.child(icon(Icon::Check, 12., c(t.colors.accent_ink)));
            }
            // The submenu opens on the rating of the book, else on 5 stars.
            if index == first {
                item = item.first_focus();
            }
            menu = menu.child(item);
        }
        // "Clear rating" starts under the words of the choices: an empty box of the width
        // of the stars stands before it (`BookMenuRating.dc.html`).
        let lead = div()
            .flex_none()
            .w(px(RATING_STARS_WIDTH))
            .debug_selector(|| "rating-clear-lead".into());
        menu.child(ui::menu_rule(t)).child(
            ui::menu_row(
                t,
                "rating-clear",
                lead,
                text!("book-menu-clear-rating"),
                None,
                None,
                false,
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.close_more(cx);
                this.say_on_page(view::rating_item(None));
                this.set_rating(None, cx)
            })),
        )
    }

    /// Closes "More actions" and its submenu.
    pub(crate) fn close_more(&mut self, cx: &mut Context<Self>) {
        self.desk.menu = None;
        self.book.more_sub.close();
        cx.notify();
    }

    /// Escape or Left in a submenu of "More actions": the submenu closes, and the focus goes
    /// back to its item. The menu stays.
    pub(crate) fn close_more_sub(&mut self, cx: &mut Context<Self>) {
        self.book.more_sub.close();
        cx.notify();
    }
}
