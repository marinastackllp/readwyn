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
            .child(div().flex_1())
            .child(self.library_search(t, least, window, cx))
            .children(can_add.then(|| self.add_books_control(t, add, labelled, cx)))
            .children(crate::chrome::bar_controls(
                t,
                self.chrome,
                crate::chrome::Set::All,
            ))
            // The second child is the space before the field, and the third is the field.
            .on_children_prepainted(move |bounds, window, _| {
                let (Some(space), Some(field)) = (bounds.get(1), bounds.get(2)) else {
                    return;
                };
                let now = Some(SearchRoom {
                    room: f32::from(space.size.width + field.size.width),
                    labelled,
                });
                if rooms.replace(now) != now {
                    window.on_next_frame(|window, _| window.refresh());
                }
            })
    }

    /// If the field cannot hold its placeholder without the label either, the label stays.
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
        let with_label = if last.labelled {
            last.room
        } else {
            last.room - label_room
        };
        with_label >= least || with_label + label_room < least
    }
}
