//! The first run (`docs/ui/accessibility.md`, "The first run"): the sheet "Make Readwyn easy
//! for you" (`design/quire/FirstRunAccessibility.dc.html`), then the introduction
//! (`design/quire/Introduction.dc.html`). The steps and the slides are in
//! `ryn_view::intro`.
//!
//! - Each choice applies at once. "Next" is the default button: Return presses it.
//! - The sheet of the choices has no close button, and Escape does nothing there. Its quiet
//!   button "Skip introduction", left of "Next", ends the first run without the slides, as
//!   "Skip" of a slide does; the choices stay. Tab order: the choices, "Skip introduction",
//!   "Next". Larger text is one Tab stop, the chosen size: Tab leaves the radio group, and
//!   the arrow keys move in it. Return on the focused "Skip introduction" presses it.
//! - Each slide but the last has the quiet button "Skip" before "Back"
//!   (`design/quire/Introduction.dc.html`). "Skip", and Escape on any slide, close the
//!   slides, at the first run and from Help › Readwyn Introduction, as the last button
//!   does: at the first run its end is stored.
//! - The last button is "Go to my library" over an empty library, else "Start reading"
//!   (`design/quire/IntroductionStartReading.dc.html`).
//! - On a slide, Return goes to the next slide, and the arrow keys go back and forward.
//!   Return on "Back" presses "Back". The tooltips of "Back" and "Next" name the arrow
//!   keys. The focus stays on "Next" from slide to slide, and a screen reader hears the
//!   sentence and the place of each slide once, in the status of the slide. Shift-Tab from
//!   "Next" reaches "Back", then "Skip" (each slide but the last). Return on the focused
//!   "Back" or "Skip" presses that button. A screen reader names "Skip" "Skip the
//!   introduction" (`intro-skip-tip`).
//! - The end of the first run gives the focus to the search of the library (`end_intro`).
//! - Help › Readwyn Introduction opens the slides again; on Linux and Windows, which have
//!   no menu bar of the app, the button "Readwyn introduction" of Settings › Appearance
//!   does it too ([`show_in_library_window`]). These slides have the same keys and "Skip",
//!   and their end does not change `Accessibility::introduced`.

mod pictures;

use gpui::prelude::FluentBuilder;
use gpui::{
    A11y, AnyElement, App, ClickEvent, Context, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, Live, ParentElement, Role, ScrollHandle, StatefulInteractiveElement, Styled,
    Window, div, linear_color_stop, linear_gradient, px,
};
use ryn_api::ReaderSettings;
use ryn_text::text;
use ryn_view::intro::{Intro, IntroStep, SLIDES, actions};

use crate::sheet;
use crate::theme::Theme;
use crate::ui::{self, Kind, TextStyled, c};
use crate::window::LibraryWindow;

gpui::actions!(readwyn_intro, [CloseIntro]);

/// The key context of the sheet of the choices and of the slides: Escape there is
/// [`CloseIntro`], before a binding of Escape of the library window takes it.
pub const INTRO_CONTEXT: &str = "IntroSheet";

/// The width of the sheet of the choices and of the slides.
const CHOICES_WIDTH: f32 = 520.;
const SLIDE_WIDTH: f32 = 560.;

/// The first run or the introduction while it shows.
pub struct IntroSheet {
    pub intro: Intro,
    /// The focus of "Next": it stays there from slide to slide.
    next: FocusHandle,
    /// The focus of the last button ("Start reading" or "Go to my library"), in the place
    /// of "Next" on the last slide. The focus moves to it: a button that only changes its
    /// name, as "Next" does, makes Orca say "Start reading" without its role
    /// (`docs/ui/accessibility.md`, "The robots").
    start: FocusHandle,
    /// The focus of "Skip" (of "Skip introduction" on the sheet of the choices) and of
    /// "Back": Return presses the focused one of them, not "Next". A reader who goes to
    /// "Skip" with Tab and presses Return skips.
    skip: FocusHandle,
    back: FocusHandle,
    /// The focus goes to "Next" at the next frame.
    focus_next: bool,
    /// The step on which the sheet opened, or on which the slides began after the choices.
    /// The dialog says the sentence of that slide as its description when the focus goes
    /// into it, and the status of the sentence is not live there. Otherwise Orca reads the
    /// sentence of the status before the name of the dialog, and says the place twice
    /// (`docs/ui/accessibility.md`, "The robots"). The status speaks each later slide.
    opened_on: IntroStep,
    /// The chosen size of Larger text on the sheet of the choices.
    larger_text_focus: FocusHandle,
    /// The reader settings as they are now, once loaded: "Easy-to-read books" and "Stronger
    /// contrast" change them. A change in Settings or in a book over the sheet comes here
    /// ([`LibraryWindow::set_intro_reader`]).
    reader: Option<ReaderSettings>,
    /// The scroll of the picture of a slide and of the choices: the fade at their lower
    /// edge shows while more is under it.
    picture_scroll: ScrollHandle,
    choices_scroll: ScrollHandle,
}

