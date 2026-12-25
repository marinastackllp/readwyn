use ryn_view::reader::picture::{LargePicture, OpenPicture};

use super::*;

actions!(
    readwyn_reader_picture,
    [PictureLeft, PictureRight, PictureUp, PictureDown]
);

// Not UI text: the key contexts. The page keys exclude `ReaderPanel`.
const CONTEXT: &str = "ReaderPanel ReaderPicture";
const KEY_STEP: f32 = 80.0;

pub(super) fn bindings() -> Vec<KeyBinding> {
    // Not UI text: a key context.
    let context = Some("ReaderPicture");
    [
        crate::keys::binding("left", PictureLeft, context),
        crate::keys::binding("right", PictureRight, context),
        crate::keys::binding("up", PictureUp, context),
        crate::keys::binding("down", PictureDown, context),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[derive(Default)]
pub struct PictureUi {
    pub open: Option<OpenPicture>,
    press: Option<PicturePress>,
}

#[derive(Clone, Copy)]
struct PicturePress {
    start: gpui::Point<gpui::Pixels>,
    last: gpui::Point<gpui::Pixels>,
    moved: bool,
}

fn in_area(position: gpui::Point<gpui::Pixels>) -> (f32, f32) {
    (
        f32::from(position.x),
        f32::from(position.y) - TOOLBAR_HEIGHT,
    )
}

impl ReaderView {
    pub(super) fn open_picture(&mut self, picture: LargePicture, cx: &mut Context<Self>) {
        self.close_popovers(cx);
        self.popovers.picture = PictureUi {
            open: Some(OpenPicture::new(picture)),
            press: None,
        };
        cx.notify();
    }

    pub(super) fn close_picture(&mut self) -> bool {
        std::mem::take(&mut self.popovers.picture).open.is_some()
    }

    fn change_picture(&mut self, change: impl FnOnce(&mut OpenPicture), cx: &mut Context<Self>) {
        if let Some(open) = &mut self.popovers.picture.open {
            change(open);
            cx.notify();
        }
    }

    /// `false`: no picture is open.
    pub(super) fn drag_picture(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) -> bool {
        let ui = &mut self.popovers.picture;
        let Some(open) = &mut ui.open else {
            return false;
        };
        let Some(press) = &mut ui.press else {
            return true;
        };
        let way = position - press.start;
        press.moved |= f32::from(way.x).abs() + f32::from(way.y).abs() >= DRAG_DISTANCE;
        if press.moved {
            let step = position - press.last;
            press.last = position;
            open.pan(step.x.into(), step.y.into());
            cx.notify();
        }
        true
    }

    fn release_picture(&mut self, event: &gpui::MouseUpEvent, cx: &mut Context<Self>) {
        let press = self.popovers.picture.press.take();
        // The second click of a double click belongs to the first one.
        if press.is_none_or(|press| press.moved) || event.click_count > 1 {
            return;
        }
        let at = in_area(event.position);
        let open = self.popovers.picture.open.as_mut();
        if open.is_some_and(|open| !open.click(at)) {
            self.close_picture();
        }
        cx.notify();
    }

    fn scroll_picture(&mut self, event: &ScrollWheelEvent, cx: &mut Context<Self>) {
        let (dx, dy) = scroll_step(event, cx).pixels();
        let at = in_area(event.position);
        self.change_picture(
            |open| {
                if event.modifiers.secondary() {
                    open.wheel_zoom(dy, at);
                } else {
                    open.pan(dx, dy);
                }
            },
            cx,
        );
    }

    fn pinch_listener(&self, cx: &mut Context<Self>) -> gpui::Canvas<()> {
        let view = cx.entity().downgrade();
        gpui::canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                window.on_mouse_event(move |event: &gpui::PinchEvent, phase, _, cx| {
                    if phase != gpui::DispatchPhase::Bubble || !bounds.contains(&event.position) {
                        return;
                    }
                    let at = in_area(event.position);
                    let by = 1.0 + event.magnification;
                    view.update(cx, |view, cx| {
                        view.change_picture(|open| open.zoom_at(open.zoom * by, at), cx);
                    })
                    .ok();
                });
            },
        )
        .absolute()
        .size_full()
    }

    pub(super) fn render_picture(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let viewport = window.viewport_size();
        let open = self.popovers.picture.open.as_mut()?;
        open.set_area((
            f32::from(viewport.width),
            f32::from(viewport.height) - TOOLBAR_HEIGHT,
        ));
        let (picture, rect, zoomed) = (open.picture.clone(), open.rect(), open.is_zoomed());
        let bar = self.picture_bar(window, cx);
        let name = picture
            .alt
            .unwrap_or_else(|| text!("reader-picture-title").to_owned());
        let cursor = if zoomed {
            gpui::CursorStyle::OpenHand
        } else {
            gpui::CursorStyle::PointingHand
        };
        let area = div()
            .id("reader-picture-area")
            .debug_selector(|| "reader-picture-area".into())
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, event: &MouseDownEvent, _, _| {
                    view.popovers.picture.press = Some(PicturePress {
                        start: event.position,
                        last: event.position,
                        moved: false,
                    });
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|view, event: &gpui::MouseUpEvent, _, cx| {
                    view.release_picture(event, cx)
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|view, _: &gpui::MouseUpEvent, _, _| {
                    view.popovers.picture.press = None;
                }),
            )
            .on_scroll_wheel(cx.listener(|view, event: &ScrollWheelEvent, _, cx| {
                view.scroll_picture(event, cx);
                cx.stop_propagation();
            }))
            .child(
                div()
                    .debug_selector(|| "reader-picture-large".into())
                    .absolute()
                    .left(px(rect.x))
                    .top(px(rect.y))
                    .w(px(rect.width))
                    .h(px(rect.height))
                    .cursor(cursor)
                    .child(img(picture.path).size_full().object_fit(ObjectFit::Contain)),
            )
            .child(self.pinch_listener(cx));
        let keys = text!(
            "reader-picture-keys",
            larger = crate::keys::label("⌘+").as_str()
        );
        let dialog = div()
            .id("reader-picture")
            .debug_selector(|| "reader-picture".into())
            .a11y(
                gpui::A11y::labeled(gpui::Role::Dialog, name)
                    .description(keys)
                    .modal(),
            )
            .tab_trap()
            .key_context(CONTEXT)
            .occlude()
            .absolute()
            .size_full()
            .flex()
            .flex_col()
            .bg(color(palette(self.theme).chrome))
            .child(bar)
            .child(area);
        Some(self.with_picture_actions(dialog, cx).into_any_element())
    }

    fn picture_bar(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let chrome = crate::chrome::Chrome::of(window, cx);
        let lead = chrome.bar_lead(window.zoom());
        let title = text!("reader-picture-back").to_owned();
        let least = bar::back_least(t, window, &title);
        let tip = text!("reader-picture-back-tip");
        let back = bar::back_button(t, "reader-picture-close", "reader-picture-back", title, tip)
            .on_click(cx.listener(|view, _, _, cx| {
                view.close_picture();
                cx.notify();
            }));
        let open = self.popovers.picture.open.as_ref();
        let zoom = open.filter(|open| open.is_zoomed()).map(|open| {
            ui::button("reader-picture-zoom", Kind::Normal)
                .size(Size::Small)
                .label(ryn_view::comic::layout::zoom_label(open.zoom))
                .tooltip(text!(
                    "reader-picture-fit",
                    shortcut = crate::keys::label("⌘0")
                ))
                .build(t)
                .tnum()
                .debug_selector(|| "reader-picture-zoom".into())
                .on_click(cx.listener(|view, _, _, cx| view.change_picture(OpenPicture::fit, cx)))
        });
        let right = bar::bar_right()
            .children(zoom)
            .children(crate::chrome::bar_controls_at(
                t,
                chrome,
                crate::chrome::Set::All,
                bar::TOP_BAR_RIGHT,
            ));
        let left = bar::bar_left(crate::chrome::claim(back), lead, least);
        bar::top_bar(t, left, None, right)
    }

    fn with_picture_actions(&self, dialog: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        use crate::menus::{DefaultSize, GoBack, GoToPage, ZoomIn, ZoomOut};
        fn zoom<A: gpui::Action>(
            dialog: Stateful<Div>,
            cx: &mut Context<ReaderView>,
            change: fn(&mut OpenPicture),
        ) -> Stateful<Div> {
            dialog.on_action(cx.listener(move |view, _: &A, _, cx| view.change_picture(change, cx)))
        }
        fn closes_picture_first<A: gpui::Action>(
            dialog: Stateful<Div>,
            cx: &mut Context<ReaderView>,
        ) -> Stateful<Div> {
            dialog.on_action(cx.listener(|view, _: &A, _, cx| {
                view.close_picture();
                cx.notify();
                cx.propagate();
            }))
        }
        let dialog = zoom::<ZoomIn>(dialog, cx, |open| open.step(true));
        let dialog = zoom::<ZoomOut>(dialog, cx, |open| open.step(false));
        let dialog = zoom::<DefaultSize>(dialog, cx, OpenPicture::fit);
        let dialog = zoom::<PictureLeft>(dialog, cx, |open| open.pan(KEY_STEP, 0.0));
        let dialog = zoom::<PictureRight>(dialog, cx, |open| open.pan(-KEY_STEP, 0.0));
        let dialog = zoom::<PictureUp>(dialog, cx, |open| open.pan(0.0, KEY_STEP));
        let dialog = zoom::<PictureDown>(dialog, cx, |open| open.pan(0.0, -KEY_STEP));
        let dialog = closes_picture_first::<FindInBook>(dialog, cx);
        let dialog = closes_picture_first::<FindNext>(dialog, cx);
        let dialog = closes_picture_first::<FindPrevious>(dialog, cx);
        let dialog = closes_picture_first::<contents::ShowHighlights>(dialog, cx);
        let dialog = closes_picture_first::<BackToReading>(dialog, cx);
        let dialog = closes_picture_first::<GoBack>(dialog, cx);
        let dialog = closes_picture_first::<GoToPage>(dialog, cx);
        let dialog = closes_picture_first::<NextPage>(dialog, cx);
        closes_picture_first::<PreviousPage>(dialog, cx)
    }
}
