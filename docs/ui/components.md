# UI components

This document lists the shared components of the UI crate. `docs/architecture.md`, "UI crate rule", gives what the UI crate does. The doc comment of each component gives what it does; this document gives the rules across components and where to find them.

## The toast stack

The module doc of `crates/ryn-ui/src/window/toast_stack.rs` gives the two kinds of toast, their order, and the API. `docs/ui/accessibility.md`, "The keyboard", gives what a screen reader hears of a held toast, and where the focus goes when it ends.

## The place of a failure

`docs/ui/text.md`, "Messages of failure", gives the words of a message of failure. This table gives its place. One kind of failure shows in one kind of place, in each feature.

| The failure | The place | Boards |
|---|---|---|
| A step that the user started in the library window or on a book page, and that stopped. A refusal that happens once: another device did not take a change. | The toast of an error: the message in the colour of a failure, with "Dismiss" (with the label "Error" and its icon if the setting Shapes is on, `LibraryShapes.dc.html`). It stays until the user dismisses it. | `LibraryShapes.dc.html`, `LibraryFileNotOpened.dc.html`, `BookRatingRefused.dc.html`, `LibraryOfflineRefused.dc.html` |
| A step of the reader or of the comic reader that stopped: a bookmark, a highlight, the place, a chapter, Listen | The toast of the reader, 76 px over the bottom, over the footer: the whole message in the colour of a failure, with "Dismiss". The footer keeps its place line. It stays until the user dismisses it (`Notice::failure`, `crates/ryn-view/src/reader/source.rs`). | `ReaderError.dc.html`, `ComicReaderError.dc.html` |
| A step that the user started in a sheet, and that stopped | The toast over the sheet, at the top of the window. The sheet stays open with its input. | `SyncReviewToast.dc.html` |
| A step that ended and did only a part of its work: an import, "Add books", a sync with a reading service, a send to an e-reader | The toast or the summary of the end, with the count of the items that failed and the first reason. Each item that failed keeps its reason in its row. | `ComicImportError.dc.html`, `SyncServiceDone.dc.html` |
| A state that lasts: another device out of reach, an e-reader that needs access or is busy, a file of settings that does not read, changes kept offline that do not go, a sandbox that limits a folder | A notice in the screen of the state, with its action. It goes when the state ends. | `LibraryOffline.dc.html`, `SyncAccess.dc.html`, `SyncMtpBusy.dc.html`, `SettingsMacsDamaged.dc.html`, `SettingsRemoteFlushStopped.dc.html`, `ImportSandbox.dc.html` |
| A download or a long step of the background: a dictionary, a voice, a font, the 3D materials, an audiobook | The state of its row or its panel: the reason in red, what is kept, and "Try again" or "Continue". | `SettingsWordNet.dc.html`, `LinuxLookupDownload.dc.html`, `LibraryLanguageOfferFailed.dc.html`, `BookAudiobookStopped.dc.html` |
| A screen or a part of a screen that cannot draw its content: the 3D library, a page of a comic | The failed state of the screen, with the way back, or of the page, while the rest of the screen stays. | `Library3dFailed.dc.html`, `ComicReaderCorrupt.dc.html` |
| A failure before the app has a window | The alert of the system, then the app ends. | `StartFailed.dc.html` |
| The last run of the app closed unexpectedly | The card in the sidebar. | `LibraryClosedUnexpectedly.dc.html` |

- A failure never shows only in the log, and never only as a sound or a colour. A screen reader hears the toast of an error at once (`docs/ui/accessibility.md`).
- A step that the app started by itself (the check for updates, a sync that runs again) tells nothing while it tries again: `notices_with` and `RETRY` (`crates/ryn-platform/src/updates.rs`) give the check for updates, and `docs/storage.md`, "Faults of the network", the other steps. If it cannot go on, it shows the state that lasts.
- A partial end is not an error: the toast keeps the check of what was done, and adds the count of what failed (`ComicImportError.dc.html`).

## Skeletons

The module doc of `crates/ryn-ui/src/ui/skeleton.rs` and `ui::SKELETON_DELAY` give the rules.

## A part that scrolls into view

The module doc of `crates/ryn-ui/src/ui/reveal.rs` (`ui::Drawn`) gives it.

## Text of each length

A translation is often longer than English: Tamil is the longest of the 12 languages, and German and Polish come next. Tamil also has taller glyphs, and Japanese and Chinese have no spaces. A screen changes its layout for a long translation; a translation does not change its meaning to fit. A label never sits in a fixed width without a wrap: the label wraps, its box grows, or another part of the screen gives way (a button drops to its icon, the buttons go under the text). The doc comment of each helper below gives its sizes.

