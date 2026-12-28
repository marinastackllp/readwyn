//! Headless layout tests of the `ryn-ui` screens.
//! A fault of a translation has a test in `tests/checks/in_<language>_<group>.rs`. Such a
//! test starts with `own_process!` and sets the language before its first text
//! (`ryn_text::set_language`). A fault of a text that the code makes has a test in
//! `crates/ryn-view/tests/checks/texts_in_<language>_<group>.rs`.
//! Trap: the text system of the tests gives every character the same advance (0.6 em), so a test
//! can pass without its fix. A fault that only the real font shows needs a capture in the language
//! (`tools/readwyn-linux box capture --language ta`).

#![cfg_attr(not(test), warn(clippy::unwrap_used))]
