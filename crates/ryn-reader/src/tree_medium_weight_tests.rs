use crate::test_tree::{built, runs, texts};

#[test]
fn a_heading_of_weight_500_is_medium_and_not_bold() {
    let built = built(
        "<html><head><style>h2 { font-weight: 500 }</style></head><body>\
         <h2>Chapter XX</h2><p>Plain <span style=\"font-weight: 500\">medium</span> \
         <b>bold</b></p></body></html>",
    );
    let weights: Vec<(&str, bool, bool)> = texts(&built.blocks)
        .into_iter()
        .flat_map(runs)
        .filter(|run| !run.text.trim().is_empty())
        .map(|run| (run.text.trim(), run.style.bold, run.style.medium))
        .collect();
    assert_eq!(
        weights,
        [
            ("Chapter XX", false, true),
            ("Plain", false, false),
            ("medium", false, true),
            ("bold", true, false),
        ]
    );
}
