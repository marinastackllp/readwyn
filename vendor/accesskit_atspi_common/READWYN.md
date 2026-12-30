# accesskit_atspi_common 0.21.1 with the Readwyn patch

This folder is accesskit_atspi_common 0.21.1 from crates.io (MIT OR Apache-2.0, as its `Cargo.toml` states) with thirteen changes. The workspace uses it through `[patch.crates-io]` in the root `Cargo.toml`. `accesskit_unix` uses it for the AT-SPI tree of GPUI on Linux (`vendor/gpui/READWYN.md`, "A tree for screen readers"). The package of crates.io has no licence file. The files `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE.chromium` (the parts that come from Chromium), and `AUTHORS` of this folder come from the tag `accesskit_atspi_common-v0.21.1` of https://github.com/AccessKit/accesskit.

The step `nextest` of `GATE` (`tools/land-tool/src/land.rs`) runs the tests of the crate. To run them alone: `cargo nextest run -p accesskit_atspi_common --lib`.

## The change: the level of a heading

accesskit_atspi_common 0.21.1 gives a heading the AT-SPI role `Heading` without its level. Orca, as a browser gives it, reads the level from the object attribute `level`. The patch adds the attribute `level` to the attributes of a node of the role `Heading` with a level.

The changed file is `src/node.rs`, in `NodeWrapper::attributes`, with the test `a_heading_gives_its_level_as_an_attribute` in the module `readwyn_tests` at the end of the file. The change carries a comment that starts with "Readwyn:".

## The change: the words of a value

accesskit_atspi_common 0.21.1 gives a node with a number (a slider, a progress bar) only the number of the AT-SPI interface `Value`. Orca says the words of a value from the object attribute `valuetext`, as browsers give `aria-valuetext`, and else the number: the robot users (AI agents that tried the app through Orca) heard "3" for the line spacing "1.5 lines". The patch adds the attribute `valuetext` with the string value of a node that has a number and a string value. A text field has a string value without a number, and gets no `valuetext`.

The changed file is `src/node.rs`, in `NodeWrapper::attributes`, with the tests `a_slider_gives_the_words_of_its_value` and `a_text_field_gives_no_valuetext` in the module `readwyn_tests` at the end of the file. The change carries a comment that starts with "Readwyn:".

The check in the VM is open: Orca reads `valuetext` when the value changes only if AT-SPI does not keep an old copy of the attributes. AccessKit sends no event `object:attributes-changed`.

## The change: a sentence is its line

accesskit_atspi_common 0.21.1 answers a text call by sentence (`Granularity::Sentence`) with the error `UnsupportedTextGranularity`: AccessKit has no sentences. Orca reads Say All by sentence, so Say All read nothing in the reader. The patch answers a sentence with the line that holds the offset, so that Say All reads line by line. A paragraph is no fallback: the text runs of a page have no line break, so a paragraph would be the whole chapter.

The changed file is `src/util.rs`, in `text_range_from_offset`, with the test `a_sentence_of_a_text_is_its_line` in the module `readwyn_tests` of `src/node.rs`. The change carries a comment that starts with "Readwyn:".

## The change: the size of a set

accesskit_atspi_common 0.21.1 gives the object attribute `setsize` only from a container of the node with a size (`size_of_set_from_container`), and never from the node itself. GPUI gives an item of a list, a menu, or a group of choices its own place and size (`A11y::position`), so Orca got `posinset` without `setsize`, counted the children of the parent, and said "2 of 5" for the first of 4 items of a menu with a heading. The patch gives the size of the node itself first, and else the size of its container.

The changed file is `src/node.rs`, in `NodeWrapper::size_of_set`, with the test `an_item_with_its_own_size_gives_its_set_size` in the module `readwyn_tests`. The change carries a comment that starts with "Readwyn:".

## The change: a new list sends no change of its selection

accesskit_atspi_common 0.21.1 sends `object:selection-changed` for a container whose items changed their selection, and also for a container that the same update adds with a selected item. Orca moves its focus to the selected item of such a container: when the page of a book opened with a menu, Orca said "Overview page tab." and left the menu. The patch sends no change of the selection for a container that the update adds, as it sends none for a container that the update removes.

The changed file is `src/adapter.rs`, in `AdapterChangeHandler::emit_selection_changed`, with the test `a_tab_list_that_appears_sends_no_change_of_its_selection` in the module `readwyn_tests` of `src/node.rs`. The change carries a comment that starts with "Readwyn:".

## The change: a node whose interfaces change is added again

