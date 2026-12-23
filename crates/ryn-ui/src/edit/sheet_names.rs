//! The fields of names of the edit sheet (`EditDetails.dc.html`): Authors, Genres, and
//! Tags. Each name is a chip with a remove button, and the field at the end of the list
//! adds a name. The authors field offers the authors of the library in a menu while the
//! user types.

use super::*;

/// The width of the author menu under the authors field.
const AUTHOR_MENU: f32 = 340.0;
/// The widest that an empty names field gets for its placeholder (`names_field`): less
/// than the narrowest well, the well of the tags.
const NAME_INPUT_MOST: f32 = 200.0;

/// A field of names of the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Names {
    Authors,
    Genres,
    Tags,
}

/// How long the node of the button of a removed name stays in the tree for a screen reader
/// ([`Leaving`]).
const LEAVING: std::time::Duration = std::time::Duration::from_secs(1);

/// The stable key of the node of the button that removes `name` from the list `kind`
/// (`gpui::A11y::key`).
fn chip_key(kind: Names, name: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    kind.hash(&mut hasher);
    name.hash(&mut hasher);
    hasher.finish()
}

/// The button of a name that the user just removed, as a node without a box. The focus goes
/// to the field of the list, and Orca compares the new focus with the old one to say only
/// what is new. A focus that leaves a node that is gone makes Orca read the window and the
/// dialog again ("Readwyn", "Edit details dialog …"; `docs/ui/accessibility.md`, "The
/// robots"). The node stays in the tree for [`LEAVING`], with the key and the name of the
/// button.
pub(super) struct Leaving {
    /// Counts the removals: the end of the time of one removal does not take the node
    /// of a later one.
    pub(super) count: usize,
    pub(super) key: u64,
    pub(super) label: String,
}

impl Names {
    pub(super) const ALL: [Names; 3] = [Names::Authors, Names::Genres, Names::Tags];

    pub(super) fn field(self) -> Field {
        match self {
            Names::Authors => Field::Authors,
            Names::Genres => Field::Genres,
            Names::Tags => Field::Tags,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Names::Authors => text!("edit-authors"),
            Names::Genres => text!("edit-genres"),
            Names::Tags => text!("edit-tags"),
        }
    }
}

impl LibraryWindow {
    /// Tab or Shift-Tab leaves the field of a list with a typed name: the name goes into
    /// the list, as Return does, and a screen reader hears it. Otherwise the name stays in
    /// the field in silence, and the reader cannot tell whether a save keeps it
    /// (`docs/ui/accessibility.md`, "The robots"). The name goes in as typed, also in the
    /// authors, whose menu offers the authors of the library: only a choice in the menu
    /// takes one of them.
    pub(super) fn add_typed_name(&mut self, kind: Names, cx: &mut Context<Self>) {
        let Some(edit) = self.edit_to_change() else {
            return;
        };
        let input = edit.names(kind).clone();
        let typed = input.read(cx).text();
        if typed.trim().is_empty() {
            return;
        }
        if edit.form.add_name(&kind.field(), &typed) {
            edit.say_added(kind.field());
        }
        edit.form.reset_author_choice();
        input.update(cx, |input, cx| input.set_text("", cx));
        self.sync_inputs(cx);
    }

    /// Save, Cancel, and Escape take a name that is typed but not yet in its list, as Tab
    /// does: a save keeps it, and a close asks first. The text of the field is in no value
    /// of the form, so without this the name goes with the sheet and nothing says so.
    pub(super) fn add_typed_names(&mut self, cx: &mut Context<Self>) {
        for kind in Names::ALL {
            self.add_typed_name(kind, cx);
        }
    }

    pub(super) fn add_name(&mut self, kind: Names, name: String, cx: &mut Context<Self>) {
        let Some(edit) = self.edit_to_change() else {
            return;
        };
        if name.trim().is_empty() {
            self.save_edit_now(cx);
            return;
        }
        if edit.form.add_name(&kind.field(), &name) {
            edit.say_added(kind.field());
        }
        let input = edit.names(kind).clone();
        input.update(cx, |input, cx| input.set_text("", cx));
        self.sync_inputs(cx);
    }

