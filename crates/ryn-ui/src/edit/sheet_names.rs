use super::*;

const AUTHOR_MENU: f32 = 340.0;
/// Less than the narrowest well, the well of the tags.
const NAME_INPUT_MOST: f32 = 200.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Names {
    Authors,
    Genres,
    Tags,
}

const LEAVING: std::time::Duration = std::time::Duration::from_secs(1);

fn chip_key(kind: Names, name: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    kind.hash(&mut hasher);
    name.hash(&mut hasher);
    hasher.finish()
}

pub(crate) struct AuthorMenu {
    pub(crate) choices: Vec<AuthorChoice>,
    pub(crate) hovered: usize,
    pub(crate) pick: fn(&mut LibraryWindow, Option<usize>, &mut Context<LibraryWindow>),
    pub(crate) step: fn(&mut LibraryWindow, isize, &mut Context<LibraryWindow>),
}

/// The button of a removed name, as a node without a box for [`LEAVING`]. If the focus leaves a
/// node that is gone, Orca reads the window and the dialog again.
pub(super) struct Leaving {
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

    pub(crate) fn add_typed_names(&mut self, cx: &mut Context<Self>) {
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

    pub(crate) fn with_author_menu(
        &self,
        t: &Theme,
        field: Div,
        input: Entity<TextInput>,
        menu: AuthorMenu,
        cx: &mut Context<Self>,
    ) -> Div {
        let AuthorMenu {
            choices,
            hovered,
            pick,
            step,
        } = menu;
        let open = !choices.is_empty();
        let menu = open.then(|| {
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
                menu = menu.child(item.build(t).on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| pick(this, Some(index), cx)),
                ));
            }
            menu.into_any_element()
        });
        self.anchor_below(field, menu, 12.)
            .w_full()
            .on_action(cx.listener(move |this, _: &input::Up, _, cx| step(this, -1, cx)))
            .on_action(cx.listener(move |this, _: &input::Down, _, cx| step(this, 1, cx)))
            .on_action(cx.listener(move |_, _: &input::CloseMenu, _, cx| {
                if open {
                    input.update(cx, |input, cx| input.set_text("", cx));
                    cx.notify();
                } else {
                    cx.propagate();
                }
            }))
    }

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
        let mut wrapper = div()
            .relative()
            .w_full()
            .child(well)
            .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                if sheet::is_tab_or_shift_tab(event) {
                    this.add_typed_name(kind, cx);
                }
            }));
        if kind == Names::Authors {
            let menu = AuthorMenu {
                hovered: edit.form.author_hovered(choices.len()),
                choices,
                pick: LibraryWindow::pick_author,
                step: LibraryWindow::move_author_choice,
            };
            wrapper = self.with_author_menu(t, wrapper, input, menu, cx);
        }
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(self.label_line(t, kind.label(), (&field, false), changed, cx))
            .child(wrapper)
    }
}
