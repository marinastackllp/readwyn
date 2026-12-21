use super::*;

#[test]
fn take_returns_the_sum_since_the_last_take() {
    let mut pointer = Pointer::default();
    pointer.push(3.0, -1.0);
    pointer.push(0.5, 2.0);
    assert_eq!(pointer.take(), (3.5, 1.0));
    assert_eq!(pointer.take(), (0.0, 0.0));
}

#[test]
fn the_sink_of_gpui_adds_points_with_y_down() {
    let mut pointer = Pointer::default();
    let mut sink = pointer.sink();
    sink(gpui::point(4.0, 2.5));
    sink(gpui::point(-1.0, 0.5));
    assert_eq!(pointer.take(), (3.0, 3.0));
}

#[test]
fn a_lock_drops_the_movement_from_before() {
    let mut pointer = Pointer::default();
    pointer.push(10.0, 10.0);
    pointer.lock();
    assert!(pointer.is_locked());
    assert_eq!(pointer.take(), (0.0, 0.0));
    let mut sink = pointer.sink();
    sink(gpui::point(1.0, 0.0));
    pointer.unlock();
    assert!(!pointer.is_locked());
    // A movement of the lock that came before the unlock still counts.
    assert_eq!(pointer.take(), (1.0, 0.0));
}

/// The wakes in the queue now.
fn wakes_in(wakes: &mut futures::channel::mpsc::UnboundedReceiver<()>) -> usize {
    let mut n = 0;
    while let Ok(()) = wakes.try_recv() {
        n += 1;
    }
    n
}

/// A view where nothing moves draws no frame: the first movement since the last frame
/// wakes it, once, and a lock keeps the wake.
#[test]
fn the_first_movement_since_a_frame_wakes_the_view() {
    let mut pointer = Pointer::default();
    let mut wakes = pointer.wake_on_move();
    assert_eq!(wakes_in(&mut wakes), 0);
    pointer.push(1.0, 0.0);
    pointer.push(2.0, 0.0);
    assert_eq!(wakes_in(&mut wakes), 1);
    pointer.take();
    pointer.push(0.0, 0.0);
    assert_eq!(wakes_in(&mut wakes), 0, "no movement, no wake");
    pointer.lock();
    let mut sink = pointer.sink();
    sink(gpui::point(0.0, 1.0));
    assert_eq!(wakes_in(&mut wakes), 1);
}
