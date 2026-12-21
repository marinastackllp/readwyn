//! The toolbar of the library (`.tb`, `Library.dc.html`): the title, the search field, and
//! "Add books". The search field holds its whole placeholder while the toolbar has room for
//! it: in a narrow window with a longer translation, "Add books" drops its label to its icon
//! first.

use std::cell::Cell;
use std::rc::Rc;

use ryn_text::text;

use crate::window::prelude::*;

/// The room of the search field in a frame: the width of the field and of the space before
/// it, and whether "Add books" showed its label then.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SearchRoom {
    room: f32,
    labelled: bool,
}

/// The room of the search field in the last frame, if a frame measured it.
pub(crate) type SearchRooms = Rc<Cell<Option<SearchRoom>>>;

impl LibraryWindow {
    /// The toolbar of the library (`.tb`): the title, search, and "Add books".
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
            // "Add books" with its arrow (`crate::library::add_menu`).
            .children(can_add.then(|| self.add_books_control(t, add, labelled, cx)))
            .children(crate::chrome::bar_controls(
                t,
                self.chrome,
                crate::chrome::Set::All,
            ))
            // The room of the search field: the space before it (the second child) and the
            // field (the third). A new room lays the toolbar out again in the next frame.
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

    /// Whether "Add books" shows its label (`label`) beside a search field whose whole
    /// placeholder needs `least` px. The button drops its label if the field does not hold
    /// its placeholder beside the label, and only if the field holds it without the label:
    /// otherwise the label stays, and the placeholder ends with "…". Until a frame measured
    /// the room of the field, the label shows.
    fn add_books_labelled(&self, t: &Theme, window: &Window, label: &str, least: f32) -> bool {
        let Some(last) = self.desk.search_room.get() else {
            return true;
        };
        // The width that the label adds to the button: without it, the button is the square
        // of its icon (`.btn-ic`).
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
