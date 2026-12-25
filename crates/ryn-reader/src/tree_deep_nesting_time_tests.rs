use super::*;

use std::time::Duration;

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

#[test]
fn sec_deep_nesting_builds_in_bounded_time() {
    const DEPTH: usize = 300_000;
    let mut html = String::with_capacity(DEPTH * 6 + 64);
    html.push_str("<html><body>");
    for _ in 0..DEPTH {
        html.push_str("<div>x");
    }
    html.push_str("</body></html>");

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
            (Some("◦".to_owned()), "c".to_owned()),
            (Some("3.".to_owned()), "d".to_owned()),
            (Some("•".to_owned()), "e".to_owned()),
            (None, "f".to_owned()),
        ]
    );
}

#[test]
fn sec_the_blocks_of_deeply_nested_lists_share_a_bounded_number_of_places() {
    const LISTS: usize = 498;
    const PARAGRAPHS: usize = 2_000;
    let html = format!(
        "<html><body>{}{}</body></html>",
        "<ul><li>".repeat(LISTS),
        "<p>a</p>".repeat(PARAGRAPHS)
    );
    let places: Vec<usize> = build_plain(&html)
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => Some(t.lists.len()),
            _ => None,
        })
        .collect();
    assert_eq!(places.len(), PARAGRAPHS);
    let total: usize = places.iter().sum();
    assert!(
        total <= 100 * PARAGRAPHS,
        "{PARAGRAPHS} paragraphs in {LISTS} lists hold {total} list places"
    );
}

#[test]
fn a_list_deeper_than_the_places_of_a_block_is_inside_the_items_around_it() {
    let blocks = build_plain(&format!(
        "<html><body>{}</body></html>",
        "<ul><li>a".repeat(40)
    ));
    let places: Vec<Vec<u32>> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => Some(t.lists.iter().map(|place| place.list).collect()),
            _ => None,
        })
        .collect();
    assert_eq!(places.len(), 40);
    assert_eq!(places[2], [0, 1, 2]);
    for pair in places.windows(2) {
        assert!(pair[1].starts_with(&pair[0]), "{pair:?}");
    }
}

#[test]
fn sec_many_readings_after_a_base_of_many_runs_build_in_bounded_time() {
    const RUNS: usize = 50_000;
    let base = "\u{a0}".repeat(RUNS);
    let readings = "<rt>x</rt>".repeat(RUNS);
    for html in [
        format!("<p><ruby>{base}{readings}</ruby></p>"),
        format!("<p><ruby><rb>{base}</rb>{readings}</ruby></p>"),
    ] {
        ryn_test_rules::cpu::within(
            Duration::from_secs(10),
            &format!("the render tree of a ruby of {RUNS} runs and {RUNS} readings"),
            move || build_plain(&html).len(),
        );
    }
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

#[test]
fn sec_many_different_tags_build_in_bounded_time() {
    const TAGS: usize = 100_000;
    let mut html = String::from(
        "<html><head><style>p:first-of-type { font-weight: bold }</style></head><body>",
    );
    for n in 0..TAGS {
        html.push_str(&format!("<a{n:07}/>"));
    }
    html.push_str("<p>One.</p><p>Two.</p></body></html>");

    let blocks = ryn_test_rules::cpu::within(
        Duration::from_secs(12),
        &format!("the render tree of {TAGS} elements with different tags"),
        move || build_plain(&html),
    );
    let bold: Vec<bool> = blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => Some(&t.inlines),
            _ => None,
        })
        .flatten()
        .filter_map(|i| match i {
            Inline::Text(run) => Some(run.style.bold),
            Inline::LineBreak => None,
        })
        .collect();
    assert_eq!(bold, [true, false]);
}
