use ryn_api::{Accent, Scheme};

use super::*;
use crate::app_icon;

/// The width of a theme choice (`.th-opt`) and the height of its picture (`.pv`).
const THEME_WIDTH: f32 = 132.0;
const THEME_HEIGHT: f32 = 86.0;

/// An option of the library: its id, its text, its second line, whether it is on, and
/// the change that turns it over.
type LibraryOption = (
    &'static str,
    &'static str,
    Option<&'static str>,
    bool,
    fn(&mut Appearance),
);

impl SettingsWindow {
    pub(super) fn render_appearance(&mut self, t: &Theme, cx: &mut Context<Self>) -> Rows {
        let appearance = theme::appearance(cx);
        let mut rows = Rows::new(self.one_column);
        rows.add_choice(
            t,
            ryn_text::text!("settings-appearance-theme"),
            None,
            self.theme_choice(t, appearance, cx),
        );
        rows.add_choice(
            t,
            ryn_text::text!("settings-appearance-accent-colour"),
            None,
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(self.accent_choice(t, appearance, cx))
                .child(ui::sm(t).child(state::accent_note(ryn_api::system::MAC))),
        );
        rows.add(
            t,
            ryn_text::text!("settings-appearance-library"),
            None,
            library_options(t, appearance, cx),
        );
        rows.foot = Some(appearance_foot(t));
        rows
    }

    /// The themes, a choice of one for a screen reader: each theme says its name and
    /// whether it is chosen, and the arrow keys choose the theme after or before.
    fn theme_choice(&self, t: &Theme, appearance: Appearance, cx: &mut Context<Self>) -> Div {
        let schemes = Scheme::ALL;
        let mut themes = div()
            .flex()
            .flex_wrap()
            .gap(px(18.))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                let now = theme::appearance(cx);
                let index = schemes.iter().position(|s| *s == now.scheme).unwrap_or(0);
                let Some(next) = ui::choice_arrow_move(event, index, schemes.len()) else {
                    return;
                };
                cx.stop_propagation();
                // The next theme says no hint of the group: the hint was said as the focus
                // came into the group. The theme that the focus leaves keeps its
                // description.
                this.radio_stepped.step(index, next);
                this.set_appearance(
                    Appearance {
                        scheme: schemes[next],
                        ..now
                    },
                    cx,
                )
            }));
        // The pictures show what a theme colours; a screen reader hears it in words, so the
        // reader does not look for another colour of the pages. Each theme says it: Orca
        // says no description of the group, and a group without a description says its name
        // once. The place comes first ([`radio_place`]). The hint is said as the focus
        // comes into the group, not again on each arrow key
        // ([`SettingsWindow::radio_stepped`]).
        for (index, scheme) in schemes.into_iter().enumerate() {
            let on = appearance.scheme == scheme;
            let colours = self
                .radio_stepped
                .hints(index)
                .then(|| ryn_text::text!("settings-appearance-theme-spoken"));
            let item = div().id(("theme", scheme as usize)).a11y(
                gpui::A11y::labeled(gpui::Role::RadioButton, scheme.label())
                    .toggled(on)
                    .position(index + 1, schemes.len())
                    .description(radio_place(index, schemes.len(), colours)),
            );
            themes = themes.child(
                radio_item(item, on, &self.radio_focus[0])
                    .w(px(THEME_WIDTH))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .cursor_pointer()
                    .child(theme_picture(t, scheme, appearance.accent, on))
                    .child(div().font_weight(FontWeight(500.)).child(scheme.label()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_appearance(
                            Appearance {
                                scheme,
                                ..appearance
                            },
                            cx,
                        )
                    })),
            );
        }
        themes
    }

    /// The swatches of the accent colour, a choice of one too: each says the name of its
    /// colour. The name of the chosen colour follows them.
    fn accent_choice(&self, t: &Theme, appearance: Appearance, cx: &mut Context<Self>) -> Div {
        let accents = Accent::ALL;
        let mut swatches = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.))
            .pt(px(3.))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                let now = theme::appearance(cx);
                let index = accents.iter().position(|a| *a == now.accent).unwrap_or(0);
                let Some(next) = ui::choice_arrow_move(event, index, accents.len()) else {
                    return;
                };
                cx.stop_propagation();
                this.set_appearance(
                    Appearance {
                        accent: accents[next],
                        ..now
                    },
                    cx,
                )
            }));
        for (index, accent) in accents.into_iter().enumerate() {
            let on = appearance.accent == accent;
            let fill = Theme::of(false, accent).colors.accent;
            let mut dot = div().size(px(20.)).rounded_full().bg(c(fill));
            if accent == Accent::Lime {
                dot = dot.border_1().border_color(c(0x00000026));
            }
            let item = div().id(("accent", accent as usize)).a11y(
                gpui::A11y::labeled(gpui::Role::RadioButton, accent.label())
                    .toggled(on)
                    .position(index + 1, accents.len())
                    .description(radio_place(index, accents.len(), None)),
            );
            let mut swatch = radio_item(item, on, &self.radio_focus[1])
                .debug_selector(move || format!("accent-{}", accent.id()))
                .relative()
                .size(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(dot)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_appearance(
                        Appearance {
                            accent,
                            ..appearance
                        },
                        cx,
                    )
                }));
            if on {
                swatch = swatch.child(
                    div()
                        .absolute()
                        .top(px(-2.))
                        .left(px(-2.))
                        .size(px(30.))
                        .rounded_full()
                        .border_2()
                        .border_color(c(t.colors.ink)),
                );
            }
            swatches = swatches.child(swatch);
        }
        swatches.child(
            div()
                .ml(px(6.))
                .font_weight(FontWeight(500.))
                .child(appearance.accent.label()),
        )
    }

    pub fn set_appearance(&mut self, appearance: Appearance, cx: &mut Context<Self>) {
        self.note_applied();
        let before = theme::appearance(cx);
        theme::apply(appearance, cx);
        if appearance.accent != before.accent {
            app_icon::show(appearance.accent, cx);
        }
        shared::publish(Change::Appearance(appearance), cx);
        self.call(
            None,
            cx,
            move |backend| settings_actions::set_appearance(backend, appearance),
            |_, (), _| {},
        );
    }
}

