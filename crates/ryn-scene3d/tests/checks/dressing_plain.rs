use crate::support_dressing as support;

#[test]
fn without_the_models_no_room_shows_the_same_thing_twice_with_the_same_turn_and_size() {
    ryn_test_rules::own_process!();
    ryn_scene3d::assets::use_folder(None);
    support::assert_no_thing_twice();
}
