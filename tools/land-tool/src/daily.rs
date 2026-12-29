macro_rules! daily {
    () => {
        concat!(
            "(binary_id(ryn-convert) & test(=html::html_depth_limit_tests::the_text_inside_200000_nested_elements_stays))",
            " | (binary_id(ryn-convert) & test(=html::html_lists_nested_without_items_time_tests::sec_the_cleaning_of_lists_nested_without_items_ends_in_time))",
            " | (binary_id(ryn-convert) & test(=mobi6::mobi6_split_of_deep_nesting_time_tests::sec_the_split_of_a_deep_document_with_a_page_break_ends_in_time))",
            " | (binary_id(ryn-convert) & test(=omnibus::source::font_obfuscation_tests::many_names_of_missing_fonts_take_one_map))",
            " | (binary_id(ryn-convert) & test(=omnibus::source::lookup_time_tests::a_book_of_many_chapters_finds_each_item_in_linear_time))",
            " | (binary_id(ryn-convert) & test(=opf::opf_hostile_packages_tests::a_document_cut_at_the_node_limit_writes_a_note))",
            " | (binary_id(ryn-convert) & test(=opf::opf_hostile_packages_tests::a_style_sheet_over_the_limit_keeps_its_first_part))",
            " | (binary_id(ryn-convert) & test(=pdf::flow::flow_running_header_time_tests::sec_running_header_check_is_linear_in_page_count))",
            " | (binary_id(ryn-convert) & test(=xml::xml_node_limit_tests::a_document_of_more_nodes_keeps_the_first_ones))",
            " | (binary_id(ryn-core) & test(=hosts::health::tests::the_panel_of_a_library_of_60000_books_opens_in_less_than_1_s))",
            " | (binary_id(ryn-covers) & test(=chosen::chosen_cover_limits_tests::a_png_over_the_pixel_limit_is_scaled_down_while_it_decodes))",
            " | (binary_id(ryn-dict) & test(=wordnet::lmf::bounds_tests::sec_a_file_that_inflates_far_more_than_xml_fails_early))",
            " | (binary_id(ryn-dict::checks) & test(=wordnet::a_lookup_in_a_large_index_takes_a_few_milliseconds))",
            " | (binary_id(ryn-library3d) & test(=ground::tests::the_ink_has_a_contrast_ratio_of_at_least_4_5))",
            " | (binary_id(ryn-library3d::checks) & test(=layout::a_ray_picks_the_book_under_the_crosshair_and_the_signs))",
            " | (binary_id(ryn-library3d::checks) & test(=layout::collision_sweep_of_each_tier))",
            " | (binary_id(ryn-library3d::checks) & test(=layout::each_count_gets_its_tier_and_every_book_a_place_in_the_order))",
            " | (binary_id(ryn-library3d::checks) & test(=layout::every_book_can_be_reached))",
            " | (binary_id(ryn-library3d::checks) & test(=layout::glides_pass_through_no_solid))",
            " | (binary_id(ryn-library3d::checks) & test(=layout::the_hall_has_the_rooms_and_floors_of_its_capacity))",
            " | (binary_id(ryn-library3d::checks) & test(=layout::the_layout_of_60000_books_is_fast))",
            " | (binary_id(ryn-library3d::checks) & test(=layout::the_structure_matches_the_prototype))",
            " | (binary_id(ryn-library3d::checks) & test(=movement::collision_sweep))",
            " | (binary_id(ryn-library3d::checks) & test(=reading::every_tier_has_a_place_to_read_within_reach_of_every_bay))",
            " | (binary_id(ryn-library3d::checks) & test(=reading::nothing_else_stands_where_the_open_book_lies))",
            " | (binary_id(ryn-library3d::checks) & test(=reading::the_way_to_a_place_to_read_goes_through_no_solid))",
            " | (binary_id(ryn-metadata::checks) & test(=cap_cover_huge_images::sec_a_cover_over_the_decode_limit_decodes_at_a_reduced_size))",
            " | (binary_id(ryn-metadata::checks) & test(=covers::the_cap_keeps_the_aspect_ratio_of_a_wide_or_a_tall_cover))",
            " | (binary_id(ryn-quicklook::checks) & test(=preview::the_header_gives_the_size_of_each_cover_of_the_corpus))",
            " | (binary_id(ryn-reader) & test(=limits_tests::the_notes_of_a_chapter_share_one_budget))",
            " | (binary_id(ryn-reader) & test(=tree::tree_deep_nesting_time_tests::sec_deep_nesting_builds_in_bounded_time))",
            " | (binary_id(ryn-render3d::checks) & test(=docs::the_documentation_of_the_crate_has_no_warning))",
            " | (binary_id(ryn-scene3d) & test(=art::tests::every_artwork_differs_from_the_others))",
            " | (binary_id(ryn-scene3d::checks) & test(=bases::every_bookcase_has_a_closed_base))",
            " | (binary_id(ryn-scene3d::checks) & test(=dressing::every_radiator_stands_against_a_wall))",
            " | (binary_id(ryn-scene3d::checks) & test(=dressing::no_room_shows_the_same_thing_twice_with_the_same_turn_and_size))",
            " | (binary_id(ryn-scene3d::checks) & test(=dressing::prints_that_share_an_artwork_hang_far_apart))",
            " | (binary_id(ryn-scene3d::checks) & test(=dressing::the_chairs_lamps_and_things_on_the_tables_vary))",
            " | (binary_id(ryn-scene3d::checks) & test(=dressing::the_chairs_of_a_table_stand_as_people_leave_them))",
            " | (binary_id(ryn-scene3d::checks) & test(=dressing_plain::without_the_models_no_room_shows_the_same_thing_twice_with_the_same_turn_and_size))",
            " | (binary_id(ryn-scene3d::checks) & test(=material_sets::the_download_of_a_gallery_has_each_file_of_its_scene))",
            " | (binary_id(ryn-scene3d::checks) & test(=material_sets::the_download_of_a_hall_has_each_file_of_its_scene))",
            " | (binary_id(ryn-scene3d::checks) & test(=material_sets::the_download_of_a_home_has_each_file_of_its_scene))",
            " | (binary_id(ryn-scene3d::checks) & test(=read::nothing_of_the_dressing_stands_where_the_open_book_lies))",
            " | (binary_id(ryn-scene3d::checks) & test(=realism::no_object_floats))",
            " | (binary_id(ryn-scene3d::checks) & test(=realism::no_two_neighbouring_planks_share_a_texture_placement))",
            " | (binary_id(ryn-scene3d::checks) & test(=realism::no_two_touching_boards_share_a_texture_placement))",
            " | (binary_id(ryn-scene3d::checks) & test(=scene::a_pendant_lights_the_foot_of_each_stair_at_dusk))",
            " | (binary_id(ryn-scene3d::checks) & test(=scene::every_book_has_one_instance_at_its_place_in_the_layout))",
            " | (binary_id(ryn-scene3d::checks) & test(=scene::nothing_that_the_bake_sees_blocks_a_lamp))",
            " | (binary_id(ryn-scene3d::checks) & test(=scene::ten_thousand_books_build_quickly))",
            " | (binary_id(ryn-scene3d::checks) & test(=scene::the_contact_shadows_on_a_rug_lie_on_the_rug))",
            " | (binary_id(ryn-scene3d::checks) & test(=scene::the_corners_of_a_room_darken))",
            " | (binary_id(ryn-scene3d::checks) & test(=scene::the_hall_has_pendants_along_its_middle_at_dusk))",
            " | (binary_id(ryn-scene3d::checks) & test(=scene::the_light_of_the_scheme_is_day_or_dusk))",
            " | (binary_id(ryn-scene3d::checks) & test(=scene::the_rooms_are_light_mapped_and_metal_glass_and_decals_are_not))",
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
