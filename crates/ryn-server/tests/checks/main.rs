//! The checks of this crate (`docs/fuzzing.md`, "Hardening tests"): fuzz regressions, security proofs,
//! and mutation gaps. One binary for the crate, so that it links once.

mod keys_commitments_and_pairing_codes;
mod limits_deadlines_and_full_gates;
mod macs_codes_requests_and_connections;
mod macs_request_with_a_taken_id;
mod macs_wrong_codes_by_address;
mod opds_catalogue_recently_added_order;
mod opds_http_bad_requests;
mod server_add_books_cannot_read_a_private_pdf;
mod server_add_books_stays_in_the_uploads;
mod server_connections_levels_and_files;
mod server_cover_image_stays_in_the_server_roots;
mod server_guest_get_file_refuses_cache_and_log;
mod server_guest_huge_body_on_a_connection;
mod server_guest_ping_body_limit;
mod server_long_app_folder_socket_place;
mod server_long_socket_path_folder;
mod server_plain_frame_after_the_handshake;
mod server_socket_greeting_and_hooks;
mod server_start_undoes_an_unfinished_import;
