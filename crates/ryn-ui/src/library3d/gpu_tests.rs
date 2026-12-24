use super::*;

#[test]
fn one_frame_that_does_not_encode_does_not_end_the_visit() {
    let mut gpu = Gpu::default();
    gpu.frame_failed("the drawable went away".into());
    assert_eq!(gpu.error, None);
    assert!(gpu.retries_frame());
}

#[test]
fn frames_that_fail_in_a_row_give_the_error_of_the_renderer() {
    let mut gpu = Gpu::default();
    for _ in 1..state::FAILED_FRAMES {
        gpu.frame_failed("no target".into());
    }
    assert_eq!(gpu.error, None);
    gpu.frame_failed("no target".into());
    assert_eq!(gpu.error.as_deref(), Some("no target"));
}

#[cfg(not(target_os = "macos"))]
#[test]
fn frames_that_the_gpu_refuses_at_the_submission_give_the_error_of_the_renderer() {
    let mut gpu = Gpu::default();
    for _ in 0..state::FAILED_FRAMES {
        gpu.frame_submitted(Err(ryn_render3d::Error("no memory".into())));
    }
    assert_eq!(gpu.error.as_deref(), Some("no memory"));
}
