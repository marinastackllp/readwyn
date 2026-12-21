//! The checks of this crate (`docs/fuzzing.md`, "Hardening tests"): fuzz regressions, security proofs,
//! and mutation gaps. One binary for the crate, so that it links once.

mod capture_by_text_of_decomposed_accents;
mod capture_repeated_clipping_text_time;
mod capture_sections_and_ranges;
mod clippings_fifo;
mod collections_of_a_classic_kindle;
mod header_record_0_and_exth;
mod kindle_device_detect_returns_on_a_link_loop;
mod kindle_device_detection_and_books;
mod kindle_device_generation_walk_ends_on_a_link_loop;
mod kindle_device_remove_book_stays_in_documents;
mod kindle_device_remove_book_stays_on_the_device;
mod kindle_device_write_book_stays_on_the_volume;
mod krds_deep_nesting_stack;
mod krds_deeply_nested_objects;
mod mbp_dates_and_first_record;
mod vocab_generated_column_memory;
mod vocab_generated_column_of_a_plain_table;
mod vocab_generated_words;
mod vocab_lookups_and_database_errors;
mod vocab_read_changes_no_file;
mod write_backup_name_and_progress;
