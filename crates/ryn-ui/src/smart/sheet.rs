//! The sheet of a smart shelf (`LibrarySmartShelf.dc.html`, `LibrarySmartShelfEdit.dc.html`,
//! and the other `LibrarySmartShelf*` boards): the name, the rules, the panel with the
//! count, and the alert of "Delete shelf…". The backend evaluates the rules.

use ryn_api::{BookRow, RuleState, SmartCondition, SmartField, SmartMatch, SmartShelf, SmartValue};
use ryn_view::smart::{PREVIEW_DELAY, SmartForm, choices, chosen_label, placeholder};

use crate::window::prelude::*;

const SHEET_WIDTH: f32 = 640.0;
const SHEET_TOP: f32 = 52.0;
const SHEET_BOTTOM: f32 = 24.0;
/// The columns of a rule (`.rule`): the field, the condition, the gaps, and the button.
const FIELD_WIDTH: f32 = 150.0;
const CONDITION_WIDTH: f32 = 130.0;
const RULE_GAP: f32 = 8.0;
const REMOVE_WIDTH: f32 = 28.0;
/// What a select of a rule takes besides its label (`.inp` with a caret): 10 px of padding
/// and the 1 px edge at each side, the 8 px gap, and the 11 px caret.
const SELECT_CHROME: f32 = 2. * 10. + 2. + 8. + 11.;
/// The least width of the value of a rule beside wider selects.
const VALUE_MIN: f32 = 140.0;
/// The padding of the body of the sheet at each side.
const SHEET_SIDES: f32 = 24.0;
/// The width of the value of a rule on the boards (`LibrarySmartShelfRules.dc.html`): the
/// sheet less its sides, the field, the condition, the remove button, and the gaps.
const VALUE_WIDTH: f32 =
    SHEET_WIDTH - 2. * SHEET_SIDES - FIELD_WIDTH - CONDITION_WIDTH - REMOVE_WIDTH - 3. * RULE_GAP;
/// The covers of the panel (`.thumbs .th`).
const THUMB_WIDTH: f32 = 36.0;

/// A plain button with an icon of 13 px (`.btn-sm.btn-plain.btn-ic`).
pub(crate) fn plain_icon(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    glyph: Icon,
    size: f32,
) -> Stateful<Div> {
    let hover = t.colors.hover;
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(c(hover)))
        .child(icon(glyph, 13., c(t.colors.ink)))
}

/// A rule of the open sheet: its field for words and numbers. The place of a rule
/// changes when the reader removes another rule: `key` stays.
struct RuleRow {
    key: u64,
    input: Entity<TextInput>,
    /// The field of the rule ("Status"): a new rule takes the focus there.
    field_focus: FocusHandle,
    _changes: Subscription,
}

pub(crate) struct SmartSheet {
    pub form: SmartForm,
    name: Entity<TextInput>,
    rows: Vec<RuleRow>,
    next_key: u64,
    focus: FocusHandle,
    /// The name takes the keyboard focus in the next frame.
    focus_name: bool,
    scroll: gpui::ScrollHandle,
    delete: bool,
    delete_focus: FocusHandle,
    /// The rule of this key takes the keyboard focus in the next frame: "Add a rule" made
    /// it. The rule comes before the button, so without the focus nothing says it
    /// (`docs/ui/accessibility.md`, "The robots").
    focus_rule: Option<u64>,
    /// True once no change of the rules came for `SEARCH_PAUSE`: a screen reader hears the
    /// count only then, as the search of the library says its results. Otherwise a count
    /// between two digits of a value is said (`docs/ui/accessibility.md`, "The robots").
    settled: bool,
    /// Sets `settled` after the pause; a new change starts it again.
    pause: Task<()>,
    /// The words of the status of the count while it is in the tree. The status keeps its
    /// node while a change of the rules keeps its words: a status that leaves the tree and
    /// comes back is said again, and Orca would say "No rule is complete yet" after each
    /// choice of a field (`docs/ui/accessibility.md`, "The robots").
    spoken: Option<String>,
    _name_changes: Subscription,
}

impl LibraryWindow {
    /// The form of the open sheet, for a test.
    pub fn smart_form(&self) -> Option<&SmartForm> {
        self.smart.as_ref().map(|s| &s.form)
    }

    pub fn new_smart_shelf(&mut self, cx: &mut Context<Self>) {
        self.open_smart_form(SmartForm::default(), cx);
    }

    pub fn edit_smart_shelf(&mut self, shelf: &SmartShelf, cx: &mut Context<Self>) {
        self.open_smart_form(SmartForm::of_shelf(shelf), cx);
    }

    /// The pencil of a shelf by hand: the sheet with only the name
    /// (`LibraryShelfEdit.dc.html`).
    pub fn edit_hand_shelf(&mut self, shelf: &str, cx: &mut Context<Self>) {
        self.open_smart_form(SmartForm::of_hand_shelf(shelf), cx);
    }

