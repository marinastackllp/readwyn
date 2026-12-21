//! The fonts and the lines of text that the renderer draws: the spine titles, the plates,
//! the signs, and the directories. `spine` draws them with Core Text on macOS, and
//! `spine_cosmic` with cosmic-text and tiny-skia on the other systems.

use std::sync::Arc;

/// The font files of the spine titles: TrueType or OpenType data. A face without data
/// falls back to a system font (Georgia and Helvetica Neue on macOS; DejaVu, Liberation,
/// or Noto on Linux).
#[derive(Clone, Debug, Default)]
pub struct SpineFonts {
    pub serif: Option<Arc<[u8]>>,
    pub serif_bold: Option<Arc<[u8]>>,
    /// [`crate::Typeface::SerifLight`] and the author lines, for example Literata Regular.
    pub serif_regular: Option<Arc<[u8]>>,
    pub sans: Option<Arc<[u8]>>,
}

impl SpineFonts {
    /// Reads the faces of the app from a folder (`crates/ryn-ui/assets/fonts`): Literata
    /// SemiBold, Bold, and Regular, and Geist SemiBold. A missing file leaves its face empty.
    pub fn from_dir(dir: &std::path::Path) -> SpineFonts {
        let read = |name: &str| std::fs::read(dir.join(name)).ok().map(Arc::from);
        SpineFonts {
            serif: read("Literata-SemiBold.ttf"),
            serif_bold: read("Literata-Bold.ttf"),
            serif_regular: read("Literata-Regular.ttf"),
            sans: read("Geist-SemiBold.ttf"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    pub text: String,
    /// The rectangle in pixels from the top left: left, top, right, bottom. The text sits on
    /// the baseline near the bottom and shrinks to fit the width.
    pub rect: [f32; 4],
    /// The cap height in pixels before it shrinks to fit.
    pub size: f32,
    /// 0: left, 0.5: centred, 1: right.
    pub align: f32,
    pub sans: bool,
    /// Letter spacing as a share of the size.
    pub tracking: f32,
}

/// The letters of an upright spine (`SpineDirection::Upright`, docs/engine/render3d.md, "The
/// spine-title atlas") on a spine of `w_mm` with `length` mm of room between the bands: each
/// letter takes a square cell of its size. Gives the size of the `title` letters in mm and
/// how many of them fit, and the size of the `name` letters at the tail. The title shrinks
/// to 30 % of the width before it loses letters at its end.
pub(crate) fn upright_cells(
    w_mm: f64,
    length: f64,
    title: usize,
    name: usize,
) -> ((f64, usize), f64) {
    let mut name_size = (w_mm * 0.4).min(5.4);
    if name > 0 {
        name_size = name_size.min(length * 0.35 / name as f64);
    }
    let gap = if name > 0 {
        (length * 0.06).max(6.0)
    } else {
        0.0
    };
    let room = (length - name as f64 * name_size - gap).max(0.0);
    let max = (w_mm * 0.62).min(12.0);
    let min = (w_mm * 0.3).min(max);
    let size = if title > 0 {
        (room / title as f64).clamp(min, max)
    } else {
        max
    };
    let fit = ((room / size).floor() as usize).min(title);
    ((size, fit), name_size)
}
