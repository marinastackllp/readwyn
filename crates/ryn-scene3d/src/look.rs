//! The look of a book: the colour of its spine, its binding, its bands, its title ink, the
//! direction of its title, and its marker. The random choices are fixed by the book ID, so
//! a book looks the same each time.

use ryn_api::{Family, Genre, Library3dBook, Rgb};
use ryn_library3d::ground::plain_ink;
use ryn_library3d::layout;
use ryn_library3d::physical::BookSize;
use ryn_library3d::rng::Rng;
use ryn_library3d::spine::{self, spine_direction};
use ryn_render3d::{
    Bands, CoverMaterial, Ink, Marker, SpineDirection, SpineStyle, SpineText, Typeface,
};

/// A colour `0xRRGGBB` in sRGB as linear RGB.
pub fn linear(hex: u32) -> [f32; 3] {
    let c = |v: u32| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    [c(hex >> 16 & 255), c(hex >> 8 & 255), c(hex & 255)]
}

/// The spine colours of a genre, for a book without a cover colour, with their weights.
/// A real shelf has many pale spines (white, cream, and grey paperbacks), as many muted
/// colours, a few dark spines, and a few bold ones. With twice the weight on the pale
/// spines, a far shelf read as a block of the same cream.
fn palette(genre: Genre) -> &'static [(u32, f64)] {
    match genre.family() {
        Family::Fiction => &[
            (0xf0ece2, 2.4),
            (0xe6dfcd, 1.8),
            (0xd9d2c2, 1.3),
            (0x1e1d1c, 1.5),
            (0x2a3550, 1.0),
            (0x6e2a2e, 1.0),
            (0x4c6a6a, 1.0),
            (0xc8a24a, 0.8),
            (0xb5473a, 0.8),
            (0x8f9c82, 1.0),
            (0x9a9a94, 1.0),
            (0xa9bcc8, 1.0),
            (0x3f5e4a, 0.6),
        ],
        Family::Speculative => &[
            (0x1c1c1e, 2.0),
            (0xe9e5dc, 2.0),
            (0x1f2a44, 1.5),
            (0x23434f, 1.0),
            (0x4a2c3d, 0.8),
            (0x5b4a6b, 0.8),
            (0x2b4f66, 1.0),
            (0xc0754e, 0.8),
            (0xb9b3a5, 1.5),
            (0x7a8a94, 1.0),
            (0xd8cfb8, 1.5),
        ],
        Family::YoungReaders => &[
            (0xd4553a, 1.0),
            (0x3c7a9e, 1.0),
            (0xe8b440, 1.0),
            (0x5e9a5a, 1.0),
            (0xf2efe6, 2.5),
            (0x8a4f9e, 0.6),
            (0x2f6f8f, 1.0),
            (0xe07b5f, 1.0),
            (0xa6c4d8, 1.0),
            (0xe9dfc8, 1.5),
        ],
        Family::PoetryDramaComics => &[
            (0xefe9dc, 2.0),
            (0x262626, 1.5),
            (0xb33a2e, 1.0),
            (0x2c5d8a, 1.0),
            (0xe3c9a6, 1.5),
            (0x6e6a5e, 1.0),
            (0xd9a13b, 0.8),
            (0x30302e, 1.0),
            (0xc9cfc6, 1.0),
        ],
        Family::Nonfiction => &[
            (0xf2efe6, 2.4),
            (0xe9e2d0, 1.8),
            (0xd6d0c4, 1.3),
            (0x2c2a26, 1.2),
            (0x5f7380, 1.0),
            (0x8a8f7a, 1.0),
            (0x6b5a3a, 0.8),
            (0x9fb0a0, 1.0),
            (0x3a3f4a, 1.0),
            (0xb8482f, 0.6),
            (0xc6b48a, 1.0),
            (0x7e94a8, 0.8),
        ],
        Family::Other => &[
            (0xd6d0c4, 2.0),
            (0x6e6a5e, 1.0),
            (0x3a3a3a, 1.0),
            (0xb9b3a5, 1.5),
            (0xeeeae0, 2.0),
        ],
    }
}

