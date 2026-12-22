//! The covers of the books: a cover with its image, the preview of a spine, and the words
//! on a cover without an image.

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    Div, Entity, FontWeight, Hsla, Img, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    Styled, StyledImage, Window, div, img, px,
};

use super::c;
use crate::images::RecentImages;
use crate::picture::{self, Fit, PictureFile};
use crate::theme::{Rgba, Theme, shadows};

/// The radius of a thumbnail (`.th`). Another cover has the radius of `.cover`
/// ([`crate::theme::Shape::cover`]).
const THUMB_RADIUS: f32 = 2.;

/// A cover up to this width is scaled to its size in pixels of the window before GPUI draws
/// it: GPUI draws a picture without mipmaps, so the lines and the text of a grid thumbnail
/// (320 px wide) at a third of its size or less break into noise. The covers up to this width
/// have a fixed width. A wider cover can change its width with the window (a tile of the
/// grid): it keeps the pixels of its file, so a change of the window loads no picture again.
const SCALED_UP_TO: f32 = 100.;

/// A cover box: every cover shows at 2:3 (its height is 1.5 times its width). A cover of
/// another shape is scaled to fill the box and cropped at its centre. The picture has the
/// shape of the box ([`crate::picture`]), so its corners are the round corners of the box.
struct Cover<'a> {
    picture: Option<PictureFile>,
    width: f32,
    radius: f32,
    shadow: bool,
    scaled: bool,
    cache: Option<&'a Entity<RecentImages>>,
    /// The title and the author, in place of a picture that does not load.
    words: Option<(&'a str, &'a str)>,
}

impl<'a> Cover<'a> {
    /// A cover `width` px wide (`.cover`), or a thumbnail (`.th`).
    fn new(t: &Theme, picture: Option<PictureFile>, width: f32, thumb: bool) -> Cover<'a> {
        Cover {
            picture,
            width,
            radius: if thumb { THUMB_RADIUS } else { t.shape.cover },
            shadow: true,
            scaled: width <= SCALED_UP_TO,
            cache: None,
            words: None,
        }
    }

    fn build(self, t: &Theme) -> Div {
        let height = (self.width * 1.5).round();
        let mut d = div()
            .flex_none()
            .w(px(self.width))
            .h(px(height))
            .rounded(px(self.radius))
            .bg(c(t.colors.cover_blank));
        if self.shadow {
            d = d.shadow(shadows(t.cover_shadow));
        }
        let Some(file) = self.picture else {
            return d;
        };
        let (width, scaled) = (self.width, self.scaled);
        let source = picture::source(file, self.cache.cloned(), move |scale| {
            if scaled {
                Fit::Fill {
                    width: picture::pixels(width, scale),
                    height: picture::pixels(height, scale),
                }
            } else {
                Fit::COVER
            }
        });
        let image = box_image(source, width, height, self.radius);
        d.child(match self.words {
            Some((title, author)) => {
                let theme = *t;
                let (title, author) = (title.to_owned(), author.to_owned());
                image.with_fallback(move || {
                    blank_cover_words(&theme, width, &title, &author).into_any_element()
                })
            }
            None => image,
        })
    }
}

/// A picture that fills a box of `width` by `height` px with round corners.
fn box_image(source: gpui::ImageSource, width: f32, height: f32, radius: f32) -> Img {
    img(source)
        .w(px(width))
        .h(px(height))
        .rounded(px(radius))
        .object_fit(ObjectFit::Fill)
}

fn file(path: Option<&PathBuf>) -> Option<PictureFile> {
    path.cloned().map(PictureFile::Path)
}

/// A cover whose picture GPUI keeps as long as the app runs, for a sheet with a few covers.
/// With `thumb`, it is a thumbnail (`.th`).
pub fn cover(t: &Theme, path: Option<&PathBuf>, width: f32, thumb: bool) -> Div {
    Cover::new(t, file(path), width, thumb).build(t)
}

/// A cover whose picture is always scaled to its size in pixels of the window (the covers of
/// the story of year in review): their widths do not follow the size of the window.
pub fn scaled_cover(t: &Theme, path: Option<&PathBuf>, width: f32) -> Div {
    Cover {
        scaled: true,
        ..Cover::new(t, file(path), width, false)
    }
    .build(t)
}

pub fn cover_image(t: &Theme, image: Arc<gpui::Image>, width: f32) -> Div {
    Cover::new(t, Some(PictureFile::Image(image)), width, false).build(t)
}

