//! The covers of the books: a cover with its image, the preview of a spine, and the words
//! on a cover without an image.

use std::path::PathBuf;

use gpui::{
    Div, FontWeight, Hsla, InteractiveElement, IntoElement, ObjectFit, ParentElement, Styled,
    StyledImage, Window, div, img, px,
};

use super::{TextStyled, c};
use crate::theme::{Rgba, Theme, shadows};

pub fn cover(t: &Theme, path: Option<&PathBuf>, width: f32, thumb: bool) -> Div {
    let size = path.and_then(image_size);
    cover_with(
        t,
        path.map(|p| p.clone().into()),
        size,
        width,
        thumb,
        None,
        None,
    )
}

/// A cover whose picture is scaled in software to its size in pixels of the window, for a small
/// cover (the covers of the story of year in review). GPUI draws a picture without mipmaps: a
/// thumbnail of the grid drawn at a quarter of its size or less samples only some of its pixels,
/// and its lines and text break into noise. The picture of this cover has the shape of the box, so
/// the crop of the cover keeps it whole.
pub fn scaled_cover(t: &Theme, path: Option<&PathBuf>, width: f32) -> Div {
    let height = (width * 1.5).round();
    let edge = t.cover_edge.map_or(0., |e| e.width);
    let (w, h) = ((width - 2. * edge).max(1.), (height - 2. * edge).max(1.));
    let source = path.map(|p| scaled_picture(p.clone(), w, h));
    // In thousandths of a point: only the shape counts.
    let size = source
        .is_some()
        .then(|| ((w * 1000.).round() as u32, (h * 1000.).round() as u32));
    cover_with(t, source, size, width, false, None, None)
}

/// The picture at `path`, cropped at its centre to the shape `w` by `h` points and scaled
/// to that size in pixels of the window that draws it.
fn scaled_picture(path: PathBuf, w: f32, h: f32) -> gpui::ImageSource {
    gpui::ImageSource::Custom(std::sync::Arc::new(
        move |window: &mut Window,
              cx: &mut gpui::App|
              -> Option<Result<std::sync::Arc<gpui::RenderImage>, gpui::ImageCacheError>> {
            let scale = window.scale_factor();
            let source = ScaledSource {
                path: path.clone(),
                width: ((w * scale).round() as u32).max(1),
                height: ((h * scale).round() as u32).max(1),
            };
            window.use_asset::<ScaledLoader>(&source, cx)
        },
    ))
}

/// A picture and its size in pixels of the window.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ScaledSource {
    path: PathBuf,
    width: u32,
    height: u32,
}

/// The loader of a scaled picture. GPUI runs it off the UI thread and keeps the picture:
/// one picture for each cover and size. The scale uses the triangle filter of the `image`
/// crate, as the saved image of year in review does.
enum ScaledLoader {}

impl gpui::Asset for ScaledLoader {
    type Source = ScaledSource;
    type Output = Result<std::sync::Arc<gpui::RenderImage>, gpui::ImageCacheError>;

    fn load(
        source: Self::Source,
        _cx: &mut gpui::App,
    ) -> impl std::future::Future<Output = Self::Output> + Send + 'static {
        // The future owns its source: it outlives the borrow of `App`.
        let ScaledSource {
            path,
            width,
            height,
        } = source;
        async move {
            let io = |e: std::io::Error| gpui::ImageCacheError::Io(std::sync::Arc::new(e));
            // The format by the bytes, as GPUI reads the covers of the library.
            let picture = image::ImageReader::open(&path)
                .map_err(io)?
                .with_guessed_format()
                .map_err(io)?
                .decode()?;
            // The triangle filter of `image` widens with the scale: each pixel takes the
            // pixels of its whole area, as the saved image of the story does.
            let mut scaled = picture
                .resize_to_fill(width, height, image::imageops::FilterType::Triangle)
                .into_rgba8();
            // GPUI draws BGRA.
            for pixel in scaled.pixels_mut() {
                pixel.0.swap(0, 2);
            }
            Ok(std::sync::Arc::new(gpui::RenderImage::new(
                smallvec::smallvec![image::Frame::new(scaled)],
            )))
        }
    }
}

pub fn cover_image(
    t: &Theme,
    image: std::sync::Arc<gpui::Image>,
    size: (u32, u32),
    width: f32,
) -> Div {
    cover_with(t, Some(image.into()), Some(size), width, false, None, None)
}

/// A cover whose image goes through `cache`. An image inside a GPUI list must name its
/// cache: the list builds its items after the cache element above it has left the stack.
/// The size of the image comes from the decoded image in the cache: the UI reads no
/// file. Until the image is decoded, it draws nothing, so its place does not matter.
pub fn cover_in(
    t: &Theme,
    path: Option<&PathBuf>,
    width: f32,
    thumb: bool,
    cache: &gpui::Entity<crate::images::RecentImages>,
    cx: &gpui::App,
) -> Div {
    let size = path.and_then(|p| cache.read(cx).image_size(p));
    cover_with(
        t,
        path.map(|p| p.clone().into()),
        size,
        width,
        thumb,
        Some(cache),
        None,
    )
}

