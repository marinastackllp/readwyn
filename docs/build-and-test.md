# Build and test

## The loops of a task

`docs/process.md`, "Work", names the loops. This section gives their commands in a Linux work container of the build server (`docs/platforms/vm-linux.md`, "The VM on the build server"). `box` below is `tools/readwyn-linux box`. Start each command as a background task: a command waits in a queue if every work container is in use.

- `box cargo` runs `box sync` first, so each cargo command builds the tree of the checkout. `box cargo nextest run` takes the profile `container` unless the command names a profile.
- The lease of a work container ends 1 hour after the last command, so the container and its `target` stay warm for the whole task.
- The tests run with cargo-nextest: each test in its own process, the tests of all binaries at one time (`.config/nextest.toml`). The profile `container` leaves out the tests that need what a work container does not have ("Tests that a work container skips").
- The time of the run of loop E, `box cargo nextest run --profile container --workspace` in a warm work container: the tests take 2,090 to 2,450 CPU-seconds. 20 runs on one commit (2026-12-18) took 182 s at the lowest load of the server, 273 s at the median, and 463 s at the highest.
- The owner accepts about 3 minutes for the tests of loop E with the 16 CPUs of a work container. The work containers keep 16 CPUs.

| Loop | Commands |
|---|---|
| A, code | Once for the task: `box watch -p CRATE --all-targets` (bacon in the work container). After each change: `box check` (the sync and the run of the watcher), and `box cargo nextest run -p CRATE -E 'test(NAME)'` for the one test. |
| B, fast gate | `box sync`, then `box cargo clippy -p CRATE... --all-targets`, and `box cargo nextest run --profile container -E 'FILTER'`. The filter names the tests that the change can affect, for example `rdeps(ryn-core)` (each crate that depends on `ryn-core`, and `ryn-core`), `package(ryn-view) & test(/reader::/)`, or `binary(checks)`. |
| C, UI | The layout snapshots of the changed screens: `box cargo nextest run --profile container -p ryn-ui-layout -E 'test(SCREEN)'`. Then `box build --capture` (only the capture binary), `SCREENS='SCREEN...' box capture`, and `tools/capture-diff compare` (`docs/platforms/vm-linux.md`, "The comparison with the approved captures"). Read the captures that it names, and compare them with the board. |
| E, full gate | `tools/land` (`docs/process.md`, "Landing on main"): `cargo fmt --all --check` and the tests of `ryn-repo-rules` on the host, then `box sync`, `box cargo clippy --workspace --all-targets -- -D warnings`, `box cargo build -p ryn-app --bin readwyn`, and `box cargo nextest run --profile container --workspace`, and clippy of the workspace in the macOS VM. `tools/land --dry-run` runs the same checks without the push. |
| J, journeys | Only for a change of a journey, of `tools/journeys`, or of `tools/ax-probe`, and when a task asks for it: `cargo run -p ryn-journeys -- run linux ID` and `cargo run -p ryn-journeys -- run macos ID`, each as a background task (`docs/journeys.md`, "How to run a journey"). Then release the lease of the desktop VM: `dc-lease release readwyn-linux-desktop --repo <worktree>`. |

### The time of a small fix

A small fix by one subagent takes 30 minutes or less, from the start of the subagent to the landing (the owner). The subagent runs loops A to C, and lands its branch with `tools/land`, which runs loop E.

### Tests that a work container skips

The comment of the profile `container` (`.config/nextest.toml`) gives each group of tests that it leaves out, and the reason. The Mac runs them, and the Linux desktop VM runs those that need a desktop session.

### Tests as a normal user

A work container runs its commands as root, and root reads and writes a file without permission. So a test of a missing permission skips as root, or checks less. The profile `container` starts each test that checks for the superuser as the user `nobody` (the wrapper `normal-user` of `.config/nextest.toml`), so the gate runs these tests fully. The other tests stay root: some of them write into the tree.

### Tests with a time budget

A test with a time budget (for example a name with `in_less_than`, `linear_time`, or `scale_linearly`) measures the CPU time of its work with `ryn_test_rules::cpu`, not the time of the clock. The module comment of `tools/test-rules/src/cpu.rs` and the doc comments of `ryn_test_rules::cpu::within`, `measure`, and `spent` give the measure and the rules of a budget.

### Checks that ran nothing

A check that ran nothing fails. It never passes as "all passed". The crate `ryn-test-rules` (`tools/test-rules`) holds the two rules.

- A test that cannot run on a platform by design uses `cfg` or `#[ignore = "reason"]`. A test that cannot run because a tool or a resource is missing calls `ryn_test_rules::skip` and returns: the doc comment of `skip` gives the skip line and `RYN_REQUIRE_ALL`.
- The Linux and Windows test runs of the wrappers set `RYN_REQUIRE_ALL=1`: `tools/readwyn-linux box cargo` for `nextest run` and `test`, the test run of `tools/readwyn-windows test`, `tools/readwyn-linux test` of the tart VM, and `tools/readwyn-vm test`. `tools/land` sets it for each check. A test run on the Mac host does not set it, so a Mac without a tool still runs the other tests. `box cargo nextest run` also gets `--no-tests=fail`: a filter that matches no test fails.
- A test or a tool of `tools/` that reads the source tree finds it with `ryn_test_rules::tree`, not with `env!("CARGO_MANIFEST_DIR")`: a `target/` that `git cow add` cloned keeps the binaries of another checkout, and cargo does not build them again. `tools/repo-rules` refuses a new `env!("CARGO_MANIFEST_DIR")` in a tool or a test. The tests that still use it are in the list `TESTS_ON_THE_TREE_OF_THE_BUILD` of `tools/repo-rules/tests/sources.rs`, and the list only gets shorter.
- The rule that reads a test log is `ryn_test_rules::log` (its module comment gives the rule), and its program `ryn-test-log`.
- libtest and nextest keep the output of a test that passed, so a skip line inside a test of a harness shows only with `--nocapture`. `RYN_REQUIRE_ALL` catches such a skip. The skip line catches a binary without a harness (`harness = false`), for example `window` of `ryn-ui`, which prints its skip line itself.

