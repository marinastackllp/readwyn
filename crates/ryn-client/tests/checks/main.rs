//! The checks of this crate (`docs/fuzzing.md`, "Hardening tests"): fuzz regressions, security proofs,
//! and mutation gaps. One binary for the crate, so that it links once.

mod client_connect_gives_no_relayable_login;
mod client_pairing_keeps_the_key_of_another_server;
mod conn_bad_answer_names_the_server;
mod conn_local_greeting_only_on_the_socket;
mod conn_login_cannot_be_relayed;
mod conn_pairing_code_stays_off_the_wire;
mod conn_pairing_proof_hides_the_code;
mod conn_replies_without_a_body_read_no_body;
mod conn_server_must_prove_its_key;
mod device_write_back_checks_the_database_path;
mod device_write_back_deletes_only_inside_the_copy;
mod device_write_back_skips_firmware_updates;
mod fake;
mod files_book_file_drops_terminal_extensions;
mod files_thumbnail_body_limit;
mod offline_queue_stays_from_an_impostor;
mod offline_queue_stays_from_an_upper_case_impostor;
mod wired_add_review_keeps_only_this_add;
mod wired_book_gives_no_server_cover_path;
mod wired_chapter_images_keep_no_server_path;
mod wired_found_covers_keep_no_server_path;
mod wired_interrupted_upload_starts_no_import;
