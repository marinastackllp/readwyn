//! The edits of an input method (IME) leave the selection inside the content, on char
//! boundaries. `setMarkedText` of macOS gives the selection relative to the marked text, in
//! UTF-16 units.

use super::*;

/// A text field as the input method and the keys see it. Each step calls the helpers of
/// `TextInput`.
struct Field {
    content: String,
    selected: Range<usize>,
    marked: Option<Range<usize>>,
}

impl Field {
    /// A field with `text` and the caret at its end.
    fn with_text(text: &str) -> Field {
        Field {
            content: text.to_owned(),
            selected: text.len()..text.len(),
            marked: None,
        }
    }

    /// `setMarkedText` without a replacement range: the input method composes `text`.
    fn set_marked_text(&mut self, text: &str, selected_utf16: Range<usize>) {
        let range = edit_range(&self.content, None, self.marked.as_ref(), &self.selected);
        let (content, marked, selected) =
            mark_text(&self.content, range, text, Some(&selected_utf16));
        self.content = content;
        self.marked = marked;
        self.selected = selected;
    }

    fn unmark_text(&mut self) {
        self.marked = None;
    }

    /// `insertText`, and each edit of the keys.
    fn insert_text(&mut self, text: &str) {
        let range = edit_range(&self.content, None, self.marked.as_ref(), &self.selected);
        let (content, selected) = replace_text(&self.content, range, text);
        self.content = content;
        self.selected = selected;
        self.marked = None;
    }

    fn backspace(&mut self) {
        if self.selected.is_empty() {
            let at = self.selected.end;
            let previous = self
                .content
                .grapheme_indices(true)
                .rev()
                .find_map(|(i, _)| (i < at).then_some(i))
                .unwrap_or(0);
            self.selected = previous..at;
        }
        self.insert_text("");
    }

    /// Home in a multi-line field.
    fn home(&self) -> usize {
        line_start(&self.content, self.selected.end)
    }

    /// End in a multi-line field.
    fn end(&self) -> usize {
        line_end(&self.content, self.selected.end)
    }

    /// What Cmd+C copies, read as `TextInput::copy` reads it.
    fn copy(&self) -> Option<String> {
        if self.selected.is_empty() {
            return None;
        }
        Some(self.content[self.selected.clone()].to_string())
    }

    fn cut(&mut self) -> Option<String> {
        let copied = self.copy();
        if copied.is_some() {
            self.insert_text("");
        }
        copied
    }
}

/// An empty note where the Japanese input method typed "k", and Backspace erased it.
fn an_emptied_composition() -> Field {
    let mut field = Field::with_text("");
    field.set_marked_text("k", 1..1);
    field.set_marked_text("", 0..0);
    field
}

#[test]
fn the_selection_of_marked_text_is_relative_to_the_marked_text() {
    assert_eq!(
        mark_text("é", 2..2, "k", Some(&(1..1))),
        ("ék".to_owned(), Some(2..3), 3..3)
    );
    assert_eq!(
        mark_text("k", 0..1, "か", Some(&(1..1))),
        ("か".to_owned(), Some(0..3), 3..3)
    );
    assert_eq!(
        mark_text("éék", 4..5, "か", Some(&(1..1))),
        ("ééか".to_owned(), Some(4..7), 7..7)
    );
    assert_eq!(
        mark_text("k", 0..1, "", Some(&(0..0))),
        (String::new(), None, 0..0)
    );
    // A selected clause of the composition.
    assert_eq!(
        mark_text("ab", 1..1, "かな", Some(&(0..2))),
        ("aかなb".to_owned(), Some(1..7), 1..7)
    );
    // A selection past the marked text stops at its end.
    assert_eq!(
        mark_text("", 0..0, "k", Some(&(5..9))),
        ("k".to_owned(), Some(0..1), 1..1)
    );
    assert_eq!(
        mark_text("a", 1..1, "k", None),
        ("ak".to_owned(), Some(1..2), 2..2)
    );
}

#[test]
fn an_edit_range_stays_inside_the_content_on_char_boundaries() {
    assert_eq!(edit_range("é", None, None, &(4..4)), 2..2);
    assert_eq!(edit_range("éé", None, Some(&(1..9)), &(0..0)), 0..4);
    assert_eq!(edit_range("ab", Some(&(1..5)), None, &(0..0)), 1..2);
    assert_eq!(edit_range("aé", Some(&(1..2)), None, &(0..0)), 1..3);
}

#[test]
fn home_after_an_emptied_composition_stays_in_the_note() {
    let field = an_emptied_composition();
    assert_eq!(field.home(), 0);
}

#[test]
fn end_after_an_emptied_composition_stays_in_the_note() {
    let field = an_emptied_composition();
    assert_eq!(field.end(), 0);
}

#[test]
fn copy_and_cut_after_an_emptied_composition_take_nothing() {
    let field = an_emptied_composition();
    assert_eq!(field.copy(), None);
    let mut field = an_emptied_composition();
    assert_eq!(field.cut(), None);
    assert_eq!(field.content, "");
}

#[test]
fn backspace_after_an_emptied_composition_keeps_the_note_empty() {
    let mut field = an_emptied_composition();
    field.backspace();
    assert_eq!(field.content, "");
    assert_eq!(field.selected, 0..0);
}

#[test]
fn a_key_after_an_emptied_composition_composes_again() {
    let mut field = an_emptied_composition();
    field.set_marked_text("k", 1..1);
    assert_eq!(field.content, "k");
    assert_eq!(field.marked, Some(0..1));
    assert_eq!(field.selected, 1..1);
}

#[test]
fn a_key_after_a_composition_that_ends_after_accented_letters_goes_at_the_caret() {
    let mut field = Field::with_text("éé");
    field.set_marked_text("k", 1..1);
    field.unmark_text();
    field.insert_text("x");
    assert_eq!(field.content, "éékx");
    assert_eq!(field.selected, 6..6);
}

#[test]
fn a_new_composition_after_an_accented_letter_goes_at_the_caret() {
    let mut field = Field::with_text("é");
    field.set_marked_text("k", 1..1);
    field.unmark_text();
    field.set_marked_text("k", 1..1);
    assert_eq!(field.content, "ékk");
    assert_eq!(field.marked, Some(3..4));
    assert_eq!(field.selected, 4..4);
}

#[test]
fn a_kana_composed_after_accented_letters_leaves_the_caret_after_it() {
    let mut field = Field::with_text("éé");
    field.set_marked_text("k", 1..1);
    field.set_marked_text("か", 1..1);
    assert_eq!(field.content, "ééか");
    assert_eq!(field.copy(), None);
    assert_eq!(field.cut(), None);
    assert_eq!(field.selected, 7..7);
    assert_eq!(field.home(), 0);
    assert_eq!(field.end(), 7);
    field.unmark_text();
    field.insert_text("x");
    assert_eq!(field.content, "ééかx");
}
