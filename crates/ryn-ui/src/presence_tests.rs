use super::*;

#[test]
fn a_timer_runs_at_once_while_the_app_shows() {
    let mut presence = Presence::default();
    assert!(presence.is_shown());
    assert!(presence.wait().is_none());
}

#[test]
fn a_timer_waits_while_the_app_is_hidden_and_runs_when_it_shows() {
    let mut presence = Presence::default();
    presence.set_shown(false);
    assert!(!presence.is_shown());
    let mut first = presence.wait().expect("the timer waits");
    let mut second = presence.wait().expect("each timer waits");
    assert_eq!(first.try_recv(), Ok(None));
    // A second change to hidden wakes nothing.
    presence.set_shown(false);
    assert_eq!(first.try_recv(), Ok(None));
    presence.set_shown(true);
    assert_eq!(first.try_recv(), Ok(Some(())));
    assert_eq!(second.try_recv(), Ok(Some(())));
    assert!(presence.wait().is_none());
}
