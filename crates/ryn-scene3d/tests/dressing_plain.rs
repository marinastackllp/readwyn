//! The dressing without the models (plain materials), as the app shows a library before the
//! download of its materials (`docs/library/3d.md`, "Materials and models"): a thing of a model
//! is drawn as a design of the builder and takes its turn and size from the count of that
//! design. A test binary of its own: the choice of the assets holds for the whole process.

#[path = "support/dressing.rs"]
mod support;

#[test]
fn without_the_models_no_room_shows_the_same_thing_twice_with_the_same_turn_and_size() {
    ryn_scene3d::assets::use_folder(None);
    support::assert_no_thing_twice();
}
