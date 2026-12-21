//! The checks of this crate (`docs/fuzzing.md`, "Hardening tests"): fuzz regressions, security proofs,
//! and mutation gaps. One binary for the crate, so that it links once.

mod answers_of_a_hostile_source;
mod cap_cover_huge_images;
mod cap_cover_size_of_a_kept_cover;
mod cap_cover_white_backing;
mod fetch_and_download_cover_edges;
mod google_cover_urls;
mod open_library_cover_ids_and_titles;
