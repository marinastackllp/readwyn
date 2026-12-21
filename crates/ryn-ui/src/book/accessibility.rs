//! The tab Accessibility of the book page (`BookAccessibility.dc.html`,
//! `BookAccessibilityNone.dc.html`): the accessibility metadata of the book file in the
//! groups of the W3C display guide. `ryn_view::book::accessibility` gives the groups.

use gpui::{A11y, Role};
use ryn_text::text;
use ryn_view::book::accessibility::{self as view, Group, Line};

use crate::window::prelude::*;

impl LibraryWindow {
    /// Loads the accessibility metadata of the selected book, if it is not loaded yet.
    pub(crate) fn load_accessibility(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.state.accessibility_request() else {
            return;
        };
        self.call(
            None,
            cx,
            {
                let target = target.clone();
                move |backend| ryn_view::book::actions::load_accessibility(backend, &target)
            },
            move |view, a, _| view.state.apply_accessibility(target, a),
        );
    }

    pub(crate) fn render_accessibility(&mut self, t: &Theme) -> Div {
        let tab = div()
            .debug_selector(|| "book-accessibility".into())
            .flex()
            .flex_col()
            // The first line of the tab says the lead (`render_lines`): the drawn copy is
            // hidden, so flat review reads it once.
            .child(ui::sm(t).mt(px(20.)).a11y_hidden().child(view::lead()));
        let Some(a) = self.state.accessibility() else {
            return tab.child(
                ui::sm(t)
                    .mt(px(24.))
                    .child(text!("book-accessibility-loading")),
            );
        };
        let mut count = Count::default();
        let groups = view::groups(a);
        groups.into_iter().fold(tab, |tab, group| {
            tab.child(render_group(t, &group, &mut count))
        })
    }
}

/// The links and the lines of the tab so far: each link and each line that Tab reaches has
/// an id of its own.
#[derive(Default)]
struct Count {
    link: usize,
    line: usize,
}

/// One group: its heading, its statements, and for Conformance the detailed conformance
/// information under its own heading.
fn render_group(t: &Theme, group: &Group, count: &mut Count) -> Div {
    let mut d = div()
        .flex()
        .flex_col()
        .mt(px(24.))
        .child(
            ui::h3(t, group.kind.title()).pb(px(8.)).a11y(
                A11y::labeled(Role::Heading, group.kind.title())
                    .level(2)
                    .plain(),
            ),
        )
        .child(render_lines(t, group.kind.title(), &group.lines, count));
    if !group.details.is_empty() {
        let title = view::details_title();
        d = d
            .child(
                ui::sm(t)
                    .mt(px(16.))
                    .pb(px(6.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title)
                    .a11y(A11y::labeled(Role::Heading, title).level(3).plain()),
            )
            .child(render_lines(t, title, &group.details, count));
    }
    d
}

/// The lines of a group as a list named `name`, a line between two lines and at the ends. A
/// line is a tab stop with its text as its name, and the first line of the tab also says
/// the lead. Otherwise the tab says nothing of its panel, and Tab goes from the tab to the
/// next control of the window (`docs/ui/accessibility.md`, "The robots"). A line with a link
/// is no tab stop: its link is.
fn render_lines(t: &Theme, name: &str, lines: &[Line], count: &mut Count) -> Div {
    let total = lines.len();
    let mut list = div()
        .flex()
        .flex_col()
        .border_b_1()
        .border_color(c(t.colors.line))
        .a11y(A11y::labeled(Role::List, name.to_owned()).plain());
    for (index, line) in lines.iter().enumerate() {
        let item = div()
            .py(px(10.))
            .border_t_1()
            .border_color(c(t.colors.line))
            .text_color(c(t.colors.ink));
        let a11y = A11y::new(Role::ListItem).position(index + 1, total).plain();
        let item = match line {
            Line::Report(url) => {
                count.link += 1;
                // The link is 24 px high, a click target of the least size: its row
                // takes 2 px off each padding and keeps its height.
                item.a11y(a11y)
                    .flex()
                    .py(px(8.))
                    .child(report_link(t, count.link, &line.text(), url.clone()))
                    .into_any_element()
            }
            Line::Statement(text) | Line::Summary { text, .. } => {
                let mut a11y = a11y.label(text.clone());
                if let Line::Summary {
                    language: Some(language),
                    ..
                } = line
                {
                    a11y = a11y.language(language.clone());
                }
                if count.line == 0 {
                    a11y = a11y.description(view::lead());
                }
                count.line += 1;
                item.id(("book-accessibility-line", count.line))
                    .tab_control()
                    .a11y(a11y)
                    .child(div().a11y_hidden().child(text.clone()))
                    .into_any_element()
            }
        };
        list = list.child(item);
    }
    list
}

/// The link to the report of the certifier: it opens the web address in the browser.
fn report_link(t: &Theme, index: usize, label: &str, url: String) -> Stateful<Div> {
    div()
        .id(("book-accessibility-link", index))
        .min_h(px(24.))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .font_weight(FontWeight::MEDIUM)
        .text_color(c(t.colors.accent_ink))
        .a11y(A11y::labeled(Role::Link, label.to_owned()))
        .child(label.to_owned())
        .child(icon(Icon::OpenExternal, 12., c(t.colors.accent_ink)))
        .on_click(move |_, _, cx| cx.open_url(&url))
}
