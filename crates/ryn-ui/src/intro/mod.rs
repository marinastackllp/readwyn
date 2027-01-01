mod pictures;

use gpui::prelude::FluentBuilder;
use gpui::{
    A11y, AnyElement, App, ClickEvent, Context, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, Live, ParentElement, Role, ScrollHandle, StatefulInteractiveElement, Styled,
    Window, canvas, div, linear_color_stop, linear_gradient, px,
};
use ryn_api::ReaderSettings;
use ryn_text::text;
use ryn_view::intro::{Intro, IntroStep, SLIDES, actions};
use ryn_view::open_stores::Touched;
use ryn_view::reader::place::setting_not_saved;

use crate::settings::reader_try;
use crate::shared::open_stores;
use crate::sheet;
use crate::theme::Theme;
use crate::ui::{self, Kind, TextStyled, c};
use crate::window::LibraryWindow;

gpui::actions!(readwyn_intro, [CloseIntro]);

pub const INTRO_CONTEXT: &str = "IntroSheet";

const CHOICES_WIDTH: f32 = 520.;
const SLIDE_WIDTH: f32 = 560.;

pub struct IntroSheet {
    pub intro: Intro,
    next: FocusHandle,
    /// The last button has a focus of its own: if "Next" only changes its name, Orca says "Start
    /// reading" without its role.
    start: FocusHandle,
    skip: FocusHandle,
    back: FocusHandle,
    focus_next: bool,
    /// On this step the dialog says the sentence, and the status is not live. Otherwise Orca reads
    /// the status before the name of the dialog, and says the place twice.
    opened_on: IntroStep,
    larger_text_focus: FocusHandle,
    reader: Option<ReaderSettings>,
    picture_scroll: ScrollHandle,
    choices_scroll: ScrollHandle,
    /// The first run waits under a book that the user opens. What the user asks for shows over it.
    asked: bool,
    focus_below: Option<FocusHandle>,
}

struct Foot {
    next: FocusHandle,
    skip: FocusHandle,
    back: FocusHandle,
}

const FIRST_RUN_CHOICES: [&str; 5] = [
    "a11y-larger",
    "a11y-easy",
    "a11y-contrast",
    "a11y-motion",
    "a11y-shapes",
];

fn first_run_text(id: &str) -> &'static str {
    match id {
        "a11y-larger" => text!("intro-larger-text"),
        "a11y-easy" => text!("intro-easy-books"),
        "a11y-contrast" => text!("intro-stronger-contrast"),
        "a11y-motion" => text!("intro-less-motion"),
        _ => text!("intro-shapes"),
    }
}

/// Orca leaves out a description that is too like the name, as the drawn line of "Stronger
/// contrast" is.
fn first_run_spoken(id: &str) -> &'static str {
    match id {
        "a11y-contrast" => text!("intro-stronger-contrast-spoken"),
        _ => first_run_text(id),
    }
}

