use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    App, Bounds, Canvas, Div, Entity, FontWeight, Hsla, Img, InteractiveElement, IntoElement,
    ObjectFit, ParentElement, Pixels, Styled, StyledImage, Window, div, img, px,
};

use super::c;
use crate::images::RecentImages;
use crate::picture::{self, Fit, PictureFile};
use crate::theme::{Rgba, Theme, shadows};

pub const THUMB_RADIUS: f32 = 2.;

/// GPUI draws a picture without mipmaps: the lines and the text of a small cover break into noise,
/// so it is scaled first.
/// A wider cover can change its width with the window, and each new width would load the picture
/// again.
const SCALED_UP_TO: f32 = 100.;

struct Cover<'a> {
    picture: Option<PictureFile>,
    width: f32,
    radius: f32,
    shadow: bool,
    scaled: bool,
    cache: Option<&'a Entity<RecentImages>>,
    words: Option<(&'a str, &'a str)>,
}

impl<'a> Cover<'a> {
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

/// GPUI keeps the picture as long as the app runs: only for a sheet with a few covers.
pub fn cover(t: &Theme, path: Option<&PathBuf>, width: f32, thumb: bool) -> Div {
    Cover::new(t, file(path), width, thumb).build(t)
}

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

/// An image inside a GPUI list must name its cache: the list builds its items after the cache
/// element above it has left the stack.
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

/// Put it last in the tile. An opacity on the tile fades each layer alone in GPUI, and the shadow
/// under the cover shows through the cover.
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

const AWAY_OPACITY: f32 = 0.4;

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

pub fn cover_title_size(widest: f32, room: f32) -> f32 {
    if widest <= room || widest <= 0. {
        return COVER_TITLE_SIZE;
    }
    let size = (COVER_TITLE_SIZE * room / widest * 2.).floor() / 2.;
    size.clamp(COVER_TITLE_MIN, COVER_TITLE_SIZE)
}

struct CoverTitle {
    title: String,
    room: f32,
    ink: Hsla,
}

pub fn widest_title_word(window: &Window, title: &str, size: f32) -> f32 {
    super::widest_word_width(window, title, crate::theme::BOOK_FACE, size, 500.)
}

impl gpui::RenderOnce for CoverTitle {
    fn render(self, window: &mut Window, _: &mut gpui::App) -> impl IntoElement {
        let face = crate::theme::BOOK_FACE;
        let widest = widest_title_word(window, &self.title, COVER_TITLE_SIZE);
        let size = cover_title_size(widest, self.room);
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

/// Two borders, not two spread shadows as in the CSS: GPUI gives a shadow the radius of its element.
/// They are painted, not laid out: the layout rounds the offset of a box, and the ring then shifts.
pub fn gap_rings(radius: f32, gap: Rgba, color: Rgba) -> Canvas<()> {
    let paint = move |ringed: Bounds<Pixels>, _: (), window: &mut Window, _: &mut App| {
        // The gap goes 1 px under the ring: edges that only touch inside a pixel show the ground.
        for (out, width, color) in [(3., 3., gap), (4., 2., color)] {
            window.paint_quad(gpui::quad(
                ringed.dilate(px(out)),
                px(if radius > 0. { radius + out } else { 0. }),
                // The shader mixes the fill into the inner edge of the border: black makes it grey.
                c(color).opacity(0.),
                px(width),
                c(color),
                gpui::BorderStyle::Solid,
            ));
        }
    };
    gpui::canvas(|_, _, _| (), paint)
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

pub fn cover_rings(t: &Theme, color: Rgba) -> Canvas<()> {
    gap_rings(t.shape.cover, t.colors.win, color)
}

#[cfg(test)]
#[path = "cover_title_tests.rs"]
mod cover_title_tests;

#[cfg(test)]
#[path = "cover_tests.rs"]
mod cover_tests;
