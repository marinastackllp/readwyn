//! The daily set: the tests of the work container that leave the gate by the rule of
//! `docs/information/build-and-test.md`, "The gate or the daily set". This file is the one
//! home of the list. The step `nextest` of the gate runs the profile `container` with the
//! filter [`NOT_DAILY`], and the detector `gate` of `tools/repair` runs the same profile with
//! [`DAILY`] each day ([`DAILY_STEP`]): each test that the profile `container` runs is in one
//! of the two.
//!
//! Each entry names one test (`binary_id(B) & test(=PATH)`) or the tests of one module
//! (`binary_id(B) & test(/^PATH::/)`), with its CPU time in a work container.
//! `the_daily_set_names_only_tests_that_exist` (`tools/repo-rules/tests/daily.rs`) checks
//! that each entry names a test of the sources.

/// The filter of the daily set, as a nextest filterset. A macro, so that [`DAILY`] and
/// [`NOT_DAILY`] are one text.
macro_rules! daily {
    () => {
        concat!(
            // 2.6 s of CPU (2026-12-19)
            "(binary_id(ryn-convert) & test(=html::html_depth_limit_tests::the_text_inside_200000_nested_elements_stays))",
            // 6.1 s of CPU (2026-12-19)
            " | (binary_id(ryn-convert) & test(=html::html_lists_nested_without_items_time_tests::sec_the_cleaning_of_lists_nested_without_items_ends_in_time))",
            // 7.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-convert) & test(=mobi6::mobi6_split_of_deep_nesting_time_tests::sec_the_split_of_a_deep_document_with_a_page_break_ends_in_time))",
            // 2.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-convert) & test(=omnibus::source::font_obfuscation_tests::many_names_of_missing_fonts_take_one_map))",
            // 4.4 s of CPU (2026-12-19)
            " | (binary_id(ryn-convert) & test(=omnibus::source::lookup_time_tests::a_book_of_many_chapters_finds_each_item_in_linear_time))",
            // 2.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-convert) & test(=opf::opf_hostile_packages_tests::a_document_cut_at_the_node_limit_writes_a_note))",
            // 4.9 s of CPU (2026-12-19)
            " | (binary_id(ryn-convert) & test(=opf::opf_hostile_packages_tests::a_style_sheet_over_the_limit_keeps_its_first_part))",
            // 11.8 s of CPU (2026-12-19)
            " | (binary_id(ryn-convert) & test(=pdf::flow::flow_running_header_time_tests::sec_running_header_check_is_linear_in_page_count))",
            // 2.7 s of CPU (2026-12-19)
            " | (binary_id(ryn-convert) & test(=xml::xml_node_limit_tests::a_document_of_more_nodes_keeps_the_first_ones))",
            // 16.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-core) & test(=hosts::health::tests::the_panel_of_a_library_of_60000_books_opens_in_less_than_1_s))",
            // 2.8 s of CPU (2026-12-19)
            " | (binary_id(ryn-covers) & test(=chosen::chosen_cover_limits_tests::a_png_over_the_pixel_limit_is_scaled_down_while_it_decodes))",
            // 5.9 s of CPU (2026-12-19)
            " | (binary_id(ryn-dict) & test(=wordnet::lmf::bounds_tests::sec_a_file_that_inflates_far_more_than_xml_fails_early))",
            // 5.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-dict::wordnet) & test(=a_lookup_in_a_large_index_takes_a_few_milliseconds))",
            // 7.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d) & test(=ground::tests::the_ink_has_a_contrast_ratio_of_at_least_4_5))",
            // 5.1 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d::layout) & test(=a_ray_picks_the_book_under_the_crosshair_and_the_signs))",
            // 56.4 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d::layout) & test(=collision_sweep_of_each_tier))",
            // 2.7 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d::layout) & test(=each_count_gets_its_tier_and_every_book_a_place_in_the_order))",
            // 196.5 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d::layout) & test(=every_book_can_be_reached))",
            // 61.8 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d::layout) & test(=glides_pass_through_no_solid))",
            // 2.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d::layout) & test(=the_hall_has_the_rooms_and_floors_of_its_capacity))",
            // 4.4 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d::layout) & test(=the_layout_of_60000_books_is_fast))",
            // 2.7 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d::layout) & test(=the_structure_matches_the_prototype))",
            // 16.5 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d::movement) & test(=collision_sweep))",
            // 6.7 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d::reading) & test(=every_tier_has_a_place_to_read_within_reach_of_every_bay))",
            // 2.3 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d::reading) & test(=nothing_else_stands_where_the_open_book_lies))",
            // 6.4 s of CPU (2026-12-19)
            " | (binary_id(ryn-library3d::reading) & test(=the_way_to_a_place_to_read_goes_through_no_solid))",
            // 9.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-metadata::checks) & test(=cap_cover_huge_images::sec_a_cover_over_the_decode_limit_decodes_at_a_reduced_size))",
            // 2.7 s of CPU (2026-12-19)
            " | (binary_id(ryn-metadata::covers) & test(=the_cap_keeps_the_aspect_ratio_of_a_wide_or_a_tall_cover))",
            // 3.4 s of CPU (2026-12-19)
            " | (binary_id(ryn-quicklook::preview) & test(=the_header_gives_the_size_of_each_cover_of_the_corpus))",
            // 2.5 s of CPU (2026-12-19)
            " | (binary_id(ryn-reader) & test(=limits_tests::the_notes_of_a_chapter_share_one_budget))",
            // 2.1 s of CPU (2026-12-19)
            " | (binary_id(ryn-reader) & test(=tree::tree_deep_nesting_time_tests::sec_deep_nesting_builds_in_bounded_time))",
            // 78 to 91 s of wall time: `cargo doc` in a child process (2026-12-19, 2026-12-20)
            " | (binary_id(ryn-render3d::docs) & test(=the_documentation_of_the_crate_has_no_warning))",
            // 33.8 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d) & test(=art::tests::every_artwork_differs_from_the_others))",
            // 38.4 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::bases) & test(=every_bookcase_has_a_closed_base))",
            // 33.3 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::dressing) & test(=every_radiator_stands_against_a_wall))",
            // 34.9 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::dressing) & test(=no_room_shows_the_same_thing_twice_with_the_same_turn_and_size))",
            // 28.7 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::dressing) & test(=prints_that_share_an_artwork_hang_far_apart))",
            // 15.1 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::dressing) & test(=the_chairs_lamps_and_things_on_the_tables_vary))",
            // 4.3 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::dressing) & test(=the_chairs_of_a_table_stand_as_people_leave_them))",
            // 34.5 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::dressing_plain) & test(=without_the_models_no_room_shows_the_same_thing_twice_with_the_same_turn_and_size))",
            // 16.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::read) & test(=nothing_of_the_dressing_stands_where_the_open_book_lies))",
            // 20.2 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::realism) & test(=no_object_floats))",
            // 13.2 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::realism) & test(=no_two_neighbouring_planks_share_a_texture_placement))",
            // 23.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::realism) & test(=no_two_touching_boards_share_a_texture_placement))",
            // 25.5 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::scene) & test(=a_pendant_lights_the_foot_of_each_stair_at_dusk))",
            // 18.1 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::scene) & test(=every_book_has_one_instance_at_its_place_in_the_layout))",
            // 8.2 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::scene) & test(=nothing_that_the_bake_sees_blocks_a_lamp))",
            // 14.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::scene) & test(=ten_thousand_books_build_quickly))",
            // 2.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::scene) & test(=the_contact_shadows_on_a_rug_lie_on_the_rug))",
            // 2.3 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::scene) & test(=the_corners_of_a_room_darken))",
            // 12.8 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::scene) & test(=the_hall_has_pendants_along_its_middle_at_dusk))",
            // 3.5 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::scene) & test(=the_light_of_the_scheme_is_day_or_dusk))",
            // 23.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-scene3d::scene) & test(=the_rooms_are_light_mapped_and_metal_glass_and_decals_are_not))",
            // 6.9 s of CPU (2026-12-19)
            " | (binary_id(ryn-text::translations) & test(=a_current_translation_uses_the_terms_of_its_glossary))",
            // 2.3 s of CPU (2026-12-19)
            " | (binary_id(ryn-text::ui_text) & test(=each_message_of_the_code_is_in_english_with_its_arguments_and_each_english_message_is_used))",
            // 2.3 s of CPU (2026-12-19)
            " | (binary_id(ryn-text::ui_text) & test(=no_message_of_the_code_takes_the_text_of_an_error))",
            // 2.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-text::ui_text) & test(=the_ui_text_of_the_code_is_only_in_the_files_of_the_list))",
            // 2.4 s of CPU (2026-12-19)
            " | (binary_id(ryn-tts::checks) & test(=text_long_sentence_stack::sec_a_long_paragraph_without_a_sentence_end_does_not_overflow_the_stack))",
            // 32 tests, 75.6 s together, each 2.1 s or more of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(/^book::the_details_tab_ends_at_its_last_child_at_every_width::/))",
            // 32 tests, 102.3 s together, each 2.9 s or more of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(/^book::the_overview_tab_ends_at_its_last_child_at_every_width::/))",
            // 2.8 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=accessibility::each_click_target_is_24_px_or_larger))",
            // 2.9 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=accessibility::each_click_target_of_the_reader_and_of_settings_is_24_px_or_larger))",
            // 6.7 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=accessibility::no_control_is_outside_the_window_at_each_size))",
            // 5.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=accessibility::tab_reaches_every_screen_and_each_stop_has_a_name))",
            // 2.5 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=accessibility::the_3d_view_is_a_tab_stop_whose_node_holds_no_control))",
            // 3.5 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=accessibility::with_the_caption_buttons_of_windows_no_control_is_outside_the_window_at_each_size))",
            // 14.9 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=book::a_resized_book_screen_has_the_layout_of_a_new_one))",
            // 2.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=book::the_overview_tab_ends_with_its_content_for_a_long_title_and_text))",
            // 2.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::a_book_taken_out_asks_for_its_cover_once_and_gives_the_image_to_the_renderer))",
            // 2.7 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::a_book_taken_out_shows_its_panel_at_the_right))",
            // 2.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::a_book_without_a_cover_or_with_a_cover_that_does_not_decode_keeps_the_plain_cover))",
            // 2.8 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::a_click_ends_the_way_back))",
            // 2.1 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::a_cover_that_the_backend_cannot_give_is_asked_once_in_a_visit))",
            // 2.4 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::a_guest_mac_prepares_a_private_reader))",
            // 2.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::a_movement_key_stops_a_glide_where_the_glide_is))",
            // 2.3 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::a_movement_key_stops_the_read_and_the_book_goes_back))",
            // 2.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::a_movement_key_stops_the_way_back_and_the_book_goes_back))",
            // 2.8 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::a_stopped_read_closes_the_prepared_reader))",
            // 2.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::an_error_of_the_renderer_shows_an_alert_whose_button_goes_back_to_the_library))",
            // 2.1 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::back_from_the_book_screen_comes_back_with_the_book_on_its_shelf))",
            // 2.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::back_from_the_reader_paints_the_spread_where_the_user_stopped))",
            // 3.4 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::back_from_the_reader_walks_back_and_locks_the_pointer_again))",
            // 2.5 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::c_crouches_v_rises_on_tiptoe_and_a_movement_key_stands))",
            // 2.8 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::continue_reading_shows_the_spread_of_the_place_on_the_open_book))",
            // 2.5 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::details_opens_the_book_screen_and_back_comes_to_the_3d_library))",
            // 2.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::escape_in_the_state_failed_goes_back_to_the_library))",
            // 2.3 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::got_it_closes_the_controls_for_good_and_question_mark_shows_them_again))",
            // 2.1 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::open_for_a_book_without_an_epub_takes_the_same_way_and_comes_back))",
            // 2.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::put_back_locks_the_pointer_again_if_it_was_locked_before_the_take_out))",
            // 2.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::read_carries_the_book_to_the_table_then_the_reader_opens_and_back_returns_to_the_shelf))",
            // 2.3 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::read_prepares_the_reader_and_the_open_book_shows_its_first_spread))",
            // 2.7 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::the_3d_library_fills_the_window_with_its_top_bar_beside_the_window_controls))",
            // 2.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::the_opening_of_the_3d_library_is_said))",
            // 2.5 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::the_search_lists_the_matches_under_the_top_bar))",
            // 2.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::the_way_back_waits_a_short_moment_for_the_pages_where_the_user_stopped))",
            // 2.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library3d::with_linux_chrome_the_bar_starts_20_px_in_and_the_controls_stand_at_the_top_right))",
            // 6.3 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=library::a_selected_row_keeps_the_gap_after_its_cover_at_each_width))",
            // 2.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=reader::the_find_bar_stays_clear_of_the_buttons_of_the_top_bar))",
            // 2.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=reader::the_note_editor_stays_in_the_window_for_a_highlight_anywhere_on_the_page))",
            // 6.6 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=reader::the_page_counts_come_without_a_frame_for_each_slice))",
            // 2.8 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=reader_scroll::a_drag_stops_at_the_end_of_the_chapter_of_its_press))",
            // 5.7 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=reader_scroll::a_long_book_keeps_only_the_chapters_near_the_view))",
            // 3.0 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=screen_reader_sweeps::every_menu_of_the_library_window_has_a_name))",
            // 2.1 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=stats::escape_says_that_the_card_closed_and_the_next_escape_gives_the_focus_to_the_books))",
            // 3.9 s of CPU (2026-12-19)
            " | (binary_id(ryn-ui-layout::checks) & test(=stats::the_story_plays_by_itself_and_a_pause_stops_it))"
        )
    };
}

/// The tests of the daily set.
pub const DAILY: &str = daily!();

/// The tests of the work container without the daily set: the filter of the step `nextest`
/// of the gate.
pub const NOT_DAILY: &str = concat!("not (", daily!(), ")");

/// The step of the daily set in the detector `gate` of `tools/repair`: the words of the
/// step `nextest` of the gate (`crate::land::GATE`) with [`DAILY`] for its filter.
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
