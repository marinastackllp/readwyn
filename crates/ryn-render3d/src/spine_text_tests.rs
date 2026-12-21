use super::*;

#[test]
fn text_covers_its_rectangle_and_nothing_else() {
    let runs = [TextRun {
        text: "Science fiction".into(),
        rect: [10.0, 10.0, 190.0, 50.0],
        size: 20.0,
        align: 0.5,
        sans: false,
        tracking: 0.0,
    }];
    let img = draw_text(&SpineFonts::default(), &runs, 200, 100);
    let inside: u32 = (10..50)
        .flat_map(|y| (10..190).map(move |x| (x, y)))
        .map(|(x, y)| img[y * 200 + x] as u32)
        .sum();
    let outside: u32 = (60..100)
        .flat_map(|y| (0..200).map(move |x| (x, y)))
        .map(|(x, y)| img[y * 200 + x] as u32)
        .sum();
    assert!(inside > 50_000, "{inside}");
    assert_eq!(outside, 0);
}
