//! Settings › Accessibility (`design/quire/SettingsAccessibility.dc.html`): the choices
//! for text, seeing, motion, and sound. A choice applies at once.

use gpui::{FocusHandle, KeyDownEvent};
use ryn_api::{Accessibility, LargerText, PageTheme, ReaderSettings};
use ryn_text::text;

use super::*;

/// The id of the choice Larger text: Off and the four sizes, not a switch.
pub(crate) const LARGER_TEXT: &str = "a11y-larger";

/// One choice of the tab: its id, name, explanation, note of the system setting, and
/// whether it is on. Larger text ([`LARGER_TEXT`]) is the row of [`larger_text_row`].
pub(crate) struct Choice {
    pub id: &'static str,
    pub name: &'static str,
    pub text: String,
    pub system: Option<String>,
    pub on: bool,
}

/// The note of a choice that starts at a setting of the system.
fn system_note(setting: &'static str) -> Option<String> {
    match setting {
        "contrast" => Some(text!("settings-contrast-system").to_owned()),
        "motion" => Some(text!("settings-motion-system").to_owned()),
        "shapes" if ryn_api::system::MAC => Some(text!("settings-shapes-system").to_owned()),
        _ => None,
    }
}

/// The words of a size of Larger text: "Off", "150 %".
pub(crate) fn size_label(size: LargerText) -> String {
    if size.is_on() {
        text!("settings-larger-text-size", percent = size.percent())
    } else {
        text!("settings-larger-text-off").to_owned()
    }
}

/// The explanation of Larger text in Settings. macOS names View › Larger Text; a system
/// without a menu bar of the app names the keys of one size larger and smaller
/// (`LinuxSettingsAccessibility.dc.html`).
pub(crate) fn larger_text_explanation() -> String {
    text!(
        "settings-larger-text-explanation",
        larger = crate::keys::label("⌥⌘="),
        smaller = crate::keys::label("⌥⌘−")
    )
}

/// The row of Larger text (`SettingsAccessibility.dc.html`, `FirstRunAccessibility`): its
/// name and `explanation`, and under them the choice of Off and the four sizes, a radio
/// group in the look of a segmented control (`ui::seg_choice`, `ui::seg_option`). Tab
/// reaches only the chosen size: the other sizes call `no_tab()`. The arrow keys choose the
/// size after or before at once (`ui::choice_step`), and the focus goes with the chosen size
/// (`focus`). A click, Return, or Space on a size chooses it and takes the focus to it. A
/// screen reader hears the group "Larger text" with its explanation, and each size as
/// "150 %, selected, radio button, 3 of 5".
pub(crate) fn larger_text_row(
    t: &Theme,
    explanation: &str,
    focus: &FocusHandle,
    first: bool,
    cx: &App,
) -> Div {
    larger_text_row_explained(t, explanation, focus, first, |_| false, cx)
}

/// The index of `size` in [`LargerText::ALL`].
fn size_index(size: LargerText) -> usize {
    LargerText::ALL.iter().position(|s| *s == size).unwrap_or(0)
}

/// The index of the size that an arrow key of `event` chooses, from the size of now: the
/// arrow keys of [`larger_text_row`].
fn stepped_size(event: &KeyDownEvent, cx: &App) -> Option<(usize, usize)> {
    let step = ui::choice_step(event)?;
    let now = crate::a11y::larger_text(cx);
    let next = if step > 0 {
        now.larger()
    } else {
        now.smaller()
    };
    Some((size_index(now), size_index(next)))
}

