use std::cell::Cell;
use std::rc::Rc;

use ryn_text::text;

use crate::window::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SearchRoom {
    room: f32,
    labelled: bool,
}

pub(crate) type SearchRooms = Rc<Cell<Option<SearchRoom>>>;

impl LibraryWindow {
    pub(crate) fn render_library_toolbar(
        &mut self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let add = text!("library-add-books");
        let least = ui::field_width_for(
            window,
            t,
            self.inputs.search.read(cx).placeholder(),
            Some("⌘K"),
        );
        let can_add = self.state.server.connection.can_add_books();
        let labelled = !can_add || self.add_books_labelled(t, window, add, least);
        let rooms = self.desk.search_room.clone();
        ui::toolbar(t, false)
            .debug_selector(|| "library-header".into())
            .child(ui::h1(t, text!("library-title")))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .justify_end()
                    .child(self.library_search(t, least, window, cx)),
            )
            .children(can_add.then(|| self.add_books_control(t, add, labelled, cx)))
            .children(crate::chrome::bar_controls(
                t,
                self.chrome,
                crate::chrome::Set::All,
            ))
            // The second child holds the field and the space before it.
            .on_children_prepainted(move |bounds, window, _| {
                let Some(room) = bounds.get(1) else {
                    return;
                };
                let now = Some(SearchRoom {
                    room: f32::from(room.size.width),
                    labelled,
                });
                if rooms.replace(now) != now {
                    window.on_next_frame(|window, _| window.refresh());
                }
            })
    }

    fn add_books_labelled(&self, t: &Theme, window: &Window, label: &str, least: f32) -> bool {
        let Some(last) = self.desk.search_room.get() else {
            return true;
        };
        let (height, ..) = ui::Size::Medium.metrics();
        let label_room = ui::button("add-books", Kind::Primary)
            .icon(Icon::Plus)
            .label(label.to_owned())
            .one_line_width(window, t)
            - height;
        last.fits_label(label_room, least)
    }
}

const FIELD_LEAST: f32 = 160.;
/// The width of a text and the width of its button in the layout can differ by a part of a pixel.
/// Without the spare, the toolbar can change its form in each frame.
const SPARE: f32 = 2.;

impl SearchRoom {
    /// If the field cannot hold its placeholder without the label either, the label stays while the
    /// field keeps [`FIELD_LEAST`]: a narrower field is too small to use.
    fn fits_label(self, label_room: f32, least: f32) -> bool {
        let (with_label, spare) = if self.labelled {
            (self.room, 0.)
        } else {
            (self.room - label_room, SPARE)
        };
        with_label >= least + spare
            || (with_label >= FIELD_LEAST + spare && with_label + label_room < least - spare)
    }
}

#[cfg(test)]
#[path = "toolbar_tests.rs"]
mod tests;