/// The picture of a theme (`.th-opt .pv`): the sidebar and three covers in its colours,
/// or both halves for Match the Mac. The chosen one has an accent ring and a check.
fn theme_picture(t: &Theme, scheme: Scheme, accent: Accent, on: bool) -> Div {
    let mut picture = picture_frame(t, scheme, accent, on);
    // `overflow_hidden` clips to a rectangle, not to the rounded corners: on Linux the
    // square corners of a dark fill showed outside the border. Each fill takes the radius
    // of its corners itself: 10 px less the border of 1 px.
    let inner = if on { 10. } else { 9. };
    picture = match scheme {
        Scheme::Light | Scheme::Dark => {
            let dark = scheme == Scheme::Dark;
            let colors = &Theme::of(dark, accent).colors;
            let bar = |fill| div().h(px(5.)).rounded(px(2.)).bg(c(fill));
            let cover = |fill| div().w(px(18.)).h(px(27.)).rounded(px(2.)).bg(c(fill));
            let warm = if dark { colors.accent_ink } else { 0xff6b3dff };
            picture
                .child(
                    div()
                        .w(px(34.))
                        .h_full()
                        .rounded_l(px(inner))
                        .flex()
                        .flex_col()
                        .gap(px(5.))
                        .py(px(8.))
                        .px(px(6.))
                        .bg(c(colors.side))
                        .border_r_1()
                        .border_color(c(colors.line))
                        .child(bar(colors.accent_wash))
                        .child(bar(colors.line))
                        .child(bar(colors.line)),
                )
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .rounded_r(px(inner))
                        .bg(c(colors.win))
                        .flex()
                        .items_start()
                        .gap(px(6.))
                        .p(px(10.))
                        .child(cover(colors.accent))
                        .child(cover(warm))
                        .child(cover(colors.ink)),
                )
        }
        Scheme::System => {
            let light = Theme::of(false, accent).colors.win;
            let dark = Theme::of(true, accent).colors.win;
            picture
                .child(div().flex_1().h_full().rounded_l(px(inner)).bg(c(light)))
                .child(div().flex_1().h_full().rounded_r(px(inner)).bg(c(dark)))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .size(px(30.))
                                .rounded(px(8.))
                                .bg(c(0xffffffff))
                                .shadow(theme::shadows(&[theme::Shadow::new(
                                    0., 1., 3., 0., 0x00000040,
                                )]))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon(Icon::Display, 18., c(0x5b6270ff))),
                        ),
                )
        }
    };
    if on {
        picture = picture.child(
            div()
                .absolute()
                .right(px(6.))
                .bottom(px(6.))
                .size(px(18.))
                .rounded_full()
                .bg(c(t.colors.accent))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::Check, 10., c(t.colors.on_accent))),
        );
    }
    let mut wrapper = div().relative().w_full().child(picture);
    if on {
        wrapper = wrapper.child(
            div()
                .absolute()
                .top(px(-4.))
                .left(px(-4.))
                .right(px(-4.))
                .bottom(px(-4.))
                .rounded(px(14.))
                .border_2()
                .border_color(c(t.colors.accent)),
        );
    }
    wrapper
}

