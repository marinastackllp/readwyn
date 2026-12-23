//! "Save" of the edit sheet with an empty Title field: the library stores no book without a
//! title, so the form refuses the save and the sheet keeps what the user typed.

use super::tests::form;

#[test]
fn an_empty_title_is_no_save() {
    for title in ["", "  "] {
        let mut form = form();
        form.values.title = title.into();
        form.values.description = "A long text that the user typed.".into();
        let help = form.save().err();
        assert_eq!(help.as_deref(), Some("A book needs a title."), "{title:?}");
        // The text of the user stays, and a title makes the save work.
        assert_eq!(form.values.description, "A long text that the user typed.");
        form.values.title = "Middlemarch".into();
        assert!(form.save().is_ok());
    }
}
