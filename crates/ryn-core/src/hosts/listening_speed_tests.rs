use ryn_api::{ListenControl, ListenTurn};

use crate::config::{Paths, Settings};
use crate::test_support::core;

#[test]
fn a_chosen_speed_is_stored_at_once_within_what_the_reader_can_speak() {
    let home = tempfile::tempdir().unwrap();
    let core = core(home.path());
    for (chosen, stored) in [(1.5, 1.5), (9.0, 3.0)] {
        core.listening
            .control_listening(&core, ListenTurn::begin(), &ListenControl::Speed(chosen))
            .unwrap();
        assert_eq!(
            Settings::load(&Paths::for_home(home.path())).listen_speed,
            Some(stored),
            "the chosen speed {chosen}"
        );
    }
}