/// The rounded box of a theme picture (`.th-opt .pv`), without its content. The box of
/// Light and Dark has the window colour of its scheme under the sidebar and the body:
/// at Larger text, the edge of the sidebar falls inside a pixel, and the page white
/// showed between the two fills as a line of 1 px in the Dark picture. Match the system
/// keeps no fill: its seam lies next to the light half.
fn picture_frame(t: &Theme, scheme: Scheme, accent: Accent, on: bool) -> Div {
    let under = match scheme {
        Scheme::Light | Scheme::Dark => Some(Theme::of(scheme == Scheme::Dark, accent).colors.win),
        Scheme::System => None,
    };
    div()
        .relative()
        .w_full()
        .h(px(THEME_HEIGHT))
        .rounded(px(10.))
        .overflow_hidden()
        .flex()
        .when_some(under, |d, fill| d.bg(c(fill)))
        // `.th-opt.on .pv` replaces the ring of `ctrl-line` with the gap and the accent
        // ring: the chosen picture has no grey border.
        .when(!on, |d| d.border_1().border_color(c(t.colors.ctrl_line)))
}

#[cfg(test)]
#[path = "appearance_tests.rs"]
mod tests;

/// The options of the library: the progress under the covers, the counts in the sidebar,
/// and the larger covers.
fn library_options(t: &Theme, appearance: Appearance, cx: &mut Context<SettingsWindow>) -> Div {
    let options: [LibraryOption; 3] = [
        (
            "progress",
            ryn_text::text!("settings-appearance-show-progress-under-covers"),
            Some(ryn_text::text!(
                "settings-appearance-bar-under-each-book-you"
            )),
            appearance.progress_under_covers,
            |a| a.progress_under_covers = !a.progress_under_covers,
        ),
        (
            "counts",
            ryn_text::text!("settings-appearance-show-counts-sidebar"),
            None,
            appearance.counts_in_sidebar,
            |a| a.counts_in_sidebar = !a.counts_in_sidebar,
        ),
        (
            "larger",
            ryn_text::text!("settings-appearance-show-covers-larger"),
            Some(ryn_text::text!(
                "settings-appearance-fewer-books-row-more-each"
            )),
            appearance.larger_covers,
            |a| a.larger_covers = !a.larger_covers,
        ),
    ];
    let mut library = div().flex().flex_col();
    for (id, title, sub, on, toggle) in options {
        library = library.child(
            option_row(t, id, Mark::Check(on), title, sub.map(str::to_owned)).on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let mut next = appearance;
                    toggle(&mut next);
                    this.set_appearance(next, cx);
                }),
            ),
        );
    }
    library
}

/// The foot of Appearance: the note that the changes apply at once. Only macOS has an app
/// menu, a Help menu, and a menu bar that lists the keys. On every other system, About
/// Readwyn, the manual, the introduction, and Keyboard shortcuts open from here, four
/// buttons at the left (`LinuxSettings.dc.html`).
fn appearance_foot(t: &Theme) -> AnyElement {
    let note = ui::sm(t).child(ryn_text::text!(
        "settings-appearance-changes-apply-right-away"
    ));
    if !ryn_api::system::MAC {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .pt(px(8.))
            .child(
                small_button(
                    "about-readwyn",
                    Kind::Normal,
                    ryn_text::text!("settings-appearance-about-app"),
                )
                .build(t)
                .debug_selector(|| "about-readwyn".into())
                .on_click(|_, _, cx| {
                    crate::about::open(cx);
                }),
            )
            .child(
                small_button(
                    "readwyn-help",
                    Kind::Normal,
                    ryn_text::text!("settings-appearance-help"),
                )
                .build(t)
                .debug_selector(|| "readwyn-help".into())
                .on_click(|_, _, cx| crate::help::open(cx)),
            )
            .child(
                small_button(
                    "readwyn-introduction",
                    Kind::Normal,
                    ryn_text::text!("settings-appearance-introduction"),
                )
                .build(t)
                .debug_selector(|| "readwyn-introduction".into())
                .on_click(|_, _, cx| crate::intro::show_in_library_window(cx)),
            )
            .child(
                small_button(
                    "keyboard-shortcuts",
                    Kind::Normal,
                    ryn_text::text!("settings-appearance-shortcuts"),
                )
                .build(t)
                .debug_selector(|| "keyboard-shortcuts".into())
                .on_click(|_, _, cx| {
                    crate::shortcuts::open(cx);
                }),
            )
            .child(div().flex_1())
            .child(note)
            .into_any_element()
    } else {
        note.pt(px(8.)).text_right().into_any_element()
    }
}