/// A colour of a palette, weathered: most books a little, a few much (the square of a
/// random value sets the share of grey and paper).
fn weathered(color: [f32; 3], rng: &mut Rng) -> [f32; 3] {
    let value = rng.range(0.86, 1.08) as f32;
    let pale = (rng.next_f64().powi(2) * 0.35) as f32;
    let grey = 0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2];
    let paper = [0.62, 0.58, 0.50];
    [0, 1, 2].map(|i| {
        let c = color[i] * value;
        let c = c + (grey - c) * pale;
        (c + (paper[i] * grey.max(0.05).sqrt() - c) * pale * 0.4).clamp(0.0, 1.0)
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub color: [f32; 3],
    pub band_color: [f32; 3],
    pub roughness: f32,
    pub style: SpineStyle,
}

/// The look of a book. The colour is the cover colour of the book, else a colour of the
/// `palette` of its family, weathered. The binding comes from the format: a hardcover is a
/// jacket, cloth, or leather; every other book is paper. Then come the bands, the ink, the
/// typeface, the capitals, the wear, and the fading. Most books are a little worn, and a few
/// books are faded: with fewer worn books, the notes of the realism checks called the
/// spines clean and new. Gold foil is only for a cloth or leather cover that is not pale (a
/// linear luminance below 0.3). A book with a spine image ([`has_spine_image`]) is paper,
/// without bands and foil. The random values are fixed by the book ID.
pub fn look(book: &Library3dBook, genre: Genre, size: &BookSize) -> Look {
    let mut rng = Rng::for_book(book.id, "look");
    let color = match book.cover_color {
        Some(rgb) => linear(rgb.to_u32()),
        None => {
            let hex = rng.weighted(palette(genre));
            weathered(linear(hex), &mut rng)
        }
    };
    let luminance = 0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2];
    let hard = size.hard;
    let jacket = hard && rng.chance(0.55);
    let leather = hard && !jacket && rng.chance(0.08);
    let material = if leather {
        CoverMaterial::Leather
    } else if hard && !jacket {
        CoverMaterial::Cloth
    } else {
        CoverMaterial::Paper
    };
    let bands = *rng.pick(&[
        Bands::None,
        Bands::None,
        Bands::Lines,
        Bands::Head,
        Bands::HeadTail,
        Bands::Tail,
    ]);
    let bands = if leather { Bands::Raised } else { bands };
    // Gold foil on cloth and leather, but not on a pale cover: gold on cream cloth read as a
    // blank spine.
    let gold = material != CoverMaterial::Paper && rng.chance(0.7) && luminance < 0.3;
    let ink = if gold {
        Ink::Gold
    } else if luminance > 0.25 {
        Ink::Dark
    } else {
        Ink::Light
    };
    let band_hex = if gold {
        0xc9a45a
    } else if luminance > 0.25 {
        *rng.pick(&[0x7d2a31u32, 0x24324a, 0x2c2a26, 0x3f5e4a])
    } else {
        *rng.pick(&[0xe9e2d0u32, 0xc99a45, 0xd8cbb8])
    };
    let typeface = *rng.pick(&[
        Typeface::Serif,
        Typeface::Serif,
        Typeface::SerifBold,
        Typeface::Sans,
        Typeface::SerifLight,
    ]);
    let style = SpineStyle {
        bands,
        material,
        hardcover: hard,
        jacket,
        foil: gold,
        ink,
        typeface,
        caps: rng.chance(0.3),
        // A random value of its own, so that the other choices stay as they were.
        flat_back: hard && Rng::for_book(book.id, "back").chance(0.3),
        wear: (rng.next_f64().powf(1.3) * 13.0) as u8,
        fade: (rng.next_f64().powi(2) * 9.0) as u8,
        seed: rng.int(0, 255) as u8,
    };
    let mut look = Look {
        color,
        band_color: linear(band_hex),
        roughness: roughness(material, jacket),
        style,
    };
    if has_spine_image(book) {
        // The random values above are drawn for every book, so that a book without an
        // image keeps its look.
        look.style.material = CoverMaterial::Paper;
        look.style.jacket = hard;
        look.style.bands = Bands::None;
        look.style.foil = false;
        look.style.ink = Ink::Band;
        look.band_color = linear(plain_ink(srgb(color)).to_u32());
        look.roughness = roughness(CoverMaterial::Paper, hard);
    }
    look
}

/// The roughness of a cover. Printed card is matt and a jacket satin, because a gloss
/// looks like plastic.
fn roughness(material: CoverMaterial, jacket: bool) -> f32 {
    match material {
        CoverMaterial::Paper if jacket => 0.45,
        CoverMaterial::Paper => 0.68,
        CoverMaterial::Cloth => 0.85,
        CoverMaterial::Leather => 0.5,
    }
}

/// True if the book gets a spine image (`docs/library/3d.md`, "Real covers and spines"): a
/// spine made from its cover, or a printed spine. Such a book is a paperback, or a
/// hardcover with a jacket, of paper, without bands and foil. The title takes the ink of
/// the image (`Ink::Band`: the renderer writes the ink into `band_color` when the image
/// comes); until then, `band_color` is off-white or near black, whichever has more
/// contrast to the cover colour.
pub fn has_spine_image(book: &Library3dBook) -> bool {
    book.has_cover || book.spine_ratio.is_some()
}

fn srgb(c: [f32; 3]) -> Rgb {
    let v = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        let s = if x <= 0.003_130_8 {
            12.92 * x
        } else {
            1.055 * x.powf(1.0 / 2.4) - 0.055
        };
        (s * 255.0).round() as u8
    };
    Rgb(v(c[0]), v(c[1]), v(c[2]))
}

/// The marker of the renderer for the marker of the layout. A ribbon of a book that
/// stands forward (`pull` > 0) hangs at once in front of the shelf edge; the ribbon of a
/// book in line (a book that the user did not finish) lies on the shelf to the edge first,
/// over its `inset` plus 2 mm.
pub fn marker(marker: &layout::Marker, pull: f64, inset: f64) -> Marker {
    match *marker {
        layout::Marker::None => Marker::None,
        layout::Marker::Ribbon { length } => Marker::Ribbon {
            progress: (((length - 0.012) / 0.17).clamp(0.0, 1.0)) as f32,
            lead: if pull > 0.0 {
                0.0
            } else {
                inset as f32 + 0.002
            },
        },
        layout::Marker::Slip { accent: true } => Marker::AccentSlip,
        layout::Marker::Slip { accent: false } => Marker::PaperSlip,
    }
}

pub fn spine_text(book: &Library3dBook) -> SpineText {
    SpineText {
        direction: match spine_direction(book) {
            spine::SpineDirection::TopToBottom => SpineDirection::TopToBottom,
            spine::SpineDirection::BottomToTop => SpineDirection::BottomToTop,
            spine::SpineDirection::Upright => SpineDirection::Upright,
            spine::SpineDirection::Blank => SpineDirection::Blank,
        },
        title: book.title.clone(),
        surname: book.surname.clone(),
        author: book.authors.first().cloned().unwrap_or_default(),
        series_number: book.series.as_ref().map(|s| number(s.index)),
    }
}

/// A series number as the spine shows it: "3", "2.5".
fn number(index: f64) -> String {
    if index.fract() == 0.0 {
        format!("{}", index as i64)
    } else {
        format!("{index}")
    }
}

#[cfg(test)]
#[path = "look_tests.rs"]
mod tests;
