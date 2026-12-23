use super::*;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn sec_script_attachment_is_not_quadratic_in_fragments() {
    const SPANS: usize = 150_000;
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let face = Arc::new(FontFace::default());
        // One letter on each baseline, 20 pt apart: every span is a fragment of its own.
        let spans: Vec<TextSpan> = (0..SPANS)
            .map(|k| TextSpan {
                text: "a".into(),
                x0: 50.0,
                x1: 56.0,
                baseline: 20.0 * (k as f64 + 1.0),
                size: 10.0,
                face: face.clone(),
                invisible: false,
                starts: Vec::new(),
                rotation: 0,
            })
            .collect();
        let refs: Vec<&TextSpan> = spans.iter().collect();
        let parts = fragments(&refs);
        let count = parts.len();
        let attached = attach_scripts(parts, &mut 0usize);
        let _ = tx.send((count, attached.len()));
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok((count, attached)) => {
            assert_eq!(count, SPANS, "each span must be a fragment of its own");
            // No fragment sits beside a larger line, so nothing is attached.
            assert_eq!(attached, SPANS);
        }
        Err(_) => panic!(
            "attach_scripts did not finish in 10 s for {SPANS} one-letter fragments: \
             the work is quadratic in the number of fragments"
        ),
    }
}
