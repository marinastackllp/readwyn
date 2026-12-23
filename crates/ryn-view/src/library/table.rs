//! The boards lay out the table as a browser does with automatic layout: the free room goes to the
//! columns in proportion to the width of their widest cell on one line.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Column {
    pub natural: f32,
    pub least: f32,
    pub fixed: bool,
}

impl Column {
    pub fn natural(natural: f32) -> Self {
        Column {
            natural,
            least: natural,
            fixed: false,
        }
    }

    pub fn shrinking(natural: f32, least: f32) -> Self {
        Column {
            natural,
            least: least.min(natural),
            fixed: false,
        }
    }

    pub fn fixed(width: f32) -> Self {
        Column {
            natural: width,
            least: width,
            fixed: true,
        }
    }
}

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