    /// Opens the sheet with `form`, also in a test or a capture.
    pub fn open_smart_form(&mut self, form: SmartForm, cx: &mut Context<Self>) {
        self.desk.menu = None;
        let form = self.state.library.open_smart_sheet(form);
        let name = cx.new(|cx| {
            let mut input = TextInput::new(ryn_text::text!("smart-name-placeholder"), cx).bare();
            input.set_a11y_label(ryn_text::text!("smart-name"));
            input.set_text(&form.name, cx);
            input
        });
        let name_changes = cx.subscribe(&name, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Changed(value) => {
                if let Some(sheet) = &mut this.smart {
                    sheet.form.name = value.clone();
                }
                cx.notify();
            }
            InputEvent::Submitted(_) => this.save_smart_shelf(cx),
        });
        let mut sheet = SmartSheet {
            form,
            name,
            rows: Vec::new(),
            next_key: 0,
            focus: cx.focus_handle(),
            focus_name: true,
            scroll: gpui::ScrollHandle::new(),
            delete: false,
            delete_focus: cx.focus_handle(),
            focus_rule: None,
            settled: false,
            pause: Task::ready(()),
            spoken: None,
            _name_changes: name_changes,
        };
        for index in 0..sheet.form.rules.rules.len() {
            let row = self.smart_row(&mut sheet, index, cx);
            sheet.rows.push(row);
        }
        self.smart = Some(sheet);
        self.name_smart_rows(cx);
        self.smart_changed(cx);
    }

    /// Each field of a value says its rule: "Rule 2, value". The number follows the place
    /// of the rule, which changes when another rule goes.
    fn name_smart_rows(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &self.smart else {
            return;
        };
        for (index, row) in sheet.rows.iter().enumerate() {
            let label = ryn_text::text!("smart-rule-value-field-spoken", number = index + 1);
            row.input.update(cx, |input, _| input.set_a11y_label(label));
        }
    }

    fn smart_row(
        &mut self,
        sheet: &mut SmartSheet,
        index: usize,
        cx: &mut Context<Self>,
    ) -> RuleRow {
        let rule = &sheet.form.rules.rules[index];
        let key = sheet.next_key;
        sheet.next_key += 1;
        let hint = placeholder(rule);
        let value = rule.value.clone();
        let input = cx.new(|cx| {
            let mut input = TextInput::new(hint, cx).bare();
            input.set_text(&value, cx);
            input
        });
        let changes = cx.subscribe(&input, move |this, _, event: &InputEvent, cx| match event {
            InputEvent::Changed(value) => {
                if let Some(sheet) = &mut this.smart
                    && let Some(index) = sheet.rows.iter().position(|r| r.key == key)
                {
                    sheet.form.set_value(index, value);
                    this.smart_changed(cx);
                }
            }
            InputEvent::Submitted(_) => this.save_smart_shelf(cx),
        });
        RuleRow {
            key,
            input,
            field_focus: cx.focus_handle(),
            _changes: changes,
        }
    }

    /// Asks for the count of the rules, off the main thread and after a short pause: the
    /// typing of a value asks once. A later change, or a later answer, wins
    /// (`SmartForm::answer`).
    fn smart_changed(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if let Some(sheet) = &mut self.smart {
            sheet.settled = false;
            sheet.pause = cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(crate::window::SEARCH_PAUSE)
                    .await;
                let _ = this.update(cx, |view, cx| {
                    if let Some(sheet) = &mut view.smart {
                        sheet.settled = true;
                    }
                    cx.notify();
                });
            });
        }
        let Some(library) = self.library() else {
            return;
        };
        let Some((asked, rules)) = self.smart.as_mut().and_then(|s| s.form.ask()) else {
            return;
        };
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PREVIEW_DELAY).await;
            let current = this.update(cx, |view, _| {
                view.smart
                    .as_ref()
                    .is_some_and(|s| s.form.is_current(asked))
            });
            if !matches!(current, Ok(true)) {
                return;
            }
            let answer = cx
                .background_executor()
                .spawn(async move {
                    ryn_view::smart::actions::preview_smart_shelf(
                        backend.as_ref(),
                        &library,
                        &rules,
                    )
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                if let Some(sheet) = &mut view.smart {
                    sheet.form.answer(asked, answer.ok());
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn smart_form_mut(&mut self) -> Option<&mut SmartForm> {
        self.smart.as_mut().map(|s| &mut s.form)
    }

    pub fn add_smart_rule(&mut self, cx: &mut Context<Self>) {
        let Some(mut sheet) = self.smart.take() else {
            return;
        };
        if !sheet.form.add_rule() {
            self.smart = Some(sheet);
            return;
        }
        let index = sheet.form.rules.rules.len() - 1;
        let row = self.smart_row(&mut sheet, index, cx);
        sheet.focus_rule = Some(row.key);
        sheet.rows.push(row);
        self.smart = Some(sheet);
        self.name_smart_rows(cx);
        self.smart_changed(cx);
    }

    pub fn remove_smart_rule(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.smart
            && index < sheet.rows.len()
            && sheet.form.remove_rule(index)
        {
            sheet.rows.remove(index);
            self.name_smart_rows(cx);
            self.smart_changed(cx);
        }
    }

    pub fn set_smart_match(&mut self, matching: SmartMatch, cx: &mut Context<Self>) {
        self.desk.menu = None;
        if let Some(form) = self.smart_form_mut() {
            form.rules.matching = matching;
        }
        self.smart_changed(cx);
    }

    /// The text of the value field follows the rule after a new field or condition.
    fn sync_smart_row(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(sheet) = &self.smart
            && let (Some(rule), Some(row)) =
                (sheet.form.rules.rules.get(index), sheet.rows.get(index))
        {
            let (hint, value) = (placeholder(rule), rule.value.clone());
            row.input.update(cx, |input, cx| {
                input.set_placeholder(hint, cx);
                input.set_text(&value, cx);
            });
        }
    }

    pub fn set_smart_field(&mut self, index: usize, field: SmartField, cx: &mut Context<Self>) {
        self.desk.menu = None;
        if let Some(form) = self.smart_form_mut() {
            form.set_field(index, field);
        }
        self.sync_smart_row(index, cx);
        self.smart_changed(cx);
    }

    pub fn set_smart_condition(
        &mut self,
        index: usize,
        condition: SmartCondition,
        cx: &mut Context<Self>,
    ) {
        self.desk.menu = None;
        if let Some(form) = self.smart_form_mut() {
            form.set_condition(index, condition);
        }
        self.sync_smart_row(index, cx);
        self.smart_changed(cx);
    }

    pub fn set_smart_value(&mut self, index: usize, value: &str, cx: &mut Context<Self>) {
        self.desk.menu = None;
        if let Some(form) = self.smart_form_mut() {
            form.set_value(index, value);
        }
        self.smart_changed(cx);
    }

    fn close_smart_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.smart = None;
        self.desk.menu = None;
        window.focus(&self.focus.main);
        cx.notify();
    }

    /// "Create shelf" or "Save". A new shelf shows at once: the filter chooses it.
    pub fn save_smart_shelf(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.library() else {
            return;
        };
        let Some(sheet) = &self.smart else {
            return;
        };
        if sheet.form.is_by_hand() {
            self.rename_hand_shelf(cx);
            return;
        }
        let Some(request) = sheet.form.save_request(library, &self.state.library.facets) else {
            return;
        };
        // The request says if the save makes a shelf, and which sheet asked: the user can
        // close this sheet and open another one before the reply comes.
        let made = request.makes_shelf();
        let asked = request.sheet;
        self.call(
            None,
            cx,
            move |backend| ryn_view::smart::actions::save_smart_shelf(backend, &request),
            move |view, saved, cx| {
                if ryn_view::smart::answers_sheet(view.smart.as_ref().map(|s| &s.form), asked) {
                    view.smart = None;
                    view.desk.menu = None;
                    view.focus.smart_focus_back = true;
                }
                view.state.library.apply_save_smart_shelf(&saved, made);
                view.refresh(cx);
            },
        );
    }

    /// "Save" of the sheet of a shelf by hand: the rename. A chosen shelf stays chosen
    /// under its new name.
    fn rename_hand_shelf(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.library() else {
            return;
        };
        let Some(request) = self
            .smart
            .as_ref()
            .and_then(|s| s.form.rename_request(library, &self.state.library.facets))
        else {
            return;
        };
        let asked = request.sheet;
        let (shelf, name) = (request.shelf.clone(), request.name.clone());
        self.call(
            None,
            cx,
            move |backend| ryn_view::smart::actions::rename_shelf(backend, &request),
            move |view, (), cx| {
                if ryn_view::smart::answers_sheet(view.smart.as_ref().map(|s| &s.form), asked) {
                    view.smart = None;
                    view.desk.menu = None;
                    view.focus.smart_focus_back = true;
                }
                view.state.library.apply_rename_shelf(&shelf, &name);
                view.refresh(cx);
            },
        );
    }

    /// "Delete shelf" of the alert of a shelf by hand: every book goes off the shelf.
    fn delete_hand_shelf(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.library() else {
            return;
        };
        let Some(request) = self
            .smart
            .as_ref()
            .and_then(|s| s.form.shelf_delete_request(library))
        else {
            return;
        };
        let removed = request.shelf.clone();
        let asked = request.sheet;
        self.call(
            None,
            cx,
            move |backend| ryn_view::smart::actions::delete_shelf(backend, &request),
            move |view, (), cx| {
                if ryn_view::smart::answers_sheet(view.smart.as_ref().map(|s| &s.form), asked) {
                    view.smart = None;
                    view.focus.smart_focus_back = true;
                }
                view.state.library.apply_delete_shelf(&removed);
                view.refresh(cx);
            },
        );
    }

    pub fn delete_smart_shelf(&mut self, cx: &mut Context<Self>) {
        if self.smart.as_ref().is_some_and(|s| s.form.is_by_hand()) {
            self.delete_hand_shelf(cx);
            return;
        }
        let Some(library) = self.library() else {
            return;
        };
        let Some(request) = self
            .smart
            .as_ref()
            .and_then(|s| s.form.delete_request(library))
        else {
            return;
        };
        let removed = request.id.clone();
        let asked = request.sheet;
        self.call(
            None,
            cx,
            move |backend| ryn_view::smart::actions::delete_smart_shelf(backend, &request),
            move |view, (), cx| {
                if ryn_view::smart::answers_sheet(view.smart.as_ref().map(|s| &s.form), asked) {
                    view.smart = None;
                    view.focus.smart_focus_back = true;
                }
                view.state.library.apply_delete_smart_shelf(&removed);
                view.refresh(cx);
            },
        );
    }

    pub fn ask_delete_smart_shelf(
        &mut self,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(sheet) = &mut self.smart {
            sheet.delete = on;
            let focus = if on {
                sheet.delete_focus.clone()
            } else {
                sheet.focus.clone()
            };
            window.focus(&focus);
        }
        cx.notify();
    }

    /// One choice of a rule: its words and a caret (`.inp.sel`), 30 px high. `spoken` is
    /// its name for a screen reader, with its rule and its part: "Rule 1, field: Status". A
    /// choice that says only its value, "Status", "is", does not tell which part of which
    /// rule it is (`docs/ui/accessibility.md`, "The robots").
    #[allow(clippy::too_many_arguments)]
    fn smart_choice(
        &self,
        t: &Theme,
        id: SharedString,
        text: String,
        faint: bool,
        menu: Menu,
        spoken: String,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        // The select keeps its plain edge while its menu is open: the keyboard focus is in
        // the menu, and the focus ring shows only on the focused control
        // (`LibrarySmartShelfRules.dc.html`, `docs/ui/accessibility.md`).
        let open = self.desk.menu == Some(menu);
        let ink = if faint { t.colors.ink_2 } else { t.colors.ink };
        let selector = id.to_string();
        ui::inp(t, false, false)
            .id(id)
            .debug_selector(move || selector)
            // It says that it opens a menu: a plain push button gives no hint of the other
            // values (`docs/ui/accessibility.md`, "The robots").
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, spoken)
                    .description(ryn_text::text!("smart-choice-description"))
                    .expanded(open),
            )
            .cursor_pointer()
            // `fit_text` ends a label that is wider than its select with "…"
            // (`docs/ui/gpui.md`, "Truncation").
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(c(ink))
                    .child(crate::fit::fit_text(text, 1)),
            )
            .child(icon(Icon::Caret, 11., c(t.colors.icon)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_menu(menu, cx)))
    }

    fn smart_menu(&self, t: &Theme, id: SharedString, width: f32) -> Stateful<Div> {
        ui::menu(t, id)
            .debug_selector(|| "smart-menu".into())
            .w(px(width))
            .max_h(px(360.))
            .overflow_y_scroll()
    }

    fn smart_field_cell(
        &self,
        t: &Theme,
        index: usize,
        field: &SmartField,
        focus: &FocusHandle,
        cx: &mut Context<Self>,
    ) -> Div {
        let open = self.desk.menu == Some(Menu::SmartField(index));
        let spoken = ryn_text::text!(
            "smart-rule-field-spoken",
            number = index + 1,
            value = field.label()
        );
        let choice = self
            .smart_choice(
                t,
                format!("smart-field-{index}").into(),
                field.label().to_owned(),
                false,
                Menu::SmartField(index),
                spoken,
                cx,
            )
            .track_focus(focus);
        let menu = open.then(|| {
            let mut menu = self.smart_menu(t, "smart-fields".into(), 170.);
            for one in SmartField::ALL {
                let chosen = one == *field;
                let id = format!("smart-field-choice-{}", one.as_str());
                let label = one.label().to_owned();
                menu = menu.child(
                    ui::menu_item(t, SharedString::from(id), &label, chosen).on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.set_smart_field(index, one.clone(), cx)
                        },
                    )),
                );
            }
            menu.into_any_element()
        });
        self.anchor(choice, menu, 34., false)
    }

    fn smart_condition_cell(
        &self,
        t: &Theme,
        index: usize,
        field: &SmartField,
        condition: &SmartCondition,
        cx: &mut Context<Self>,
    ) -> Div {
        let open = self.desk.menu == Some(Menu::SmartCondition(index));
        let spoken = ryn_text::text!(
            "smart-rule-condition-spoken",
            number = index + 1,
            value = condition.label(field)
        );
        let choice = self.smart_choice(
            t,
            format!("smart-condition-{index}").into(),
            condition.label(field).to_owned(),
            false,
            Menu::SmartCondition(index),
            spoken,
            cx,
        );
        let menu = open.then(|| {
            let mut menu = self.smart_menu(t, "smart-conditions".into(), 170.);
            for one in field.conditions() {
                let id = format!("smart-condition-choice-{}", one.as_str());
                let (one, label) = (one.clone(), one.label(field).to_owned());
                let chosen = one == *condition;
                menu = menu.child(
                    ui::menu_item(t, SharedString::from(id), &label, chosen).on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.set_smart_condition(index, one.clone(), cx)
                        },
                    )),
                );
            }
            menu.into_any_element()
        });
        self.anchor(choice, menu, 34., false)
    }

    fn smart_value_choice(
        &self,
        t: &Theme,
        index: usize,
        rule: &ryn_api::SmartRule,
        cx: &mut Context<Self>,
    ) -> Div {
        let open = self.desk.menu == Some(Menu::SmartValue(index));
        let facets = &self.state.library.facets;
        let shown = chosen_label(rule, facets);
        let faint = shown.is_none();
        let words = shown.unwrap_or_else(|| placeholder(rule).to_owned());
        let spoken = ryn_text::text!(
            "smart-rule-value-spoken",
            number = index + 1,
            value = words.as_str()
        );
        let choice = self.smart_choice(
            t,
            format!("smart-value-{index}").into(),
            words,
            faint,
            Menu::SmartValue(index),
            spoken,
            cx,
        );
        let menu = open.then(|| {
            let mut menu = self.smart_menu(t, "smart-values".into(), 240.);
            let list = choices(rule, facets);
            if list.is_empty() {
                menu = menu.child(
                    ui::menu_action(
                        "smart-value-none",
                        Icon::Smart,
                        ryn_text::text!("smart-value-none"),
                    )
                    .disabled(true)
                    .build(t),
                );
            }
            for (value, label) in list {
                let chosen = value == rule.value;
                let id = format!("smart-value-choice-{value}");
                menu = menu.child(
                    ui::menu_item(t, SharedString::from(id), &label, chosen).on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| this.set_smart_value(index, &value, cx),
                    )),
                );
            }
            menu.into_any_element()
        });
        self.anchor(choice, menu, 34., false).w_full()
    }

    /// The value of a rule that the reader types (`.inp`), with "days" after a number of
    /// days.
    fn smart_value_field(
        &self,
        t: &Theme,
        input: &Entity<TextInput>,
        days: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let focus = input.focus_handle(cx);
        let focused = focus.is_focused(window);
        ui::inp(t, false, focused)
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_, window, _| window.focus(&focus))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .child(input.clone()),
            )
            .when(days, |d| {
                d.child(
                    div()
                        .flex_none()
                        .text_color(c(t.colors.ink_2))
                        .child("days"),
                )
            })
    }

    #[allow(clippy::too_many_arguments)]
    fn smart_rule_row(
        &self,
        t: &Theme,
        (index, (field_width, condition_width)): (usize, (f32, f32)),
        rule: &ryn_api::SmartRule,
        input: &Entity<TextInput>,
        field_focus: &FocusHandle,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        // The button says what it removes: without a name, it takes the text before it as
        // its name, "of these rules" (`docs/ui/accessibility.md`, "The robots").
        let remove = plain_icon(t, ("smart-remove", index), Icon::Close, REMOVE_WIDTH)
            .a11y(gpui::A11y::labeled(
                gpui::Role::Button,
                ryn_text::text!("smart-remove-rule-spoken", number = index + 1),
            ))
            .on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| this.remove_smart_rule(index, cx)),
            );
        let row = div()
            .debug_selector(move || format!("smart-rule {index}"))
            .flex()
            .items_center()
            .gap(px(RULE_GAP));
        if rule.state() == RuleState::Unknown {
            // The sentence wraps inside the box, left of the × button.
            let note = ui::inp(t, false, false)
                .flex_1()
                .min_w_0()
                .text_color(c(t.colors.ink_2))
                .child(
                    div()
                        .debug_selector(move || format!("smart-rule-unknown {index}"))
                        .flex_1()
                        .min_w_0()
                        .child(ryn_text::text!("smart-rule-unknown")),
                );
            return row.child(note).child(remove);
        }
        let value = match rule.value_kind() {
            Some(SmartValue::Choice) => self.smart_value_choice(t, index, rule, cx),
            Some(SmartValue::Nothing) | None => div(),
            Some(SmartValue::Words) => self.smart_value_field(t, input, false, window, cx),
            Some(SmartValue::Number) => self.smart_value_field(t, input, false, window, cx),
            Some(SmartValue::Days) => self.smart_value_field(t, input, true, window, cx),
        };
        row.child(
            self.smart_field_cell(t, index, &rule.field, field_focus, cx)
                .w(px(field_width)),
        )
        .child(
            self.smart_condition_cell(t, index, &rule.field, &rule.condition, cx)
                .w(px(condition_width)),
        )
        .child(div().flex_1().min_w_0().child(value))
        .child(
            div()
                .flex_none()
                .flex()
                .justify_center()
                .w(px(REMOVE_WIDTH))
                .child(remove),
        )
    }

    fn smart_match_line(&self, t: &Theme, matching: &SmartMatch, cx: &mut Context<Self>) -> Div {
        let open = self.desk.menu == Some(Menu::SmartMatch);
        // The choice says the whole sentence: with "all" alone, the dialog reads the
        // sentence without its word, "Books that match of these rules"
        // (`docs/ui/accessibility.md`, "The robots"). The texts around it are in its name. A
        // plain edge while the menu is open, as `smart_choice`. The select has the type of
        // its label line: `.inp` sets `font: inherit` after `.sm`, so the browser draws
        // "all" in the 12.5 px and the weight 500 of `.lbl` (`LibrarySmartShelf.dc.html`).
        let choice = ui::inp(t, false, false)
            .id("smart-match")
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    ryn_text::text!("smart-matching-spoken", matching = matching.label()),
                )
                .expanded(open),
            )
            .w_auto()
            .min_h(px(26.))
            .py(px(2.))
            .px(px(8.))
            .gap(px(6.))
            .cursor_pointer()
            .text_size(px(12.5))
            .font_weight(FontWeight(500.))
            .child(matching.label().to_owned())
            .child(icon(Icon::Caret, 11., c(t.colors.icon)))
            .on_click(
                cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::SmartMatch, cx)),
            );
        let menu = open.then(|| {
            let mut menu = self.smart_menu(t, "smart-matches".into(), 120.);
            for one in [SmartMatch::All, SmartMatch::Any] {
                let chosen = one == *matching;
                let id = format!("smart-match-{}", one.as_str());
                let label = one.label().to_owned();
                menu = menu.child(
                    ui::menu_item(t, SharedString::from(id), &label, chosen).on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| this.set_smart_match(one.clone(), cx),
                    )),
                );
            }
            menu.into_any_element()
        });
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(px(12.5))
            .line_height(px(17.))
            .font_weight(FontWeight(500.))
            .text_color(c(t.colors.ink_2))
            .child(
                div()
                    .a11y_hidden()
                    .child(ryn_text::text!("smart-matching-before")),
            )
            .child(self.anchor(choice, menu, 30., false))
            .child(
                div()
                    .a11y_hidden()
                    .child(ryn_text::text!("smart-matching-after")),
            )
    }

    fn smart_thumbs(&self, t: &Theme, books: &[BookRow], cx: &mut Context<Self>) -> Div {
        let mut thumbs = div()
            .debug_selector(|| "smart-covers".into())
            .flex()
            .flex_none()
            .gap(px(6.));
        for book in books {
            thumbs = thumbs.child(ui::cover_in(
                t,
                ryn_view::covers::picture(book),
                THUMB_WIDTH,
                true,
                &self.covers,
                cx,
            ));
        }
        thumbs
    }

    /// The panel with the count (`.notice`).
    fn smart_panel(&self, t: &Theme, form: &SmartForm, cx: &mut Context<Self>) -> Div {
        let colors = &t.colors;
        let panel = form.panel();
        let line = panel.line.clone();
        let title = panel.title.clone();
        let count = div()
            .debug_selector(|| "smart-count".into())
            .font_weight(FontWeight(600.))
            .child(title.clone());
        // A new count is said as it shows, so that "5 books match" does not come in silence
        // (`docs/ui/accessibility.md`, "The robots"). Each count is a node of its own. A sheet
        // without a rule says nothing yet: the reader has not changed anything.
        // "Counting…", and a count while the rules change, are not said: the count is said
        // once its answer came and no change came for a pause.
        let spoken = self
            .smart
            .as_ref()
            .and_then(|s| s.spoken.as_deref())
            .is_some_and(|words| words == title);
        let count = if !spoken {
            count.into_any_element()
        } else {
            div()
                .id(("smart-count-said", crate::library::words_key(&title)))
                .a11y(
                    gpui::A11y::new(gpui::Role::Status)
                        .label(title)
                        .live(gpui::Live::Polite),
                )
                .child(
                    count.a11y(gpui::A11y::new(gpui::Role::GenericContainer).live(gpui::Live::Off)),
                )
                .into_any_element()
        };
        div()
            .debug_selector(|| "smart-panel".into())
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(12.))
            .px(px(14.))
            .rounded(px(12.))
            .border_1()
            .border_color(c(colors.line))
            .bg(c(colors.well))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(count)
                    .when_some(line, |d, line| {
                        d.child(ui::sm(t).text_color(c(colors.ink_2)).child(line))
                    }),
            )
            .when(!panel.books.is_empty(), |d| {
                d.child(self.smart_thumbs(t, panel.books, cx))
            })
    }

    pub(crate) fn render_smart_sheet(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if std::mem::take(&mut self.focus.smart_focus_back) {
            window.focus(&self.focus.main);
        }
        let sheet = self.smart.as_mut()?;
        if std::mem::take(&mut sheet.focus_name) {
            let focus = sheet.name.focus_handle(cx);
            window.focus(&focus);
        }
        if let Some(key) = sheet.focus_rule.take()
            && let Some(row) = sheet.rows.iter().find(|r| r.key == key)
        {
            window.focus(&row.field_focus);
        }
        sheet.spoken = spoken_count(&sheet.form, sheet.settled, sheet.spoken.take());
        let sheet = self.smart.as_ref()?;
        let colors = &t.colors;
        let form = &sheet.form;
        let taken = form.name_taken(&self.state.library.facets);
        let can_save = form.can_save(&self.state.library.facets);
        // The dialog says its title and its line as its name and its description: the
        // texts of the head are not read again with the dialog.
        let head = div()
            .a11y_hidden()
            .flex()
            .flex_col()
            .gap(px(2.))
            .pt(px(20.))
            .px(px(24.))
            .pb(px(16.))
            .border_b_1()
            .border_color(c(colors.line))
            .child(
                div()
                    .text_size(px(17.))
                    .line_height(px(24.))
                    .font_weight(FontWeight(600.))
                    .child(form.title()),
            )
            .child(
                ui::sm(t)
                    .text_color(c(colors.ink_2))
                    .child(form.sheet_line()),
            );
        let name_focus = sheet.name.focus_handle(cx);
        let focused = name_focus.is_focused(window);
        let mut name_box = ui::inp(t, false, focused && !taken)
            .debug_selector(|| "smart-name".into())
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_, window, _| {
                window.focus(&name_focus)
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .child(sheet.name.clone()),
            );
        if taken {
            name_box = name_box.border_color(c(colors.negative));
        }
        let mut name = div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(ui::lbl(t, ryn_text::text!("smart-name"), false))
            .child(name_box);
        if taken {
            name = name.child(
                ui::sm(t)
                    .debug_selector(|| "smart-name-taken".into())
                    .mt(px(6.))
                    .text_color(c(colors.negative))
                    .child(ryn_text::text!("smart-name-taken")),
            );
        }
        let mut rules = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(self.smart_match_line(t, &form.rules.matching, cx));
        let (width, widths) = rule_widths(t, &form.rules.rules, window);
        for (index, rule) in form.rules.rules.iter().enumerate() {
            rules = rules.child(self.smart_rule_row(
                t,
                (index, widths),
                rule,
                &sheet.rows[index].input,
                &sheet.rows[index].field_focus,
                window,
                cx,
            ));
        }
        if form.can_add_rule() {
            rules = rules.child(
                div().flex().ml(px(-6.)).child(
                    ui::button("smart-add-rule", Kind::Link)
                        .size(Size::Small)
                        .icon(Icon::Plus)
                        .label(ryn_text::text!("smart-add-rule"))
                        .build(t)
                        .on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| this.add_smart_rule(cx)),
                        ),
                ),
            );
        }
        // The sheet of a shelf by hand has only the name (`LibraryShelfEdit.dc.html`).
        let hand = form.is_by_hand();
        let rules = (!hand).then_some(rules);
        let panel = (!hand).then(|| self.smart_panel(t, form, cx));
        let body = div()
            .id("smart-body")
            .track_scroll(&sheet.scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .py(px(20.))
            .px(px(24.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .child(name)
                    .children(rules)
                    .children(panel),
            );
        let delete = (form.id.is_some() || hand).then(|| {
            ui::button("smart-delete", Kind::Ghost)
                .label(ryn_text::text!("smart-delete"))
                .build(t)
                .debug_selector(|| "smart-delete".into())
                .text_color(c(colors.negative))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.ask_delete_smart_shelf(true, window, cx)
                }))
        });
        let foot = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .py(px(14.))
            .px(px(24.))
            .border_t_1()
            .border_color(c(colors.line))
            .bg(c(colors.well))
            .children(delete)
            .child(div().flex_1())
            .child(
                ui::button("smart-cancel", Kind::Normal)
                    .label(ryn_text::text!("smart-cancel"))
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.close_smart_sheet(window, cx)
                    })),
            )
            .child(
                ui::button("smart-save", Kind::Primary)
                    .label(form.save_label())
                    .disabled(!can_save)
                    .build(t)
                    .when(can_save, |b| {
                        b.on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| this.save_smart_shelf(cx)),
                        )
                    }),
            );
        let viewport = window.viewport_size();
        let height = (f32::from(viewport.height) - SHEET_TOP - SHEET_BOTTOM).max(0.);
        let side = crate::window::sidebar_width(f32::from(viewport.width));
        let main_width = (f32::from(viewport.width) - side).max(0.);
        let dialog =
            div()
                .id("smart-dialog")
                .debug_selector(|| "smart-sheet".into())
                // A modal sheet: a screen reader hears its name, and Tab stays in it. Tab
                // does not leave it for the toolbar behind it (`docs/ui/accessibility.md`,
                // "The robots").
                .a11y(
                    gpui::A11y::labeled(gpui::Role::Dialog, form.title())
                        .description(ryn_text::text!("smart-sheet-line"))
                        .modal(),
                )
                .tab_trap()
                .key_context(EDIT_CONTEXT)
                .track_focus(&sheet.focus)
                .on_action(cx.listener(|this, _: &CloseDialog, window, cx| {
                    this.close_smart_or_menu(window, cx)
                }))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .w(px(width))
                .max_h(px(height))
                .flex()
                .flex_col()
                .overflow_hidden()
                .rounded(px(14.))
                .bg(c(colors.panel))
                .shadow(theme::shadows(t.shadow.sheet))
                .text_color(c(colors.ink))
                .type_style(&crate::theme::ty::BODY)
                .child(head)
                .child(body)
                .child(foot);
        let alert = sheet.delete.then(|| self.render_smart_delete(t, cx));
        Some(
            // The sheet stands over the main area of the library, as on its boards: the
            // sidebar stays clear.
            ui::scrim(t, "smart-scrim")
                .left(px(side))
                .w(px(main_width))
                .items_start()
                .pt(px(SHEET_TOP))
                .child(dialog)
                .children(alert)
                .into_any_element(),
        )
    }

    fn close_smart_or_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.desk.menu.is_some() {
            self.close_menu(cx);
        } else {
            self.close_smart_sheet(window, cx);
        }
    }

    fn render_smart_delete(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let sheet = self
            .smart
            .as_ref()
            .expect("`render_smart_sheet` draws the alert only while its sheet is open");
        let text = sheet.form.delete_alert(&self.state.library.facets);
        let delete = sheet::alert_button(
            t,
            "smart-delete-confirm",
            Kind::Danger,
            ryn_text::text!("smart-delete-confirm"),
        )
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.delete_smart_shelf(cx)));
        let cancel = sheet::alert_button(
            t,
            "smart-delete-cancel",
            Kind::Normal,
            ryn_text::text!("smart-cancel"),
        )
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            this.ask_delete_smart_shelf(false, window, cx)
        }));
        let alert = ui::alert(
            t,
            "smart-delete-alert",
            &text.title,
            &text.message,
            vec![delete.into_any_element(), cancel.into_any_element()],
        )
        .debug_selector(|| "smart-delete-alert".into())
        .key_context(DIALOG_CONTEXT)
        .track_focus(&sheet.delete_focus)
        .on_action(cx.listener(|this, _: &CloseDialog, window, cx| {
            this.ask_delete_smart_shelf(false, window, cx)
        }));
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(c(t.colors.scrim))
            .occlude()
            .child(alert)
            .into_any_element()
    }
}

