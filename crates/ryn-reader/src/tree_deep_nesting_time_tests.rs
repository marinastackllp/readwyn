use super::*;

use std::time::Duration;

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

#[test]
fn sec_deep_nesting_builds_in_bounded_time() {
    const DEPTH: usize = 300_000;
    let mut html = String::with_capacity(DEPTH * 6 + 64);
    html.push_str("<html><body>");
    for _ in 0..DEPTH {
        html.push_str("<div>x");
    }
    html.push_str("</body></html>");

    // A work over the budget is a build that scans the whole frame stack for each block.
    ryn_test_rules::cpu::within(
        Duration::from_secs(10),
        &format!("the render tree of {DEPTH} nested unclosed <div> elements"),
        move || {
            let resolver = Resolver {
                style_sheet: &no_style_sheet,
                link: &no_link,
                footnote: &no_footnote,
                image: &no_image,
            };
            build_chapter(&html, &resolver).blocks.len()
        },
    );
}

fn build_plain(html: &str) -> Vec<RenderBlock> {
    let resolver = Resolver {
        style_sheet: &no_style_sheet,
        link: &no_link,
        footnote: &no_footnote,
        image: &no_image,
    };
    build_chapter(html, &resolver).blocks
}

fn texts(blocks: &[RenderBlock]) -> Vec<(Option<String>, String)> {
    blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => Some((
                t.marker.clone(),
                t.inlines
                    .iter()
                    .map(|i| match i {
                        Inline::Text(run) => run.text.clone(),
                        Inline::LineBreak => "\n".to_owned(),
                    })
                    .collect(),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn nested_lists_keep_their_markers() {
    let blocks = build_plain(
        "<html><body><ol><li>a</li><li>b<ul><li>c</li></ul></li><li>d</li></ol>\
         <ul><li><p>e</p><p>f</p></li></ul></body></html>",
    );
    assert_eq!(
        texts(&blocks),
        [
            (Some("1.".to_owned()), "a".to_owned()),
            (Some("2.".to_owned()), "b".to_owned()),
            // A `ul` in a list has circles, as in a browser.
            (Some("◦".to_owned()), "c".to_owned()),
            (Some("3.".to_owned()), "d".to_owned()),
            (Some("•".to_owned()), "e".to_owned()),
            (None, "f".to_owned()),
        ]
    );
}

#[test]
fn text_deeper_than_the_depth_limit_still_shows() {
    let mut html = String::from("<html><body>");
    for _ in 0..MAX_DEPTH + 50 {
        html.push_str("<div>");
    }
    html.push_str("<em>deep</em>");
    for _ in 0..MAX_DEPTH + 50 {
        html.push_str("</div>");
    }
    html.push_str("<p>after</p></body></html>");
    let texts: Vec<String> = texts(&build_plain(&html))
        .into_iter()
        .map(|(_, t)| t)
        .collect();
    assert_eq!(texts, ["deep", "after"]);
}