/// A [`larger_text_row`] whose size `i` also says `explanation` after its place if
/// `explained(i)`: Orca says no description of the radio group, so nothing else says what
/// Larger text does.
pub(crate) fn larger_text_row_explained(
    t: &Theme,
    explanation: &str,
    focus: &FocusHandle,
    first: bool,
    explained: impl Fn(usize) -> bool,
    cx: &App,
) -> Div {
    let now = crate::a11y::larger_text(cx);
    let name = text!("settings-larger-text");
    let count = LargerText::ALL.len();
    let mut choice = ui::seg_choice(t, name)
        .a11y(gpui::A11y::labeled(gpui::Role::RadioGroup, name).description(explanation.to_owned()))
        .debug_selector(|| "larger-text-sizes".into())
        .mt(px(8.))
        .on_key_down(move |event: &KeyDownEvent, _, cx| {
            let Some(step) = ui::choice_step(event) else {
                return;
            };
            let next = if step > 0 {
                now.larger()
            } else {
                now.smaller()
            };
            crate::a11y::change(cx, |a| a.larger_text = next);
            cx.stop_propagation();
        });
    for (i, size) in LargerText::ALL.into_iter().enumerate() {
        let on = size == now;
        let label = size_label(size);
        // Each size says its place as its description: Orca says the place of a radio
        // button only for Where Am I, and the place tells that the arrow keys give four
        // more sizes.
        let place = if explained(i) {
            super::radio_place(i, count, Some(explanation))
        } else {
            text!(
                "settings-larger-text-place-spoken",
                index = i + 1,
                count = count
            )
        };
        let spoken = gpui::A11y::labeled(gpui::Role::RadioButton, label.clone())
            .toggled(on)
            .position(i + 1, count)
            .description(place);
        let focus = focus.clone();
        // Only the chosen size is a tab stop (`ui::seg_option`), and a press of a size takes
        // the focus to it: a size that is not chosen has no focus of its own to lose when it
        // becomes the chosen size.
        choice = choice.child(
            ui::seg_option(t, ("larger-text-size", i), &label, on, i, count)
                .a11y(spoken)
                .when(on, |d| d.track_focus(&focus))
                .on_click(move |_, window, cx| {
                    crate::a11y::change(cx, |a| a.larger_text = size);
                    focus.focus(window);
                }),
        );
    }
    let row = div()
        .flex()
        .flex_col()
        .items_start()
        .px(px(16.))
        .py(px(12.))
        // The radio group says the name and the explanation.
        .child(
            div()
                .a11y_hidden()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().font_weight(FontWeight(500.)).child(name))
                .child(ui::sm(t).child(explanation.to_owned())),
        )
        .child(choice);
    if first {
        row
    } else {
        row.border_t_1().border_color(c(t.colors.line))
    }
}

/// The choices as they are now. `easy` is true if books open in the reader style Easy.
pub(crate) fn choices(cx: &App, easy: bool) -> Vec<(&'static str, Vec<Choice>)> {
    let a = crate::a11y::choices(cx);
    let system = crate::a11y::system();
    vec![
        (
            text!("settings-accessibility-text"),
            vec![
                Choice {
                    id: LARGER_TEXT,
                    name: text!("settings-larger-text"),
                    text: larger_text_explanation(),
                    system: None,
                    on: a.larger_text.is_on(),
                },
                Choice {
                    id: "a11y-easy",
                    name: text!("settings-easy-books"),
                    text: text!("settings-easy-books-explanation").to_owned(),
                    system: None,
                    on: easy,
                },
            ],
        ),
        (
            text!("settings-accessibility-seeing"),
            vec![
                Choice {
                    id: "a11y-contrast",
                    name: text!("settings-stronger-contrast"),
                    text: text!("settings-stronger-contrast-explanation").to_owned(),
                    system: system_note("contrast"),
                    on: a.stronger_contrast(system),
                },
                Choice {
                    id: "a11y-shapes",
                    name: text!("settings-shapes"),
                    text: text!("settings-shapes-explanation").to_owned(),
                    system: system_note("shapes"),
                    on: a.shapes(system),
                },
            ],
        ),
        (
            text!("settings-accessibility-motion"),
            vec![Choice {
                id: "a11y-motion",
                name: text!("settings-less-motion"),
                text: text!("settings-less-motion-explanation").to_owned(),
                system: system_note("motion"),
                on: a.less_motion(system),
            }],
        ),
        (
            text!("settings-accessibility-sound"),
            vec![Choice {
                id: "a11y-sound",
                name: text!("settings-sound-cues"),
                text: text!("settings-sound-cues-explanation").to_owned(),
                system: None,
                on: a.sound_cues,
            }],
        ),
    ]
}