accesskit_atspi_common 0.21.1 gives the interfaces of a node in the cache event `AddAccessible` when it adds the node, and later only registers or unregisters the interfaces on the bus. The cache of a screen reader keeps the interfaces of the first event. A text field that is empty has no run of text and no interface `Text`: after the robot typed in such a field, where-am-I of Orca said only "Series entry." without the text. The patch sends `AddAccessible` again for a node whose interfaces change.

The changed file is `src/adapter.rs`, in `AdapterChangeHandler::node_updated`, with the test `a_field_that_gets_its_first_text_is_added_again_to_the_cache` in the module `readwyn_tests` of `src/node.rs`. The change carries a comment that starts with "Readwyn:".

## The change: a radio button is a member of its group

accesskit_atspi_common 0.21.1 gives a node only the relation `ControllerFor`. Orca finds the group of a radio button through the relation `MemberOf`, and without it said the name of the group again at each arrow key in the group. The patch gives each radio button the relation `MemberOf`, with the radio buttons under its nearest radio group as the targets, in the order of the tree. The radio buttons of a radio group inside the group are not targets. The function `radio_buttons_of` finds them with their index in the parent, and `relation_set` now borrows its mapping function, as it uses it twice.

Orca 46 says the place of a radio button ("2 of 3") from this relation, not from `posinset`. Orca sorts the targets by their index in the parent, from the highest index to the lowest, and counts the place in that order. For radio buttons that are siblings, the place is counted from the end: the robot users heard "1 of 2" for the second of 2 (settings-09 of run 4). The order of the targets does not change the result. Orca says no place for a radio button that is not among its targets. So a radio button is among its own targets only if all the targets have the same index in their parents: Orca's sort then keeps the order of the tree, and the place is right. Else the radio button is not among its own targets, and Where Am I gives no place instead of a wrong place. Orca still finds the prior radio button among the targets, so it does not say the name of the group again at an arrow key.

The changed file is `src/node.rs`, in `PlatformNode::relation_set` and `radio_buttons_of`, with the tests `a_radio_button_is_a_member_of_the_buttons_of_its_group` and `radio_buttons_in_rows_of_their_own_are_members_of_themselves_too` in the module `readwyn_tests`. The change carries a comment that starts with "Readwyn:".

## The change: the open state of a node

accesskit_atspi_common 0.21.1 never gives the expanded state of a node (`Node::is_expanded`). Orca said neither "expanded" nor "collapsed" for any control of the app (reading-09 and notes-05 of run 4). The patch gives a node with an expanded state the AT-SPI state `Expandable`, and also `Expanded` while it is open. A change of the state sends `object:state-changed:expanded`, as every state of the state set does.

The changed file is `src/node.rs`, in `NodeWrapper::state`, with the test `a_node_that_opens_says_whether_it_is_open` in the module `readwyn_tests`. The change carries a comment that starts with "Readwyn:".

## The change: a radio group is a filler

accesskit_atspi_common 0.21.1 gives a radio group the AT-SPI role `Panel`. When the focus enters the group, Orca says each new named panel among the ancestors of the focus, and then the group of the radio button, which it takes from the nearest panel or filler: "When an e-reader connects panel. When an e-reader connects. Show Sync with the changes counted." (settings-09 of run 4). Orca does not say a filler as an ancestor, but takes the group of a radio button from it. The patch gives every radio group the role `Filler`, so that Orca says its name once. Orca 46 also says no description of a panel among the ancestors: the group Theme, a panel with a description, gave "Theme panel. Theme. Light." and no word of its description (settings-02 of the replays of run 4). A description that the user must hear goes on the radio buttons, not on the group.

The changed file is `src/node.rs`, in `NodeWrapper::role`, with the test `a_radio_group_is_a_filler` in the module `readwyn_tests`. The change carries a comment that starts with "Readwyn:".

## The change: an index of the text runs of a document

accesskit_atspi_common 0.21.1 finds the run of a text offset, and the offset of a place in a run, by a walk of every text run of the document. Each text call thus walked the whole document. A chapter of a book in the reader has hundreds of thousands of characters: each call on the 652,061 characters of Walden took 20 to 40 ms. Orca makes about fifteen text calls for each move of the caret (the count, the caret, the line, the whole text, the attributes, the text of the line), so it needed about 0.4 s for each move. With Down pressed about 0.3 s apart, it spoke the line of a later caret: one line was said twice and another not at all (reading-03 of run 4).

