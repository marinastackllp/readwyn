//! The checks of this crate (`docs/fuzzing.md`, "Hardening tests"): fuzz regressions, security proofs,
//! and mutation gaps. One binary for the crate, so that it links once.

mod import_copies_nothing_from_outside;
mod import_dates_columns_and_record_order;
mod import_fifo_cover;
mod scan_endless_books_view;
