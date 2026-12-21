//! Where the pages are in the reader area: the sizes of the bars and of the sheet, and
//! the page geometry of the views Pages and Scroll. It needs no window.

use ryn_api::{ReaderMargins, ReaderSettings, ReadingView};

use super::flow;

/// The height of the top bar (`.rtb`). The window controls sit in its middle.
pub const TOOLBAR_HEIGHT: f32 = 52.0;
/// The height of the footer of the reader (`.rfoot`): 6 px of padding, the 4 px track,
/// 8 px, the line of 28 px, and 16 px of padding. The line is as high as the small button
/// of the page ("p. 196 of 880", `btn btn-sm` of `Reader.dc.html`).
pub const FOOTER_HEIGHT: f32 = 62.0;
/// The footer of the comic reader (`ComicReader.dc.html`): its line is text of 20 px,
/// without a button, so the footer is 8 px lower than the footer of the reader.
pub const COMIC_FOOTER_HEIGHT: f32 = 54.0;
/// The ground between the sheet and the footer.
pub const SHEET_GAP: f32 = 4.0;
/// The line heights of the running head (`.run`) and of the page number (`.folio`).
pub const HEAD_HEIGHT: f32 = 16.0;
pub const NUMBER_HEIGHT: f32 = 20.0;
/// The space between the running head, the text, and the page number (`.page` gap).
pub const PAGE_GAP: f32 = 16.0;
/// The padding of the sheet under the page number.
pub const FOLIO_BOTTOM: f32 = 20.0;
/// The narrowest window area that shows two pages side by side, unless the setting "always
/// one page" is on. A narrower window shows one page.
pub const TWO_PAGE_WIDTH: f32 = 1000.0;
/// The contents panel (`.side-panel`) and the ground between it and the sheet.
pub const CONTENTS_WIDTH: f32 = 360.0;
pub const CONTENTS_GAP: f32 = 32.0;

/// The narrowest window area whose page alone has the ground of the design (64 px,
/// `ReaderLight`) with the turn buttons on it. At this width the sheet still holds the
/// column of 560 px with 72 px of padding at the default settings, so the column does
/// not change where the ground changes. Under it the ground is 24 px, without the turn
/// buttons. The comic page reader uses the same width (`comic::layout::narrow`).
pub const TURN_BUTTONS_WIDTH: f32 = 832.0;

/// Where the pages are in the reader area. The spread is one sheet of paper (`.spread`):
/// two pages side by side, or one page. Each page has its text column in the middle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geometry {
    pub pages: usize,
    pub left: f32,
    /// The width of one page: half the sheet, or the whole sheet for one page.
    pub page_width: f32,
    pub page_height: f32,
    pub margin_x: f32,
    /// The space above the text: the padding, the running head, and the space under it.
    pub margin_top: f32,
    /// The space under the text: the page number and the space around it.
    pub margin_bottom: f32,
    /// The top of the running head, from the top edge of the page.
    pub head_top: f32,
    /// The top of the page number, from the top edge of the page.
    pub number_top: f32,
    /// The ground beside the sheet has room for the turn buttons (`.turn`).
    pub turn_buttons: bool,
    /// The view Scroll: one column, and the page fields above measure a page of the text
    /// (for its number and for the print), not the sheet.
    pub scroll: bool,
    /// The height of the sheet: the page, or in the view Scroll all the room between the
    /// top bar and the footer.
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

