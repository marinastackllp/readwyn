//! The widths of the columns of the table of the library (`LibraryList.dc.html`).
//!
//! The boards lay out the table (`.tbl`, `width: 100%`) as a browser lays out a table with
//! automatic layout. Each column has a natural width: the width of its widest cell on one
//! line, the header included. A column with a set width keeps it (the column of the device,
//! `.tbl .dv`). The room that is left goes to the other columns in proportion to their
//! natural widths. So the longest title of the list sets how wide the title column is, and
//! a list of short titles gives the other columns more room
//! (`LibraryGroupSeriesList.dc.html`).

/// A column of the table: its natural width, and whether that width is set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Column {
    pub natural: f32,
    /// The least width that the column takes in a table that is too narrow for the
    /// natural widths: the widest word of a cell that wraps. `natural` for a column whose
    /// cells keep one line.
    pub least: f32,
    pub fixed: bool,
}

impl Column {
    /// A column that takes a share of the room in proportion to `natural`.
    pub fn natural(natural: f32) -> Self {
        Column {
            natural,
            least: natural,
            fixed: false,
        }
    }

    /// A column like [`Column::natural`] whose cells wrap: in a table that is too narrow,
    /// it gives its free room, down to `least`, to the title before the title cuts its
    /// text.
    pub fn shrinking(natural: f32, least: f32) -> Self {
        Column {
            natural,
            least: least.min(natural),
            fixed: false,
        }
    }

    /// A column of the set width `width`.
    pub fn fixed(width: f32) -> Self {
        Column {
            natural: width,
            least: width,
            fixed: true,
        }
    }
}

/// The widths of `columns` in a table `width` px wide. The first column is the title.
///
/// If the natural widths fit, each column that is not set grows in proportion to its natural
/// width, and the columns fill the table. If they do not fit, the other columns give room
/// down to their least widths, each in proportion to the room that it can give, until the
/// title has its natural width (a translation with longer headers and statuses). The
/// title takes what is left, at least nothing: the title cuts its text.
pub fn widths(width: f32, columns: &[Column]) -> Vec<f32> {
    let set: f32 = columns.iter().filter(|c| c.fixed).map(|c| c.natural).sum();
    let natural: f32 = columns.iter().filter(|c| !c.fixed).map(|c| c.natural).sum();
    let room = width - set;
    if natural > 0. && room >= natural {
        let scale = room / natural;
        return columns
            .iter()
            .map(|c| {
                if c.fixed {
                    c.natural
                } else {
                    c.natural * scale
                }
            })
            .collect();
    }
    let title = columns.first().filter(|c| !c.fixed);
    let others = || columns.iter().skip(1).filter(|c| !c.fixed);
    let natural_others: f32 = others().map(|c| c.natural).sum();
    let slack: f32 = others().map(|c| c.natural - c.least).sum();
    let wanted = title.map_or(0., |t| t.natural) - (room - natural_others);
    let share = if slack > 0. {
        (wanted / slack).clamp(0., 1.)
    } else {
        0.
    };
    let given = |c: &Column| c.natural - (c.natural - c.least) * share;
    let others_width: f32 = others().map(given).sum();
    columns
        .iter()
        .enumerate()
        .map(|(i, c)| {
            if c.fixed {
                c.natural
            } else if i == 0 {
                (room - others_width).max(0.)
            } else {
                given(c)
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
