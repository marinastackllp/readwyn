use super::*;
use serde_json::json;

fn run(score: i64, lcp: f64) -> Run {
    Run {
        score,
        lcp,
        cls: 0.0,
        tbt: 0.0,
        fcp: 0.9,
        kb: 120.0,
        lcp_element: String::new(),
    }
}

#[test]
fn the_median_run_is_kept_and_misses_fail() {
    let (kept, runs) = median(vec![run(99, 1.0), run(93, 2.0), run(99, 1.4)]);
    assert_eq!(kept, run(99, 1.4));
    assert_eq!(
        runs.iter().map(|r| r.score).collect::<Vec<_>>(),
        [93, 99, 99]
    );
    assert!(!bad(&kept));
    assert!(bad(&run(94, 1.0)));
    assert!(bad(&run(100, 2.6)));
    assert!(bad(&Run {
        cls: 0.11,
        ..run(100, 1.0)
    }));
}

#[test]
fn a_report_gives_its_measurements_and_line() {
    let report = json!({
        "categories": {"performance": {"score": 0.97}},
        "audits": {
            "largest-contentful-paint": {"numericValue": 1834.0},
            "cumulative-layout-shift": {"numericValue": 0.0123},
            "total-blocking-time": {"numericValue": 12.4},
            "first-contentful-paint": {"numericValue": 912.0},
            "total-byte-weight": {"numericValue": 204800.0},
            "largest-contentful-paint-element": {"details": {"items": [
                {"items": [{"node": {"snippet": "<h1 class=\"hero\">"}}]}
            ]}}
        }
    });
    let r = read(&report).unwrap();
    assert_eq!(r.score, 97);
    assert_eq!(
        line("/", "mobile", &r, std::slice::from_ref(&r)),
        "ok   /            mobile  score  97  LCP 1.83 s  CLS 0.012  TBT 12 ms  FCP 0.91 s  200 KB  (scores 97)  <h1 class=\"hero\">"
    );
    assert_eq!(file_name("/"), "index");
    assert_eq!(
        file_name("/blog/import-calibre-library/"),
        "blog-import-calibre-library"
    );
}
