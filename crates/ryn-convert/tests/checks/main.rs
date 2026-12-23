//! The checks of this crate (`docs/fuzzing.md`, "Hardening tests"): fuzz regressions, security proofs,
//! and mutation gaps. One binary for the crate, so that it links once.

mod book_mobi_metadata_many_subjects_time;
mod html_deep_nesting_in_the_conversion;
mod html_orphan_list_item_and_much_whitespace_time;
mod mobi6_anchors_in_a_run_of_page_breaks_time;
mod mobi6_deeply_nested_chapter;
mod mobi6_large_ncx_index_time;
mod mobi_ncx_huge_cncx_count;
mod mobi_out_repeated_spine_entries;
mod mobi_out_repeated_stylesheet_links;
mod mobi_out_unmatched_end_tags_time;
mod omnibus_long_lists_time;
mod omnibus_narration;
mod opf_long_spine_time;
mod opf_zip_bomb;
mod palmdoc_bookmarks_time;
mod pdb_dump_huge_cncx_count;
mod pdb_huge_text_length;
mod pdf_dump_lines_of_a_huge_page;
mod pdf_empty_large_images_time;
mod pdf_page_lines_bounded_blocks;
mod xml_deep_container;