/// A cover whose image goes through `cache`. An image inside a GPUI list must name its
/// cache: the list builds its items after the cache element above it has left the stack.
pub fn cover_in(
    t: &Theme,
    path: Option<&PathBuf>,
    width: f32,
    thumb: bool,
    cache: &Entity<RecentImages>,
) -> Div {
    Cover {
        cache: Some(cache),
        ..Cover::new(t, file(path), width, thumb)
    }
    .build(t)
}

/// [`cover_in`] with the words of a cover without an image ([`blank_cover_words`]) in
/// place of an image that does not load: a cover file that is gone or broken still shows
/// the title and the author.
pub fn cover_in_titled(
    t: &Theme,
    path: Option<&PathBuf>,
    width: f32,
    cache: &Entity<RecentImages>,
    title: &str,
    author: &str,
) -> Div {
    Cover {
        cache: Some(cache),
        words: Some((title, author)),
        ..Cover::new(t, file(path), width, false)
    }
    .build(t)
}

/// A cover of the stack of a series (`.pile .cv`): the stack gives the radius, and its own
/// shadow.
pub fn cover_in_stack(
    t: &Theme,
    path: Option<&PathBuf>,
    width: f32,
    radius: f32,
    cache: &Entity<RecentImages>,
) -> Div {
    Cover {
        radius,
        shadow: false,
        cache: Some(cache),
        ..Cover::new(t, file(path), width, true)
    }
    .build(t)
}

/// The preview of a spine image `height` px high (Edit details, `EditDetailsSpine.dc.html`):
/// as wide as the image at that height, between 12 and 48 px; without an image, 0.16 of
/// its height. A wider or narrower image is cropped at its centre, as a cover is.
pub fn spine_preview(
    t: &Theme,
    file: Option<PictureFile>,
    size: Option<(u32, u32)>,
    height: f32,
) -> Div {
    let width = match size {
        Some((w, h)) if file.is_some() && h > 0 => {
            (height * w as f32 / h as f32).round().clamp(12., 48.)
        }
        _ => (height * 0.16).round(),
    };
    let d = div()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded(px(THUMB_RADIUS))
        .bg(c(t.colors.cover_blank))
        .shadow(shadows(t.cover_shadow));
    match file {
        Some(file) => {
            let source = picture::source(file, None, move |scale| Fit::Fill {
                width: picture::pixels(width, scale),
                height: picture::pixels(height, scale),
            });
            d.child(box_image(source, width, height, THUMB_RADIUS))
        }
        None => d,
    }
}

/// The wash over a tile that is not available (`.tile.away { opacity: .4 }`): put it last in
/// the tile. A browser fades the tile as one picture. GPUI fades each layer alone, so the
/// shadow under a faded cover shows through the cover (`docs/ui/gpui.md`, "Opacity of a
/// group"). The ground of the page over the whole tile, at the rest of the opacity, gives the
/// colours of the browser. It reaches over the shadow, the rings, and the fill of a picked
/// tile, and stays inside the gap of the grid. It takes no click.
pub fn away_wash(t: &Theme) -> Div {
    const REACH: f32 = 12.;
    div()
        .debug_selector(|| "away-wash".into())
        .absolute()
        .top(px(-REACH))
        .left(px(-REACH))
        .right(px(-REACH))
        .bottom(px(-REACH))
        .bg(c(t.colors.win).opacity(1. - AWAY_OPACITY))
}

/// `.tile.away { opacity: .4 }`.
const AWAY_OPACITY: f32 = 0.4;

/// The words on a cover without an image (`.cover.blank`), to lay over it. A thumbnail
/// narrower than 60 px shows the first letter of the title. The title takes the size at
/// which its widest unbreakable part fits (`ryn_text::line_break::unbreakable_parts`). A
/// Japanese title is not one long word, so it keeps the size of 17 px and wraps between
/// its characters. A width that the code measures word by word (`split_whitespace`)
/// treats a Japanese text as one long word: measure the parts of `unbreakable_parts`
/// instead.
pub fn blank_cover_words(t: &Theme, width: f32, title: &str, author: &str) -> Div {
    let colors = &t.colors;
    let d = div().absolute().inset_0();
    if width < 60. {
        let letter: String = title.chars().take(1).collect();
        return d
            .flex()
            .items_center()
            .justify_center()
            .font_family(crate::theme::BOOK_FACE)
            .text_size(px(9.))
            .text_color(c(colors.ink))
            .child(letter);
    }
    d.p(px(14.))
        .flex()
        .flex_col()
        .justify_between()
        .overflow_hidden()
        .child(gpui::Component::new(CoverTitle {
            title: title.to_owned(),
            room: width - 28.,
            ink: c(colors.ink),
        }))
        .child(
            div()
                .text_size(px(11.))
                .line_height(px(14.))
                .text_color(c(colors.ink_2))
                .child(author.to_owned()),
        )
}

