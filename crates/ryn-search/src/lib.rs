//! Find in the open book (`docs/reading/search.md`), and the loose fold of the searches of
//! the library ([`loose`]).
//!
//! # Matching rules
//!
//! `docs/reading/search.md`, "Matching rules", numbers these rules. [`fold`] is the one fold
//! of them, and [`find`] is the one matcher. The search of the Notebook and the search of My
//! Words (`ryn_api::notebook::matches_query`) use them too, with each rule but rule 5 (the
//! chapter) and rule 6 (the shown text). So "wonderful" finds a highlight
//! `won&shy;der&shy;ful` (rule 7).
//!
//! - Rule 1: the fold of a character ([`fold`]) is its lowercase form if that is one character,
//!   else the character itself. The final sigma "ς" folds to "σ". Folded text has the offsets
//!   of the text.
//! - Rule 2: a query is the folded text that the user typed ([`query_chars`]). An empty query
//!   matches nothing.
//! - Rule 3: a query matches at each offset where the folded chapter holds it: inside words too
//!   ("sss" in "potsss"). Accents, spaces, and punctuation match as typed: "ville" does not
//!   match "villé", and "gave up" does not match "gave—up".
//! - Rule 4: in each chapter the matches are taken from the start and do not overlap: after a
//!   match at `p`, the next match starts at `p + length` or later. "ss" is 2 matches in
//!   "ssss".
//! - Rule 5: a match does not cross a chapter (a spine document).
//! - Rule 7: an invisible character inside a word of the text
//!   (`ryn_parse::chars::is_invisible_in_word`: U+00AD SOFT HYPHEN, U+2060 WORD JOINER,
//!   U+FEFF) is no character for a match, and the query leaves it out: the page does not
//!   show it, and the user cannot type it. A match keeps the offsets of the text, from its
//!   first character to its last.
//!
//! Rule 6 (the shown text of a chapter) is a rule of the caller: `docs/reading/search.md`.
//!
//! [`find`] reads the canonical text that the reader holds and folds each character as it
//! reads it. [`snippet`] gives the context of one match.
//!
//! [`loose`] is the other fold: the searches of the library, where accents do not count.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod loose;
mod matcher;

pub use matcher::{Match, Snippet, find, fold, query_chars, snippet};
