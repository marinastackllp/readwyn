use super::*;

#[test]
fn a_frame_without_a_gpu_time_gives_the_adaptive_quality_nothing() {
    let times = Mutex::new(Vec::new());
    keep_gpu_time(&times, 0.0);
    keep_gpu_time(&times, 2.5);
    assert_eq!(*times.lock(), vec![2.5]);
}

#[test]
fn a_metering_that_is_no_number_keeps_the_last_result() {
    let log = Mutex::new(Some(1.0));
    keep_view_log(&log, f32::NAN);
    assert_eq!(*log.lock(), Some(1.0));
    keep_view_log(&log, 2.0);
    assert_eq!(*log.lock(), Some(2.0));
}

#[test]
fn a_pixel_buffer_has_pixels() {
    assert!(check_pixel_buffer(1, 1).is_ok());
    assert!(check_pixel_buffer(0, 1).is_err());
    assert!(check_pixel_buffer(1, 0).is_err());
}

#[test]
fn a_cut_is_a_large_turn_or_a_large_step() {
    let a = Camera {
        position: [0.0; 3],
        ..Camera::default()
    };
    let step = Camera {
        position: [0.0, 0.0, 0.5],
        ..a
    };
    let far = Camera {
        position: [0.0, 0.0, 1.5],
        ..a
    };
    let turn = Camera { yaw: 0.6, ..a };
    assert!(!is_cut(&a, &step));
    assert!(is_cut(&a, &far));
    assert!(is_cut(&a, &turn));
}
