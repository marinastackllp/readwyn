//! The checks of this crate (`docs/fuzzing.md`, "Hardening tests"): fuzz regressions, security proofs,
//! and mutation gaps. One binary for the crate, so that it links once.

mod anchor_placement_time;
mod booktext_notes_of_a_large_block_time;
mod booktext_page_list_of_missing_paths_time;
mod booktext_ranges_and_stray_end_tags;
mod booktext_unmatched_end_tags_time;
mod comic_cb7_compression_ratio;
mod comic_info_page_lookup_time;
mod comic_long_names_sort_time;
mod comic_scan_time;
mod epub_check_case_spellings_of_one_toc_time;
mod epub_check_many_dead_toc_links_time;
mod epub_check_many_toc_items_time;
mod epub_many_subjects_time;
mod epub_overlay_files_of_a_long_spine_time;
mod epub_repeated_itemrefs_text_limit;
mod epub_repeated_spine_and_many_subjects;
mod epub_unmatched_itemrefs_time;
mod font_file_limits;
mod mobi_many_subjects_and_authors;
mod pdf_content_direct_font_loads_once;
mod pdf_content_direct_font_stays_cached;
mod pdf_content_inline_images_of_repeated_forms;
mod pdf_content_limits;
mod pdf_content_page_contents_limit;
mod pdf_document_unterminated_strings_time;
mod pdf_nav_shared_annots_limit;
mod pdf_nav_shared_name_tree_kids;
mod pdf_object_scan_and_metadata_time;
mod pdf_text_inline_font_loads_once;
mod pdf_text_long_font_dictionary_time;
mod point_kobo_points_of_a_deep_chapter_time;