/// [`cover_in`] with the words of a cover without an image ([`blank_cover_words`]) in
/// place of an image that does not load: a cover file that is gone or broken still shows
/// the title and the author.
#[allow(clippy::too_many_arguments)]
pub fn cover_in_titled(
    t: &Theme,
    path: Option<&PathBuf>,
    width: f32,
    thumb: bool,
    cache: &gpui::Entity<crate::images::RecentImages>,
    cx: &gpui::App,
    title: &str,
    author: &str,
) -> Div {
    let size = path.and_then(|p| cache.read(cx).image_size(p));
    cover_with(
        t,
        path.map(|p| p.clone().into()),
        size,
        width,
        thumb,
        Some(cache),
        Some((title, author)),
    )
}

/// The preview of a spine image `height` px high (Edit details, `EditDetailsSpine.dc.html`):
/// as wide as the image at that height, between 12 and 48 px; without an image, 0.16 of
/// its height. A wider or narrower image is cropped at its centre, as a cover is.
pub fn spine_preview(
    t: &Theme,
    source: Option<gpui::ImageSource>,
    size: Option<(u32, u32)>,
    height: f32,
) -> Div {
    let width = match size {
        Some((w, h)) if source.is_some() && h > 0 => {
            (height * w as f32 / h as f32).round().clamp(12., 48.)
        }
        _ => (height * 0.16).round(),
    };
    let mut d = div()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded(px(2.))
        .overflow_hidden()
        .bg(c(t.colors.cover_blank))
        .edge(t.cover_edge);
    if !t.cover_shadow.is_empty() {
        d = d.shadow(shadows(t.cover_shadow));
    }
    if let Some(source) = source {
        let edge = t.cover_edge.map_or(0., |e| e.width);
        let (w, h) = (width - 2. * edge, height - 2. * edge);
        let (x, y, iw, ih) = match size {
            Some((pw, ph)) => ryn_view::state::cover_crop(pw as f32, ph as f32, w, h),
            None => (0., 0., w, h),
        };
        d = d.child(
            div()
                .relative()
                .w(px(w))
                .h(px(h))
                .rounded(px(2.))
                .overflow_hidden()
                .child(
                    img(source)
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .w(px(iw))
                        .h(px(ih))
                        .object_fit(ObjectFit::Fill),
                ),
        );
    }
    d
}

/// A cover box: every cover shows at 2:3 (its height is 1.5 times `width`). A cover of
/// another shape is scaled to fill the box and cropped at its centre.
fn cover_with(
    t: &Theme,
    source: Option<gpui::ImageSource>,
    size: Option<(u32, u32)>,
    width: f32,
    thumb: bool,
    cache: Option<&gpui::Entity<crate::images::RecentImages>>,
    words: Option<(&str, &str)>,
) -> Div {
    let height = (width * 1.5).round();
    let mut d = div()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded(px(t.shape.cover))
        .bg(c(t.colors.cover_blank))
        .edge(t.cover_edge);
    if !thumb && !t.cover_shadow.is_empty() {
        d = d.shadow(shadows(t.cover_shadow));
    }
    // The image covers the box and is cropped at its centre. GPUI's own "cover" fit
    // keeps the top of a tall image, so the UI places the image itself: scaled to cover
    // the box, centred, and clipped by the box.
    if let Some(source) = source {
        let edge = t.cover_edge.map_or(0., |e| e.width);
        let (w, h) = (width - 2. * edge, height - 2. * edge);
        let (x, y, iw, ih) = match size {
            Some((pw, ph)) => {
                let (left, top, sw, sh) = ryn_view::state::cover_crop(pw as f32, ph as f32, w, h);
                (left, top, sw, sh)
            }
            None => (0., 0., w, h),
        };
        d = d.child(
            div()
                .relative()
                .w(px(w))
                .h(px(h))
                .rounded(px(t.shape.cover))
                .overflow_hidden()
                .child({
                    let image = img(source)
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .w(px(iw))
                        .h(px(ih))
                        .object_fit(ObjectFit::Fill);
                    let image = match words {
                        Some((title, author)) => {
                            let theme = *t;
                            let (title, author) = (title.to_owned(), author.to_owned());
                            image.with_fallback(move || {
                                blank_cover_words(&theme, width, &title, &author).into_any_element()
                            })
                        }
                        None => image,
                    };
                    match cache {
                        Some(cache) => image.image_cache(cache),
                        None => image,
                    }
                }),
        );
    }
    d
}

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

thread_local! {
    static SIZES: std::cell::RefCell<std::collections::HashMap<PathBuf, Option<(u32, u32)>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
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

pub fn image_sizes_read() -> usize {
    SIZES.with(|sizes| sizes.borrow().len())
}

fn image_size(path: &PathBuf) -> Option<(u32, u32)> {
    SIZES.with(|sizes| {
        *sizes
            .borrow_mut()
            .entry(path.clone())
            .or_insert_with(|| image::image_dimensions(path).ok())
    })
}

#[cfg(test)]
#[path = "cover_title_tests.rs"]
mod cover_title_tests;

#[cfg(test)]
#[path = "cover_ring_tests.rs"]
mod cover_ring_tests;
