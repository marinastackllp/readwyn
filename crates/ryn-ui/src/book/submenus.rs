use gpui::{Bounds, ElementId, Pixels, Point};
use ryn_text::text;
use ryn_view::book as view;

use super::screen::STATUS_MENU_WIDE;
use crate::window::prelude::*;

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

    pub(crate) fn width(self) -> f32 {
        match self {
            MoreSub::Status => STATUS_MENU_WIDE,
            MoreSub::Shelves => 240.,
            MoreSub::Rating => 220.,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct MoreGeometry {
    menu: Option<Bounds<Pixels>>,
    items: [Option<Bounds<Pixels>>; 3],
    submenu: Option<Bounds<Pixels>>,
    viewport: f32,
}

impl MoreGeometry {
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

const SUBMENU_GAP: f32 = 4.;
const RATING_STARS_WIDTH: f32 = 72.;

impl LibraryWindow {
    /// The first child of the menu: the items and the submenu draw their places after it, in the
    /// same frame.
    pub(crate) fn more_pointer_canvas(&self, cx: &mut Context<Self>) -> gpui::Canvas<()> {
        let geometry = self.book.more_geometry.clone();
        let this = cx.entity().downgrade();
        gpui::canvas(
            move |bounds, window, _| {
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

    pub fn more_item_bounds(&self, name: &str) -> Option<Bounds<Pixels>> {
        let sub = match name {
            "status" => MoreSub::Status,
            "shelves" => MoreSub::Shelves,
            "rating" => MoreSub::Rating,
            _ => return None,
        };
        self.book.more_geometry.get().items[sub.index()]
    }

    pub fn more_submenu_bounds(&self) -> Option<Bounds<Pixels>> {
        self.book.more_geometry.get().submenu
    }

    pub(crate) fn more_action(
        &self,
        id: impl Into<ElementId>,
        glyph: Icon,
        label: impl Into<SharedString>,
    ) -> ui::MenuAction {
        ui::menu_action(id, glyph, label).passing(self.book.more_sub.aiming())
    }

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
            if index == first {
                item = item.first_focus();
            }
            menu = menu.child(item);
        }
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

    pub(crate) fn close_more(&mut self, cx: &mut Context<Self>) {
        self.desk.menu = None;
        self.book.more_sub.close();
        cx.notify();
    }

    pub(crate) fn close_more_sub(&mut self, cx: &mut Context<Self>) {
        self.book.more_sub.close();
        cx.notify();
    }
}
