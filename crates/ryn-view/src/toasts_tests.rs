use super::*;

#[test]
fn hold_gives_new_ids_in_order() {
    let mut held = HeldToasts::default();
    assert!(held.is_empty());
    let (first, out) = held.hold("Removed “Middlemarch”.".into());
    assert_eq!(out, None);
    let (second, out) = held.hold("Removed “Walden”.".into());
    assert_eq!(out, None);
    assert!(second > first);
    assert_eq!(held.ids(), vec![first, second]);
    let texts: Vec<&str> = held.toasts().iter().map(|t| t.text.as_str()).collect();
    assert_eq!(texts, ["Removed “Middlemarch”.", "Removed “Walden”."]);
    assert!(!held.is_empty());
}

#[test]
fn release_removes_only_its_toast() {
    let mut held = HeldToasts::default();
    let (first, _) = held.hold("one".into());
    let (second, _) = held.hold("two".into());
    let (third, _) = held.hold("three".into());
    assert!(held.release(second));
    assert_eq!(held.ids(), vec![first, third]);
    assert!(!held.release(second), "a toast goes once");
    assert_eq!(held.ids(), vec![first, third]);
}

#[test]
fn a_fourth_hold_pushes_out_the_oldest_and_keeps_three() {
    let mut held = HeldToasts::default();
    let (first, _) = held.hold("one".into());
    let (second, _) = held.hold("two".into());
    let (third, _) = held.hold("three".into());
    let (fourth, out) = held.hold("four".into());
    assert_eq!(out, Some(first));
    assert_eq!(held.ids(), vec![second, third, fourth]);
    assert_eq!(held.toasts().len(), MAX_HELD);
}

#[test]
fn a_released_id_is_never_given_again() {
    let mut held = HeldToasts::default();
    let (first, _) = held.hold("one".into());
    held.release(first);
    let (second, _) = held.hold("two".into());
    assert_ne!(first, second);
}
