use super::*;

#[test]
fn a_call_whose_answer_was_lost_does_not_run_again() {
    let lost: ApiResult<()> = Err(ryn_api::fault::Fault::NetworkLost.error());
    assert!(!runs_again(&lost, true));
    assert!(!runs_again(&lost, false));
}

#[test]
fn a_call_that_did_not_reach_the_stopped_process_runs_again() {
    let unreachable: ApiResult<()> = Err(ApiError::new(
        ErrorKind::Network,
        "the background server does not answer",
    ));
    assert!(runs_again(&unreachable, true));
}

#[test]
fn only_a_call_that_did_not_run_in_the_other_process_runs_again() {
    let refused: ApiResult<()> = Err(ryn_core::call_not_run());
    assert!(runs_again(&refused, true));
    let cut: ApiResult<()> = Err(ryn_core::libraries_closed());
    assert!(!runs_again(&cut, true));
    assert!(runs_again(&cut, false));
    let in_another_language: ApiResult<()> = Err(ApiError::new(
        ErrorKind::Network,
        "Die Bibliotheken ziehen um.",
    )
    .marked(ErrorMark::LibrariesClosed));
    assert!(!runs_again(&in_another_language, true));
}

#[test]
fn a_call_that_worked_or_failed_otherwise_does_not_run_again() {
    assert!(!runs_again(&Ok(()), true));
    let refused: ApiResult<()> = Err(ApiError::invalid("no"));
    assert!(!runs_again(&refused, true));
}

#[test]
fn a_lost_answer_on_this_mac_is_no_change_for_the_queue() {
    let lost: ApiResult<()> = Err(ryn_api::fault::Fault::NetworkLost.error());
    assert!(!goes_to_queue(false, &lost));
    assert!(goes_to_queue(true, &lost));
    assert!(!goes_to_queue(true, &Ok(())));
    let refused: ApiResult<()> = Err(ApiError::invalid("no"));
    assert!(!goes_to_queue(true, &refused));
}
