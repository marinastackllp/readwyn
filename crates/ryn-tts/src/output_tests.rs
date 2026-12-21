use super::*;

#[test]
fn clips_play_in_order_and_report_their_place() {
    let out = Manual::new(10);
    out.push(1, vec![0.1; 5]);
    out.push(2, vec![0.2; 3]);
    out.push(3, Vec::new());
    assert_eq!(out.queued(), [1, 2]);
    out.advance(4);
    assert_eq!(
        out.playing(),
        Some(Playing {
            id: 1,
            played: 4,
            len: 5
        })
    );
    out.advance(2);
    assert_eq!(out.playing().map(|p| (p.id, p.played)), Some((2, 1)));
    out.advance(10);
    assert_eq!(out.playing(), None);
}

#[test]
fn a_paused_queue_does_not_move() {
    let out = Manual::new(10);
    out.push(1, vec![0.1; 5]);
    out.set_paused(true);
    out.advance(3);
    assert_eq!(out.playing().map(|p| p.played), Some(0));
    out.set_paused(false);
    out.advance(3);
    assert_eq!(out.playing().map(|p| p.played), Some(3));
    out.clear();
    assert!(out.queued().is_empty());
}

#[test]
fn a_device_frame_gets_the_sample_on_every_channel() {
    let mut queue = Queue::default();
    queue.clips.push_back((7, vec![0.5, -0.5], 0));
    let mut data = [9.0f32; 6];
    queue.fill(&mut data, 2);
    assert_eq!(data, [0.5, 0.5, -0.5, -0.5, 0.0, 0.0]);
    assert!(queue.playing().is_none());
}

#[test]
fn the_clock_plays_in_real_time() {
    let clock = Clock::new();
    clock.push(1, vec![0.0; CLOCK_RATE as usize]);
    std::thread::sleep(Duration::from_millis(200));
    let played = clock.playing().map(|p| p.played).unwrap_or(0);
    assert!(
        (2_400..12_000).contains(&played),
        "{played} samples after 0.2 s"
    );
}