/// The words of the status of the count in this frame. `before` is the words of the status
/// in the frame before. A count is said once its answer came and no change of the rules
/// came for a pause (`settled`). While the rules change, the status stays in the tree if
/// its words stay, so that a screen reader does not say them again. A sheet without a rule
/// says nothing yet.
fn spoken_count(form: &SmartForm, settled: bool, before: Option<String>) -> Option<String> {
    if form.rules.rules.is_empty() {
        return None;
    }
    let title = form.panel().title;
    if settled && !form.waits() {
        return Some(title);
    }
    before.filter(|words| *words == title)
}

/// The width of the sheet: `wanted`, at least `SHEET_WIDTH`, and at most the main part of
/// the window less 24 px at each side.
fn smart_sheet_width(window: &Window, wanted: f32) -> f32 {
    let viewport = f32::from(window.viewport_size().width);
    let main_width = (viewport - crate::window::sidebar_width(viewport)).max(0.);
    (main_width - 48.).clamp(0., wanted.max(SHEET_WIDTH))
}

/// The width of the sheet and the widths of the field and the condition of the rules:
/// `FIELD_WIDTH` and `CONDITION_WIDTH`, or wider if a label that the rules show is wider,
/// so that each select shows its whole label. The sheet grows by what the selects take
/// more than on the board, so that the value keeps `VALUE_WIDTH` (a longer language:
/// Tamil "இந்தக் காலத்துக்குள் இல்லை"). If the window has no room for that, the selects take at
/// most the room that leaves the value `VALUE_MIN`; a label that is still wider ends with
/// "…".
fn rule_widths(t: &Theme, rules: &[ryn_api::SmartRule], window: &Window) -> (f32, (f32, f32)) {
    let body = &crate::theme::ty::BODY;
    let width = |label: &str| {
        ui::text_width(window, label, t.text.body.family, body.size, body.weight).ceil()
            + SELECT_CHROME
    };
    let field = rules
        .iter()
        .map(|rule| width(rule.field.label()))
        .fold(FIELD_WIDTH, f32::max);
    let condition = rules
        .iter()
        .map(|rule| width(rule.condition.label(&rule.field)))
        .fold(CONDITION_WIDTH, f32::max);
    // The row: the sheet less its sides, the remove button, and three gaps.
    let chrome = 2. * SHEET_SIDES + REMOVE_WIDTH + 3. * RULE_GAP;
    let sheet = smart_sheet_width(window, chrome + field + condition + VALUE_WIDTH);
    let room = sheet - chrome - VALUE_MIN;
    if field + condition <= room {
        return (sheet, (field, condition));
    }
    let field = field.min((room / 2.).max(room - condition));
    (sheet, (field, (room - field).max(CONDITION_WIDTH)))
}
