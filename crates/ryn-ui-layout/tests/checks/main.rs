//! The headless layout checks of the `ryn-ui` screens. One binary for
//! the crate, so that GPUI links once. Each module is the checks of one screen or one
//! topic. Two files are binaries of their own, because they change the state of the
//! process for the tests beside them: `tests/languages.rs` sets the language of the
//! process, and `tests/reader_fonts.rs` adds fonts of the reader (`docs/ui/gpui.md`, "Added
//! fonts in a test").

#[path = "../common/mod.rs"]
mod common;

mod accessibility;
mod add_progress;
mod book;
mod book_highlights;
mod book_loading;
mod book_remove_device;
mod book_review_unsaved;
mod book_send_again;
mod chrome;
mod comic;
mod cover_rings;
mod edit;
mod edit_menu;
mod edit_typed_names;
mod first_run;
mod first_run_reader_settings;
mod health;
mod health_failed_fetch;
mod import;
mod import_into_library;
mod import_over_a_sheet;
mod job_notice;
mod library;
mod library3d;
mod library_boards;
mod library_book_menu;
mod library_device;
mod library_filters;
mod library_remove_undo;
mod library_search;
mod library_series;
mod library_toolbar;
mod library_window;
mod listen;
mod many;
mod menus;
mod notebook;
mod notebook_typed_notes;
mod omnibus;
mod pairing;
mod quit_by_the_system;
mod quit_while_importing;
mod quit_with_unsaved_details;
mod reader;
mod reader_apps;
mod reader_bookmarks;
mod reader_contents;
mod reader_find;
mod reader_full_screen;
mod reader_highlight_bar;
mod reader_highlight_undo;
mod reader_highlights;
mod reader_jump_back;
mod reader_listen_start;
mod reader_look_up;
mod reader_notes;
mod reader_opened_file;
mod reader_page;
mod reader_scroll;
mod reader_scroll_keeps_place;
mod reader_shapes;
mod reader_text_panel;
mod review;
mod save_that_fails;
mod screen_reader_gaps;
mod screen_reader_press;
mod screen_reader_sweeps;
mod scroll;
mod settings_appearance;
mod settings_ereaders;
mod settings_libraries;
mod settings_other_devices;
mod settings_reading;
mod settings_reading_services;
mod settings_tabs;
mod shelves_by_hand;
mod shortcuts;
mod smart_shelves;
mod snapshots;
mod stats;
mod sync;
mod text_field_undo;
mod text_fields;
mod timers;
mod toast;
mod toast_stack;
mod updates;
mod widgets;
