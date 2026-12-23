//! The place of a Paste from the text menu: a right-click where no text is puts the caret
//! there, and a right-click on a word selects the word.

use gpui::prelude::*;
use gpui::{
    AppContext, ClipboardItem, Context, Entity, Modifiers, MouseButton, Pixels, Point,
    TestAppContext, Window, div, point, px,
};
use ryn_ui::input::{MenuCommand, TextInput};

struct OneField(Entity<TextInput>);

impl Render for OneField {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p(px(20.)).w(px(340.)).child(self.0.clone())
    }
}

fn line(cx: &mut Context<TextInput>) -> TextInput {
    TextInput::new("", cx)
}

fn area(cx: &mut Context<TextInput>) -> TextInput {
    TextInput::multiline("", cx).min_height(120.)
}

/// The text of the field `new` that holds `text`, after a right-click at `place` and Paste
/// of "X". `place` gets the top left and the bottom right corner of the text.
fn pasted(
    new: fn(&mut Context<TextInput>) -> TextInput,
    text: &str,
    place: impl FnOnce(Point<Pixels>, Point<Pixels>) -> Point<Pixels>,
) -> String {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Default::default(), cx);
    });
    let (view, vcx) = cx.add_window_view(|_, cx| OneField(cx.new(new)));
    let field = view.read_with(vcx, |view, _| view.0.clone());
    field.update(vcx, |field, cx| field.set_text(text, cx));
    vcx.run_until_parked();
    vcx.write_to_clipboard(ClipboardItem::new_string("X".into()));
    let bounds = field
        .read_with(vcx, |field, _| field.text_bounds())
        .expect("the field is drawn");
    let at = place(bounds.origin, bounds.bottom_right());
    vcx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    vcx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    assert!(
        field.read_with(vcx, |field, _| field.menu_open()),
        "the right-click opens the text menu"
    );
    field.update_in(vcx, |field, window, cx| {
        field.run_menu(MenuCommand::Paste, window, cx)
    });
    field.read_with(vcx, |field, _| field.text())
}

const TWO_LINES: &str = "First line\nSecond line";

#[test]
fn a_paste_right_of_a_line_goes_to_the_end_of_that_line() {
    let text = pasted(area, TWO_LINES, |start, end| {
        point(end.x - px(10.), start.y + px(8.))
    });
    assert_eq!(text, "First lineX\nSecond line");
}

#[test]
fn a_paste_right_of_the_last_line_goes_to_the_end_of_the_text() {
    let text = pasted(area, TWO_LINES, |_, end| {
        point(end.x - px(10.), end.y - px(8.))
    });
    assert_eq!(text, "First line\nSecond lineX");
}

#[test]
fn a_paste_below_the_last_line_removes_no_text() {
    let left = pasted(area, TWO_LINES, |start, end| {
        point(start.x + px(1.), end.y + px(20.))
    });
    assert_eq!(left, "First line\nXSecond line");
    let right = pasted(area, TWO_LINES, |_, end| end + point(px(-10.), px(20.)));
    assert_eq!(right, "First line\nSecond lineX");
}

/// The room above and below the text of a single-line field belongs to its line.
#[test]
fn a_paste_right_of_the_text_of_a_single_line_field_goes_to_its_end() {
    for y in [-3., 8.] {
        let text = pasted(line, "Emma Woodhouse", |start, end| {
            point(end.x - px(10.), start.y + px(y))
        });
        assert_eq!(text, "Emma WoodhouseX", "{y} px below the top of the text");
    }
}

#[test]
fn a_paste_left_of_the_text_goes_to_its_start() {
    let right_aligned = |cx: &mut Context<TextInput>| line(cx).align_right();
    assert_eq!(
        pasted(right_aligned, "42", |start, _| start
            + point(px(10.), px(8.))),
        "X42"
    );
    assert_eq!(
        pasted(area, TWO_LINES, |start, _| start + point(px(-5.), px(8.))),
        "XFirst line\nSecond line"
    );
}

#[test]
fn a_paste_on_a_word_replaces_the_word() {
    let on_first_word = |start: Point<Pixels>, _| start + point(px(5.), px(8.));
    assert_eq!(pasted(line, "Emma Woodhouse", on_first_word), "X Woodhouse");
    assert_eq!(
        pasted(area, TWO_LINES, on_first_word),
        "X line\nSecond line"
    );
}
