use gpui::Hsla;
use ryn_view::book::share::{ReviewCardText, ReviewShape};
use ryn_view::reader::layout::FragmentFont;
use ryn_view::stats::ImageCover;

use crate::card_image::{BRAND, BrandColors, Painter, Place};
use crate::reader::snapshot::{Canvas, Surface};

#[derive(Debug, Clone)]
pub struct ReviewCard {
    pub text: ReviewCardText,
    pub cover: ImageCover,
    pub colors: CardColors,
    pub ui_face: String,
    pub title_face: String,
    pub book_face: String,
}

#[derive(Debug, Clone, Copy)]
pub struct CardColors {
    pub panel: Hsla,
    pub ink: Hsla,
    pub ink_2: Hsla,
    pub line: Hsla,
    pub accent: Hsla,
    pub accent_ink: Hsla,
    pub on_accent: Hsla,
    pub star: Hsla,
    pub star_empty: Hsla,
    pub cover_blank: Hsla,
    pub warn: Hsla,
}

/// In points. The PNG has twice as many pixels.
pub fn size(shape: ReviewShape) -> (f32, f32) {
    match shape {
        ReviewShape::Portrait => (420., 640.),
        ReviewShape::Wide => (600., 315.),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ReviewType {
    max: f32,
    min: f32,
    leading: f32,
}

const SHORT_SCALE: f32 = 1.25;
const SHORT_LINES: usize = 3;
const SIZE_STEP: f32 = 0.5;

#[derive(Debug, Clone, PartialEq)]
struct ReviewLines {
    size: f32,
    line_height: f32,
    lines: Vec<String>,
}

fn fit_review(
    review: &str,
    width: f32,
    height: f32,
    kind: ReviewType,
    wrap: &mut dyn FnMut(&str, f32, f32, usize) -> Vec<String>,
) -> ReviewLines {
    let at = |size: f32,
              wrap: &mut dyn FnMut(&str, f32, f32, usize) -> Vec<String>,
              max_lines: usize| {
        let line_height = (size * kind.leading).round();
        ReviewLines {
            size,
            line_height,
            lines: wrap(review, size, width, max_lines),
        }
    };
    let short = at(kind.max * SHORT_SCALE, &mut *wrap, usize::MAX);
    if short.lines.len() <= SHORT_LINES && short.lines.len() as f32 * short.line_height <= height {
        return short;
    }
    let mut size = kind.max;
    loop {
        let fit = at(size, &mut *wrap, usize::MAX);
        if fit.lines.len() as f32 * fit.line_height <= height {
            return fit;
        }
        if size - SIZE_STEP < kind.min {
            let line_height = fit.line_height;
            let most = ((height / line_height).floor() as usize).max(1);
            return at(size, &mut *wrap, most);
        }
        size -= SIZE_STEP;
    }
}

fn lines_in<C: Canvas>(
    p: &mut Painter<C>,
    text: &str,
    font: Option<&C::Font>,
    width: f32,
    max_lines: usize,
) -> Vec<String> {
    let Some(font) = font else {
        return vec![];
    };
    let canvas = &mut p.canvas;
    crate::fit::fit_lines(text, width, max_lines, &mut |line| {
        canvas.bounds(line, font).width
    })
}

fn review_lines<C: Canvas>(
    p: &mut Painter<C>,
    card: &ReviewCard,
    width: f32,
    height: f32,
    kind: ReviewType,
) -> ReviewLines {
    let face = card.book_face.clone();
    let italic = FragmentFont {
        italic: true,
        ..FragmentFont::default()
    };
    fit_review(
        &card.text.review,
        width,
        height,
        kind,
        &mut |text, size, width, max_lines| {
            let font = p.styled_font(&face, size, italic);
            lines_in(p, text, font.as_ref(), width, max_lines)
        },
    )
}

fn draw_review<C: Canvas>(
    p: &mut Painter<C>,
    card: &ReviewCard,
    fit: &ReviewLines,
    x: f32,
    top: f32,
) {
    let italic = FragmentFont {
        italic: true,
        ..FragmentFont::default()
    };
    let font = p.styled_font(&card.book_face, fit.size, italic);
    for (n, line) in fit.lines.iter().enumerate() {
        let y = top + n as f32 * fit.line_height;
        p.text(line, font.as_ref(), card.colors.ink, x, y, fit.line_height);
    }
}

fn medium() -> FragmentFont {
    FragmentFont {
        medium: true,
        ..FragmentFont::default()
    }
}

fn foot<C: Canvas>(p: &mut Painter<C>, card: &ReviewCard, left: f32, right: f32, y: f32, gap: f32) {
    let c = card.colors;
    p.fill(
        c.line,
        Place {
            x: left,
            y: y - gap - 1.,
            w: right - left,
            h: 1.,
        },
    );
    let date = p.font(&card.ui_face, 12.5, false);
    if let Some(finished) = &card.text.finished {
        p.text(finished, date.as_ref(), c.ink_2, left, y, 20.);
    }
    let small = p.font(&card.ui_face, 12., false);
    let name = p.width(ryn_text::text!("stats-image-app"), small.as_ref());
    let colors = BrandColors {
        accent: c.accent,
        on_accent: c.on_accent,
        ink_2: c.ink_2,
    };
    p.brand(right - name - 8. - BRAND, y, colors, small.as_ref());
}

fn kicker<C: Canvas>(p: &mut Painter<C>, card: &ReviewCard, x: f32, y: f32) {
    let font = p.font(&card.ui_face, 12., true);
    let text = crate::theme::KICKER.set(&card.text.kicker);
    p.text(&text, font.as_ref(), card.colors.accent_ink, x, y, 16.);
}

const SPOILERS_ICON: f32 = 12.5;
const SPOILERS_GAP: f32 = 6.;

fn spoilers<C: Canvas>(p: &mut Painter<C>, card: &ReviewCard, right: f32, y: f32) {
    if !card.text.spoilers {
        return;
    }
    let c = card.colors;
    let font = p.styled_font(&card.ui_face, 12.5, medium());
    let words = ryn_text::text!("book-share-spoilers");
    let x = right - p.width(words, font.as_ref()) - SPOILERS_GAP - SPOILERS_ICON;
    p.eye_off(
        c.warn,
        c.panel,
        x,
        y + (16. - SPOILERS_ICON) / 2.,
        SPOILERS_ICON,
    );
    p.text(
        words,
        font.as_ref(),
        c.warn,
        x + SPOILERS_ICON + SPOILERS_GAP,
        y,
        16.,
    );
}

fn paint_portrait<C: Canvas>(card: &ReviewCard) -> image::RgbaImage {
    const SIDE: f32 = 36.;
    const TOP: f32 = 36.;
    const BOTTOM: f32 = 28.;
    const COVER_W: f32 = 112.;
    const COVER_GAP: f32 = 20.;
    const MIDDLE_PAD: f32 = 28.;
    let (w, h) = size(ReviewShape::Portrait);
    let mut p = Painter::<C>::new(w, h);
    let c = card.colors;
    p.rounded(c.panel, Place { x: 0., y: 0., w, h }, 20.);
    let cover = Place {
        x: SIDE,
        y: TOP,
        w: COVER_W,
        h: COVER_W * 1.5,
    };
    p.cover(&card.cover, c.cover_blank, c.ink, cover);
    let x = SIDE + COVER_W + COVER_GAP;
    let column = w - SIDE - x;
    let title_font = p.styled_font(&card.title_face, 30., medium());
    let title = lines_in(&mut p, &card.text.title, title_font.as_ref(), column, 3);
    let author_font = p.styled_font(&card.ui_face, 15., medium());
    let author = card
        .text
        .author
        .as_deref()
        .map(|a| lines_in(&mut p, a, author_font.as_ref(), column, 2))
        .unwrap_or_default();
    let stars = card.text.rating.is_some();
    let height = 16.
        + 8.
        + 36. * title.len() as f32
        + if author.is_empty() {
            0.
        } else {
            2. + 20. * author.len() as f32
        }
        + if stars { 10. + 22. } else { 0. };
    let mut y = (cover.y + cover.h - 2. - height).max(TOP);
    let head_bottom = (cover.y + cover.h).max(y + height + 2.);
    spoilers(&mut p, card, w - SIDE, 24.);
    kicker(&mut p, card, x, y);
    y += 16. + 8.;
    for line in &title {
        p.text(line, title_font.as_ref(), c.ink, x, y, 36.);
        y += 36.;
    }
    if !author.is_empty() {
        y += 2.;
        for line in &author {
            p.text(line, author_font.as_ref(), c.accent_ink, x, y, 20.);
            y += 20.;
        }
    }
    if stars {
        y += 10.;
        p.stars(
            card.text.rating,
            x,
            y + 2.,
            18.,
            20.,
            [c.star, c.star_empty],
        );
    }
    let foot_y = h - BOTTOM - 20.;
    foot(&mut p, card, SIDE, w - SIDE, foot_y, 16.);
    let room_top = head_bottom + MIDDLE_PAD;
    let room_bottom = foot_y - 16. - 1. - MIDDLE_PAD;
    const MARK: f32 = 34. + 8.;
    let kind = ReviewType {
        max: 19.,
        min: 15.,
        leading: 1.58,
    };
    let text_w = w - 2. * SIDE;
    let fit = review_lines(&mut p, card, text_w, room_bottom - room_top - MARK, kind);
    let block = MARK + fit.lines.len() as f32 * fit.line_height;
    let top = room_top + ((room_bottom - room_top) - block).max(0.) / 2.;
    let mark = p.font(&card.book_face, 64., false);
    p.text("\u{201c}", mark.as_ref(), c.accent, SIDE, top, 64.);
    draw_review(&mut p, card, &fit, SIDE, top + MARK);
    p.finish()
}

fn paint_wide<C: Canvas>(card: &ReviewCard) -> image::RgbaImage {
    const PAD: f32 = 32.;
    const GAP: f32 = 28.;
    const MIDDLE_PAD: f32 = 14.;
    let (w, h) = size(ReviewShape::Wide);
    let mut p = Painter::<C>::new(w, h);
    let c = card.colors;
    p.rounded(c.panel, Place { x: 0., y: 0., w, h }, 20.);
    let cover_h = h - 2. * PAD;
    let cover = Place {
        x: PAD,
        y: PAD,
        w: cover_h / 1.5,
        h: cover_h,
    };
    p.cover(&card.cover, c.cover_blank, c.ink, cover);
    let x = cover.x + cover.w + GAP;
    let column = w - PAD - x;
    spoilers(&mut p, card, w - PAD, 22.);
    let mut y = PAD;
    kicker(&mut p, card, x, y);
    y += 16. + 6.;
    let title_font = p.styled_font(&card.title_face, 28., medium());
    for line in lines_in(&mut p, &card.text.title, title_font.as_ref(), column, 1) {
        p.text(&line, title_font.as_ref(), c.ink, x, y, 34.);
    }
    y += 34. + 2.;
    const STAR: f32 = 15.;
    const STAR_STEP: f32 = 17.;
    let stars_w = if card.text.rating.is_some() {
        4. * STAR_STEP + STAR
    } else {
        0.
    };
    let author_font = p.styled_font(&card.ui_face, 14.5, medium());
    let mut after = x;
    if let Some(author) = &card.text.author {
        let room = if stars_w > 0. {
            column - stars_w - 12.
        } else {
            column
        };
        if let Some(line) = lines_in(&mut p, author, author_font.as_ref(), room, 1).first() {
            p.text(line, author_font.as_ref(), c.accent_ink, x, y, 20.);
            after = x + p.width(line, author_font.as_ref()) + 12.;
        }
    }
    if stars_w > 0. {
        p.stars(
            card.text.rating,
            after,
            y + 2.5,
            STAR,
            STAR_STEP,
            [c.star, c.star_empty],
        );
    }
    let head_bottom = y + 20.;
    let foot_y = h - PAD - 20.;
    foot(&mut p, card, x, w - PAD, foot_y, 12.);
    let room_top = head_bottom + MIDDLE_PAD;
    let room_bottom = foot_y - 12. - 1. - MIDDLE_PAD;
    let kind = ReviewType {
        max: 16.,
        min: 13.,
        leading: 1.5,
    };
    let fit = review_lines(&mut p, card, column, room_bottom - room_top, kind);
    let block = fit.lines.len() as f32 * fit.line_height;
    let top = room_top + ((room_bottom - room_top) - block).max(0.) / 2.;
    draw_review(&mut p, card, &fit, x, top);
    p.finish()
}

pub fn paint(card: &ReviewCard, shape: ReviewShape) -> image::RgbaImage {
    match shape {
        ReviewShape::Portrait => paint_portrait::<Surface>(card),
        ReviewShape::Wide => paint_wide::<Surface>(card),
    }
}

pub fn png(card: &ReviewCard, shape: ReviewShape) -> Option<Vec<u8>> {
    crate::card_image::png(&paint(card, shape))
}

#[cfg(test)]
#[path = "review_image_tests.rs"]
mod tests;
