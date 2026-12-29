macro_rules! daily {
    () => {
        concat!(
            "(binary_id(ryn-convert::checks) & test(=mobi_out::every_source_epub_converts_to_mobi6_with_the_same_text))",
            " | (binary_id(ryn-core) & test(=hosts::health::tests::the_panel_of_a_library_of_60000_books_opens_in_less_than_1_s))",
            " | (binary_id(ryn-dict) & test(=wordnet::lmf::bounds_tests::sec_a_file_that_inflates_far_more_than_xml_fails_early))",
            " | (binary_id(ryn-dict::checks) & test(=wordnet::a_lookup_in_a_large_index_takes_a_few_milliseconds))",
            " | (binary_id(ryn-library3d::checks) & test(=layout::collision_sweep_of_each_tier))",
            " | (binary_id(ryn-library3d::checks) & test(=movement::collision_sweep))",
            " | (binary_id(ryn-make-brand::bin/ryn-make-brand) & test(=covers::tests::the_covers_are_the_committed_files))",
            " | (binary_id(ryn-make-brand::bin/ryn-make-brand) & test(=tests::the_committed_large_app_icons_are_what_the_program_makes))",
            " | (binary_id(ryn-quicklook::checks) & test(=preview::the_header_gives_the_size_of_each_cover_of_the_corpus))",
            " | (binary_id(ryn-render3d::checks) & test(=docs::the_documentation_of_the_crate_has_no_warning))",
            " | (binary_id(ryn-scene3d::checks) & test(=scene::the_light_map_of_a_hall_keeps_its_detail))",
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
        "--package=*",
        "--package=gpui",
        "--package=taffy",
        "--package=accesskit_atspi_common",
        "--package=misaki-rs",
        "-E",
        DAILY,
    ],
);

#[cfg(all(test, unix))]
#[path = "daily_tests.rs"]
mod tests;
