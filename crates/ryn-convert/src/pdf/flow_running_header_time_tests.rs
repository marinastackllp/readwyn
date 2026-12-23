// The test compares two documents of the same size and shape: one where every page
// has a different header text (each set holds one page), and one where every page has
// the same header text (each set holds every page). With a linear check, the two runs
// take about the same time.

use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use ryn_formats::pdf::FontFace;

use crate::pdf::flow::remove_furniture;
use crate::pdf::layout::{Line, Piece, Script};

const PAGES: usize = 60_000;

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

/// Letters only, without Roman numeral letters, so that the furniture key of each page
/// differs and keeps every word.
fn letters(mut n: usize) -> String {
    const ALPHABET: &[u8] = b"abefghjknopqrstu";
    let mut out = String::new();
    for _ in 0..5 {
        out.push(ALPHABET[n % ALPHABET.len()] as char);
        n /= ALPHABET.len();
    }
    out
}

/// Four short lines on each page, at the baselines 50, 70, 650, and 670.
fn pages(same_header: bool) -> Vec<Vec<Line>> {
    let face = Arc::new(FontFace::default());
    (0..PAGES)
        .map(|p| {
            let text = if same_header {
                "HEAD".to_owned()
            } else {
                format!("head {}", letters(p))
            };
            [50.0, 70.0, 650.0, 670.0]
                .iter()
                .map(|&b| line(&text, p, b, &face))
                .collect()
        })
        .collect()
}

fn timed(same_header: bool, budget: Duration) -> Option<Duration> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut pages = pages(same_header);
        let start = Instant::now();
        let _ = remove_furniture(&mut pages);
        let _ = tx.send(start.elapsed());
    });
    rx.recv_timeout(budget).ok()
}

#[test]
fn sec_running_header_check_is_linear_in_page_count() {
    let baseline = timed(false, Duration::from_secs(120))
        .expect("remove_furniture with a different header on each page did not finish in 120 s");
    let budget = baseline * 4 + Duration::from_secs(1);
    let repeated = timed(true, budget);
    assert!(
        repeated.is_some(),
        "remove_furniture with the same header on {PAGES} pages took more than {budget:?} \
         (4 x {baseline:?} + 1 s, the time with a different header on each page): the \
         repeated-header check walks the whole page set of the key for each candidate line"
    );
}
