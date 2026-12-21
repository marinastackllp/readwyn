use super::*;

fn at(text: &str, caret: usize) -> Snapshot {
    Snapshot {
        text: text.into(),
        selection: caret..caret,
    }
}

/// Types `letters` one by one at the end of `text`, as the keys do.
fn type_letters(history: &mut History, text: &mut String, letters: &str) {
    for letter in letters.chars() {
        let end = text.len();
        history.record(at(text, end), end..end, &letter.to_string());
        text.push(letter);
    }
}

#[test]
fn a_new_field_has_nothing_to_undo_or_redo() {
    let mut history = History::default();
    assert!(!history.can_undo());
    assert!(!history.can_redo());
    assert_eq!(history.undo(at("", 0)), None);
    assert_eq!(history.redo(at("", 0)), None);
}

#[test]
fn a_run_of_typing_is_one_step() {
    let mut history = History::default();
    let mut text = String::new();
    type_letters(&mut history, &mut text, "Middle");
    assert!(history.can_undo());
    assert_eq!(history.undo(at(&text, 6)), Some(at("", 0)));
    assert!(!history.can_undo());
    assert!(history.can_redo());
    assert_eq!(history.redo(at("", 0)), Some(at("Middle", 6)));
    assert!(!history.can_redo());
    assert!(history.can_undo());
}

#[test]
fn a_move_of_the_caret_ends_a_run_of_typing() {
    let mut history = History::default();
    let mut text = String::new();
    type_letters(&mut history, &mut text, "march");
    // The caret goes to the start, and "Middle" comes there.
    history.record(at(&text, 0), 0..0, "M");
    assert_eq!(history.undo(at("Mmarch", 1)), Some(at("march", 0)));
    assert_eq!(history.undo(at("march", 0)), Some(at("", 0)));
}

#[test]
fn a_paste_and_a_line_break_are_steps_of_their_own() {
    let mut history = History::default();
    let mut text = String::new();
    type_letters(&mut history, &mut text, "One");
    // The paste.
    history.record_step(at("One", 3));
    history.record(at("One two three", 13), 13..13, "\n");
    type_letters(&mut history, &mut "One two three\n".to_owned(), "x");
    assert_eq!(
        history.undo(at("One two three\nx", 15)),
        Some(at("One two three\n", 14))
    );
    assert_eq!(
        history.undo(at("One two three\n", 14)),
        Some(at("One two three", 13))
    );
    assert_eq!(history.undo(at("One two three", 13)), Some(at("One", 3)));
    assert_eq!(history.undo(at("One", 3)), Some(at("", 0)));
}

#[test]
fn a_run_of_backspace_is_one_step_and_typing_after_it_another() {
    let mut history = History::default();
    let mut text = String::new();
    type_letters(&mut history, &mut text, "Middle");
    history.record(at("Middle", 6), 5..6, "");
    history.record(at("Middl", 5), 4..5, "");
    type_letters(&mut history, &mut "Midd".to_owned(), "x");
    assert_eq!(history.undo(at("Middx", 5)), Some(at("Midd", 4)));
    assert_eq!(history.undo(at("Midd", 4)), Some(at("Middle", 6)));
    assert_eq!(history.undo(at("Middle", 6)), Some(at("", 0)));
}

#[test]
fn typing_over_a_selection_starts_a_run() {
    let mut history = History::default();
    let mut text = String::new();
    type_letters(&mut history, &mut text, "abc");
    let selected = Snapshot {
        text: "abc".into(),
        selection: 0..3,
    };
    history.record(selected.clone(), 0..3, "x");
    history.record(at("x", 1), 1..1, "y");
    assert_eq!(history.undo(at("xy", 2)), Some(selected));
    assert_eq!(history.undo(at("abc", 3)), Some(at("", 0)));
}

#[test]
fn an_edit_after_an_undo_drops_the_redo() {
    let mut history = History::default();
    let mut text = String::new();
    type_letters(&mut history, &mut text, "abc");
    history.undo(at("abc", 3));
    assert!(history.can_redo());
    history.record(at("", 0), 0..0, "z");
    assert!(!history.can_redo());
}

#[test]
fn the_start_of_an_input_method_text_is_a_step() {
    let mut history = History::default();
    let mut text = String::new();
    type_letters(&mut history, &mut text, "ab");
    history.record_step(at("ab", 2));
    assert_eq!(history.undo(at("abか", 5)), Some(at("ab", 2)));
    assert_eq!(history.undo(at("ab", 2)), Some(at("", 0)));
}

#[test]
fn a_field_keeps_at_most_its_steps_and_clear_forgets_them() {
    let mut history = History::default();
    for n in 0..MOST_STEPS + 5 {
        history.record_step(at(&n.to_string(), 0));
    }
    let mut undone = 0;
    let mut last = None;
    while let Some(step) = history.undo(at("", 0)) {
        undone += 1;
        last = Some(step);
    }
    assert_eq!(undone, MOST_STEPS);
    assert_eq!(last, Some(at("5", 0)), "the oldest steps went first");
    history.record_step(at("a", 0));
    history.clear();
    assert!(!history.can_undo());
    assert!(!history.can_redo());
}
