use std::sync::Arc;

use ryn_formats::pdf::FontFace;

use crate::pdf::flow::remove_furniture;
use crate::pdf::layout::{Line, Piece, Script};

fn line(text: &str, page: usize, baseline: f64, face: &Arc<FontFace>) -> Line {
    Line {
        page,
        x0: 50.0,
        x1: 350.0,
        baseline,
        size: 10.0,
        pieces: vec![Piece {
            text: text.to_owned(),
            x0: 50.0,
            x1: 350.0,
            size: 10.0,
            baseline,
            face: Arc::clone(face),
            script: Script::Normal,
            space_before: false,
            starts: Vec::new(),
            links: Vec::new(),
        }],
        column: 0,
        column_x0: 0.0,
        column_x1: 400.0,
    }
}

#[test]
fn sec_running_header_check_is_linear_in_page_count() {
    let face = Arc::new(FontFace::default());
    let pages = |size: usize| -> Vec<Vec<Line>> {
        let page = |p: usize| [50.0, 670.0].map(|b| line("HEAD", p, b, &face));
        (0..size).map(|p| page(p).to_vec()).collect()
    };
    ryn_test_rules::cpu::assert_linear(
        "the check of one header on each page",
        1_500,
        pages,
        |mut pages| remove_furniture(&mut pages),
    );
}