impl LibraryWindow {
    pub fn start_first_run(&mut self, cx: &mut Context<Self>) {
        if let Some(error) = crate::shared::appearance_store(cx).read_error() {
            self.state.notices.error(error.message);
            self.message_shown(cx);
        } else if !crate::a11y::choices(cx).introduced {
            self.open_intro(Intro::first_run(), cx);
        }
    }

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
            asked: !intro.ends_first_run(),
            focus_below: None,
        });
        self.load_intro_reader(cx);
        cx.notify();
    }

    fn load_intro_reader(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            |reason| ryn_text::text!("settings-not-loaded", reason = reason),
            cx,
            actions::load_reader,
            |this, reader, cx| {
                // A change that came during the read is newer than its reply.
                if this.intro.as_ref().is_some_and(|s| s.reader.is_none()) {
                    this.set_intro_reader(reader, cx);
                }
            },
        );
    }

    pub(crate) fn set_intro_reader(&mut self, reader: ReaderSettings, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.intro {
            sheet.reader = Some(reader);
            cx.notify();
        }
    }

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

    fn end_intro(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = self.intro.take() else {
            return;
        };
        if sheet.intro.ends_first_run() {
            crate::a11y::change(cx, |a| *a = sheet.intro.ended(*a));
            self.focus_search(window, cx);
        }
        if let Some(below) = sheet.focus_below {
            window.focus(&below);
        }
        cx.notify();
    }

    fn intro_back(&mut self, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.intro {
            sheet.intro.back();
            cx.notify();
        }
    }

    fn close_intro(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.intro.as_ref().is_some_and(|s| s.intro.can_close()) {
            self.end_intro(window, cx);
        }
    }

    fn skip_choices(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .intro
            .as_ref()
            .is_some_and(|s| s.intro.can_skip_choices())
        {
            self.end_intro(window, cx);
        }
    }

    /// A save writes all reader settings. Before they are read, it would put the defaults over the
    /// settings of the user.
    fn toggle_intro_choice(&mut self, id: &'static str, cx: &mut Context<Self>) {
        let read = self.intro.as_ref().and_then(|s| s.reader);
        let next = crate::settings::accessibility::toggle(id, cx, read.unwrap_or_default());
        if next.is_some() && read.is_none() {
            self.load_intro_reader(cx);
        } else if let (Some(before), Some(next)) = (read, next) {
            let tried = reader_try(&before, &next);
            if let Some(sheet) = &mut self.intro {
                sheet.reader = Some(next);
            }
            crate::shared::publish(crate::shared::Change::Reader(next), cx);
            let turn = crate::shared::store_orders(cx).reader.next();
            let order = turn.clone();
            let store = open_stores(cx).begin_change(Touched::default(), move |backend| {
                order
                    .store(|| actions::set_reader(backend, next))
                    .map_err(setting_not_saved)
            });
            self.store_setting(tried, turn, cx, store);
        }
        cx.notify();
    }

    pub(crate) fn intro_asked(&self) -> bool {
        self.intro.as_ref().is_some_and(|s| s.asked)
    }

    pub(crate) fn focus_book(&mut self, book: &FocusHandle, window: &mut Window) {
        window.focus(book);
        if let Some(sheet) = &mut self.intro {
            sheet.focus_below = None;
        }
    }

    pub(crate) fn render_intro_over(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sheet = self.intro.as_mut().filter(|s| s.asked)?;
        if sheet.focus_below.is_none() {
            let own = [&sheet.next, &sheet.start, &sheet.skip, &sheet.back];
            let focused = window.focused(cx).filter(|focused| !own.contains(&focused));
            // A book that opens under the slides takes the focus.
            sheet.focus_next |= focused.is_some();
            sheet.focus_below = focused;
        }
        self.render_intro(t, window, cx)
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
        let has_skip = sheet.intro.can_skip() || sheet.intro.can_skip_choices();
        let lost = (!has_skip && sheet.skip.is_focused(window))
            || (!sheet.intro.can_go_back() && sheet.back.is_focused(window));
        let focus_next = std::mem::take(&mut sheet.focus_next) || other.is_focused(window) || lost;
        let target = match sheet.intro.step {
            IntroStep::Choices => &sheet.larger_text_focus,
            IntroStep::Slide(_) => &next,
        };
        if focus_next {
            window.focus(target);
        }
        // An open book takes the focus back as it renders, and a prepaint runs after that.
        let after_the_book = focus_next.then(|| {
            let target = target.clone();
            canvas(move |_, window, _| window.focus(&target), |_, _, _, _| {})
        });
        let intro = sheet.intro;
        let opened_on = sheet.opened_on;
        let handles = Foot {
            next,
            skip: sheet.skip.clone(),
            back: sheet.back.clone(),
        };
        let most = sheet::height(window, 24., 24.);
        let panel = match intro.slide() {
            None => self.render_choices(t, cx),
            Some(slide) => self.render_slide(t, intro, slide, &handles, opened_on, cx),
        }
        .max_h(px(most));
        Some(
            ui::scrim(t, "intro-scrim")
                .type_style(&t.text.body)
                .items_center()
                .children(after_the_book)
                .child(panel)
                .into_any_element(),
        )
    }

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
                choice.system.as_deref(),
                choice.on,
                i == 0,
            );
            let spoken = first_run_spoken(id);
            let row = if spoken == first_run_text(id) {
                row
            } else {
                row.a11y(
                    A11y::labeled(Role::Switch, choice.name.to_owned())
                        .description(ryn_text::join_sentences(
                            std::iter::once(spoken).chain(choice.system.as_deref()),
                        ))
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
        let in_book = self.reader.is_some() || self.comic.is_some();
        let empty_library = self.state.shows_welcome() && !in_book;
        let next_label = intro.next_label(empty_library);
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
            // On the last slide the focus moves to the last button, and Orca presents the dialog
            // again with the sentence: a live status would say it twice.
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
            .child(div().a11y_hidden().child(slide.sentence));
        let mut next_button = ui::button(next_id, Kind::Primary).label(next_label);
        if let Some(tip) = intro.next_tip(empty_library) {
            next_button = next_button.tooltip(tip);
        }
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

pub fn show_again(view: &mut LibraryWindow, cx: &mut Context<LibraryWindow>) {
    match view.intro.as_mut().filter(|s| s.intro.ends_first_run()) {
        Some(first_run) => first_run.asked = true,
        None => view.open_intro(Intro::again(), cx),
    }
    if let Some(library3d) = &view.library3d {
        library3d.update(cx, |library3d, cx| library3d.release_input(cx));
    }
    cx.notify();
}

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
