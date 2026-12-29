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
    let started = Instant::now();
    let clock = Clock::new();
    clock.push(1, vec![0.0; 60 * CLOCK_RATE as usize]);
    loop {
        std::thread::sleep(Duration::from_millis(5));
        let earliest = started.elapsed().as_secs_f64();
        let played = clock.playing().expect("the clip of 60 s plays").played as f64;
        let latest = started.elapsed().as_secs_f64();
        let seconds = played / f64::from(CLOCK_RATE);
        assert!(seconds <= latest, "{seconds} s played in {latest} s");
        // The clock moves in steps, so it comes near the real time only after some of them.
        if seconds >= 0.1 && seconds > earliest * 0.75 {
            return;
        }
        assert!(latest < 30.0, "{seconds} s played in {latest} s");
    }
}

#[test]
fn an_output_that_works_is_kept_and_another_one_is_opened_again() {
    let kept = KeptOutput::opened_with(|| Arc::new(Manual::new(10)));
    let first = kept.get();
    assert!(Arc::ptr_eq(&first, &kept.get()));
    for state in [OutputState::Outdated, OutputState::Lost] {
        let old = Arc::new(Manual::new(10));
        old.set_state(state);
        kept.set(old.clone());
        let new = kept.get();
        assert!(!Arc::ptr_eq(&new, &(old as Arc<dyn Output>)), "{state:?}");
        assert!(Arc::ptr_eq(&new, &kept.get()));
    }
}

#[test]
fn the_silent_clock_in_place_of_a_missing_device_is_not_kept() {
    let kept = KeptOutput::opened_with(|| device_or_clock(Err("no device".to_owned())));
    let first = kept.get();
    assert!(!Arc::ptr_eq(&first, &kept.get()));
}

#[test]
fn an_error_of_the_stream_tells_if_it_still_plays() {
    use cpal::ErrorKind;
    for (error, state) in [
        (ErrorKind::Xrun, OutputState::Works),
        (ErrorKind::DeviceChanged, OutputState::Works),
        (ErrorKind::StreamInvalidated, OutputState::Outdated),
        (ErrorKind::DeviceNotAvailable, OutputState::Lost),
        (ErrorKind::HostUnavailable, OutputState::Lost),
        (ErrorKind::BackendError, OutputState::Lost),
    ] {
        assert_eq!(state_after(error), state, "{error:?}");
    }
}