### Layout snapshots

`crates/ryn-ui-layout/tests/checks/snapshots.rs` draws the main screens on GPUI's test platform, without a window, and compares the tree of each screen for screen readers with its file in `crates/ryn-ui-layout/tests/checks/snapshots/`. Its module comment gives the rules and the steps to accept a change.

### The build in a work container

- A build in a work container runs with 16 jobs, and the server keeps its 8 build slots. The guide of the build server, outside this repository, gives the setting. A cold build of about 3 minutes is acceptable (the owner): a build is slower only while many builds run at one time.
- The work containers share one cache of rustc (`kache`). The owner chose kache, not sccache. It leaves out `ort-sys`: kache keys `ort-sys` by its arguments, not by the libraries that it bundles ("ONNX Runtime"), and a shared cache must not give a build an old library.
- Each dependency builds once in a build of `readwyn` and `capture`. The build dependency `naga` of `vendor/gpui` has the features of the `naga` of `wgpu` (`vendor/gpui/READWYN.md`, "The change: one build of naga"), and the secrets of Linux use `oo7` on the `zbus` 5 of GPUI (`docs/platforms/linux.md`, "The platform services").
- The workspace has no `cargo-hakari` (the owner). A workspace-hack names each dependency with the features of every build of the workspace, also of the tests: the app that ships would take the features of the dev-dependencies, for example `gpui` with `test-support` and `image` with the decoders of GIF, ICO, TIFF, and WebP. A dependency that builds twice is fixed at its source, and the shared cache and the warm `target` cover the other features of a test build.
- Cargo builds a dependency once for the host and the target only if both ask for the same features. If `cargo build --timings` shows a crate twice, compare the features of its two units.
- The cache keys an entry by the path of the target folder. Every work container builds in `/work/readwyn/target`, so a container gets the entries of the other containers. A build in another folder starts without them.

## Faults that a person found

The rule: `docs/process.md`, "A fault that a person finds". One line for each fault, oldest first: the date, the fault (with the id of its finding, if the repair run had it), the test that finds it now, and why no test found it before.

