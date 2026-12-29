macro_rules! daily {
    () => {
        concat!(
            "(binary_id(ryn-convert) & test(=html::html_depth_limit_tests::the_text_inside_200000_nested_elements_stays))",
            " | (binary_id(ryn-convert) & test(=html::html_lists_nested_without_items_time_tests::sec_the_cleaning_of_lists_nested_without_items_ends_in_time))",
            " | (binary_id(ryn-convert) & test(=mobi6::mobi6_split_of_deep_nesting_time_tests::sec_the_split_of_a_deep_document_with_a_page_break_ends_in_time))",
            " | (binary_id(ryn-convert) & test(=opf::opf_hostile_packages_tests::a_document_cut_at_the_node_limit_writes_a_note))",
            " | (binary_id(ryn-convert) & test(=opf::opf_hostile_packages_tests::a_style_sheet_over_the_limit_keeps_its_first_part))",
            " | (binary_id(ryn-convert) & test(=xml::xml_node_limit_tests::a_document_of_more_nodes_keeps_the_first_ones))",
            " | (binary_id(ryn-core) & test(=hosts::health::tests::the_panel_of_a_library_of_60000_books_opens_in_less_than_1_s))",
            " | (binary_id(ryn-covers) & test(=chosen::chosen_cover_limits_tests::a_png_over_the_pixel_limit_is_scaled_down_while_it_decodes))",
            " | (binary_id(ryn-dict) & test(=wordnet::lmf::bounds_tests::sec_a_file_that_inflates_far_more_than_xml_fails_early))",
            " | (binary_id(ryn-dict::checks) & test(=wordnet::a_lookup_in_a_large_index_takes_a_few_milliseconds))",
            " | (binary_id(ryn-library3d::checks) & test(=layout::collision_sweep_of_each_tier))",
            " | (binary_id(ryn-library3d::checks) & test(=movement::collision_sweep))",
            " | (binary_id(ryn-metadata::checks) & test(=cap_cover_huge_images::sec_a_cover_over_the_decode_limit_decodes_at_a_reduced_size))",
            " | (binary_id(ryn-metadata::checks) & test(=covers::the_cap_keeps_the_aspect_ratio_of_a_wide_or_a_tall_cover))",
            " | (binary_id(ryn-quicklook::checks) & test(=preview::the_header_gives_the_size_of_each_cover_of_the_corpus))",
            " | (binary_id(ryn-reader) & test(=limits_tests::the_notes_of_a_chapter_share_one_budget))",
            " | (binary_id(ryn-reader) & test(=tree::tree_deep_nesting_time_tests::sec_deep_nesting_builds_in_bounded_time))",
            " | (binary_id(ryn-render3d::checks) & test(=docs::the_documentation_of_the_crate_has_no_warning))",
            " | (binary_id(ryn-scene3d::checks) & test(=scene::the_light_map_of_a_hall_keeps_its_detail))",
            " | (binary_id(ryn-text::checks) & test(=translations::a_current_translation_uses_the_terms_of_its_glossary))",
            " | (binary_id(ryn-text::checks) & test(=ui_text::each_message_of_the_code_is_in_english_with_its_arguments_and_each_english_message_is_used))",
            " | (binary_id(ryn-text::checks) & test(=ui_text::no_message_of_the_code_takes_the_text_of_an_error))",
            " | (binary_id(ryn-text::checks) & test(=ui_text::the_ui_text_of_the_code_is_only_in_the_files_of_the_list))",
            " | (binary_id(ryn-tts::checks) & test(=text_long_sentence_stack::sec_a_long_paragraph_without_a_sentence_end_does_not_overflow_the_stack))",
            " | (binary_id(ryn-ui-layout::checks) & test(=accessibility::each_click_target_is_24_px_or_larger))",
            " | (binary_id(ryn-ui-layout::checks) & test(=accessibility::each_click_target_of_the_reader_and_of_settings_is_24_px_or_larger))",
            " | (binary_id(ryn-ui-layout::checks) & test(=accessibility::no_control_is_outside_the_window_at_each_size))",
            " | (binary_id(ryn-ui-layout::checks) & test(=accessibility::tab_reaches_every_screen_and_each_stop_has_a_name))",
            " | (binary_id(ryn-ui-layout::checks) & test(=accessibility::with_the_caption_buttons_of_windows_no_control_is_outside_the_window_at_each_size))"
        )
    };
}

pub const DAILY: &str = daily!();

pub const NOT_DAILY: &str = concat!("not (", daily!(), ")");

pub const DAILY_STEP: (&str, &[&str]) = (
    "daily",
    &[
        "tools/readwyn-linux",
        "box",
        "cargo",
        "nextest",
        "run",
        "--profile",
        "container",
        "--workspace",
        "-E",
        DAILY,
    ],
);

#[cfg(all(test, unix))]
#[path = "daily_tests.rs"]
mod tests;
