use ryn_api::{ReaderMargins, ReaderSettings, ReadingView};

use super::flow;

pub const TOOLBAR_HEIGHT: f32 = 52.0;
/// 6 px of padding, the 4 px track, 8 px, the line of 28 px, and 16 px of padding.
pub const FOOTER_HEIGHT: f32 = 62.0;
pub const COMIC_FOOTER_HEIGHT: f32 = 54.0;
pub const SHEET_GAP: f32 = 4.0;
pub const HEAD_HEIGHT: f32 = 16.0;
pub const NUMBER_HEIGHT: f32 = 20.0;
pub const PAGE_GAP: f32 = 16.0;
pub const FOLIO_BOTTOM: f32 = 20.0;
pub const TWO_PAGE_WIDTH: f32 = 1000.0;
pub const CONTENTS_WIDTH: f32 = 360.0;
pub const CONTENTS_GAP: f32 = 32.0;

/// At this width the sheet still holds the column of 560 px with 72 px of padding, so the column
/// does not change where the ground changes.
pub const TURN_BUTTONS_WIDTH: f32 = 832.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geometry {
    pub pages: usize,
    pub left: f32,
    pub page_width: f32,
    pub page_height: f32,
    pub margin_x: f32,
    pub margin_top: f32,
    pub margin_bottom: f32,
    pub head_top: f32,
    pub number_top: f32,
    pub turn_buttons: bool,
    /// In the view Scroll, the page fields above measure a page of the text (for its number and for
    /// the print), not the sheet.
    pub scroll: bool,
    pub view_height: f32,
}

impl Geometry {
    pub fn spread_width(&self) -> f32 {
        self.page_width * self.pages as f32
    }

    pub fn text_width(&self) -> f32 {
        (self.page_width - 2.0 * self.margin_x).max(100.0)
    }

    pub fn text_height(&self) -> f32 {
        (self.page_height - self.margin_top - self.margin_bottom).max(100.0)
    }
}

pub fn geometry(width: f32, height: f32, settings: &ReaderSettings, contents: bool) -> Geometry {
    if settings.view == ReadingView::Scroll {
        return scroll_geometry(width, height, settings, contents);
    }
    let wide = width >= TWO_PAGE_WIDTH;
    let buttons_fit = width >= TURN_BUTTONS_WIDTH;
    let two = wide && !settings.always_one_page && !contents;
    let column_of_two = two || contents;
    let (measure, pad) = match (column_of_two, settings.margins) {
        (true, ReaderMargins::Narrow) => (28.0, 36.0),
        (true, ReaderMargins::Medium) => (470.0 / 19.0, 52.0),
        (true, ReaderMargins::Wide) => (21.0, 72.0),
        (false, ReaderMargins::Narrow) => (34.0, 48.0),
        (false, ReaderMargins::Medium) => (560.0 / 19.0, 72.0),
        (false, ReaderMargins::Wide) => (25.0, 96.0),
    };
    let column = (measure * settings.size()).round();
    // Beside the contents panel, the page keeps the column of the closed panel if it fits, so that
    // the lines and the page numbers stay when the panel opens or closes.
    let without = contents.then(|| geometry(width, height, settings, false));
    let side = if two || (contents && wide) {
        72.0
    } else if !contents && buttons_fit {
        64.0
    } else {
        24.0
    };
    let room_left = if contents {
        CONTENTS_WIDTH + CONTENTS_GAP
    } else {
        side
    };
    let room = (width - room_left - side).max(if contents { 0.0 } else { 240.0 });
    let kept = without
        .filter(|g| g.text_width() > room - 2.0 * pad)
        .and_then(|g| kept_at_right(width, g.text_width(), side, pad));
    // Whole pixels: the page pictures of the curl turns line up with the pages.
    let (left, page_width, margin_x) = if two {
        let page_width = (room / 2.0).min(column + 2.0 * pad).floor();
        let text = (page_width - 2.0 * pad).max(100.0);
        let left = ((width - 2.0 * page_width) / 2.0).round();
        (left, page_width, ((page_width - text) / 2.0).floor())
    } else if let (Some(without), Some((ground, pad))) = (without, kept) {
        let page_width = without.text_width() + 2.0 * pad;
        let left = (width - ground - page_width).round();
        (left, page_width, pad)
    } else {
        let page_width = room.floor();
        let column = without.map_or(column, |g| g.text_width());
        let text = column.min(page_width - 2.0 * pad).max(100.0);
        // An even ground beside the column keeps its width to the pixel.
        let page_width = match without {
            Some(_) => page_width - (page_width - text).rem_euclid(2.0),
            None => page_width,
        };
        (room_left, page_width, ((page_width - text) / 2.0).floor())
    };
    let page_height = (height - SHEET_GAP).max(200.0).floor();
    let head_top = match without {
        Some(g) => g.head_top,
        None if column_of_two => 34.0,
        None => 40.0,
    };
    Geometry {
        pages: if two { 2 } else { 1 },
        left,
        page_width,
        page_height,
        margin_x,
        margin_top: head_top + HEAD_HEIGHT + PAGE_GAP,
        margin_bottom: FOLIO_BOTTOM + NUMBER_HEIGHT + PAGE_GAP,
        head_top,
        number_top: page_height - FOLIO_BOTTOM - NUMBER_HEIGHT,
        turn_buttons: buttons_fit && !contents,
        scroll: false,
        view_height: page_height,
    }
}