- 2026-12-20: in the Notebook, a press of the page link "p. 2" of a highlight at rest (screen reader) also deleted the highlight: the hidden actions lay under the link. Test: `a_press_of_a_control_of_a_highlight_at_rest_does_only_its_action` (`crates/ryn-ui-layout/tests/checks/notebook.rs`). Before: no test pressed a control of a row at rest through the tree of the screen reader, which GPUI does as a click.
- 2026-12-20: the build rows of `site/data/crates.csv` followed the host of `cargo tree`, so `tools/site seo` failed on Linux with the list of a Mac (`owner-site-crates-of-each-target-with-a-switcher-any`). Tests: `a_normal_dependency_follows_the_target_and_a_build_dependency_the_host` (`tools/site-tools/src/resolve_tests.rs`), `the_same_input_gives_the_same_file` (`tools/site-tools/src/crates_tests.rs`). Before: no test gave the generator the graph of another host.
- 2026-12-20: a landing waited only one time of 600 s for the macOS VM and then went through as "not checked" (`owner-landing-waits-ten-times-for-the-macos-vm-any`). Tests: `the_vm_in_wait_4_keeps_one_claim_in_the_queue_and_names_each_wait`, `a_vm_that_never_comes_ends_after_10_waits_with_the_rule_after_the_last_wait`, `ten_failed_claims_take_ten_full_waits` (`tools/land-tool/src/macos_tests.rs`). Before: no test let the VM stay away longer than one wait.
- 2026-12-20: the sandboxed macOS app left a `._<name>` file beside each file and folder that it made on a FAT e-reader, because the App Sandbox gave each one `com.apple.quarantine` (`owner-no-quarantine-files-on-an-e-reader-any`). Tests: `the_app_leaves_no_quarantine_file_on_an_e_reader` (`crates/ryn-app/tests/bundle.rs`), and the step "quit" of the journey `kindle-sync`. Before: no test read the entitlements for this, and `kindle-sync` named only the files that it expected.
- 2026-12-20: `tools/repair` could not record the answer of the owner to an escalated finding, and the task text of a finding of `owner` did not state the test and the note line that `tools/repair landed` needs (`owner-repair-tool-cannot-record-an-answer-of-the-owner-any`). Tests: `tools/repair-tool/src/store_answer_tests.rs`, `the_repair_task_of_a_finding_of_the_owner_states_the_test_and_the_note_line` (`tools/repair-tool/src/task_tests.rs`). Before: no test took an escalated finding back from the owner or read that task text.
- 2026-12-20: no test told apart the buttons of the import sheet in and outside the App Sandbox (`owner-import-sheet-sandbox-button-has-no-test-any`). Tests: `in_the_app_sandbox_the_import_asks_for_the_calibre_library` and `outside_the_app_sandbox_the_import_shows_the_folder_and_choose_another` (`crates/ryn-ui-layout/tests/checks/import.rs`). Before: the layout tests had no App Sandbox, and the journey `calibre-import` accepts both buttons.
- 2026-12-21: `cargo clippy -p gpui --all-targets` failed on the examples of `vendor/gpui` that take a dev-dependency, which cargo gives only to a member of the workspace (`owner-gpui-examples-fail-clippy-all-targets-any`). Test: `an_example_of_a_vendored_crate_takes_no_dev_dependency` (`tools/repo-rules/tests/manifests.rs`). Before: the gate lints only the members.
- 2026-12-21: the top doc of `tools/land-tool/src/lib.rs` named only `lease` as built on each system, not `daily`, the constants, and `dc_lease_program` (`owner-land-tool-lib-doc-names-only-lease-any`). Test: `the_top_doc_names_each_item_that_builds_on_each_system` (`tools/land-tool/src/lib_tests.rs`). Before: no test read the `#[cfg(unix)]` marks.
- 2026-12-21: `a_leftover_rollback_journal_rolls_back_in_the_copy_and_the_e_reader_keeps_its_files` (`tools/journeys/src/device/sql_tests.rs`) passed also if SQLite spilled no page (`owner-weak-test-leftover-rollback-journal-checks-no-spill-any`). Test: the same test now checks that the database file differs from its committed state and alone does not give the committed rows. Before: only a comment stated the spill.
- 2026-12-21: a screen reader press clicked a resize edge over a control behind a sheet, or through a custom element (`owner-a11y-custom-element-is-no-control-for-a-press-any`). Tests: `a_press_never_resizes_the_window_at_an_edge_over_the_control`, `a_press_does_not_click_through_a_control_of_a_custom_element` (`crates/ryn-ui-layout/tests/checks/screen_reader_press.rs`). Before: tests pressed only `div` controls.
- 2026-12-21: `write_vocab` (`VocabFiles::HotJournal`) and `ryn_fixtures::sqlite::write_hot_journal` each made a hot journal, the first with a fault (`owner-two-helpers-make-a-hot-journal-any`). Test: `the_database_file_alone_holds_the_change_and_an_open_gives_the_committed_rows` (`crates/ryn-fixtures/src/sqlite_tests.rs`). Before: no check finds a second helper.
- 2026-12-22: the watchdog of `watched` (`tools/repair-tool/src/macos.rs`) left its `sleep` alive until the limit after each command that ended in time: `kill $watchdog` ended only its subshell (`owner-repair-watchdog-leaves-its-sleep-process-any`). Test: `a_command_within_its_limit_leaves_no_process_of_its_watchdog` (`tools/repair-tool/src/macos_tests.rs`). Before: no test listed the processes of the group after the end.
- 2026-12-22: `ryn-site check` waited without end on an address with a fragment (`/acknowledgements/#crates-h`): from its second load, Chrome sends no load event, and the wait had no limit (`owner-site-check-hangs-on-an-address-with-a-fragment-any`). Tests: `each_load_of_an_address_with_a_fragment_ends_with_its_load_event`, `a_wait_for_an_event_that_never_comes_ends_at_the_limit`, `a_wait_ends_at_the_limit_also_while_other_messages_come`, `a_page_gives_the_name_of_its_screenshot` (`tools/site-tools/src/check_tests.rs`). Before: no test let Chrome answer a navigation by its own rule.
- 2026-12-22: after a SIGKILL of `ryn-land`, its macOS claim waited on as an orphan (`owner-land-tool-sigkill-leaves-an-orphan-claim-any`). Test: `a_sigkill_of_ryn_land_ends_its_claim_and_releases_the_lease` (`tools/land-tool/src/macos_tests.rs`). Before: no test killed the check.
- 2026-12-22: `land-check` and `landings` failed landed repairs on pre-fix landings (`owner-repair-detectors-with-a-window-count-landings-before-the-fix-any`). Test: `land_check_counts_only_the_landings_after_the_landing_of_a_finding` (`tools/repair-tool/src/detectors_tests.rs`). Before: no test landed a finding.
- 2026-12-22: the record of a landing kept only the first line of the error of a failed journey build, and no file kept the rest (`owner-journey-build-failure-keeps-only-the-first-line-of-the-error-any`). Tests: `a_failed_build_keeps_the_last_lines_of_its_error_in_the_record` (`tools/land-tool/src/journey_tests.rs`), `a_failed_step_of_the_build_keeps_its_whole_error_in_the_run_folder` (`tools/journeys/src/host_tests.rs`). Before: the tests gave the note one line of error.
- 2026-12-22: on Linux, a Kindle load during an eject showed "read-only" (`owner-kindle-eject-on-linux-shows-read-only-alert-any`). Test: `a_load_of_a_kindle_that_udisks_just_unmounted_says_that_it_left` (`crates/ryn-device-sync/src/send_to_device_books_at_an_eject_tests.rs`). Before: the load had no probe, and no test probed a folder that refuses its list.
- 2026-12-22: a macOS test that is ignored or gone kept its finding `open` or `landed`: a run of its group passed only the tests that it named `ok` (`owner-repair-finding-of-a-test-that-no-longer-runs-never-ends-any`). Test: `a_group_that_ran_to_its_end_confirms_a_test_that_is_ignored_or_gone` (`tools/repair-tool/src/macos_tests.rs`). Before: no test gave a run without the test of a finding.
- 2026-12-22: the sandboxed app gave a calibre library and a system file a read-write bookmark (`owner-calibre-and-cli-folders-get-a-read-write-bookmark-any`). Tests: `the_calibre_library_of_the_import_gets_read_only_access` (`crates/ryn-view/src/import/actions_tests.rs`), `each_bookmark_keeps_the_access_of_its_feature` (`crates/ryn-platform/src/access_tests.rs`). Before: no test saw the access.
- 2026-12-22: the step "quit" of `kobo-sync` and the fault runs E and K of `kobo-sync` and `kindle-sync` checked only named files, so an extra file on the e-reader passed (`owner-kobo-sync-check-lists-only-books-any`). Test: `each_run_with_an_e_reader_lists_each_file_of_the_volume` (`tools/journeys/src/journey_tests.rs`); these runs now list each file of the volume. Before: no test read which files a journey checks.
- 2026-12-22: on Linux with X11, typed capitals landed on the wrong letters (a newcomer test): a key came back late from the input method and took the Shift of that moment. Tests: `readwyn_late_key_tests` (`vendor/gpui/src/platform/linux/x11/event.rs`). Before: no test gave a key after a change of Shift, and the typing tool of the strangers hid the fault with pauses.
- 2026-12-22: a delete of a highlight in the reader had no message and no Undo. Test: `each_way_to_delete_offers_the_undo` (`crates/ryn-ui-layout/tests/checks/reader_highlight_undo.rs`). Before: only the Notebook had a test.
- 2026-12-22: the bar of a highlight stayed over another page and deleted a highlight that nobody saw. Tests: `a_panel_that_opens_closes_the_bar`, `the_bar_goes_with_the_page_of_its_highlight` (`crates/ryn-ui-layout/tests/checks/reader_highlight_bar.rs`). Before: no test changed the pages under an open bar.
- 2026-12-22: on the landing page of the website, the mark of Listen did not follow the voice: the page took the time of a word from the number of its letters, up to 0.8 s wrong. Test: `each_word_of_the_narration_has_its_time` (`tools/repo-rules/tests/documents.rs`). Before: the checks of the page looked at one mark, not at its time in the recording.
- 2026-12-22: the Natural English voices read "child’s." as "child" and the letter "S". Test: `a_possessive_before_a_mark_is_one_word` (`crates/ryn-tts/src/phonemes_tests.rs`). Before: no test read the sounds of an apostrophe.
- 2026-12-22: on X11 with a German input source, `ß`, `ä`, `€`, and the dead acute key closed the app, as did Korean: the decoder of the text of an input method gave an error, and `zed-xim` panics on it. Tests: `crates/ryn-platform/tests/compound_text.rs`. Before: no test gave the decoder the bytes of Xlib.
- 2026-12-22: after a jump from the contents panel, the reader offered no way back. Test: `a_jump_from_the_contents_panel_offers_the_way_back_and_back_uses_it` (`crates/ryn-ui-layout/tests/checks/reader_jump_back.rs`). Before: only a search and a link had a test of the way back.
- 2026-12-22: after a send, only a message of a few seconds said to eject the Kobo. Test: `the_card_says_how_many_books_the_eject_adds` (`crates/ryn-view/src/sync/state_card_hints_tests.rs`). Before: only the message had a test.
- 2026-12-22: with two e-readers, nothing said that the card shows one of them. Test: `the_card_says_that_more_e_readers_are_connected` (the same file). Before: each test had one device.
- 2026-12-22: Sync said "Up to date" for a device without a book of the library. Test: `the_cards_say_that_no_book_is_on_both_sides` (`crates/ryn-view/src/sync/mod_tests.rs`). Before: each test shared a book.
- 2026-12-22: the welcome page said "another device" for another computer. Test: `the_way_to_other_libraries_says_another_computer` (`crates/ryn-ui-layout/tests/checks/first_run.rs`). Before: no test read the words.
- 2026-12-22: the dictionary download stopped at a server that it could not reach. Test: `the_second_address_serves_when_the_first_cannot_be_reached` (`crates/ryn-core/tests/checks/dictionaries.rs`). Before: only a missing file tested the second address.
- 2026-12-22: "Try again" of the dictionary seemed to do nothing. Test: `try_again_says_that_it_tries_again` (`crates/ryn-view/src/reader/lookup_tests.rs`). Before: no test pressed it twice.
- 2026-12-22: the note editor of the reader dropped a typed note at a press beside it or a jump (`owner-data-loss-note-editor-of-the-reader-drops-a-typed-note-any`), the close of the book (`owner-data-loss-closing-the-book-drops-a-typed-note-any`), and "Close the Book" (`owner-data-loss-menu-item-close-the-book-drops-a-typed-note-any`). Test: `only_cancel_and_escape_drop_a_typed_note` (`crates/ryn-ui-layout/tests/checks/reader_highlight_bar.rs`). Before: tests typed a note only before a resize.
- 2026-12-22: in the Notebook and on the book screen, a failed Undo of a delete lost the highlight (`owner-data-loss-undo-of-a-highlight-in-the-notebook-goes-after-one-failure-any`). Test: `an_undo_that_fails_stays_in_the_toast_of_the_window` (`crates/ryn-ui-layout/tests/checks/book_highlights.rs`). Before: only the reader had this test.
- 2026-12-23: the save of "Fetch missing details" stored nothing if the cache file of one ticked cover was gone (`owner-data-loss-fetch-missing-details-saves-nothing-if-one-cover-file-is-gone-an-da7c75ab`). Test: `applying_the_review_saves_the_other_fields_and_books_when_one_cover_file_is_gone` (`crates/ryn-core/tests/checks/health_fetch.rs`). Before: only "Find better covers" had a test with a cover file that is gone.
- 2026-12-23: in the Notebook, a failed Undo of a delete hid the Undo of a newer delete (`owner-data-loss-failed-undo-of-a-highlight-hides-the-undo-of-a-newer-delete-any`). Test: `a_failed_undo_keeps_the_undo_of_a_newer_delete` (`crates/ryn-ui-layout/tests/checks/book_highlights.rs`). Before: each test deleted one highlight.
- 2026-12-23: a quit or a close of the window lost a typed note of the reader (`owner-data-loss-quit-with-the-note-editor-open-drops-the-typed-note-any`). Test: `the_end_of_the_app_stores_the_typed_note` (`crates/ryn-ui-layout/tests/checks/reader_highlight_bar.rs`). Before: only the held toasts had a quit test.
- 2026-12-23: in the reader, a failed store of a note lost the text (`owner-data-loss-failed-store-of-a-note-loses-the-typed-text-any`). Tests: `crates/ryn-ui-layout/tests/checks/reader_note_unsaved.rs`. Before: no test let that store fail.
- 2026-12-23: in the reader, a failed Undo was lost if the book closed before the reply (`owner-data-loss-reader-loses-the-undo-of-a-highlight-if-the-book-closes-before-t-cf187f7a`), and hid a newer Undo (`owner-data-loss-reader-failed-undo-of-a-highlight-hides-the-undo-of-a-newer-dele-5bed82eb`). Tests: `an_undo_that_fails_after_the_book_closed_shows_in_the_window`, `a_failed_undo_keeps_the_undo_of_a_newer_delete_in_the_reader` (`crates/ryn-ui-layout/tests/checks/reader_highlight_undo.rs`). Before: no test.

