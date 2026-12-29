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
    let rects = atlas(&plates).rects();
    assert_eq!(rects.len(), plates.len());
    for i in 0..rects.len() {
        for j in i + 1..rects.len() {
            let (p, q) = (rects[i], rects[j]);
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
    let before = atlas(&plates).draw(&plates).rgba;
    set_fonts(app);
    assert!(
        atlas(&plates).draw(&plates).rgba != before,
        "the plates keep the old fonts"
    );
}
