# accesskit_macos 0.27.2 with the Readwyn patch

This folder is accesskit_macos 0.27.2 from crates.io (MIT OR Apache-2.0, as its `Cargo.toml` states) with the changes below. The workspace uses it through `[patch.crates-io]` in the root `Cargo.toml`. GPUI (`vendor/gpui`) uses it as the adapter of its tree for screen readers on macOS (`vendor/gpui/READWYN.md`, "A tree for screen readers"). The package of crates.io has no licence file. The files `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE.chromium` (the parts that come from Chromium), and `AUTHORS` of this folder come from the tag `accesskit_macos-v0.27.2` of https://github.com/AccessKit/accesskit.

The page of the reader gives VoiceOver its headings, its tables, and the language of its text. accesskit_macos 0.27.2 gave VoiceOver none of these:

- A heading had the role "Heading". VoiceOver finds a heading only by the role "AXHeading", and said "Heading not found" for VO-Command-H.
- A table gave no rows. VoiceOver said "empty table" and skipped its cells.
- The language of a text was only an attribute of the attributed string of a text range.

## The changes

Each change carries a comment that starts with "Readwyn:". All are in `src/node.rs`.

- `Role::Heading` is the role "AXHeading". The value of a heading is its level, as a number.
- A node of the role `Table`, `Grid`, or `TreeGrid` answers `accessibilityRows` with its children of the role `Row`, `accessibilityRowCount` and `accessibilityColumnCount` with its `row_count` and `column_count`, `accessibilityColumnHeaderUIElements` with the cells of the role `ColumnHeader` of its rows, and `accessibilityCellForColumn:row:` with the cell of that `row_index` and `column_index`.
- A row answers `accessibilityIndex` with its `row_index`. A cell (`Cell`, `GridCell`, `ColumnHeader`, `RowHeader`) answers `accessibilityRowIndexRange` and `accessibilityColumnIndexRange` with its `row_index` and `column_index`, one long.
- A node with a language (its own, or the inherited language of AccessKit) answers the attribute "AXLanguage" of `accessibilityAttributeValue:`.
- `Role::Document` is the role "AXWebArea", without a subrole ("The rotor").
- `Role::Math` has no subrole: a plain group ("The rotor").
- A node of the role `List` in a document has the subrole "AXContentList" (`in_document`, "The rotor").

The check: on 2026-11-20 in `readwyn-vm`, VoiceOver said "heading level 1 The Lamp Room" for "find next heading", and read the table of the sample book cell by cell: "In table Day column 1, row 1", "High water column 2, row 1", then down the column "Day Monday".

## The search of the rotor

The rotor of VoiceOver (VO-U) fills its menus (Headings, Links, Tables, Lists, Images, Form controls, Landmarks) with the parameterized attributes `AXUIElementsForSearchPredicate` and `AXUIElementCountForSearchPredicate`. accesskit_macos 0.27.2 answered neither, so the rotor of Readwyn had only "Window Spots". The macOS 26 SDK makes the attribute public: `NSAccessibilityUIElementsForSearchPredicateParameterizedAttribute`, the keys `NSAccessibilitySearch*Key`, and the values `NSAccessibility*SearchKey` of `NSAccessibilityConstants.h`. The patch follows that header. It uses no source of another project.