The patch keeps an index of the text runs of one document: for each run its offset in scalar values, its byte in the whole text, its count of characters, and its neighbours on the line, and the whole text of the document. A text call makes the index if the context keeps none for its document, and then finds an offset by a binary search of the runs and a walk of one run. These calls use the index:

- `character_count`, `caret_offset`, and `selection`;
- `string_at_offset` for a character, a line, and a sentence (a sentence is its line, "A sentence is its line" above). A word and a paragraph still take the walk of AccessKit;
- `text`;
- `text_attribute_value` and `text_attribute_run`. The runs where the attributes change are found at the first call that asks for them, with the attributes that AccessKit compares.

Each call gives what the walk of AccessKit gives. A document whose text a call cannot index takes the walk: a password field, a run of another tree, a run whose character lengths do not match its text, and a run whose neighbour on the line is no run of the document.

`Adapter::update` drops the index, while it holds the tree, after each update that changes more than text selections. An update that changes only text selections (a move of the caret) or `flow_to` keeps it. Such an update also sends no change of a text without the comparison of the old and the new text of the whole document, and it takes the offset of the event `object:text-caret-moved` from the kept index.

The changed files:

- `src/text_index.rs` (new): `TextIndex`, `update_keeps_text`, and the count of the indexes that a test thread built.
- `src/context.rs`: the field `Context::text_index`, `Context::text_index`, `Context::kept_text_index`, and `Context::forget_text_index`.
- `src/node.rs`: the text calls above of `PlatformNode`, and `atspi_offset`.
- `src/adapter.rs`: `Adapter::update`, `AdapterChangeHandler::text_kept`, `AdapterChangeHandler::caret_offset`, and `AdapterChangeHandler::emit_text_change_if_needed`.
- `src/lib.rs`: the module `text_index`.

The tests `the_text_calls_share_one_index_and_give_what_the_walk_gives` and `a_move_of_the_caret_keeps_the_index_and_a_new_text_drops_it` in the module `readwyn_tests` of `src/node.rs` check each call against the walk of AccessKit, on a page with runs in paragraphs and outside them, a letter with a combining accent, a character of four bytes, and a bold run. Each change carries a comment that starts with "Readwyn:".

## The change: the old node loses the focus first

accesskit_atspi_common 0.21.1 sends `object:state-changed:focused` for the node that gains the focus before the event for the node that loses it. Orca skips an event of its queue when a later event of the same type waits for another object. When Orca was busy, it skipped the gain of the new node for the later loss of the old node: Left from the tab Details to the tab Review said nothing (listening-03 of run 6). The patch sends the loss of the old node first, then the gain of the new node.

The changed file is `src/adapter.rs`, in `AdapterChangeHandler::focus_moved`, with the test `the_old_node_loses_the_focus_before_the_new_node_gains_it` in the module `readwyn_tests` of `src/node.rs`. The change carries a comment that starts with "Readwyn:".

## The change: a node that gains the focus sends no change of its open state

accesskit_atspi_common 0.21.1 sends a change of each state of a node that an update changes. When a menu closed, its button got the focus back and closed in the same update. Orca said the change of the open state, "collapsed", and then the focused button with "collapsed" again (other-devices-05 of run 6). The patch sends no change of the states `Expanded` and `Expandable` of a node that gains the focus in the update: the event of the focus says the state. A node that keeps the focus still sends the change.

The changed file is `src/node.rs`, in `NodeWrapper::notify_state_changes`, with the test `a_button_that_gets_the_focus_as_it_closes_sends_no_change_of_its_open_state` in the module `readwyn_tests`. The change carries a comment that starts with "Readwyn:".

## The change: Orca reads on from the page that shows

accesskit_atspi_common 0.21.1 answers a call for the caret of a document with the focus of its text selection. After → and ← in the reader, the caret stays on the old page, because Orca says one character for a move of the caret after these keys. Say All of Orca asks for the caret and reads on from there, so it went back to the old page, and Readwyn stored that place. If a document names one run in its property `flow_to`, the patch answers the call for the caret with the first character of that run. The caret does not move, so the adapter sends no event `object:text-caret-moved`. GPUI sets the property (`Window::a11y_reads_on_from`).

The changed files are `src/node.rs`, in `PlatformNode::caret_offset`, and `src/text_index.rs`, in `same_but_text_selection`, with the test `orca_reads_on_from_the_page_that_shows_and_hears_no_move_of_the_caret` in the module `readwyn_tests` of `src/node.rs`. The change in `src/node.rs` carries a comment that starts with "Readwyn:".