/// The focus handles of the buttons of the foot of a slide: the default button ("Next" or
/// the last button), "Skip", and "Back".
struct Foot {
    next: FocusHandle,
    skip: FocusHandle,
    back: FocusHandle,
}

/// The choices of the first-run sheet: the ids of Settings › Accessibility
/// (`crate::settings::accessibility`), without the sound cues of the 3D library.
const FIRST_RUN_CHOICES: [&str; 5] = [
    "a11y-larger",
    "a11y-easy",
    "a11y-contrast",
    "a11y-motion",
    "a11y-shapes",
];

/// The short line of each choice on the first-run sheet.
fn first_run_text(id: &str) -> &'static str {
    match id {
        "a11y-larger" => text!("intro-larger-text"),
        "a11y-easy" => text!("intro-easy-books"),
        "a11y-contrast" => text!("intro-stronger-contrast"),
        "a11y-motion" => text!("intro-less-motion"),
        _ => text!("intro-shapes"),
    }
}

/// The line of a choice for a screen reader, if it is not the drawn line. Orca leaves out a
/// description that is too like the name: "Stronger edges and lines, and a high-contrast
/// page." is too like "Stronger contrast", and Orca says nothing after the name
/// (`docs/ui/accessibility.md`, "The robots").
fn first_run_spoken(id: &str) -> &'static str {
    match id {
        "a11y-contrast" => text!("intro-stronger-contrast-spoken"),
        _ => first_run_text(id),
    }
}

impl LibraryWindow {
    /// Starts the first run if the user has not seen it: at the start of the app. The app
    /// calls it in `ryn_ui::run`, not in `LibraryWindow::new`: the tests that make a window do
    /// not see the first run. If the stored appearance did not read, the app does not know
    /// whether the user saw it: the first run does not show, and a toast says the fault.
    pub fn start_first_run(&mut self, cx: &mut Context<Self>) {
        if let Some(error) = ryn_view::settings::actions::unread_appearance() {
            self.state.notices.error(error.message);
            self.message_shown(cx);
        } else if !crate::a11y::choices(cx).introduced {
            self.open_intro(Intro::first_run(), cx);
        }
    }

    /// Shows `intro`.
    pub fn open_intro(&mut self, intro: Intro, cx: &mut Context<Self>) {
        self.intro = Some(IntroSheet {
            intro,
            next: cx.focus_handle().tab_stop(true),
            start: cx.focus_handle().tab_stop(true),
            skip: cx.focus_handle().tab_stop(true),
            back: cx.focus_handle().tab_stop(true),
            focus_next: intro.step != IntroStep::Choices,
            opened_on: intro.step,
            larger_text_focus: cx.focus_handle(),
            reader: None,
            picture_scroll: ScrollHandle::new(),
            choices_scroll: ScrollHandle::new(),
        });
        self.load_intro_reader(cx);
        cx.notify();
    }

    /// Reads the reader settings that the choices of the sheet change.
    fn load_intro_reader(&mut self, cx: &mut Context<Self>) {
        self.call(None, cx, actions::load_reader, |this, reader, cx| {
            // A change that came during the read is newer than its reply.
            if this.intro.as_ref().is_some_and(|s| s.reader.is_none()) {
                this.set_intro_reader(reader, cx);
            }
        });
    }

