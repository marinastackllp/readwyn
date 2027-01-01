use super::*;
use ryn_api::{Accessibility, Appearance, Library3dSettings};

#[test]
fn a_field_inside_a_field_has_its_own_path() {
    let appearance = Appearance {
        accessibility: Accessibility {
            sound_cues: true,
            ..Accessibility::default()
        },
        ..Appearance::default()
    };
    let (before, now) = (
        stored_fields(&Appearance::default()),
        stored_fields(&appearance),
    );
    let changed: Vec<&String> = now
        .keys()
        .filter(|f| before.get(*f) != now.get(*f))
        .collect();
    assert_eq!(changed, [".accessibility.sound_cues"]);
}

#[test]
fn a_field_that_the_store_leaves_out_is_not_in_the_map() {
    let fields = stored_fields(&Library3dSettings::default());
    assert!(fields.contains_key(".look_speed"));
    assert!(!fields.contains_key(".materials"));
}
