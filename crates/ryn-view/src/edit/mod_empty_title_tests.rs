use super::tests::form;

#[test]
fn an_empty_title_is_no_save() {
    for title in ["", "  "] {
        let mut form = form();
        form.values.title = title.into();
        form.values.description = "A long text that the user typed.".into();
        let help = form.save().err();
        assert_eq!(help.as_deref(), Some("A book needs a title."), "{title:?}");
        assert_eq!(form.values.description, "A long text that the user typed.");
        form.values.title = "Middlemarch".into();
        assert!(form.save().is_ok());
    }
}
