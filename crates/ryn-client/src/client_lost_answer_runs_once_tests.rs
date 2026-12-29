use super::*;

#[test]
fn only_a_call_that_did_not_run_in_the_other_process_runs_again() {
    let network = |message: &str| ApiError::new(ErrorKind::Network, message);
    let lost = ryn_api::fault::Fault::NetworkLost.error();
    let closed = ryn_core::libraries_closed;
    // In another language, only the mark tells the error.
    let closed_in_german =
        network("Die Bibliotheken ziehen um.").marked(ErrorMark::LibrariesClosed);
    for (case, result, stopped, again) in [
        ("a lost answer", Err(lost.clone()), true, false),
        (
            "a lost answer of a process that runs",
            Err(lost),
            false,
            false,
        ),
        ("no process", Err(network("no answer")), true, true),
        ("not run", Err(ryn_core::call_not_run()), true, true),
        ("cut", Err(closed()), true, false),
        ("cut before the stop", Err(closed()), false, true),
        ("cut, in German", Err(closed_in_german), true, false),
        ("a result", Ok(()), true, false),
        ("a refusal", Err(ApiError::invalid("no")), true, false),
    ] {
        assert_eq!(runs_again(&result, stopped), again, "{case}: {result:?}");
    }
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
