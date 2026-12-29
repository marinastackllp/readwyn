use crate::pdf::flow::{self, FlowImage, Kind};
use crate::pdf::layout::Line;

#[test]
fn sec_image_placement_is_linear_in_pages_and_images() {
    let input = |size: usize| {
        let pages: Vec<Vec<Line>> = (0..size).map(|_| Vec::new()).collect();
        let images: Vec<FlowImage> = (0..size)
            .map(|k| FlowImage {
                index: 0,
                page: 0,
                x0: 0.0,
                y0: (k % 700) as f64,
                x1: 1.0,
                y1: (k % 700) as f64 + 1.0,
            })
            .collect();
        (pages, images)
    };
    ryn_test_rules::cpu::assert_linear(
        "the flow of empty pages and placed images",
        3_000,
        input,
        |(pages, images)| {
            let blocks = flow::blocks(pages, &images, &[], 10.0);
            let placed = blocks.iter().filter(|b| matches!(b.kind, Kind::Image(_)));
            assert_eq!(
                placed.count(),
                images.len(),
                "each placed image has a block"
            );
        },
    );
}
