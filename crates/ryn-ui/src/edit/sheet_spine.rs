//! The spine of the edit sheet (`EditDetailsSpine.dc.html`): the spine image of the 3D
//! library, where it comes from, and "Change spine" with its menu.

use super::*;
use crate::picture::PictureFile;

impl LibraryWindow {
    pub fn load_spine(&mut self, source: SpineSource, cx: &mut Context<Self>) {
        let (Some(library), Some(edit)) = (self.library(), &mut self.edit) else {
            return;
        };
        self.desk.menu = None;
        let sheet = edit.focus.clone();
        let request = edit.form.spine_request(library, source);
        let source = request.source.clone();
        let asked = EditBook {
            library: request.library.clone(),
            ..edit.form.edit_book()
        };
        self.call(
            None,
            cx,
            move |backend| actions::load_spine(backend, &request),
            move |view, preview, cx| {
                if let Some(edit) = view.edit_that_asked(&sheet)
                    && edit.form.apply_spine(source, preview, &asked)
                {
                    edit.show_new_spine();
                    edit.say_spine();
                    cx.notify();
                }
            },
        );
    }

    /// The spine image of the 3D library (`EditDetailsSpine.dc.html`): its preview, where
    /// it comes from, and "Change spine".
    pub(super) fn render_edit_spine(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let edit = self.edit_sheet();
        let form = &edit.form;
        let colors = &t.colors;
        let file: Option<PictureFile> = match (&form.spine, &edit.spine) {
            (Some(Some(_)), Some(image)) => Some(PictureFile::Image(image.clone())),
            (Some(_), _) => None,
            (None, _) => form
                .spine_stored
                .as_ref()
                .map(|s| PictureFile::Path(s.thumb_path.clone())),
        };
        let changed = form.changed(&Field::Spine);
        let preview = div()
            .flex_none()
            .rounded(px(2.))
            .child(ui::spine_preview(t, file, form.spine_size(), SPINE_HEIGHT))
            .when(changed, |d| d.shadow(new_image_ring(colors)));
        let mut about = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(ui::lbl(t, text!("edit-spine"), false).mb(px(2.)))
            // "Change spine" says where the spine comes from.
            .child(
                ui::sm(t)
                    .text_color(c(colors.ink))
                    .a11y_hidden()
                    .child(form.spine_origin()),
            );
        if let Some(line) = form.spine_line() {
            about = about.child(
                was_row(t)
                    .mt(px(4.))
                    .debug_selector(|| "edit-spine-line".into())
                    .child(changed_dot(t))
                    // Its Undo says it.
                    .child(div().a11y_hidden().child(line))
                    .child(self.undo_button(t, Field::Spine, cx)),
            );
        }
        let open = self.desk.menu == Some(Menu::Spine);
        let change = ui::button("change-spine", Kind::Normal)
            .size(Size::Small)
            .label(text!("edit-change-spine"))
            .caret()
            .pressed(open)
            .full_width()
            .build(t)
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, text!("edit-change-spine"))
                    .description(form.spine_origin())
                    .expanded(open),
            )
            .debug_selector(|| "change-spine".into())
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::Spine, cx)));
        let item = |id: &'static str, icon: Icon, label: &'static str| {
            ui::menu_action(id, icon, label)
                .build(t)
                .debug_selector(move || id.into())
        };
        let menu = open.then(|| {
            named_menu(t, "spine-menu", text!("edit-change-spine"))
                .debug_selector(|| "spine-menu".into())
                .min_w(px(260.))
                .child(
                    item("spine-choose", Icon::Image, text!("edit-choose-image"))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.choose_spine(cx))),
                )
                .child(
                    item("spine-paste", Icon::Paste, text!("edit-paste-image"))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.paste_spine(cx))),
                )
                .when(form.file_spine, |menu| {
                    menu.child(
                        item("spine-file", Icon::File, text!("edit-spine-from-file")).on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.load_spine(SpineSource::BookFile, cx)
                            }),
                        ),
                    )
                })
                .when(form.has_spine(), |menu| {
                    menu.child(ui::menu_rule(t)).child(
                        ui::menu_action("spine-remove", Icon::Trash, text!("edit-remove-spine"))
                            .danger()
                            .build(t)
                            .debug_selector(|| "spine-remove".into())
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.desk.menu = None;
                                this.set_spine(None, cx)
                            })),
                    )
                })
                .into_any_element()
        });
        div()
            .debug_selector(|| "edit-spine".into())
            .flex()
            .gap(px(12.))
            .mt(px(6.))
            .child(preview)
            .child(
                about.child(div().flex_1()).child(
                    self.anchor_below_or_over(change, menu, 6., &edit.spine_button)
                        .w_full(),
                ),
            )
    }
}