/// The page geometry for a reader area of `width` x `height` (the room between the top
/// bar and the footer). The sheet shows two pages if the area is at least
/// [`TWO_PAGE_WIDTH`] wide, unless the settings ask for one page or the contents panel
/// (`contents`) is open. With the panel open, the text column is the column of the same
/// area with the panel closed if that column fits right of the panel, else a narrower
/// column beside the panel. No text lies under the panel.
pub fn geometry(width: f32, height: f32, settings: &ReaderSettings, contents: bool) -> Geometry {
    if settings.view == ReadingView::Scroll {
        return scroll_geometry(width, height, settings, contents);
    }
    let wide = width >= TWO_PAGE_WIDTH;
    let buttons_fit = width >= TURN_BUTTONS_WIDTH;
    let two = wide && !settings.always_one_page && !contents;
    // The page of two (`.page`, `.spread`) and the page beside the contents panel have
    // a column of 470 px at 19 pt and 52 px of padding at the outer edges; a page alone
    // (`ReaderLight`) has 560 px and 72 px.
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
    // Beside the contents panel, the page keeps the column and the head of the pages of
    // the same window without the panel, if that column fits right of the panel. So the
    // lines and the page numbers stay when the panel opens or closes.
    let without = contents.then(|| geometry(width, height, settings, false));
    // The ground beside the sheet: 72 px beside two pages and right of the contents
    // panel (24 px under 1000 px, and 24 px where only that keeps the column of the closed
    // panel right of the panel), 64 px beside one page (`ReaderLight`), and 24 px beside
    // one page under [`TURN_BUTTONS_WIDTH`].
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
    // Beside the panel, the sheet has only the room of the window: it stays in it.
    let room = (width - room_left - side).max(if contents { 0.0 } else { 240.0 });
    // The column of the closed panel at the right of the window, if it fits right of the
    // panel: the ground right of the sheet, and the padding.
    let kept = without
        .filter(|g| g.text_width() > room - 2.0 * pad)
        .and_then(|g| kept_at_right(width, g.text_width(), side, pad));
    // Whole pixels: the page pictures of the curl turns line up with the pages.
    let (left, page_width, margin_x) = if two {
        // Each page is half the sheet, with its column in the middle: the sheet grows no
        // wider than two columns with their padding, and stays in the middle.
        let page_width = (room / 2.0).min(column + 2.0 * pad).floor();
        let text = (page_width - 2.0 * pad).max(100.0);
        let left = ((width - 2.0 * page_width) / 2.0).round();
        (left, page_width, ((page_width - text) / 2.0).floor())
    } else if let (Some(without), Some((ground, pad))) = (without, kept) {
        // The room beside the panel is narrower than the page of the column, but the
        // column fits right of the panel. A narrower column would be another layout, with
        // other page numbers. So the page keeps the column and stands at the right of the
        // window. The panel lies over the left part of the padding, never over the column.
        let page_width = without.text_width() + 2.0 * pad;
        let left = (width - ground - page_width).round();
        (left, page_width, pad)
    } else {
        // The page beside the panel. If the column of the closed panel does not fit right
        // of the panel, the column is narrower: another layout, with its own page numbers,
        // while the panel is open.
        let page_width = room.floor();
        let column = without.map_or(column, |g| g.text_width());
        let text = column.min(page_width - 2.0 * pad).max(100.0);
        // Beside the panel, the ground beside the column is even, so that the column
        // keeps its width to the pixel: the page is 1 px narrower if it must be.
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

/// The column start of the page beside the contents panel: no text lies under the panel.
/// The sheet of `ReaderContents` stands [`CONTENTS_GAP`] right of the panel.
const CONTENTS_COLUMN_START: f32 = CONTENTS_WIDTH + CONTENTS_GAP;

/// The ground right of the sheet and the padding of a page that keeps a column of `text`
/// at the right of a window of `width`, with the contents panel open. The column must
/// start at [`CONTENTS_COLUMN_START`] or further right, with a padding of 16 px at least.
/// The ground is `side` (72 px from 1000 px) if the column fits with it, else 24 px. None:
/// the column does not fit right of the panel.
fn kept_at_right(width: f32, text: f32, side: f32, pad: f32) -> Option<(f32, f32)> {
    const NARROW_GROUND: f32 = 24.0;
    const LEAST_PAD: f32 = 16.0;
    [side, NARROW_GROUND].into_iter().find_map(|ground| {
        // The padding left of the column, if the column starts where the room beside
        // the panel starts.
        let most = (width - ground - text - CONTENTS_COLUMN_START).floor();
        (most >= LEAST_PAD).then(|| (ground, most.min(pad)))
    })
}

/// The geometry of the view Scroll (`ReaderScroll`): a single sheet in the middle of the
/// room, with one column of text. The column of the default settings is 560 px with
/// 100 px of padding. The padding is 72 px for Narrow, 100 px for Normal, and 128 px for
/// Wide. A narrow room takes the padding first, down to 48 px. The sheet fills the height
/// of the room; the height of the window changes no line. With the contents panel open,
/// the panel and its gap take `CONTENTS_WIDTH` + `CONTENTS_GAP` (392 px) of the room, and
/// the sheet moves right (`ReaderScrollContents`). In a wide window, the column keeps its
/// width, so the panel changes no line.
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
    // Beside the panel, the sheet has only the room of the window: it stays in it.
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
