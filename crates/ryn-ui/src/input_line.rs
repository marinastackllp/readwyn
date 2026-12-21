//! The element of a single-line field (`crate::input`): it shapes the text on one line,
//! scrolls it so that the caret stays in view, and paints the selection, the marks, and
//! the caret. A placeholder wider than the field ends with "…".

use super::*;

/// The element that draws a single-line [`TextInput`].
pub(super) struct TextElement {
    pub(super) input: Entity<TextInput>,
}

pub(super) struct PrepaintState {
    line: Option<ShapedLine>,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
}

impl IntoElement for TextElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.input.read(cx);
        let selected_range = input.selected_range.clone();
        let cursor = input.cursor_offset();
        let (text, runs) = input.shaping(window, false);
        let font_size = window.text_style().font_size.to_pixels(window.rem_size());
        let mut line = window
            .text_system()
            .shape_line(text.clone(), font_size, &runs, None);
        // A placeholder wider than the field ends with "…", measured as GPUI shapes it
        // (`fit::fit_lines`): a translation can be longer than the field ("தலைப்புகள்,
        // ஆசிரியர்கள், தொடர்களில் தேடவும்").
        if input.content.is_empty() && line.width > bounds.size.width {
            let shape = |text: &str| {
                let run = TextRun {
                    len: text.len(),
                    ..runs[0].clone()
                };
                window.text_system().shape_line(
                    SharedString::from(text.to_owned()),
                    font_size,
                    &[run],
                    None,
                )
            };
            let cut = crate::fit::fit_lines(&text, f32::from(bounds.size.width), 1, &mut |t| {
                f32::from(shape(t).width)
            });
            if let Some(cut) = cut.first() {
                line = shape(cut);
            }
        }
        let height = bounds.bottom() - bounds.top();
        // A text wider than the field scrolls, so the caret stays in view. A field
        // without the keyboard focus shows the start of its text.
        let caret_width = px(1.5);
        let focused = input.focus_handle.is_focused(window);
        let caret_x = line.x_for_index(cursor);
        let width = bounds.size.width;
        let mut scroll = if focused { input.scroll_x } else { px(0.) };
        if focused {
            if caret_x - scroll > width - caret_width {
                scroll = caret_x - width + caret_width;
            }
            if caret_x < scroll {
                scroll = caret_x;
            }
        }
        let scroll = field_scroll(scroll, line.width, width, caret_width, input.align_right);
        let left = bounds.left() - scroll;
        let caret = Bounds::new(
            point(left + caret_x, bounds.top()),
            size(caret_width, height),
        );
        let (selection, cursor) = if selected_range.is_empty() {
            (None, Some(cursor_quad(caret.origin, height, input.palette)))
        } else {
            (
                Some(selection_quad(
                    point(left + line.x_for_index(selected_range.start), bounds.top()),
                    point(left + line.x_for_index(selected_range.end), bounds.bottom()),
                    input.palette,
                )),
                None,
            )
        };
        self.input.update(cx, |input, _| {
            input.scroll_x = scroll;
            input.last_caret = Some(caret);
        });
        PrepaintState {
            line: Some(line),
            cursor,
            selection,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        let line = prepaint
            .line
            .take()
            .expect("`prepaint` sets the line, and GPUI paints once after each `prepaint`");
        let origin = point(bounds.left() - self.input.read(cx).scroll_x, bounds.top());
        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            if let Some(selection) = prepaint.selection.take() {
                window.paint_quad(selection)
            }
            line.paint(origin, window.line_height(), window, cx).ok();
            if focus_handle.is_focused(window)
                && let Some(cursor) = prepaint.cursor.take()
            {
                window.paint_quad(cursor);
            }
        });
        // A screen reader reads the text of the field through a run of text, with the caret
        // and the selection (`docs/ui/accessibility.md`, "The robots"). The placeholder is not
        // text of the field.
        let input = self.input.read(cx);
        if window.a11y_collecting() && !input.content.is_empty() {
            let text = display_text(&input.content);
            let chars = |byte: usize| {
                text.get(..byte.min(text.len()))
                    .map_or(0, |part| part.chars().count())
            };
            let selected = chars(input.selected_range.start)..chars(input.selected_range.end);
            let run = gpui::A11yTextRun {
                selected: Some(selected),
                ..gpui::A11yTextRun::new(&text, |i| line.x_for_index(i))
            };
            let box_of_run = Bounds::new(origin, size(line.width, window.line_height()));
            window.a11y_text_run(&run, box_of_run);
        }
        self.input.update(cx, |input, _cx| {
            input.last_layout = Some(line);
            input.last_bounds = Some(bounds);
        });
    }
}
