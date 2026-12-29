use super::*;

#[test]
fn text_covers_its_rectangle_and_nothing_else() {
    let Some(tree) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let fonts = SpineFonts::from_dir(&tree.join("crates/ryn-ui/assets/fonts"));
    let runs = [TextRun {
        text: "Science fiction".into(),
        rect: [10.0, 10.0, 190.0, 50.0],
        size: 20.0,
        align: 0.5,
        sans: false,
        tracking: 0.0,
    }];
    let img = draw_text(&fonts, &runs, 200, 100);
    let shown = |x: usize, y: usize| img[y * 200 + x] as u32;
    let inside: u32 = (10..50)
        .flat_map(|y| (10..190).map(move |x| (x, y)))
        .map(|(x, y)| shown(x, y))
        .sum();
    assert!(inside > 50_000, "{inside}");
    let outside: Vec<_> = (0..100)
        .flat_map(|y| (0..200).map(move |x| (x, y)))
        .filter(|&(x, y)| !((9..191).contains(&x) && (9..51).contains(&y)))
        .filter(|&(x, y)| shown(x, y) > 0)
        .collect();
    assert!(outside.is_empty(), "ink at {:?}", &outside[..1]);
}