The doc comments of these helpers give their rules: a button (`Button::one_line_width`), a menu (`.menu.grows` of `design/quire/quire.css`, `ui::SECOND_LINE_MAX`, `ui::widest_text`), a menu clear of its button (`LibraryWindow::anchor_below_or_over`, `anchor_over_bar`), the room under a selection bar (the module doc of `crates/ryn-ui/src/many/bar.rs`), the search field (`ui::field_width_for`) and the reader bar (`bar::back_least`, `file_room`), a title that wraps (the module doc of `crates/ryn-ui/src/fit.rs`), a column of a table (`Column::shrinking`; for a date, `TableNaturals` of `crates/ryn-ui/src/library/grid.rs`), a popover (`crates/ryn-ui/src/reader/popover.rs`), a button over a cover (`send_label_fits`), and a review (`kind_column::review_lines`). A list beside the content takes its widest line up to a limit (`LIBRARIES_MENU_MAX`, `notebook_books_width`). The crate doc of `crates/ryn-ui-layout` gives where a test of a long translation goes, and the trap of its fake text system.

- **A field keeps a least width:** the name field of a device (`NAME_FIELD_MIN` of `crates/ryn-ui/src/sync/screen.rs`) and the name fields of the edit sheet (`NAME_INPUT_LEAST` of `crates/ryn-ui/src/sheet.rs`). A placeholder that is wider than its field ends with "…" (`crates/ryn-ui/src/input_line.rs`).
- **A field has a spoken name of its own if its placeholder is short.** A placeholder can leave out the verb for its width; the field then says the action with `TextInput::a11y_label` (`window-search-spoken`).
- **A text keeps its words; the buttons and the figures beside it move.** A row of a text and its buttons wraps. The text has a flex basis: a least width (`TEXT_MIN` of `crates/ryn-ui/src/settings/libraries.rs`; `FINDING_TEXT_MIN` of `crates/ryn-ui/src/health/screen.rs`), or for a name its whole measured width and at least `TOP_NAME_MIN` (`crates/ryn-ui/src/stats/screen.rs`). If the room is less, the buttons or the figures go to a line under the text, and the text does not wrap to one word a line. The eject button of the device card goes to the row of the name, and the status line takes the width under both (`crates/ryn-ui/src/window/sidebar.rs`).
- **A label stays with its control.** If the labels of a segmented control do not fit beside its row label, the control goes under the row label at the full width of the panel (`seg_fits`, `head_fits` of `crates/ryn-ui/src/reader/text.rs`). A line of two pairs of a label and a control wraps between the pairs (the line Network of `crates/ryn-ui/src/settings/devices.rs`). The label before a menu button is at least as wide as its widest word, and wraps only at its spaces (`TURN_LABEL` of `crates/ryn-ui/src/settings/reading.rs`).
- **A row of tabs wraps.** The tabs of the library, of a book, of the reader panel, and of Settings wrap to a second row, and the content starts under the last row.
- **A row stretches to its column.** The rows of a list are items of a flex column, so a row keeps the width of the column when another row grows. A card in a plain `div` takes the width of its longest line and can push its buttons out of the card.
- **A picture keeps its own width in a wider column.** A cover keeps its size (`SIDE`) at the left of its column, also if a long button makes the column wider, so the words on a drawn cover wrap to the cover, not to the column.
- **A sheet grows with its controls.** The sheet of a smart shelf widens by the width that its selects need, up to the main area of the window. A bar over the page (the offer to listen) widens up to the room between margins of 72 px, and never grows over the footer or over the text of the page (`ReaderView::with_offer_room`).
- **A chip or a pill takes its measured width** (`chip_drawn_width`, `labels_fit`, `source::chip_fits`). If the room cannot hold the chip and the title, the chip goes and the title stays.
- **A row of two actions wraps.** The actions of a ready audiobook wrap to two lines in the cover column; the second action keeps the margin of −6 px of the first, so its text lines up with the text above it (`BookAudiobookReady.dc.html`).
- **A row or a tile grows with its label.** A row or a tile with a label has a least height and a padding, not a fixed height (`.st`, `.ck` of `design/quire/quire.css`): one line keeps the look of the board, and a label that wraps keeps its padding. A word of a label that is wider than its tile gets smaller, down to 10 px, and does not break (`FitText::shrinks_long_words`): a fixed tile can be narrower than a word in the font of another system. A Japanese name breaks between its kana, and its last line keeps two kana at least (`docs/ui/text.md`, "Line breaks").
- **The words give the space of a sentence, not the layout.** A line with a bold part is one message, drawn as one `gpui::StyledText` with a bold highlight (`ryn_view::sync::direction_count`, `server_line` of `crates/ryn-ui/src/window/sidebar.rs`, `sheet::summary_with_note`). Two elements with a gap put a space where Japanese and Chinese write none, and a note beside a count wraps in a narrow column (`docs/ui/text.md`, "Known traps").
- **A unit stays whole, and a text of the code takes the forms of the language.** A path, a key, a date, and a separator dot with its word do not break: use the helpers of `docs/ui/text.md`, "Line breaks". A percent, a quote, two sentences, a list, and an estimate of pages take the helpers of `docs/ui/text.md`, "Known traps". A line of two parts is one message, not two messages that the code joins.

## Where the state of a component lives

`docs/architecture.md` gives the rules.

