use crate::test_tree::{built, runs, texts_and_cells};
use ryn_api::{MAX_FONT_SCALE, MIN_FONT_SCALE};

fn nested(tag: &str, size: &str, inside: &str) -> String {
    let open = format!("<{tag} style=\"font-size:{size}\">").repeat(100);
    let close = format!("</{tag}>").repeat(100);
    format!("{open}{inside}{close}")
}

#[test]
fn the_scale_of_100_nested_font_sizes_stays_in_the_limits_of_the_page() {
    let cell = |inside: String| format!("<table><tr><td>{inside}</td></tr></table>");
    for (name, html, expected) in [
        (
            "small runs",
            format!("<p>{}</p>", nested("span", "50%", "tiny")),
            vec![MIN_FONT_SCALE],
        ),
        (
            "large runs of a cell",
            cell(nested("span", "250%", "a<br/>b")),
            vec![MAX_FONT_SCALE; 2],
        ),
    ] {
        let built = built(&html);
        let scales: Vec<f32> = texts_and_cells(&built.blocks)
            .into_iter()
            .flat_map(runs)
            .map(|run| run.style.scale)
            .collect();
        assert_eq!(scales, expected, "{name}");
    }
    let built = built(&nested("div", "250%", "<p>big</p>"));
    let scales: Vec<f32> = texts_and_cells(&built.blocks)
        .iter()
        .map(|block| block.scale)
        .collect();
    assert_eq!(scales, [MAX_FONT_SCALE], "a large block");
}