const COVER_TITLE_SIZE: f32 = 17.;
const COVER_TITLE_MIN: f32 = 11.;

/// The title size of a drawn cover: 17 px, or less on a narrow cover, so that the widest
/// word of the title fits `room` and the title wraps only between words. A word of
/// Japanese or Chinese is a part between two places where a line may break
/// (`ryn_text::line_break::unbreakable_parts`). `widest` is the width of that word at
/// 17 px. The size goes down in half pixels, to 11 px at least.
pub fn cover_title_size(widest: f32, room: f32) -> f32 {
    if widest <= room || widest <= 0. {
        return COVER_TITLE_SIZE;
    }
    let size = (COVER_TITLE_SIZE * room / widest * 2.).floor() / 2.;
    size.clamp(COVER_TITLE_MIN, COVER_TITLE_SIZE)
}

/// The title of a drawn cover (`.cover.blank .bt`). It measures its
/// words with the text system of the window to choose its size ([`cover_title_size`]).
struct CoverTitle {
    title: String,
    room: f32,
    ink: Hsla,
}

/// The width of the widest word of `title` in the book face, weight 500, at `size`. A word
/// is a part between two places where a line may break (`ryn_text::line_break`): a
/// Japanese title is not one long word.
pub fn widest_title_word(window: &mut Window, title: &str, size: f32) -> f32 {
    super::widest_word_width(window, title, crate::theme::BOOK_FACE, size, 500.)
}

impl gpui::RenderOnce for CoverTitle {
    fn render(self, window: &mut Window, _: &mut gpui::App) -> impl IntoElement {
        let face = crate::theme::BOOK_FACE;
        let widest = widest_title_word(window, &self.title, COVER_TITLE_SIZE);
        let size = cover_title_size(widest, self.room);
        // The line height keeps the ratio of the design, 21 to 17.
        let line_height = (size * 21. / COVER_TITLE_SIZE).round();
        div()
            .font_family(face)
            .text_size(px(size))
            .line_height(px(line_height))
            .font_weight(FontWeight(500.))
            .text_color(self.ink)
            .child(self.title)
    }
}

/// The distance of the gap and of the ring from the edge of a cover
/// (`0 0 0 2px var(--win), 0 0 0 4px var(--accent)`).
pub const COVER_RING_GAP: f32 = 2.0;
pub const COVER_RING_OUT: f32 = 4.0;

/// The ring around the cover of a tile (`.tile.new .cover`: the accent; `.tile:hover
/// .cover`: `ctrl-line`): a gap of 2 px in the window colour, then 2 px in `color`. The
/// caller puts both after the cover in a box of the size of the cover.
///
/// CSS rounds a spread shadow with the radius of the box plus the spread, and paints the
/// first shadow of a list on top. GPUI gives every shadow the radius of its element and
/// paints the last on top (`docs/ui/gpui.md`, "Stacked shadows"): a list of two spread
/// shadows drew one 4 px ring of the outer colour over the gap, with square corners
/// (capture `added`, 2026-12-02). The rings are therefore two borders, each with the
/// radius of the cover plus its distance from the cover.
pub fn cover_rings(t: &Theme, color: Rgba) -> [Div; 2] {
    let ring = |out: f32, color: Rgba, name: &'static str| {
        div()
            .debug_selector(move || name.into())
            .absolute()
            .top(px(-out))
            .left(px(-out))
            .right(px(-out))
            .bottom(px(-out))
            .rounded(px(if t.shape.cover > 0. {
                t.shape.cover + out
            } else {
                0.
            }))
            // Each ring is 2 px wide: the gap from 0 to 2 px, the ring from 2 to 4 px.
            .border(px(COVER_RING_OUT - COVER_RING_GAP))
            .border_color(c(color))
    };
    [
        ring(COVER_RING_GAP, t.colors.win, "cover-ring-gap"),
        ring(COVER_RING_OUT, color, "cover-ring"),
    ]
}

#[cfg(test)]
#[path = "cover_title_tests.rs"]
mod cover_title_tests;

#[cfg(test)]
#[path = "cover_ring_tests.rs"]
mod cover_ring_tests;

#[cfg(test)]
#[path = "cover_tests.rs"]
mod cover_tests;