`ReaderView` and `LibraryWindow` hold one component for each feature, not one field for each value. `tools/repo-rules` checks the count of their fields and the length of each file of `crates/ryn-ui/src`.

## The fonts of the scripts

The faces of the UI (Geist, Literata, Lexend, Atkinson Hyperlegible) have Latin letters only. A letter of Tamil, Japanese, Simplified Chinese, Traditional Chinese, or Korean draws with the fallbacks of its family. The module comments of `crates/ryn-ui/src/languages/fonts.rs` (the fallbacks, their order, and a change) and `crates/ryn-ui/src/languages/system_fonts.rs` (the font of the system of a script), `system_fonts::assume` (the fonts of the captures), and `ryn_view::languages::LanguagesState::fallbacks` give the rules.

## The panels of the toolbar

`LibraryWindow::menu_backdrop` (`crates/ryn-ui/src/window/toast.rs`) gives the rule of the menus, and `LibraryWindow::over_filter_panel` (`crates/ryn-ui/src/library/add_menu.rs`) the rule of a panel of the toolbar. The module doc of `crates/ryn-ui/src/library/book_menu.rs` gives where the menu of a book opens.

## The parts of more than one feature

The doc comment of each part gives what it draws.

- `job_notice::download_line`: the line under the name of a download, with `job_notice::progress_line` and `job_notice::progress_line_measured`.
- `sheet::alert_button`: a button of an alert.
- `ui::small_button`: a small button with a label.
- `FullScreenUi::place_bars`: the bars of the reader and of the comic reader.
- `sheet::sync_first_alert`: the alert before a change of an e-reader that can lose reading: the tag "Experimental" over the default button that syncs Device → Readwyn first, the button of the change without the sync, and Cancel (`BookSendAgain.dc.html`, `BookRemoveFromDevice.dc.html`, `SettingsDevicesRestore.dc.html`). Without an open library, the alert of the restore has no sync button and no tag (`SettingsDevicesRestoreNoLibrary.dc.html`).
- `listen::sample_button`: the play button of the sample of a voice. Each holds a `ryn_view::listen::sample::VoiceSample`, which knows the voice whose sample plays.
- `reader::contents::empty_tab`: an empty tab of the contents panel of the reader, and of the list of bookmarks of a comic.
- `LibraryWindow::copy_card` and `LibraryWindow::save_card` (`crates/ryn-ui/src/card_image.rs`): "Copy image" and "Save as image…" of a card, each with its own toasts (`CardWords`).

## The part rule

A part draws one element tree of a board. A site gives the part its ids and its handlers. If two sites differ on a board, the difference stays a parameter, or the sites stay apart.

## The rules of accessibility for a component

`docs/ui/accessibility.md` gives the rules of the whole app. A shared widget keeps these rules, so that each site gets them. The doc comment of each widget gives what a screen reader hears of it: `ui::button`, `bar_button`, `ui::switch`, `ui::switch_inactive`, `ui::switch_row`, `ui::check`, `ui::radio`, `ui::tab`, `ui::menu` (with `ui::menu_list`, `ui::menu_switch`, `ui::menu_check`, `ui::menu_parent`, `ui::submenu`, and `ui::SubmenuPointer`), `ui::stars_text`, `ui::status_shape`, `ui::spoken_alert`, `ui::alert`, `sheet::panel`, and `sheet::waiting_panel`. The Readwyn methods of a `Div` of GPUI give the tab stops and the focus ring: `no_tab()`, `tab_control()`, `tab_trap()`, `focus_ring_inset()`, and `on_focus_within`; `theme::focus_ring` and `ui::focus_ring` draw the ring of `design/quire/FocusRing.dc.html`.

- Each control gives its role, its name, and its state with `.a11y(A11y::...)`.
- `ui::menu`, its items, and its submenus: the doc comments of `crates/ryn-ui/src/ui/menu.rs` give the keys, what a screen reader hears, and how the pointer opens and closes a submenu (`ui::SubmenuPointer`).
- `TextInput` is a text field: its name is `a11y_label`, else its placeholder. A read-only field is a label.
- A decoration, or a picture that the text says again, calls `a11y_hidden()`.
- A change that the user must hear without a move of the focus is a live region (`A11y::live`): the toast, the place in the footer of the reader, and the sentence of a slide.
- An action that shows under the pointer also shows while the focus is in its row (`on_focus_within`). The site keeps the focused row apart from the hovered row.
- A click target is 24 × 24 px or larger.
- With "Larger text", each window has the zoom of `crate::a11y::apply_zoom_to`. A component uses the sizes of its board; the zoom makes them larger. A width that the sidebar leaves to a screen takes `window::sidebar_width`: the rail is narrower than the sidebar (`docs/ui/accessibility.md`, "The layouts at each size").

## Line breaks of Japanese, Chinese, and Korean

`docs/ui/text.md`, "Line breaks", gives the rule. `ui::blank_cover_words` gives the title of a drawn cover, and the trap of a width that the code measures word by word.
