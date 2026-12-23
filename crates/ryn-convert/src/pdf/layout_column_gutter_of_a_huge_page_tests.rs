// An abort ends the whole test binary, so the test runs the layout in a child process
// (this test binary again, filtered to this test) and checks the exit status of the
// child.

use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_formats::pdf::{FontFace, PageContent, TextSpan};

use crate::pdf::layout;

const CHILD: &str = "RYN_COLUMN_GUTTER_OF_A_HUGE_PAGE_CHILD";
const NAME: &str = "sec_column_gutter_of_a_huge_page_does_not_abort";

fn span(text: &str, x0: f64, x1: f64, baseline: f64, size: f64) -> TextSpan {
    TextSpan {
        text: text.into(),
        x0,
        x1,
        baseline,
        size,
        face: Arc::new(FontFace::default()),
        invisible: false,
        starts: Vec::new(),
        rotation: 0,
    }
}

/// The page: `/MediaBox [0 0 1000000000000000 800]`, eight one-word
/// lines at the left edge, and one word near the right edge.
fn huge_page() -> PageContent {
    let mut spans: Vec<TextSpan> = (0..8)
        .map(|i| span("a", 10.0, 16.0, 100.0 + 20.0 * f64::from(i), 12.0))
        .collect();
    spans.push(span(
        "b",
        999_999_999_999_000.0,
        999_999_999_999_006.0,
        300.0,
        12.0,
    ));
    PageContent {
        width: 1e15,
        height: 800.0,
        spans,
        ..PageContent::default()
    }
}

#[test]
fn sec_column_gutter_of_a_huge_page_does_not_abort() {
    if std::env::var_os(CHILD).is_some() {
        // The child: lay out the page. A histogram of one bin for each point aborts here.
        let lines = layout::page_lines(&huge_page(), 0);
        assert!(
            lines.iter().any(|l| l.text().contains('a')),
            "{:?}",
            lines.iter().map(layout::Line::text).collect::<Vec<_>>()
        );
        return;
    }
    let exe = std::env::current_exe().expect("the path of the test binary");
    let mut child = Command::new(exe)
        .args([NAME, "--test-threads=1", "--nocapture"])
        .env(CHILD, "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the child test process");
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("wait for the child") {
            break status;
        }
        if start.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the layout of a page 10^15 points wide did not end within 60 s");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let output = child
        .wait_with_output()
        .expect("read the output of the child");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        status.success(),
        "the layout of a page 10^15 points wide ended the process ({status:?}); \
         a crafted MediaBox must not abort the app.\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains("1 passed"),
        "the child did not run the test.\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
}
