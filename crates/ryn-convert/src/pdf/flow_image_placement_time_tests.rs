use std::time::Duration;

use crate::pdf::flow::{self, FlowImage, Kind};
use crate::pdf::layout::Line;

#[test]
fn sec_image_placement_is_linear_in_pages_and_images() {
    const PAGES: usize = 50_000;
    const IMAGES: usize = 500_000;
    // The CPU time (`ryn_test_rules::cpu`): the work took 0.68 s under nextest on
    // 2026-12-18, so the budget is about ten times that.
    // A placement that scans every image for every page takes many times
    // the budget.
    let image_blocks = ryn_test_rules::cpu::within(
        Duration::from_secs(7),
        &format!("flow::blocks of {PAGES} empty pages and {IMAGES} placed images"),
        move || {
            let pages: Vec<Vec<Line>> = (0..PAGES).map(|_| Vec::new()).collect();
            // The same image, drawn again and again on the first page.
            let images: Vec<FlowImage> = (0..IMAGES)
                .map(|k| FlowImage {
                    index: 0,
                    page: 0,
                    x0: 0.0,
                    y0: (k % 700) as f64,
                    x1: 1.0,
                    y1: (k % 700) as f64 + 1.0,
                })
                .collect();
            let markers: Vec<Vec<String>> = Vec::new();
            let blocks = flow::blocks(pages, &images, &markers, 10.0);
            blocks
                .iter()
                .filter(|b| matches!(b.kind, Kind::Image(_)))
                .count()
        },
    );
    assert_eq!(
        image_blocks, IMAGES,
        "each placed image gives one image block before the duplicates are removed"
    );
}
