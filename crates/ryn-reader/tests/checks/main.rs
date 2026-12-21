//! The checks of this crate (`docs/fuzzing.md`, "Hardening tests"): fuzz regressions, security proofs,
//! and mutation gaps. One binary for the crate, so that it links once.

mod css_style_rule_matching_limit;
mod image_repeated_references_decompress_once;
mod lib_long_spine_and_contents_time;
mod lib_long_spine_of_missing_files_time;
