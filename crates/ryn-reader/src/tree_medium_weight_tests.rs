//! The weight 500 of a book (`font-weight: 500`) reaches its runs as `RunStyle::medium`,
//! as the chapter title of `.prose h2` draws. Bold wins over medium.

use super::*;

fn no_style_sheet(_: &str) -> Option<String> {
    None
}

fn no_link(_: &str) -> Option<ryn_api::LinkTarget> {
    None
}

fn no_footnote(_: &str, _: Option<&str>) -> Option<String> {
    None
}

fn no_image(_: &str) -> Option<ImageInfo> {
    None
}

/// The text and the style of each run of `body`.
fn runs(body: &str) -> Vec<(String, RunStyle)> {
    let resolver = Resolver {
        style_sheet: &no_style_sheet,
        link: &no_link,
        footnote: &no_footnote,
        image: &no_image,
    };
    build_chapter(body, &resolver)
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => Some(t),
            _ => None,
        })
        .flat_map(|t| &t.inlines)
        .filter_map(|i| match i {
            Inline::Text(run) => Some((run.text.clone(), run.style)),
            Inline::LineBreak => None,
        })
        .collect()
}

#[test]
fn a_heading_of_weight_500_is_medium_and_not_bold() {
    let runs = runs(
        "<html><head><style>h2 { font-weight: 500 }</style></head><body>\
         <h2>Chapter XX</h2><p>Plain <span style=\"font-weight: 500\">medium</span> \
         <b>bold</b></p></body></html>",
    );
    let style = |text: &str| {
        runs.iter()
            .find(|(t, _)| t.trim() == text)
            .map(|(_, style)| (style.bold, style.medium))
            .unwrap_or_else(|| panic!("no run {text:?} in {runs:?}"))
    };
    assert_eq!(style("Chapter XX"), (false, true));
    assert_eq!(style("medium"), (false, true));
    assert_eq!(style("bold"), (true, false));
    assert_eq!(style("Plain"), (false, false));
}
