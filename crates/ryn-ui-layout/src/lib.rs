//! Headless layout tests of the `ryn-ui` screens. The tests are in `tests/`. They use
//! GPUI's test platform: it opens no window, and its text system gives every character
//! the same advance (0.6 em).
//!
//! A fault of a long translation that a test can show has a test in the language that
//! showed it: `tests/in_<language>_<group>.rs` (`in_tamil_s.rs`, `in_spanish_ab.rs`,
//! `in_japanese_ac.rs`). Each file is a binary of its own that sets the language before its
//! first text (`ryn_text::set_language`). A fault of a text that the code makes has a test
//! in `crates/ryn-view/tests/texts_in_<language>_<group>.rs`.
//!
//! Known trap: the fake text system measures the text, not the real fonts: every character
//! of Japanese, Chinese, or Korean has the same width, and some Tamil labels are narrower
//! there than in Noto Sans Tamil, so a test can pass without its fix. A fault that only the
//! real font shows (a wrong weight, a glyph, the height of the lines, the form of a mark, a
//! line break of Japanese, Chinese, or Korean) needs a capture in the language
//! (`tools/readwyn-linux box capture --language ta`; `docs/information/text.md`,
//! "Check the screens of a language").

#![cfg_attr(not(test), warn(clippy::unwrap_used))]