## The targets `window` and `capture`

- `cargo check --workspace --all-targets` compiles the targets `window` and `capture` of `ryn-ui`, and `cargo clippy --workspace --all-targets` checks them. A plain `cargo test` also starts them.
- Each target opens a window only if its variable is set: `RYN_WINDOW_TESTS` for `window`, `RYN_CAPTURE` for `capture`. If not, it exits with status 0. The check is the first statement of `main`. `crates/ryn-ui/tests/boundary.rs` checks this, and it checks that the VM scripts set the variables.
- Only the VM scripts set these variables. `tools/readwyn-vm test` sets `RYN_WINDOW_TESTS=1`. `ryn-vnc capture` (`tools/vnc/src/capture.rs`), the driver of `tools/readwyn-vm capture` and `tools/readwyn-linux capture`, sets `RYN_CAPTURE=1`.
- The target `window` runs only on macOS. On Linux it only compiles: the function `wheel_notch_at` needs AppKit.

## Run the tests

- `cargo test` runs the host tests. It does not run `ryn-app --test read_capture` and `ryn-app --test perf`, because these targets have `test = false`. It runs the hardening tests and the regression tests of the fuzz inputs, but it does not build the fuzz targets and does not run `cargo mutants` (`docs/fuzzing.md`, "Hardening tests").
- `cargo test -p ryn-ui-layout` runs the headless layout tests. They draw the library window on the test platform of GPUI, which opens no window, and check the bounds of the elements that have a debug selector. The test platform gives every character the same width.
- `tools/readwyn-vm test` builds `ryn-ui --test window` and `crates/ryn-render3d/tests/frame_commands.rs` on the host and runs them in the tart guest. `tools/readwyn-vm capture` and `tools/readwyn-vm read-capture` run the captures (`docs/platforms/vm-macos.md`, "Wrapper script"). Compare each PNG with the board of the same screen and theme. A lookup capture also writes `OUT/<theme>-<screen>.txt` with the bounds of the popover (`POPOVER x y width height`): crop the popover with these bounds before the comparison.
- The conversion tests of `crates/ryn-convert/tests/` read `corpus/` ("The private files") and run external tools: `epubcheck`, `kindling-cli`, and the `leotaku/mobi` wrapper in `.tools/` (`tools/fetch-tools` fills it), calibre's `ebook-convert` at `/opt/homebrew/bin/ebook-convert`, and `java`. They keep the outputs of the tools in `target/ryn-convert-cache`, keyed by the content of the input. `ryn-pdf-eval/tests/pdf_corpus.rs` does not run calibre: it reads `corpus/pdf/baseline.json`, which `tools/pdf-baseline` makes.
- The parser tests of `ryn-dict` read recorded Dictionary Services output in `crates/ryn-dict/tests/fixtures` ("The private files"): `ode` from the host and `noad` from the VM. `cargo run -p ryn-dict --example record -- DIR` records them again. For `noad`, run the example binary in the guest. The tests in `crates/ryn-dict/src/macos.rs` ask the macOS Dictionary of the computer that runs them.
- No test makes a live network call. The metadata sources and the sync service use `ryn_http::FakeHttp`.
- `cargo test -p ryn-render3d` renders offscreen with Metal and opens no window, so it runs on the host. On the paravirtual Metal driver of a VM, three tests do not check their limit: the two upscale tests of `crates/ryn-render3d/tests/grade.rs`, and the CPU limit of `a_frame_of_sixty_thousand_books_costs_little_cpu`. A real GPU and lavapipe check them. `RYN_RENDER3D_OUT=<folder>` keeps the image of each test as a PNG.
- `node prototypes/library-3d/check.mjs` checks the generator of the 3D library prototype. It needs `.design-cache/spines/data/`.