/// Turns the switch `id` over. Easy-to-read books changes the reader settings: `reader`
/// gives the settings now, and the change returns the new ones. Larger text is no switch:
/// [`larger_text_row`] chooses its size. "Stronger contrast" on chooses the page colour
/// High contrast. "Stronger contrast" off gives back the page colour App if the page colour
/// is High contrast. The user can choose another page colour after.
pub(crate) fn toggle(id: &str, cx: &mut App, reader: ReaderSettings) -> Option<ReaderSettings> {
    let system = crate::a11y::system();
    let flip = |a: &mut Accessibility| match id {
        "a11y-contrast" => a.stronger_contrast = Some(!a.stronger_contrast(system)),
        "a11y-shapes" => a.shapes = Some(!a.shapes(system)),
        "a11y-motion" => a.less_motion = Some(!a.less_motion(system)),
        "a11y-sound" => a.sound_cues = !a.sound_cues,
        _ => {}
    };
    if id == "a11y-easy" {
        let mut next = reader;
        next.toggle_easy_to_read();
        return Some(next);
    }
    crate::a11y::change(cx, flip);
    // Stronger contrast chooses the page colour High contrast, and gives back the colour
    // of the app when it goes off. The user can choose another colour after.
    if id == "a11y-contrast" {
        let strong = crate::a11y::stronger_contrast(cx);
        let page = match (strong, reader.page_theme) {
            (true, _) => PageTheme::HighContrast,
            (false, PageTheme::HighContrast) => PageTheme::App,
            (false, page) => page,
        };
        if page != reader.page_theme {
            return Some(ReaderSettings {
                page_theme: page,
                ..reader
            });
        }
    }
    None
}

impl SettingsWindow {
    pub(super) fn render_accessibility(&mut self, t: &Theme, cx: &mut Context<Self>) -> Rows {
        let reader = self.state.reader;
        let easy = reader.easy_to_read();
        let mut rows = Rows::new(self.one_column);
        for (group, list) in choices(cx, easy) {
            let mut body = ui::list(t);
            for (i, choice) in list.into_iter().enumerate() {
                let id = choice.id;
                if id == LARGER_TEXT {
                    // The size that the focus comes to says the explanation; a size that an
                    // arrow key chose does not say it again. A change of the size says that
                    // it applies at once, as every change in Settings does.
                    let stepped = &self.larger_stepped;
                    let row = larger_text_row_explained(
                        t,
                        &choice.text,
                        &self.larger_text_focus,
                        i == 0,
                        |index| stepped.hints(index),
                        cx,
                    );
                    body = body.child(
                        row.capture_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                            if let Some((from, to)) = stepped_size(event, cx) {
                                this.larger_stepped.step(from, to);
                                if from != to {
                                    this.note_applied();
                                }
                            }
                        }))
                        .capture_any_mouse_down(
                            cx.listener(|this, _: &MouseDownEvent, _, _| this.note_applied()),
                        ),
                    );
                    continue;
                }
                body = body.child(
                    ui::switch_row(
                        t,
                        id,
                        choice.name,
                        &choice.text,
                        choice.system.as_deref(),
                        choice.on,
                        i == 0,
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.note_applied();
                            let reader = this.state.reader;
                            if let Some(next) = toggle(id, cx, reader) {
                                this.set_reader(next, cx);
                            }
                            cx.notify();
                        },
                    )),
                );
            }
            rows.add(t, group, None, body.w_full());
        }
        rows.foot = Some(
            ui::sm(t)
                .pt(px(8.))
                .text_right()
                .child(text!("settings-accessibility-foot"))
                .into_any_element(),
        );
        rows
    }
}
