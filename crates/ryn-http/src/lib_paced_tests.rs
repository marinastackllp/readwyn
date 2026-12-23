use std::sync::Arc;
use std::time::Duration;

use super::{FakeHttp, FakePaceClock, HttpClient, Pace, Paced, Request};

const INTERVAL: Duration = Duration::from_millis(150);

fn paced(http: Arc<FakeHttp>, clock: &Arc<FakePaceClock>) -> Paced {
    Paced {
        inner: http,
        pace: Pace::with_clock(INTERVAL, clock.clone()),
    }
}

#[test]
fn paced_requests_wait_for_the_interval_between_them() {
    let http = Arc::new(FakeHttp::new());
    let clock = Arc::new(FakePaceClock::default());
    let paced = paced(http.clone(), &clock);
    for _ in 0..3 {
        paced
            .send(&Request::get("https://www.goodreads.com/api/auth_user"))
            .unwrap();
    }
    assert_eq!(clock.waits(), [INTERVAL, INTERVAL]);
    assert_eq!(http.requests().len(), 3);
}

#[test]
fn a_pace_waits_only_for_the_rest_of_the_interval() {
    let http = Arc::new(FakeHttp::new());
    let clock = Arc::new(FakePaceClock::default());
    let paced = paced(http, &clock);
    paced.send(&Request::get("https://example.com/a")).unwrap();
    clock.advance(Duration::from_millis(100));
    paced.send(&Request::get("https://example.com/b")).unwrap();
    clock.advance(Duration::from_millis(200));
    paced.send(&Request::get("https://example.com/c")).unwrap();
    assert_eq!(clock.waits(), [Duration::from_millis(50)]);
}

#[test]
fn the_system_clock_waits_for_the_interval() {
    let pace = Pace::new(Duration::from_millis(20));
    let start = std::time::Instant::now();
    pace.wait();
    pace.wait();
    assert!(start.elapsed() >= Duration::from_millis(20));
}
