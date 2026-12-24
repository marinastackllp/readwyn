use super::*;

#[test]
fn every_plate_gets_its_own_rectangle() {
    let plates: Vec<Plate> = (0..50)
        .map(|i| Plate {
            width: 0.1 + i as f32 * 0.02,
            height: 0.05 + (i % 5) as f32 * 0.04,
            runs: vec![run("Fiction", [0.0, 0.0, 0.1, 0.05], 0.02, 0.5, true)],
        })
        .collect();
    let a = atlas(&plates);
    for i in 0..a.rects.len() {
        for j in i + 1..a.rects.len() {
            let (p, q) = (a.rects[i], a.rects[j]);
            let apart = p[2] <= q[0] || q[2] <= p[0] || p[3] <= q[1] || q[3] <= p[1];
            assert!(apart, "{i} and {j} overlap");
        }
    }
}

#[test]
fn the_plates_take_the_fonts_of_the_newest_visit() {
    let plates = [Plate {
        width: 0.1,
        height: 0.05,
        runs: vec![run("Fiction", [0.0, 0.0, 0.1, 0.05], 0.02, 0.5, true)],
    }];
    let app = fonts();
    set_fonts(SpineFonts::default());
    let before = atlas(&plates).texture.rgba;
    set_fonts(app);
    assert!(atlas(&plates).texture.rgba != before, "the old fonts");
}
