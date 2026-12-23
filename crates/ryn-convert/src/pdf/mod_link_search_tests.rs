use super::*;
use ryn_formats::pdf::FontFace;
use std::sync::Arc;
use std::time::Duration;

fn piece(x0: f64, x1: f64, baseline: f64, size: f64) -> Piece {
    Piece {
        text: "a".into(),
        x0,
        x1,
        size,
        baseline,
        face: Arc::new(FontFace::default()),
        script: Script::Normal,
        space_before: false,
        starts: vec![x0 as f32],
        links: Vec::new(),
    }
}

/// The link of a piece of one letter.
fn linked(piece: &Piece) -> Option<usize> {
    piece.links.first().map(|(_, link)| *link)
}

fn line(pieces: Vec<Piece>) -> Line {
    Line {
        page: 0,
        x0: 0.0,
        x1: 600.0,
        baseline: pieces.first().map_or(0.0, |p| p.baseline),
        size: 10.0,
        pieces,
        column: 0,
        column_x0: 0.0,
        column_x1: 600.0,
    }
}

fn link(x0: f64, y0: f64, x1: f64, y1: f64) -> PageLink {
    PageLink {
        x0,
        y0,
        x1,
        y1,
        target: LinkTarget::Uri("https://example.com/".into()),
    }
}

/// The reference of the test: a test of every link of the page, in order.
fn every_link(lines: &[Line], links: &[PageLink], first: usize) -> Vec<Option<usize>> {
    lines
        .iter()
        .flat_map(|l| l.pieces.iter())
        .map(|piece| {
            let (cx, cy) = (
                (piece.x0 + piece.x1) / 2.0,
                piece.baseline - piece.size * 0.3,
            );
            links
                .iter()
                .position(|l| {
                    cx >= l.x0 - 1.0 && cx <= l.x1 + 1.0 && cy >= l.y0 - 2.0 && cy <= l.y1 + 2.0
                })
                .map(|k| first + k)
        })
        .collect()
}

/// A small generator of numbers, so that the test is the same in each run.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self, below: f64) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64 * below
    }
}

#[test]
fn each_piece_gets_the_first_link_that_covers_it() {
    let mut n = Numbers(7);
    let mut lines = Vec::new();
    for row in 0..60 {
        let baseline = 20.0 + 12.0 * f64::from(row);
        let pieces = (0..12)
            .map(|_| {
                let x0 = n.next(560.0);
                piece(x0, x0 + 4.0 + n.next(40.0), baseline + n.next(3.0), 10.0)
            })
            .collect();
        lines.push(line(pieces));
    }
    // A piece without a number for its height is in no link.
    lines.push(line(vec![piece(10.0, 20.0, f64::NAN, 10.0)]));
    // Links that overlap, of many sizes, one over the whole page, and one with an edge
    // that is not a number.
    let mut links: Vec<PageLink> = (0..300)
        .map(|_| {
            let (x0, y0) = (n.next(600.0), n.next(760.0));
            link(x0, y0, x0 + n.next(80.0), y0 + n.next(30.0))
        })
        .collect();
    links.insert(150, link(0.0, 0.0, 600.0, 800.0));
    links.insert(20, link(f64::NAN, 100.0, 200.0, 140.0));
    let expected = every_link(&lines, &links, 40);
    assert!(expected.iter().flatten().count() > 100, "{expected:?}");
    assert!(link_pieces(&mut lines, &links, 40));
    let found: Vec<Option<usize>> = lines
        .iter()
        .flat_map(|l| l.pieces.iter())
        .map(linked)
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn a_link_in_a_text_without_spaces_covers_only_its_characters() {
    let mut text = piece(10.0, 60.0, 100.0, 10.0);
    text.text = "\u{898B}\u{3088}\u{7B2C}\u{4E00}\u{7AE0}".into();
    text.starts = vec![10.0, 20.0, 30.0, 40.0, 50.0];
    let mut lines = vec![line(vec![text])];
    assert!(link_pieces(&mut lines, &[link(29.0, 90.0, 61.0, 101.0)], 0));
    assert_eq!(lines[0].pieces[0].links, [(6..15, 0)]);
}

#[test]
fn a_page_without_links_keeps_its_pieces() {
    let mut lines = vec![line(vec![piece(10.0, 20.0, 100.0, 10.0)])];
    assert!(link_pieces(&mut lines, &[], 0));
    assert_eq!(linked(&lines[0].pieces[0]), None);
}

/// 200,000 one-letter pieces on one baseline and 200,000 links at the same height that
/// cover none of them. A test of every link for each piece makes 4e10 tests. The search
/// stops at `MAX_LINK_CHECKS`, and the pieces after it get no link.
#[test]
fn many_pieces_and_many_links_at_one_height_stay_bounded() {
    const COUNT: usize = 200_000;
    let mut lines = vec![line(
        (0..COUNT)
            .map(|k| {
                let x0 = (k % 1_000) as f64 * 0.5;
                piece(x0, x0 + 0.4, 100.0, 10.0)
            })
            .collect(),
    )];
    let links: Vec<PageLink> = (0..COUNT)
        .map(|_| link(900.0, 90.0, 950.0, 110.0))
        .collect();
    // The CPU time (`ryn_test_rules::cpu`): the work took 1.7 s under nextest on
    // 2026-12-18, so the budget is about ten times that.
    let (complete, lines) = ryn_test_rules::cpu::within(
        Duration::from_secs(20),
        "a link search of 200,000 pieces and 200,000 links",
        move || (link_pieces(&mut lines, &links, 0), lines),
    );
    assert!(!complete, "the page must go over the limit");
    assert!(lines[0].pieces.iter().all(|p| linked(p).is_none()));
}

/// Many links at one height, and the first of them covers every piece: each piece
/// stops at its first test, so the page stays under the limit.
#[test]
fn a_link_over_every_piece_ends_the_search_of_each_piece() {
    const COUNT: usize = 100_000;
    let mut lines = vec![line(
        (0..COUNT)
            .map(|k| {
                let x0 = (k % 1_000) as f64 * 0.5;
                piece(x0, x0 + 0.4, 100.0, 10.0)
            })
            .collect(),
    )];
    let mut links = vec![link(0.0, 0.0, 600.0, 800.0)];
    links.extend((0..COUNT).map(|_| link(0.0, 0.0, 600.0, 800.0)));
    assert!(link_pieces(&mut lines, &links, 3));
    assert!(lines[0].pieces.iter().all(|p| linked(p) == Some(3)));
}
