use super::*;

#[derive(Clone)]
pub(super) struct LaidLine {
    pub(super) start: usize,
    pub(super) y: Pixels,
    pub(super) line: WrappedLine,
    pub(super) gap: Option<Pixels>,
}

impl LaidLine {
    pub(super) fn height(&self, line_height: Pixels) -> Pixels {
        hard_line_height(
            self.line.wrap_boundaries().len() + 1,
            self.line.len() == 0,
            line_height,
            self.gap,
        )
    }

    pub(super) fn row_starts(&self) -> Vec<usize> {
        let runs = self.line.runs();
        std::iter::once(0)
            .chain(
                self.line
                    .wrap_boundaries()
                    .iter()
                    .map(|b| runs[b.run_ix].glyphs[b.glyph_ix].index),
            )
            .collect()
    }

    pub(super) fn position(
        &self,
        index: usize,
        ends_row: bool,
        line_height: Pixels,
    ) -> Option<Point<Pixels>> {
        let starts = self.row_starts();
        match starts.iter().skip(1).position(|&start| start == index) {
            Some(row) if !ends_row => Some(point(px(0.), line_height * (row + 1) as f32)),
            _ => self.line.position_for_index(index, line_height),
        }
    }
}

pub(super) fn position_in(
    lines: &[LaidLine],
    place: Place,
    line_height: Pixels,
) -> Option<Point<Pixels>> {
    let laid = lines
        .iter()
        .find(|l| place.offset >= l.start && place.offset <= l.start + l.line.len())?;
    let local = laid.position(place.offset - laid.start, place.ends_row, line_height)?;
    Some(point(local.x, local.y + laid.y))
}

/// The first offset of a wrapped row is also the end of the row above: `ends_row` is that end.
#[derive(Clone, Copy)]
pub(super) struct Place {
    pub(super) offset: usize,
    pub(super) ends_row: bool,
}

impl From<usize> for Place {
    fn from(offset: usize) -> Place {
        Place {
            offset,
            ends_row: false,
        }
    }
}

impl TextInput {
    pub(super) fn go_to(&mut self, place: Place, select: bool, cx: &mut Context<Self>) {
        if select {
            self.select_to(place.offset, cx);
        } else {
            self.move_to(place.offset, cx);
        }
        self.caret_ends_row = place.ends_row;
    }

    pub(super) fn caret_place(&self) -> Place {
        Place {
            offset: self.cursor_offset(),
            ends_row: self.caret_ends_row,
        }
    }

    pub(super) fn place_for_position(&self, position: Point<Pixels>) -> Place {
        if self.content.is_empty() || self.last_lines.is_empty() {
            return 0.into();
        }
        let line_height = self.last_line_height;
        let laid = self
            .last_lines
            .iter()
            .rev()
            .find(|l| position.y >= l.y)
            .unwrap_or(&self.last_lines[0]);
        let height = laid.height(line_height);
        let y = (position.y - laid.y).max(px(0.)).min(height - px(1.));
        let local = match laid
            .line
            .closest_index_for_position(point(position.x.max(px(0.)), y), line_height)
        {
            Ok(index) | Err(index) => index,
        };
        let row = (y / line_height) as usize;
        Place {
            offset: laid.start + local.min(laid.line.len()),
            ends_row: laid.row_starts().get(row + 1) == Some(&local),
        }
    }

    pub(super) fn move_vertically(&mut self, direction: f32, select: bool, cx: &mut Context<Self>) {
        let target: Place = if !self.multiline {
            if direction < 0.0 {
                0.into()
            } else {
                self.content.len().into()
            }
        } else {
            let line_height = self.last_line_height;
            let Some(position) = position_in(&self.last_lines, self.caret_place(), line_height)
            else {
                return;
            };
            let x = self.goal_x.unwrap_or(position.x);
            let y = position.y + line_height / 2. + line_height * direction;
            let total = self
                .last_lines
                .last()
                .map(|l| l.y + l.height(line_height))
                .unwrap_or_default();
            let target = if y < px(0.) {
                0.into()
            } else if y >= total {
                self.content.len().into()
            } else {
                self.place_for_position(point(x, y))
            };
            self.goal_x = Some(x);
            target
        };
        let goal_x = self.goal_x;
        self.go_to(target, select, cx);
        self.goal_x = goal_x;
    }
}
