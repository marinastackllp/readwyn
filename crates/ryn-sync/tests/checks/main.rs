//! The checks of this crate (`docs/fuzzing.md`, "Hardening tests"): fuzz regressions, security proofs,
//! and mutation gaps. One binary for the crate, so that it links once.

mod debug_texts_hide_secrets;
mod goodreads_credentials_errors_and_reviews;
mod goodreads_nested_auth_user_response;
mod goodreads_review_bytes_limit;
mod goodreads_review_total_limit;
mod plan_change_at_last_synced;
