use super::sm_app_service_status::{NOT_FOUND, NOT_REGISTERED, REQUIRES_APPROVAL};
use super::*;

const ENABLED: isize = 1;

#[test]
fn a_server_that_the_user_turned_off_in_login_items_asks_for_the_approval() {
    for ok in [false, true] {
        for before in [NOT_REGISTERED, REQUIRES_APPROVAL, NOT_FOUND] {
            assert_eq!(
                app_service_end(true, ok, before, REQUIRES_APPROVAL),
                AppServiceEnd::NeedsApproval,
                "ok {ok}, status {before} before"
            );
        }
    }
}

#[test]
fn a_server_that_macos_does_not_start_or_stop_gives_its_error() {
    assert_eq!(
        app_service_end(true, false, NOT_REGISTERED, NOT_REGISTERED),
        AppServiceEnd::NotStarted
    );
    for before in [ENABLED, REQUIRES_APPROVAL] {
        assert_eq!(
            app_service_end(false, false, before, before),
            AppServiceEnd::NotStopped
        );
    }
    for before in [NOT_REGISTERED, NOT_FOUND] {
        assert_eq!(
            app_service_end(false, false, before, before),
            AppServiceEnd::Done
        );
    }
    assert_eq!(
        app_service_end(true, true, NOT_FOUND, ENABLED),
        AppServiceEnd::Done
    );
}