    /// Gives the sheet the reader settings as they are now: a choice of the sheet stores
    /// them all, so an old copy would undo what the user chose in another place.
    pub(crate) fn set_intro_reader(&mut self, reader: ReaderSettings, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.intro {
            sheet.reader = Some(reader);
            cx.notify();
        }
    }

    /// "Next" or Return: the next step, or the end after the last slide.
    fn intro_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.intro else {
            return;
        };
        let was_choices = sheet.intro.step == IntroStep::Choices;
        if sheet.intro.advance() {
            self.end_intro(window, cx);
        } else if was_choices {
            sheet.focus_next = true;
            sheet.opened_on = sheet.intro.step;
        }
        cx.notify();
    }

    /// The end of the introduction: the last button, "Skip", "Skip introduction", or Escape.
    /// The end of the first run is stored: it does not show again. The choices stay.
    fn end_intro(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = self.intro.take() else {
            return;
        };
        if sheet.intro.ends_first_run() {
            crate::a11y::change(cx, |a| *a = sheet.intro.ended(*a));
            // The reader hears where they are: the search of the library, which the first
            // slide names, or "Add books" of an empty library (the home of the focus). Without
            // it the focus stays on the window alone.
            self.focus_search(window, cx);
        }
        cx.notify();
    }

    fn intro_back(&mut self, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.intro {
            sheet.intro.back();
            cx.notify();
        }
    }

    /// "Skip" or Escape: a slide closes, at the first run too, with the end of the last
    /// button. The sheet of the choices stays.
    fn close_intro(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.intro.as_ref().is_some_and(|s| s.intro.can_close()) {
            self.end_intro(window, cx);
        }
    }

    /// "Skip introduction" of the sheet of the choices: the first run ends without the
    /// slides, as "Skip" of a slide ends it. The choices that the user made stay.
    fn skip_choices(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .intro
            .as_ref()
            .is_some_and(|s| s.intro.can_skip_choices())
        {
            self.end_intro(window, cx);
        }
    }

    /// Turns the choice `id` over, as Settings › Accessibility does. While the reader
    /// settings have not read, the sheet reads them again and stores no change of them: a
    /// save writes them all, so it would put the defaults over the settings of the user.
    fn toggle_intro_choice(&mut self, id: &'static str, cx: &mut Context<Self>) {
        let read = self.intro.as_ref().and_then(|s| s.reader);
        let next = crate::settings::accessibility::toggle(id, cx, read.unwrap_or_default());
        if next.is_some() && read.is_none() {
            self.load_intro_reader(cx);
        } else if let Some(next) = next {
            if let Some(sheet) = &mut self.intro {
                sheet.reader = Some(next);
            }
            crate::shared::publish(crate::shared::Change::Reader(next), cx);
            self.call(
                None,
                cx,
                move |backend| actions::set_reader(backend, next),
                |_, (), _| {},
            );
        }
        cx.notify();
    }

    pub(crate) fn render_intro(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sheet = self.intro.as_mut()?;
        let last = sheet.intro.on_last_slide();
        let (next, other) = if last {
            (sheet.start.clone(), &sheet.next)
        } else {
            (sheet.next.clone(), &sheet.start)
        };
        // The default button keeps the focus from slide to slide, also when "Next" becomes
        // the last button and back. It takes the focus of "Skip" and of "Back" when they go:
        // "Skip" on the last slide, "Back" on the first. "Skip introduction" of the sheet of
        // the choices has the focus of "Skip".
        let has_skip = sheet.intro.can_skip() || sheet.intro.can_skip_choices();
        let lost = (!has_skip && sheet.skip.is_focused(window))
            || (!sheet.intro.can_go_back() && sheet.back.is_focused(window));
        if std::mem::take(&mut sheet.focus_next) || other.is_focused(window) || lost {
            window.focus(&next);
        }
        let intro = sheet.intro;
        let opened_on = sheet.opened_on;
        let handles = Foot {
            next,
            skip: sheet.skip.clone(),
            back: sheet.back.clone(),
        };
        // The sheet is never higher than the window less 24 px above and below it: the
        // middle scrolls (`FirstRunAccessibility.dc.html`, right).
        let most = sheet::height(window, 24., 24.);
        let panel = match intro.slide() {
            None => self.render_choices(t, cx),
            Some(slide) => self.render_slide(t, intro, slide, &handles, opened_on, cx),
        }
        .max_h(px(most));
        Some(
            ui::scrim(t, "intro-scrim")
                .items_center()
                .child(panel)
                .into_any_element(),
        )
    }

    /// Return presses "Next", or "Skip", "Skip introduction", or "Back" if it has the focus;
    /// on a slide the arrow keys go back and forward, and Escape closes the slides. The keys
    /// of a slide come before the controls. On a slide, Return on another control than the
    /// default button goes on to that control.
    fn intro_keys(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(sheet) = &self.intro else {
            return false;
        };
        let slides = sheet.intro.step != IntroStep::Choices;
        let on_skip = slides && sheet.skip.is_focused(window);
        let on_skip_choices = sheet.intro.can_skip_choices() && sheet.skip.is_focused(window);
        let on_back = slides && sheet.back.is_focused(window) && sheet.intro.can_go_back();
        let default = if sheet.intro.on_last_slide() {
            &sheet.start
        } else {
            &sheet.next
        };
        let focus_elsewhere = window.focused(cx).is_some_and(|focus| focus != *default);
        let return_presses_next = sheet.intro.return_presses_next(focus_elsewhere);
        match event.keystroke.key.as_str() {
            "enter" if !event.keystroke.modifiers.modified() && on_skip_choices => {
                self.skip_choices(window, cx)
            }
            "enter" if !event.keystroke.modifiers.modified() && on_skip => {
                self.close_intro(window, cx)
            }
            "enter" if !event.keystroke.modifiers.modified() && on_back => self.intro_back(cx),
            "enter" if !event.keystroke.modifiers.modified() && return_presses_next => {
                self.intro_next(window, cx)
            }
            "right" if slides => self.intro_next(window, cx),
            "left" if slides => self.intro_back(cx),
            "escape" => self.close_intro(window, cx),
            _ => return false,
        }
        true
    }

    fn render_choices(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let easy = self
            .intro
            .as_ref()
            .and_then(|s| s.reader)
            .is_some_and(|r| r.easy_to_read());
        let choices: Vec<_> = crate::settings::accessibility::choices(cx, easy)
            .into_iter()
            .flat_map(|(_, list)| list)
            .collect();
        let mut list = ui::list(t);
        for (i, id) in FIRST_RUN_CHOICES.into_iter().enumerate() {
            let Some(choice) = choices.iter().find(|c| c.id == id) else {
                continue;
            };
            if id == crate::settings::accessibility::LARGER_TEXT {
                if let Some(sheet) = &self.intro {
                    list = list.child(crate::settings::accessibility::larger_text_row(
                        t,
                        first_run_text(id),
                        &sheet.larger_text_focus,
                        i == 0,
                        cx,
                    ));
                }
                continue;
            }
            let row = ui::switch_row(
                t,
                id,
                choice.name,
                first_run_text(id),
                // The note of the system setting that the switch starts at, as in
                // Settings › Accessibility.
                choice.system.as_deref(),
                choice.on,
                i == 0,
            );
            // The switch says its spoken line in place of the drawn line, which is hidden.
            let spoken = first_run_spoken(id);
            let row = if spoken == first_run_text(id) {
                row
            } else {
                row.a11y(
                    A11y::labeled(Role::Switch, choice.name.to_owned())
                        .description(spoken)
                        .toggled(choice.on),
                )
            };
            list = list.child(row.on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_intro_choice(id, cx)),
            ));
        }
        let body = div()
            .id("intro-choices-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .when_some(self.intro.as_ref(), |d, sheet| {
                d.track_scroll(&sheet.choices_scroll)
            })
            .flex()
            .flex_col()
            .gap(px(12.))
            .px(px(24.))
            .pt(px(20.))
            .pb(px(20.))
            .child(list.flex_none())
            .child(
                ui::sm(t)
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(crate::assets::icon(
                        crate::assets::Icon::Settings,
                        12.,
                        c(t.colors.icon),
                    ))
                    .child(text!("intro-same-choices")),
            );
        // "Skip introduction": a quiet button left of "Next", with the gap of the foot
        // (`FirstRunAccessibility.dc.html`). Its label says what it skips and is its name for
        // a screen reader: a name that does not contain the label breaks the rule of the
        // label in the name. It has the focus of "Skip", so that Return on it skips.
        let skip =
            self.intro
                .as_ref()
                .filter(|sheet| sheet.intro.can_skip_choices())
                .map(|sheet| {
                    ui::button("intro-choices-skip", Kind::Ghost)
                        .label(sheet.intro.skip_choices_label())
                        .build(t)
                        .debug_selector(|| "intro-choices-skip".into())
                        .track_focus(&sheet.skip)
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.skip_choices(window, cx)
                        }))
                });
        sheet::panel(t, "intro-choices", || "intro-choices".into(), CHOICES_WIDTH)
            .key_context(INTRO_CONTEXT)
            .on_action(cx.listener(|this, _: &CloseIntro, window, cx| this.close_intro(window, cx)))
            .a11y(A11y::labeled(Role::Dialog, text!("intro-choices-title")).modal())
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if this.intro_keys(event, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .type_style(&crate::theme::ty::BODY)
            .child(sheet::head(
                t,
                text!("intro-choices-title"),
                text!("intro-choices-lead"),
            ))
            // The fade at the lower edge says that more choices are under it
            // (`FirstRunAccessibility.dc.html`, 200 %).
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(body)
                    .children(
                        self.intro
                            .as_ref()
                            .and_then(|sheet| lower_fade(t.colors.panel, &sheet.choices_scroll)),
                    ),
            )
            .child(
                sheet::foot(t).child(div().flex_1()).children(skip).child(
                    ui::button("intro-next", Kind::Primary)
                        .label(text!("intro-next"))
                        .build(t)
                        .debug_selector(|| "intro-next".into())
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.intro_next(window, cx)
                        })),
                ),
            )
    }

    fn render_slide(
        &self,
        t: &Theme,
        intro: Intro,
        slide: ryn_view::intro::Slide,
        handles: &Foot,
        opened_on: IntroStep,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let index = match intro.step {
            IntroStep::Slide(index) => index,
            IntroStep::Choices => 0,
        };
        let last = intro.on_last_slide();
        // "Go to my library" over the welcome page of an empty library, else "Start reading".
        let empty_library = self.state.shows_welcome();
        let next_label = intro.next_label(empty_library);
        // The last button is a button of its own, with its own focus (`start`).
        let next_id = if last { "intro-start" } else { "intro-next" };
        let place = intro.place().unwrap_or_default();
        let mut dots = div().a11y_hidden().flex().gap(px(5.));
        for i in 0..SLIDES.len() {
            let on = i == index;
            dots = dots.child(div().size(px(6.)).rounded_full().bg(c(if on {
                t.colors.accent_line
            } else {
                t.colors.ctrl_line
            })));
        }
        let say = div()
            .debug_selector(|| "intro-sentence".into())
            // A screen reader speaks the sentence and the place after each change. On the
            // slide on which the sheet opened, the dialog says the sentence (`opened_on`).
            // On the last slide too: the focus moves to "Start reading", and Orca presents
            // the dialog again with the sentence as its description, so a live status would
            // say the sentence twice (`docs/ui/accessibility.md`, "The robots"). The name of
            // the dialog says the place.
            .a11y(
                A11y::new(Role::Status)
                    .label(intro.spoken().unwrap_or_default())
                    .live(if intro.step == opened_on || last {
                        Live::Off
                    } else {
                        Live::Polite
                    }),
            )
            .px(px(32.))
            .pt(px(24.))
            .pb(px(28.))
            .face(crate::theme::SENTENCE_FACE, 18., 500.)
            .line_height(px(27.))
            // The status says the sentence with its place: the text is not a second node.
            .child(div().a11y_hidden().child(slide.sentence));
        // The tooltip of the default button names the arrow key that does the same.
        let mut next_button = ui::button(next_id, Kind::Primary).label(next_label);
        if let Some(tip) = intro.next_tip(empty_library) {
            next_button = next_button.tooltip(tip);
        }
        // "Skip" closes the slides as Escape does: a quiet button before "Back", 6 px
        // further from it than the gap of the foot, so that it stands apart from the buttons
        // that move through the slides, on each slide but the last (`Introduction.dc.html`).
        // Tab order: Skip, Back, Next. Its tooltip is its spoken name (`Button::spoken`).
        let skip = intro.can_skip().then(|| {
            ui::button("intro-skip", Kind::Ghost)
                .label(intro.skip_label())
                .tooltip(intro.skip_tip())
                .spoken(intro.skip_tip())
                .build(t)
                .debug_selector(|| "intro-skip".into())
                .track_focus(&handles.skip)
                .mr(px(6.))
                .on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.close_intro(window, cx)),
                )
        });
        let foot = sheet::foot(t)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(dots)
                    .child(ui::sm(t).tnum().a11y_hidden().child(place)),
            )
            .child(div().flex_1())
            .children(skip)
            .child(
                ui::button("intro-back", Kind::Normal)
                    .label(text!("intro-back"))
                    .tooltip(intro.back_tip())
                    .disabled(!intro.can_go_back())
                    .build(t)
                    .debug_selector(|| "intro-back".into())
                    .when(intro.can_go_back(), |b| b.track_focus(&handles.back))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.intro_back(cx))),
            )
            .child(
                next_button
                    .build(t)
                    .debug_selector(|| "intro-next".into())
                    .track_focus(&handles.next)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| this.intro_next(window, cx)),
                    ),
            );
        sheet::panel(t, "intro-slides", || "intro-slides".into(), SLIDE_WIDTH)
            .key_context(INTRO_CONTEXT)
            .on_action(cx.listener(|this, _: &CloseIntro, window, cx| this.close_intro(window, cx)))
            .a11y(
                A11y::labeled(Role::Dialog, intro.dialog_label())
                    .description(slide.sentence.to_owned())
                    .modal(),
            )
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if this.intro_keys(event, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .type_style(&crate::theme::ty::BODY)
            // In a low window (Larger text), only the picture gets lower and scrolls: the
            // sentence, the place, and the buttons stay in sight
            // (`IntroductionLarger200.dc.html`).
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id("intro-slide-body")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .when_some(self.intro.as_ref(), |d, sheet| {
                                d.track_scroll(&sheet.picture_scroll)
                            })
                            .child(pictures::picture(t, slide.picture)),
                    )
                    .children(
                        self.intro
                            .as_ref()
                            .and_then(|sheet| lower_fade(t.colors.well, &sheet.picture_scroll)),
                    ),
            )
            .child(say.flex_none())
            .child(foot)
    }
}