### The sample books

`crates/ryn-fixtures` makes the sample books of the checks of the screen readers, of links and footnotes, of maths, and of read-along audio. Their text is synthetic, so they need no download.

- "The Keeper's Almanac" (`ryn_fixtures::structure`) has each part of a page that a screen reader reads, and the two copies of the accessibility claims (`ryn_fixtures::claims`) have its text. "The Night Crossing" (`ryn_fixtures::narration`) has media overlays. The module comments of `crates/ryn-fixtures/src/main.rs` and of each module give the commands and the steps in the VMs.

## The private files

The test books (`corpus/`), the Kindle data of a real person, the recorded dictionary entries of `ryn-dict`, two fuzz inputs, the notes of the e-readers, and the stack file of the website are not in this repository: their licences or their content allow no public copy. The private repository `marinastackllp/readwyn-private` holds each file at the path that it would have in this tree. Its `AGENTS.md` gives the rules for these files.

- `tools/private-files.commit` names the commit of the private repository that this tree needs. `tools/private-files fetch` clones the private repository to the folder `readwyn-private` beside the main checkout, if that clone is missing, and writes the files of the commit to `~/.local/share/readwyn-private/<commit>/`. Each checkout and each worktree of the machine reads that folder.
- `ryn_test_rules::private` is the one helper that finds a private file. Its module comment gives the variable `READWYN_PRIVATE`, the folder of the files in a work container and in each VM, and the reason for a fetch in place of a git submodule.
- Without the private files, `cargo build --workspace` passes, and a test that needs a private file prints `skipped:` with the cause: it did not run ("Checks that ran nothing"). With `RYN_REQUIRE_ALL=1`, that test fails with the cause, so no test is skipped on a machine of the project.
- To change a private file: commit and push in the clone, write the new commit hash to `tools/private-files.commit`, run `tools/private-files fetch`, and land. A tool that writes a private file writes to the clone.