- `src/search.rs` is the search over the tree of AccessKit. It uses no AppKit type: `crates/ryn-ui-layout/tests/checks/accessibility.rs` includes it with `#[path]` and runs it over the tree of a page of the sample book (`the_rotor_lists_the_headings_and_the_links_of_a_page_in_reading_order`), with the unit tests of `search_tests` in the file.
- The dictionary of a search: `AXSearchKey` (a string or an array of strings; no key matches each element), `AXStartElement`, `AXDirection` (`AXDirectionNext`, `AXDirectionPrevious`), `AXResultsLimit` (0 or less, or no value, gives every element), `AXImmediateDescendantsOnly`, `AXVisibleOnly` (the elements in the bounds of the root), and `AXSearchText` (the name, the value, or the description holds the text, in any case). A value of another type is as if the key were not there.
- The search walks the elements under the element that VoiceOver asks, in the order of the tree, with the filter of AccessKit. "Next" gives the elements after the start element, "previous" the elements before it, nearest first, without the elements that hold the start element. A start element that is not under the asked element, or is the asked element, starts the search at the first (or the last) element.
- The keys: a heading (with its level, or the level of the start element for "same level"), a link (`Link` and the DPUB links; "visited" by the flag of AccessKit), a list, a table (with the nesting of the start element for "same level"), a graphic, a landmark, a control, a button, a check box, a radio group, an outline, a text field, static text, a blockquote, an article, a frame, the elements that can take the keyboard focus, the same role as the start element, and another role. A key that the tree of AccessKit cannot answer (the font, the misspelled words, the live regions, ...) matches no element.
- `src/node.rs`: each element lists the two attributes in `accessibilityParameterizedAttributeNames` (after the names of its class) and answers them in `accessibilityAttributeValue:forParameter:`. Each other attribute goes to the class (`NSAccessibilityElement`).
- `src/adapter.rs`: `Adapter::view_parameterized_attribute_names`, `Adapter::is_search_attribute`, and `Adapter::view_search` let the view of the window, and the window, answer the search over the whole tree. `Adapter::log_parameterized` writes the other parameterized attributes that a client asks them to the log. GPUI calls them (`vendor/gpui/READWYN.md`, "The search of the rotor").
- `src/log.rs`: in a debug build, if `RYN_AX_LOG` names a file, the adapter writes a line for each parameterized attribute that a client asks, each attribute without a method of its own, each search with its predicate and its result, and each action of a client: `setAccessibilityFocused:`, `setAccessibilitySelectedTextRange:`, and `accessibilityPerformAction:` (for example `perform Heading(...) "Counting the Flashes" AXScrollToVisible`). Then each element also takes `accessibilityAttributeValue:` for every attribute, so that the log shows it. A release build writes nothing.
- `tools/ax-probe search KEY [previous]` asks the window and the elements of its first two levels for the search, as a client does, and takes each element out of its `AXSearchResultElement`. `tools/ax-probe attr AXCustomRotors` prints the rotors and the parameterized attributes of the focused element.
- In a debug build, objc2 checks the type of each message. AppKit gives the parameterized attribute names of `NSView` and the keys of a search as Swift arrays, whose `count` is an `Int`, and the check of `NSArray::count` aborted the app. The names join with `arrayByAddingObjectsFromArray:` (`with_search_names`), and the keys go through `objectEnumerator`.
- AppKit rewrites the search on its way: the keys come as an array, the limit as `Int.max`, and each element goes to the client in a dictionary under `AXSearchResultElement`.
- Full Keyboard Access moves its focus in web content with the search `AXKeyboardFocusableSearchKey` (limit 1) of the web content that it entered, also from the elements after it. A search of that key alone, asked of an element under the window, goes through the whole window in the order of the tree, from the start element, and round to the other end (`focusable_in_the_window`). Without a start element it starts at the asked element: its first element, or for "previous" its last element. Before this, on 2026-11-20 in `readwyn-vm-c`, a page without a link answered nothing, and Full Keyboard Access stayed on the page for every Tab; the next answer then gave the control after the page, and Full Keyboard Access asked the page again from that control and stayed there. The test is `the_keyboard_focusable_search_of_a_page_goes_on_through_the_window` of `search_tests`.

## The rotor

VoiceOver sends the search of its rotor (`AXUIElementsForSearchPredicate`) only to web content: an element of the role "AXWebArea" (`NSAccessibilityWebAreaRole` of the macOS 26 SDK). While the document of Readwyn was a group (`AXGroup`, subrole `AXDocument`), the rotor listed only "Window Spots", and rotors of `NSAccessibilityCustomRotor` stayed empty: VoiceOver never called their delegate.

- `Role::Document` is "AXWebArea" without a subrole. VoiceOver then asks the document for the search of each kind of its rotor (headings, links, tables, form controls, landmarks, frames), and lists the menus that have an item. It also asks for the text markers of WebKit (`AXTextMarkerRangeForUIElement`); the patch does not answer them, and VoiceOver reads by line, by item, and with VO-A all the same.
- In web content VoiceOver reads a node by its children, and some roles sound otherwise than in a group. The patch therefore changes two subroles:
  - `Role::Math` has no subrole. VoiceOver said nothing for a group "AXDocumentMath" without the maths attributes of WebKit; a plain group gives the words of the formula in its line.
  - A `List` in a document has the subrole "AXContentList", as a list of a web page. VoiceOver says "list 3 items" and each item once. Without it, it said "A soft linen cloth group (1 of 3)" and then the line again.
- VoiceOver scrolls an element of web content into view with `AXScrollToVisible` only if the element lists the action. Without the action, VoiceOver moved its cursor to a heading and left the page where it was. GPUI gives the action to the nodes of a document that stand for a run (`vendor/gpui/READWYN.md`, "A tree for screen readers").
