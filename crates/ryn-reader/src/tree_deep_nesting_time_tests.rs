use super::*;
use crate::test_tree::{built, runs, text, texts};

fn assert_builds_in_linear_time(what: &str, size: usize, html: impl Fn(usize) -> String) {
    ryn_test_rules::cpu::assert_linear(what, size, html, |html| built(&html));
}

#[test]
fn sec_deep_nesting_builds_in_bounded_time() {
    assert_builds_in_linear_time("the tree of nested unclosed <div> elements", 600, |depth| {
        format!(
            "<html><body>{}</body></html>",
            "<div>x<div><div><div><div>".repeat(depth / 5)
        )
    });
}

#[test]
fn nested_lists_keep_their_markers() {
    let built = built(
        "<html><body><ol><li>a</li><li>b<ul><li>c</li></ul></li><li>d</li></ol>\
         <ul><li><p>e</p><p>f</p></li></ul></body></html>",
    );
    let items: Vec<(Option<&str>, String)> = texts(&built.blocks)
        .into_iter()
        .map(|block| (block.marker.as_deref(), text(block)))
        .collect();
    let expected = [
        (Some("1."), "a"),
        (Some("2."), "b"),
        (Some("◦"), "c"),
        (Some("3."), "d"),
        (Some("•"), "e"),
        (None, "f"),
    ];
    assert_eq!(
        items,
        expected.map(|(marker, text)| (marker, text.to_owned()))
    );
}

#[test]
fn sec_the_blocks_of_deeply_nested_lists_share_a_bounded_number_of_places() {
    let built = built(&format!(
        "<html><body>{}<p>a</p><p>b</p></body></html>",
        "<ul><li>".repeat(200)
    ));
    let places: Vec<usize> = texts(&built.blocks)
        .iter()
        .map(|block| block.lists.len())
        .collect();
    assert_eq!(places.len(), 2);
    assert!(places.iter().all(|places| *places <= 20), "{places:?}");
}

#[test]
fn a_list_deeper_than_the_places_of_a_block_is_inside_the_items_around_it() {
    let built = built(&format!(
        "<html><body>{}</body></html>",
        "<ul><li>a".repeat(40)
    ));
    let places: Vec<Vec<u32>> = texts(&built.blocks)
        .iter()
        .map(|block| block.lists.iter().map(|place| place.list).collect())
        .collect();
    assert_eq!(places.len(), 40);
    assert_eq!(places[2], [0, 1, 2]);
    for pair in places.windows(2) {
        assert!(pair[1].starts_with(&pair[0]), "{pair:?}");
    }
}

#[test]
fn sec_many_readings_after_a_base_of_many_runs_build_in_bounded_time() {
    let base = |readings: usize| "\u{a0}".repeat(16 * readings);
    let readings = |readings: usize| "<rt>x</rt>".repeat(readings);
    assert_builds_in_linear_time("the readings of a base of many runs", 60, |size| {
        format!("<p><ruby>{}{}</ruby></p>", base(size), readings(size))
    });
    assert_builds_in_linear_time("the readings of an <rb> of many runs", 60, |size| {
        format!(
            "<p><ruby><rb>{}</rb>{}</ruby></p>",
            base(size),
            readings(size)
        )
    });
}

#[test]
fn text_deeper_than_the_depth_limit_still_shows() {
    let deep = MAX_DEPTH + 50;
    let built = built(&format!(
        "<html><body>{}<em>deep</em>{}<p>after</p></body></html>",
        "<div>".repeat(deep),
        "</div>".repeat(deep)
    ));
    let shown: Vec<String> = texts(&built.blocks).into_iter().map(text).collect();
    assert_eq!(shown, ["deep", "after"]);
}

#[test]
fn sec_many_different_tags_build_in_bounded_time() {
    let html = |tags: usize| {
        let tags: String = (0..tags).map(|n| format!("<a{n:07}/>")).collect();
        format!(
            "<html><head><style>p:first-of-type {{ font-weight: bold }}</style></head><body>\
             {tags}<p>One.</p><p>Two.</p></body></html>"
        )
    };
    let built = built(&html(10));
    let bold: Vec<bool> = texts(&built.blocks)
        .into_iter()
        .flat_map(runs)
        .map(|run| run.style.bold)
        .collect();
    assert_eq!(bold, [true, false]);
    assert_builds_in_linear_time("the tree of elements with different tags", 350, html);
}