## Free space for the upload tests

The upload tests of `ryn-server` (the library and `tests/protocol.rs`) and `ryn-client` (`tests/two_macs.rs`) use the real volume of the temporary folder. An upload must leave `server::UPLOAD_RESERVE_PERCENT` (5 %) of the volume free (`docs/engine/server.md`). If the host has less free space, about 29 of these tests fail with "Mac A is almost out of space." Check `df -h` before you read these failures as faults of the code.

## Git worktrees

- A new git worktree has no `.tools/`, because `.gitignore` ignores it. The conversion tests then fail with "… is missing: run tools/fetch-tools". Link the folder of the main checkout: `ln -s <main checkout>/.tools .tools`.
- In `readwyn-linux`, a worktree can see a folder `.tools` of an earlier overlay with empty model folders, instead of the link of the worktree. The tests of `ryn-scene3d` then find no models ("3D library: model ...: No such file or directory"). `no_room_shows_the_same_thing_twice_with_the_same_turn_and_size` and `the_floor_is_darker_at_the_foot_of_each_thing` then fail. Copy the models into that folder in the guest first. A copy at the path of the link does nothing. `find .tools/library3d/ -name '*.gltf' | wc -l` in the guest must give 58.
- `.git/info/exclude` names `.design-cache/` as a folder, so a symbolic link `.design-cache` in a worktree is not ignored. Leave the link out of a commit: `git add -A -- . ':!.design-cache'`.

## The tools of the repository

A tool of the same kind of job is a command of an existing crate, not a crate of its own: `tools/serve` serves a folder and the design boards (`--boards`), `tools/make-fonts` makes the fonts of the UI and of the scripts (`scripts`), and `tools/make-brand` makes the brand assets and the device drawings (`devices`).

## The profile dist

- `[profile.dist]` of `Cargo.toml` builds what ships: `tools/make-app` builds the app and the Quick Look library with it into `target/dist/`. The comment of the profile gives its settings and the reason for opt-level 3.
- The Quick Look extension ships without symbols. The comment of its build in `tools/make-app` gives the steps (docs/reading/reader.md, "Quick Look").
- `Contents/Helpers/espeak-ng` is for arm64 only and stripped (`docs/reading/listening.md`, "Text to sounds").
- The app binary has no ring: `ryn-http` gives ureq the crypto of aws-lc-rs, which the protocol uses too (`ryn_protocol::tls`).
- The regex Unicode tables stay (about 0.35 MB): the subword pattern of `vendor/misaki-rs/src/g2p.rs` uses `\p{L}`, `\p{Lu}`, and `\p{Ll}`, other patterns use `\S` and `\d`, and `kitoken` reads its patterns from the tokenizer of a model.
- The comments of `MACOSX_DEPLOYMENT_TARGET` in `tools/make-app`, of `FONTS` in `crates/ryn-ui/src/fonts.rs` (a `static`, not a `const`), and of `crates/ryn-tts/build.rs` (LTO) give three traps of the build.

## Crash reports

- A crash report of App Store Connect names the functions and the lines only with the dSYM of the binary that crashed. The two dSYMs are `target/dist/readwyn.dSYM` (the app) and `target/dist/ReadwynPreview.dSYM` (the Quick Look extension). Each has the UUID of its binary (`dwarfdump --uuid`).
- Trap: the cache of rustc of this Mac (`kache`) makes an empty dSYM for a program that it caches. `tools/make-app` therefore builds the programs without the cache, and stops if a dSYM of the profile dist has no function. Its comment gives the signs and the remedy. The dSYM of the app has about 223,000 functions (about 225 MB).
- `tools/make-app --store` writes each build into an archive of Xcode, `~/Library/Developer/Xcode/Archives/<date>/Readwyn <build>.xcarchive`, with the signed app, the two dSYMs, and `Info.plist`. The comment of the archive in `tools/make-app` gives why. One archive takes about 290 MB.
- To symbolicate an address by hand: `atos -o <archive>/dSYMs/readwyn.dSYM/Contents/Resources/DWARF/<file> -arch arm64 -l <load address> <address>`.
- A report of the panic hook gives the load address of the binary ("Load address") and its UUID ("UUID") (`ryn_platform::crash::report_text`). The UUID names the dSYM of the build (`dwarfdump --uuid`). Give the load address to `-l` of `atos`, and each address of the backtrace after it. In a binary of the profile dist the backtrace has no names, because the binary has no symbols.

## The Mac App Store build

`tools/make-app --store` makes the store build and the installer package `target/dist/Readwyn.pkg`. The comment at the top of `tools/make-app` gives the variables that it needs. Only the owner's Mac has the files of the signing.

