use super::*;

fn no_style_sheet(_: &str) -> Option<String> {
    None
}

fn no_link(_: &str) -> Option<ryn_api::LinkTarget> {
    None
}

fn no_footnote(_: &str, _: Option<&str>) -> Option<ryn_formats::NoteText> {
    None
}

fn no_image(_: &str) -> Option<ImageInfo> {
    None
}

fn markers(html: &str) -> Vec<Option<String>> {
    let resolver = Resolver {
        style_sheet: &no_style_sheet,
        link: &no_link,
        footnote: &no_footnote,
        image: &no_image,
    };
    build_chapter(html, &resolver)
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => Some(t.marker.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn an_ordered_list_that_starts_at_the_largest_number_does_not_overflow() {
    let markers = markers(
        "<html><body><ol start=\"9223372036854775807\"><li>a</li><li>b</li></ol>\
         </body></html>",
    );
    assert_eq!(
        markers,
        [
            Some("9223372036854775807.".to_owned()),
            Some("9223372036854775807.".to_owned()),
        ]
    );
}
