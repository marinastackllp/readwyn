//! The checks of this crate (`docs/fuzzing.md`, "Hardening tests"): fuzz regressions, security proofs,
//! and mutation gaps. One binary for the crate, so that it links once.

mod cache_lists_pages_and_counts;
mod cache_queries_and_applied_segments;
mod cache_reading_speed_of_huge_samples;
mod cache_reading_stats_lists;
mod cache_time_spent_overflow;
mod event_blobs_and_unknown_records;
mod log_largest_numbers_and_out_of_range_progress;
mod log_planted_largest_sequence_number;
mod log_writer_segment_and_tail;
mod store_book_id_bound;
mod store_catch_up_of_a_fifo_segment;
mod store_compaction_and_record_order;
mod store_compaction_of_linked_blobs;
mod store_compaction_of_linked_segments;
mod store_open_of_a_fifo_segment;