- The untracked `.env` holds the key ID and the issuer ID of the App Store Connect API, the team ID, the two signing identities, and the keychain `readwyn-signing.keychain-db` with its password. The keychain holds the identities "Apple Distribution" and "3rd Party Mac Developer Installer" and the intermediate certificate WWDR G3 (`AppleWWDRCA-2030.cer` of Xcode). Its key partition list lets `codesign` and `productbuild` sign without a prompt.
- The untracked `.tools/store/` holds the private keys, the certificates, and the profiles "Readwyn Mac App Store" (`com.readwyn.Readwyn`) and "Readwyn Quick Look Mac App Store" (`com.readwyn.Readwyn.preview`). The certificates and the profiles expire on 2027-11-15. The program of the accent icon helpers (`com.readwyn.Readwyn.icon`), espeak-ng, and the Dock tile plug-in have no restricted entitlement and need no profile.
- `tools/app-store` calls the App Store Connect API with the team key. The API cannot create an app record (`POST /v1/apps` gives 403): the owner creates it in App Store Connect. The app record has the Apple ID `6835218688` and the SKU `readwyn-mac`.
- Upload: `xcrun altool --upload-package target/dist/Readwyn.pkg -t macos --apple-id 6835218688 --bundle-id com.readwyn.Readwyn --bundle-version <CFBundleVersion> --bundle-short-version-string <version> --apiKey <key ID> --apiIssuer <issuer ID>`. Each upload needs a higher `CFBundleVersion` (`tools/make-app` makes one from the minute of the build).
- `macos/store/en-US/` holds the text of the listing, one file for each field of App Store Connect. `macos/store/privacy-label.md` holds the answers of the privacy label.
- A screenshot of the listing is a 1280 × 800 PNG of `tools/readwyn-vm capture` in the light theme. It shows no art of a third party (App Review guideline 5.2.1). The covers of the sample books are drawings of Readwyn (`docs/ui/design-assets.md`), so a capture of each screen can be in the listing. The listing has `reader`, `lookup`, `reader-listen`, `sync`, `library-3d-walk`, and `comic-spread`.

## The languages of the bundle

macOS draws its own parts of the app (the open and save dialogs, the items that AppKit adds to the menus, for example "Emoji & Symbols") in a language of the app only if the bundle declares that language. System Settings › General › Language & Region › Applications lists only an app that declares two or more languages. `tools/make-app` declares each folder of `locales/` with `tools/language-declarations` (`docs/ui/text.md`, "The declarations to the systems"). The module comment of `tools/language-declarations/src/macos.rs` and its keys (`APP_KEYS`, `PREVIEW_KEYS`) give the files and the keys.

- The app writes the language of Settings › Language to the key `AppleLanguages` of its own domain, as System Settings does (`crates/ryn-platform/src/languages.rs`). macOS then draws its parts in that language, if the bundle declares it.
- Check in the macOS VM: choose a language of the app in Settings, start the app again, and open the open dialog and the Edit menu. Both are in that language. The language list of System Settings shows the app with its languages.

## The log of the app

GPUI and the crates of Readwyn log their errors through the crate `log` (for example `log_err`). By default the app installs no logger. `READWYN_LOG` writes them to stderr (`crates/ryn-app/src/logger.rs`). Use it for a check in a VM, with stderr in a file.

## The developer knobs

A release build that testers get does not change its behavior because of an environment variable. A variable for a check or a debug run is a knob: `ryn-knobs` holds its name (`ryn_knobs::Knob`), and `Knob::var` reads it only in a build that reads the knobs (`ryn_knobs::ON`). The module comment of `crates/ryn-knobs/src/lib.rs` gives the builds that read the knobs, the builds that ship, and the other reads of the environment.

The knobs are `RYN_PAGE_TURN_MS`, `RYN_LANGUAGE`, `READWYN_UPDATE_URL`, `READWYN_HOST_IDLE`, `READWYN_HOST_HOLD_JOBS`, `RYN_TTS_PRONUNCIATION`, `READWYN_ONNXRUNTIME`, `READWYN_ESPEAK`, `READWYN_ESPEAK_DATA`, `READWYN_LIBRARY3D_ASSETS`, `READWYN_3D_PAGES_OUT`, `READWYN_3D_RUN`, `READWYN_3D_LIBRARY`, `READWYN_3D_RUN_OUT`, `READWYN_3D_RUN_MINUTES`, `READWYN_3D_RUN_STAY`, `READWYN_3D_RUN_LEAVE`, and the looks of the 3D library `RENDER_FINE_DETAIL`, `RENDER_VIEW_METERING`, `RENDER_VIEW_KEY`, `RENDER_SHADOW_SATURATION`, `RENDER_BLOOM`, `RENDER_CA`, `RENDER_DISTORTION`, and `RENDER_SOFTNESS` (`ryn_knobs::ALL`). The doc comment of each constant of `ryn-knobs` gives what the knob does. A search of the name gives the tools and the tests that set it.

These variables stay out of `ryn-knobs`:

- `READWYN_LOG`, `READWYN_POINTER_LOG`, and `RYN_BAKE_LOG` write a log to standard error and change nothing else ("The log of the app").
- `READWYN_LIBRARY` is a feature of `readwyn-cli`: its help names it (`docs/engine/cli.md`).
- `RYN_TEST_PANIC` (`crates/ryn-ui/src/lib.rs`) and `RYN_AX_LOG` (`vendor/accesskit_macos/src/log.rs`) are read only in a debug build (`cfg(debug_assertions)`). A release build with the feature `knobs` has no such code either.
- GPUI (`vendor/gpui`) reads its own variables on Linux and Windows: `ZED_HEADLESS`, `GPUI_X11_SCALE_FACTOR`, `ZED_DEVICE_ID`, `ZED_PATH_SAMPLE_COUNT`, `ZED_FONTS_GAMMA`, `ZED_FONTS_GRAYSCALE_ENHANCED_CONTRAST`, and `GPUI_DISABLE_DIRECT_COMPOSITION`. They are the remedies of GPUI for a display or a GPU, and the macOS build reads none of them.
- The variables of the tests (for example the children of the stack tests, `RYN_IMAGE_WRITE`, `RYN_KINDLE_MOUNT`) are in test code only. The name of the variable of a child process gives what its test checks, for example `RYN_XML_DEEP_NESTING_CHILD`.

## ONNX Runtime

