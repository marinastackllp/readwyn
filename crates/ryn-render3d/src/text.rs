use std::sync::Arc;

#[derive(Clone, Debug, Default)]
pub struct SpineFonts {
    pub serif: Option<Arc<[u8]>>,
    pub serif_bold: Option<Arc<[u8]>>,
    pub serif_regular: Option<Arc<[u8]>>,
    pub sans: Option<Arc<[u8]>>,
    /// macOS does not read them: Core Text finds each face that the app registers.
    pub scripts: Vec<Arc<Vec<u8>>>,
}

impl SpineFonts {
    pub fn from_dir(dir: &std::path::Path) -> SpineFonts {
        let read = |name: &str| std::fs::read(dir.join(name)).ok().map(Arc::from);
        SpineFonts {
            serif: read("Literata-SemiBold.ttf"),
            serif_bold: read("Literata-Bold.ttf"),
            serif_regular: read("Literata-Regular.ttf"),
            sans: read("Geist-SemiBold.ttf"),
            scripts: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    pub text: String,
    /// Left, top, right, bottom, in pixels from the top left. The text shrinks to fit the width.
    pub rect: [f32; 4],
    /// The cap height in pixels, before the text shrinks to fit.
    pub size: f32,
    /// 0: left, 0.5: centred, 1: right.
    pub align: f32,
    pub sans: bool,
    /// As a share of the size.
    pub tracking: f32,
}

/// Gives the size of the title letters in mm and how many of them fit, then the size of the name
/// letters.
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
