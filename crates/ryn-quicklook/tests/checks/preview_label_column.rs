use ryn_quicklook::label_column;
use ryn_text::Texts;
use skrifa::MetadataProvider;
use skrifa::instance::{LocationRef, Size};

const GEIST: &[u8] = include_bytes!("../../../ryn-ui/assets/fonts/Geist-Regular.ttf");

/// `None` for a text in a font of the system.
fn width(text: &str) -> Option<f64> {
    let font = skrifa::FontRef::new(GEIST).unwrap();
    let metrics = font.glyph_metrics(Size::new(12.5), LocationRef::default());
    text.chars()
        .map(|letter| metrics.advance_width(font.charmap().map(letter)?))
        .sum::<Option<f32>>()
        .map(f64::from)
}

fn widest_label(language: &str) -> Option<f64> {
    let files: Vec<_> = ryn_text::files(language)
        .iter()
        .copied()
        .filter(|(name, _)| *name == "quicklook.ftl")
        .collect();
    let texts = Texts::from_sources(&[(language, files.as_slice())], &[language]);
    let labels = ["format", "length", "language", "publisher"];
    labels
        .iter()
        .map(|label| width(texts.message(&format!("quicklook-{label}"))))
        .try_fold(0.0, |widest: f64, width| Some(widest.max(width?)))
}

#[test]
fn each_label_fits_its_column_and_english_keeps_the_board() {
    assert_eq!(label_column(widest_label("en").unwrap()), 72.0);
    for language in ryn_text::languages() {
        let Some(widest) = widest_label(language) else {
            continue;
        };
        let column = label_column(widest);
        assert!(column >= widest, "{language}: {widest} in {column}");
    }
}