const CONTENTS_COLUMN_START: f32 = CONTENTS_WIDTH + CONTENTS_GAP;

fn kept_at_right(width: f32, text: f32, side: f32, pad: f32) -> Option<(f32, f32)> {
    const NARROW_GROUND: f32 = 24.0;
    const LEAST_PAD: f32 = 16.0;
    [side, NARROW_GROUND].into_iter().find_map(|ground| {
        let most = (width - ground - text - CONTENTS_COLUMN_START).floor();
        (most >= LEAST_PAD).then(|| (ground, most.min(pad)))
    })
}

pub fn scroll_geometry(
    width: f32,
    height: f32,
    settings: &ReaderSettings,
    contents: bool,
) -> Geometry {
    const LEAST_PAD: f32 = 48.0;
    let (measure, pad) = match settings.margins {
        ReaderMargins::Narrow => (34.0, 72.0),
        ReaderMargins::Medium => (560.0 / 19.0, 100.0),
        ReaderMargins::Wide => (25.0, 128.0),
    };
    let side = if contents && width >= TWO_PAGE_WIDTH {
        72.0
    } else {
        24.0
    };
    let room_left = if contents {
        CONTENTS_WIDTH + CONTENTS_GAP
    } else {
        side
    };
    let room = (width - room_left - side).max(if contents { 0.0 } else { 240.0 });
    let column = (measure * settings.size()).round();
    let text = column.min(room - 2.0 * LEAST_PAD).max(100.0).floor();
    let sheet = (text + 2.0 * pad).min(room).floor();
    let head_top = 40.0;
    let margin_top = head_top + HEAD_HEIGHT + PAGE_GAP;
    let margin_bottom = FOLIO_BOTTOM + NUMBER_HEIGHT + PAGE_GAP;
    let page_height = flow::SCROLL_PAGE_HEIGHT + margin_top + margin_bottom;
    Geometry {
        pages: 1,
        left: (room_left + (room - sheet) / 2.0).round(),
        page_width: sheet,
        page_height,
        margin_x: ((sheet - text) / 2.0).floor(),
        margin_top,
        margin_bottom,
        head_top,
        number_top: page_height - FOLIO_BOTTOM - NUMBER_HEIGHT,
        turn_buttons: false,
        scroll: true,
        view_height: height.max(200.0).floor(),
    }
}

#[cfg(test)]
#[path = "geometry_tests.rs"]
mod tests;