/// The fade at the lower edge of a part that scrolls, while more of it is under the edge:
/// from clear to `ground`, the colour of the part.
fn lower_fade(ground: crate::theme::Rgba, scroll: &ScrollHandle) -> Option<gpui::Div> {
    let most = f32::from(scroll.max_offset().height);
    let offset = f32::from(scroll.offset().y);
    if most < 0.5 || offset <= -most + 0.5 {
        return None;
    }
    let to = c(ground);
    let from = gpui::Hsla { a: 0., ..to };
    Some(
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(px(24.))
            .bg(linear_gradient(
                180.,
                linear_color_stop(from, 0.),
                linear_color_stop(to, 1.),
            )),
    )
}

/// Help › Readwyn Introduction: the slides again, in the library window.
pub fn show_again(view: &mut LibraryWindow, cx: &mut Context<LibraryWindow>) {
    view.open_intro(Intro::again(), cx);
}

/// The button "Readwyn introduction" of Settings › Appearance (Linux and Windows): the
/// slides again, in the library window, which comes to the front of Settings.
pub fn show_in_library_window(cx: &mut App) {
    let Some(handle) = cx
        .windows()
        .into_iter()
        .find_map(|window| window.downcast::<LibraryWindow>())
    else {
        return;
    };
    let _ = handle.update(cx, |view, window, cx| {
        window.activate_window();
        show_again(view, cx);
    });
}

#[cfg(test)]
#[path = "reader_unread_tests.rs"]
mod reader_unread_tests;
