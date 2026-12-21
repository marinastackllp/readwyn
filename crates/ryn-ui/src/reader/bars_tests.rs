use super::*;

#[test]
fn the_top_bar_drops_its_labels_then_the_chapter_title() {
    let wide = BarLayout {
        labels: true,
        chapter_title: true,
    };
    let middle = BarLayout {
        labels: false,
        chapter_title: true,
    };
    let narrow = BarLayout {
        labels: false,
        chapter_title: false,
    };
    assert_eq!(bar_layout(1280.0), wide);
    assert_eq!(bar_layout(1000.0), wide);
    assert_eq!(bar_layout(999.0), middle);
    assert_eq!(bar_layout(720.0), middle);
    assert_eq!(bar_layout(719.0), narrow);
    assert_eq!(bar_layout(640.0), narrow);
}