    /// Removes a name of a list. The focus goes to the field of the list: the button of the
    /// name goes away with it, and the focus does not fall to the window.
    pub(super) fn remove_name(
        &mut self,
        kind: Names,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(edit) = self.edit_to_change() else {
            return;
        };
        let field = kind.field();
        let name = edit
            .form
            .names(&field)
            .and_then(|list| list.get(index))
            .cloned();
        edit.form.remove_name(&field, index);
        if let Some(name) = name {
            edit.say(ryn_view::edit::name_removed_spoken(&field, &name));
            // The node of the button stays a moment, so that the screen reader still
            // finds the old focus when the focus moves ([`Leaving`]).
            let count = edit.leaving.as_ref().map_or(0, |l| l.count + 1);
            edit.leaving = Some(Leaving {
                count,
                key: chip_key(kind, &name),
                label: text!("edit-remove-name", name = name.as_str()),
            });
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(LEAVING).await;
                let _ = this.update(cx, |view, cx| {
                    if let Some(edit) = &mut view.edit
                        && edit.leaving.as_ref().is_some_and(|l| l.count == count)
                    {
                        edit.leaving = None;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        // The caret goes to the field of the list: the next typing adds a name there, not to
        // the field that had the focus before the click on ×.
        window.focus(&edit.names(kind).focus_handle(cx));
        self.sync_inputs(cx);
    }

    pub(super) fn author_choices(&self, cx: &App) -> Vec<AuthorChoice> {
        let Some(edit) = &self.edit else {
            return Vec::new();
        };
        edit.form
            .author_choices(&self.state.library.facets.authors, &edit.typed_author(cx))
    }

    pub(super) fn pick_author(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        // The filter of `edit_to_change`: the call borrows the authors of the library too.
        let Some(edit) = self.edit.as_mut().filter(|edit| !edit.saving) else {
            return;
        };
        let typed = edit.typed_author(cx);
        match edit
            .form
            .pick_author(&self.state.library.facets.authors, &typed, index)
        {
            AuthorPicked::Nothing => {}
            AuthorPicked::Save => {
                self.save_edit_now(cx);
            }
            AuthorPicked::Added => {
                edit.say_added(Field::Authors);
                let input = edit.names(Names::Authors).clone();
                input.update(cx, |input, cx| input.set_text("", cx));
                self.sync_inputs(cx);
            }
        }
    }

    pub(super) fn move_author_choice(&mut self, step: isize, cx: &mut Context<Self>) {
        let count = self.author_choices(cx).len();
        if let Some(edit) = &mut self.edit
            && edit.form.move_author_choice(step, count)
        {
            cx.notify();
        }
    }

    /// A list of names: a name (`.tok`) for each, and a field at the end that adds one.
    /// The authors field opens the author menu while the user types.
    pub(super) fn names_field(
        &self,
        t: &Theme,
        kind: Names,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let edit = self.edit_sheet();
        let field = kind.field();
        let changed = edit.form.changed(&field);
        let input = edit.names(kind).clone();
        // The field says what it does, also when it shows no placeholder (the genres of a
        // book with genres): without a name it was a silent tab stop.
        let spoken = match kind {
            Names::Authors => text!("edit-placeholder-author"),
            Names::Genres => text!("edit-placeholder-genre"),
            Names::Tags => text!("edit-placeholder-tag"),
        };
        input.update(cx, |input, _| input.set_a11y_label(spoken));
        let focus = input.focus_handle(cx);
        let focused = focus.is_focused(window);
        let list = edit.form.names(&field).unwrap_or_default().to_vec();
        let no_names = list.is_empty();
        let label = kind.label();
        let mut well = ui::inp(t, changed, focused)
            .debug_selector(move || format!("edit-well {label}"))
            .flex_wrap()
            .cursor_text()
            .on_mouse_down(MouseButton::Left, {
                let focus = focus.clone();
                move |_, window, _| window.focus(&focus)
            });
        for (index, name) in list.iter().enumerate() {
            // The button of a chip says what it does to which name: "Remove Unknown". With
            // the name of the chip before it ("Unknown") alone, the reader does not know
            // that it removes (`docs/ui/accessibility.md`, "The robots"). Its description
            // names the list and the place in it, "Author 1 of 2": the label of the list is
            // not spoken on the way into it. Its node keeps its id by the name, also while
            // the names before it go.
            let tip = text!("edit-remove-name", name = name.as_str());
            let place = ryn_view::edit::name_place_spoken(&field, index + 1, list.len());
            let remove = sheet::name_remove(
                t,
                format!("remove-{}-{index}", kind.label()),
                Some(tip.clone()),
            )
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, tip)
                    .description(place)
                    .key(chip_key(kind, name)),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.remove_name(kind, index, window, cx)
            }));
            let chip = name.clone();
            well = well.child(
                ui::removable_tok(t, name)
                    .debug_selector(move || format!("chip {chip}"))
                    .child(remove),
            );
        }
        // The empty field is as wide as its placeholder, up to `NAME_INPUT_MOST`: a longer
        // translation ("குறிச்சொல்லைச் சேர்க்கவும்") moves the field to a line of its own
        // under the names, where the whole placeholder shows. A wider placeholder ends
        // with "…".
        let least = {
            let input = input.read(cx);
            if input.text().is_empty() {
                let size = sheet::name_input_size(no_names);
                ui::text_width(window, input.placeholder(), t.text.body.family, size, 400.)
                    .ceil()
                    .clamp(sheet::NAME_INPUT_LEAST, NAME_INPUT_MOST)
            } else {
                sheet::NAME_INPUT_LEAST
            }
        };
        well = well.child(sheet::name_input(input.clone(), no_names).min_w(px(least)));
        if let Some(name) = edit.form.source(&field) {
            well = well.child(
                ui::source_tag(t, name).debug_selector(move || format!("edit-source {label}")),
            );
        }
        let typed = input.read(cx).text();
        let choices = if kind == Names::Authors && focused && !typed.trim().is_empty() {
            self.author_choices(cx)
        } else {
            Vec::new()
        };
        let menu = (!choices.is_empty()).then(|| {
            let hovered = edit.form.author_hovered(choices.len());
            let mut menu = ui::menu_list(t, "author-menu")
                .debug_selector(|| "author-menu".into())
                .w(px(AUTHOR_MENU));
            for (index, choice) in choices.iter().enumerate() {
                if matches!(choice, AuthorChoice::New(_)) && index > 0 {
                    menu = menu.child(ui::menu_rule(t));
                }
                let (glyph, kbd) = match choice {
                    AuthorChoice::Library { .. } => (Icon::Person, true),
                    AuthorChoice::New(_) => (Icon::Plus, false),
                };
                let mut item = ui::menu_action(("author-choice", index), glyph, choice.label())
                    .hovered(index == hovered);
                if let Some(sub) = choice.second_line() {
                    item = item.second_line(sub);
                }
                if kbd && index == hovered {
                    item = item.kbd("↩");
                }
                menu = menu.child(item.build(t).on_click(cx.listener(
                    move |this, _: &ClickEvent, _, cx| this.pick_author(Some(index), cx),
                )));
            }
            menu.into_any_element()
        });
        // Tab and Shift-Tab add a typed name before the focus moves on: the key goes on
        // to the window, which moves the focus.
        let mut wrapper = div()
            .relative()
            .w_full()
            .child(well)
            .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                let keys = &event.keystroke;
                if keys.key == "tab"
                    && !keys.modifiers.secondary()
                    && !keys.modifiers.control
                    && !keys.modifiers.alt
                {
                    this.add_typed_name(kind, cx);
                }
            }));
        if kind == Names::Authors {
            let open = menu.is_some();
            // The menu opens 12 px under the well, also when the names take two rows.
            wrapper = self
                .anchor_below(wrapper, menu, 12.)
                .w_full()
                .on_action(
                    cx.listener(|this, _: &input::Up, _, cx| this.move_author_choice(-1, cx)),
                )
                .on_action(
                    cx.listener(|this, _: &input::Down, _, cx| this.move_author_choice(1, cx)),
                )
                .on_action(cx.listener(move |this, _: &input::CloseMenu, _, cx| {
                    if open {
                        if let Some(edit) = &this.edit {
                            let input = edit.names(Names::Authors).clone();
                            input.update(cx, |input, cx| input.set_text("", cx));
                        }
                        cx.notify();
                    } else {
                        cx.propagate();
                    }
                }));
        }
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(self.label_line(t, kind.label(), (&field, false), changed, cx))
            .child(wrapper)
    }
}
