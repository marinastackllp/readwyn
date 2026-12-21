use super::*;

/// One frame that does not encode is skipped: the view draws the next frame again, and the
/// visit goes on (`docs/library/3d.md`, "When the 3D library cannot open").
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