- The build that ships links an ONNX Runtime with only the operators of the voices, without CoreML and without telemetry. `tools/make-app` gets it from `tools/ort-build` and sets `ORT_LIB_LOCATION`; `ort-sys` then links its static libraries instead of the library of pyke. A debug build, `cargo test`, and the Linux packages keep the libraries of pyke and of the package.
- The module comments of `tools/ort-build/src/main.rs` and `tools/ort-build/src/lib.rs`, and `ort_build::BUILD_OPTIONS`, give the commands, the list of the operators, the steps for a new voice, and the options of the build. Its comments give the traps of `kache`, `re2`, and CMake.
- The library of pyke is built for macOS 13.4 and has CoreML. This library is built for macOS 11, as `macos/Info.plist` says.

## Work with many agents

Use subagents when the task needs them. A large review (for example a fuzz target for every parser) splits into two kinds of step. A workflow runs at most 8 agents at one time on this host.

- **Workers** read code, write code and tests, and judge results. A worker never runs `cargo`, `rustc`, `cargo fuzz`, or `cargo mutants`. A worker that cannot compile its code reads the signatures, the types, and the existing tests of the code that it calls. A worker writes only new files of its own (for example `<module>_<what_it_checks>_tests.rs`), and returns what it needs in other files (the wiring of the gate) as structured output.
- **The exception for small workflows:** in a workflow of at most 4 workers, a worker in its own git worktree may run `cargo check -p` of its crate and its own tests, through `tools/readwyn-linux box cargo`. Each such worker takes a work container and a build slot, so a larger workflow keeps the build gates.
- **The test files stay one file for each check** (the owner). A test file is not merged into the test file of its module: parallel branches then add no lines to the same file, and a merge gives no conflict. An agent leaves the tests out of a search with the glob of `docs/map.md`, "The search".
- **Build gates** are the only steps that build, test, fuzz, or run mutants, except under the exception for small workflows. A gate runs at a checkpoint, after every worker of a round returned, and builds the work of all of them at once. Scripts of the gate do the wiring (`Cargo.toml`, `mod` lines, the fuzz `Cargo.toml`, `.cargo/mutants.toml`) from the outputs of the workers. Only one gate runs at a time. The gate sends each compile error to a repair worker that owns the file.

## Panics

- The production code is the library and binary targets of `crates/`, built without `cfg(test)`. `ryn-fixtures`, `ryn-pdf-eval`, `ryn-render3d-demo`, and `tools/` are not production code.
- If real input or a failed call can reach a site, the site returns an error. Real input is a file, a network message, a database row, an environment variable, a path, or a user action. A failed call is I/O, a thread start, serialization, or FFI.
- If a site cannot fail, it states why: an `.expect` message names the invariant, and a `panic!` or an `unreachable!` has the reason.
- The locks of small state are `parking_lot` locks. The lock of `Store` is a `std` lock: `lock_store` of `crates/ryn-host/src/store.rs` maps a poisoned lock to the error of the call.
- A reply of a paired server is real input: the server can be another version or another implementation. The client checks a reply where it enters, if one check covers the sites that use it (for example `ryn_api::reading_place::runs_fit` in `Wired::reader_chapter`), and else each site uses `get`, `checked_*`, or `saturating_*`.
- A value of the library data (seconds, word counts, timestamps, counts) can be at the end of its type in a damaged cache, a hostile log, or a reply: a sum or a rounding of such a value saturates. `Cache::stats_sessions` and `Cache::stats_books` cap the values that they read at `MAX_SECONDS` and `MAX_SAMPLE_AMOUNT`.
- `spread.page == usize::MAX` is "the last spread" of a chapter that is not resolved yet. A site that adds to the page uses `checked_add`, or resolves the spread first (`resolve_last_spread`, `ryn_view::reader::pages::spread_need`).
- The audit of the panic sites: each site that the lints below flag gets one class. (1) Real input can reach it and make it panic, or overflow so that a release build gives a wrong result. (2) It cannot fail, for a named reason. (3) A `catch_unwind` or a fuzz target already covers it; a site of the UI thread is never covered by a fuzz target alone. A separate check confirms each site of class 1 before its fix, and the fix has a test that fails before it. Each confirmed site has a test (`docs/fuzzing.md`, "Hardening tests"). These lints are not in `Cargo.toml`. Run the audit again after a large change:

  ```bash
  cargo clippy -p <each production crate> --message-format=json -- -W clippy::indexing_slicing -W clippy::string_slice -W clippy::arithmetic_side_effects -W clippy::panic -W clippy::expect_used -W clippy::unreachable -W clippy::integer_division
  ```

  The lints flag integer arithmetic only, not `f32` or `f64`. Most sites of the parsers (`ryn-formats`, `ryn-convert`) cannot fail: the fuzz targets made them check each length and offset.
- The panic hook and its traps (a panic that does not unwind, `PanicHookInfo::can_unwind`, the hook that must not panic): the module doc of `crates/ryn-platform/src/crash.rs`, `install`, `on_panic`, and its module `abort`.
- A debug build panics on purpose if `RYN_TEST_PANIC` is set, for the check of the hook in the VM (`docs/platforms/vm-macos.md`, "The panic hook"). A release build has no such code, also with the feature `knobs`.

## Numeric casts

- In `ryn-store`, `ryn-core`, `ryn-convert`, and `ryn-formats`, an `as` cast is used only if it cannot lose a value on real input. If a value can overflow or lose its sign, use a checked conversion (`try_from`, `checked_*`, `saturating_*`) and return an error or a clamped value.
- This rule does not apply to the 3D crates (`ryn-render3d`, `ryn-scene3d`, `ryn-library3d`).

## Comments

- Keep a comment only if a reader needs it: the reason for a decision, a hidden invariant, a platform trap, a `SAFETY` note, a pointer to a document or a board, or a doc test.
- Do not write a comment that the code already says, or an explanation that nobody needs.
