use ryn_api::calls::*;

use crate::test_support::core;

#[test]
fn a_name_that_differs_only_in_the_form_of_an_accented_letter_is_taken() {
    for (there, name, taken) in [
        ("Caf\u{e9}", "Cafe\u{301}", true),
        ("Cafe\u{301}", "CAF\u{c9}", true),
        ("Cafe", "Caf\u{e9}", false),
    ] {
        let home = tempfile::tempdir().unwrap();
        let core = core(home.path());
        core.create_library(there).unwrap();
        assert_eq!(
            core.create_library(name).is_err(),
            taken,
            "a new library {name:?} beside {there:?}"
        );
    }
}
