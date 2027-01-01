# The interface: components, GPUI, and the design system

Read this file if you change what a screen draws or how it takes input, or if you change a board, a layout test, a capture, or a design asset.

The screens are in `crates/ryn-ui/src/`, one module for each feature. They draw with GPUI, which `vendor/gpui` holds. The state and the actions behind a screen are in the module of the same name in `crates/ryn-view/src/`.

The shared components are in `crates/ryn-ui/src/ui/`, the sheets in `crates/ryn-ui/src/sheet.rs`, the text fields in `crates/ryn-ui/src/input.rs`, and the toasts and the anchors of menus in `crates/ryn-ui/src/window/toast.rs`. The colours, type, and shadows are in `crates/ryn-ui/src/theme/`.

The design system "Quire" is in `design/quire/`. Each `<Name>.dc.html` is the board of one screen or state. Read `design/quire/README.md` first. `tools/view-boards` shows the boards, and `tools/render-board` renders them.

The layout tests are in `crates/ryn-ui-layout/tests/`. The tools of the design assets are `tools/make-brand` and `tools/make-fonts`. The web prototypes are in `prototypes/`.

Each new control or action also needs `docs/information/accessibility.md`. A new sheet, menu, list, or toast also needs `docs/information/accessibility-dialogs.md`. A new or changed text needs `docs/information/text.md`.

## Pictures, fonts, and music in a public repository

- Never commit a picture of a publisher's book cover, and never let a capture show one. This applies to the whole repository, not only to `design/quire/covers/`. Draw a sample cover with `ryn-make-brand covers`.
- Never commit a picture of a web prototype (`prototypes/`) that shows books or covers of the owner. Save it in `.design-cache/`. `.gitignore` does not name that folder: run `git check-ignore .design-cache/x` first.
- Put the source fonts for `ryn-make-fonts scripts` in `.design-cache/script-fonts/`, and never commit them. `.gitignore` does not name `.design-cache/`, so git can offer the folder for a commit in a new clone.
- Music that ships in the app must be CC0 or dedicated to the public domain, and the source page must say so for that exact track. Do not use a track under CC BY, the Pixabay Content License, or a "royalty free" offer.

## The boards decide

- The boards of `design/quire/` are the authority for the UI. If a document describes a screen differently from its board, follow the board and correct the document. The covers of year in review are the one exception (`docs/information/reader.md`, "Cards of year in review").
- If no board shows a screen or a state that you build, draw its board first. Commit the board before the UI code or together with it. No check finds a screen without a board.
- A shared part of `crates/ryn-ui/src` draws one element tree of a board. Each place that uses it gives it the ids and the handlers. If the boards of two places differ, make the difference a parameter of the part, or keep two separate implementations. Do not move a place away from its board to share the code.

## Check a UI change

- Passing tests do not prove that a UI change is right. If you change what the UI draws or how it handles input, run the new build in a VM, capture the screen, look at the PNG, and compare it with its board. If you change what a screen draws, do this in the light theme and in the dark theme. No check does this comparison.
- Capture the affected screens before and after a UI change:
  1. Before the change, capture the screens of `origin/main` and run `tools/capture-diff approve`. A new checkout has no approved captures, so `compare` only says `new`.
  2. After the change, first run the layout tests of the changed screens: `tools/readwyn-linux box cargo nextest run -p ryn-ui-layout -E 'test(SCREEN)'`. Accept a changed snapshot of `crates/ryn-ui-layout/tests/checks/snapshots.rs` only after you compare its words with the board that its test names.
  3. Run `tools/readwyn-linux box build --capture`. Without it, the next step shows the old binary, because `capture` builds nothing.
  4. Run `SCREENS='SCREEN...' tools/readwyn-linux box capture`, then `tools/capture-diff compare`.
  5. Look at each capture and each diff PNG that the comparison names, and compare it with its board in `design/quire/`. Approve by name only the screens whose capture is correct.
- GPUI can measure a word up to about 2 px wider than Chrome does on a board. A button or badge sized by its text is then wider in the app, and its neighbours shift by the sum. If only such edges differ from the board, compare the ink, padding, and font size before you change a value.
- Do not judge a capture by eye. Read its exact pixel values with ImageMagick (`magick shot.png -crop 1xH+X+0 txt:`). To prove that no pixel changed, use `magick compare -metric AE`: `ryn-capture-diff` lets small differences pass by default.
- If `tools/capture-diff compare` reports a change of a Linux capture that starts at x=0 y=0, first check the place of the window in the PNG. GNOME sometimes puts the window at another place. Then capture that screen again before you look for a fault in the UI.

## Write a layout test

- In a layout test, `debug_bounds` returns the bounds of the elements that the last frame drew. If a test must prove that an element is gone, draw a new frame first.

## Show a failure

- Each type of failure has one type of place, in all features:
  - A user step that stops, or a refused change: an error toast that stays until the user dismisses it.
  - A condition that persists (a device out of reach): a notice in its screen, with the action that helps, until the condition ends.
  - A long background step: its row or panel, with the reason, what the app kept, and "Try again" or "Continue".
  - A screen or page that cannot draw: a failed state there. The rest stays usable.
- Show each failure to the user as visible words. A line in the log, a sound, or a colour is not enough alone. For a toast, use the shared error toast (`LibraryWindow::error`, or `Notice::failure` in the reader): a screen reader speaks it immediately. If the toast shows an `ApiError`, use `LibraryWindow::failure`: it puts the sentence of what was not done before the reason.
- A new failure does not take away an error toast: its message comes after the earlier ones. `Failures` (`crates/ryn-view/src/failure.rs`) joins the messages for the window, a book, a comic, Settings, and the voice picker.
  - The toast shows the first three failures and the number of the others. "Dismiss" ends the failures that the toast shows, and then the others show.
  - If the toast offers the "Undo" of a failure, it names that failure. If that failure is later than the third, it takes the third place. "Dismiss" ends only the "Undo" of a failure that the toast names.
  - An information covers the error toast only for its time.
  - A new try of a change ends the failure of its earlier try, and no other failure. This is true only if both tries have an equal `Step`, or save the same field at the same `Place` with `Try::of_fields`. No new try ends a failure without a `Step` or a `Try`: the user dismisses it, or the app ends it with `end_error`. Examples are a failure inside a book or a comic, a review that was not stored, a typed note that was not stored when its list closed, and a setting that was refused after Settings closed. The library window and Settings keep their failures apart: a setting that one of them stores does not end the failure in the other. The voice is the exception: a voice that the user chooses in a book ends the failure of that voice in Settings.
  - The target of a `Step` is the thing that the user changes: the book and the field, the shelf, or the setting. Two different changes at one place never have an equal `Step`, and a second try of one change has an equal `Step`. Thus do not put the value that the user gives (a name, the book to keep) into the target. The order of a list does not count: give it as a `BTreeSet`. The compiler refuses a `Vec` (`Target` in `crates/ryn-view/src/failure.rs`). `LibraryWindow::call` with a busy line, `store_change`, `start_job`, `store_before_quit`, and `store_result_before_quit` need a `Step`. If the change shows no busy line, use `Step::quiet`. Use `Step::only` if the app has only one such change at that place. If the tries of one change can show different busy lines, use `Step::quiet` and `with_line`.
  - Each `Step` and `Try` also holds the `Place` of the change (`crates/ryn-view/src/failure.rs`): an equal change at another place is another change. If the call goes to a library, use `ViewState::place_of`. If it goes to the connected computer but to no library, use `place_of_computer`. If it always stays on this computer, use `Place::App`. Take the place when the change begins: the user can connect to another computer before the reply comes.
  - In a target, name an e-reader by its `DeviceIdentity`, not by its mount path: two e-readers can have the same path, one after the other. The identity is the mount path only while the e-reader has no key. If an e-reader gets its key between two tries (its first copy or its first sync writes it), the failure of the first try stays until the user dismisses it.
  - If one store saves several settings or options, each field is a change of its own. Use `Try::of_fields`, and give it to `store_setting`, or to `begin_try`, `saved`, and `refused` of the notices around `store_try_before_quit`.
  - If an error ends, the message or the "Undo" that waits under it shows. It does not matter who ends the error: "Dismiss", a reply, a poll, or the opening of a page. In `LibraryWindow`, end an error with `end_error`.
  - The library window owns an "Undo" that it offers. If a comic shows the failure of that "Undo", it does not give the failure to the library window when it closes.
  - When a book or a comic closes, the library window takes the failures that the user did not dismiss. They show after an "Undo" that waits.
  - Settings shows a refused change in the same toast (`ToastBox` in `crates/ryn-ui/src/window/toast.rs`). The owner decided on 2027-01-01 that the toast stays until the user dismisses it, or until the same setting is saved. A change of another setting ends the failure only if its store also saves the refused value. Another tab and a close of Settings end no failure: the next opening of Settings shows it again. Give each change in Settings its target (`Setting` in `crates/ryn-view/src/settings/notices.rs`).
  - The line at the end of the form of Settings is only for a wrong value in a field, a hint, and a load that failed.
- If a step that the user started in a sheet fails, keep the sheet open with everything that the user entered, and show the error toast over it. The user can then correct the input or try again. `toast_spot` in `crates/ryn-ui/src/window/toast.rs` gives the position of the toast.
- If a step on many items (an import, "Add books", a sync, a send) finishes but some items fail, its final toast or summary gives the number of failed items and the reason of the first one. If the UI lists the items, each failed item shows its own reason in its row.
- If the app started a step by itself (an update check, a sync that runs again) and the step fails, show no message while the app still tries again. If the step cannot go on, show a notice of a condition that persists, not a toast.

## Fields, menus, and popovers

- In a sheet, dialog, or popover, Return in a text field does the primary action: the handler of `InputEvent::Submitted` (`crates/ryn-ui/src/input.rs`) calls the action of the default button. The exception is a field that adds a name to a list (Add author, genres, tags): Return adds the name.
- If you anchor a new menu or popover to its control, keep it 8 px inside the window. `anchor`, `anchor_below`, and `anchor_above` of `LibraryWindow` (`crates/ryn-ui/src/window/toast.rs`) do this. In another place, call `snap_to_window_with_margin(px(8.))` on the `anchored()` element: its default fit mode lets the menu touch the edge of the window.

## Make room for long and larger text

- If a translation is too long for a screen, change the layout, not the meaning. First write a layout test in that language that fails (the head of `crates/ryn-ui-layout/src/lib.rs` gives the way). Never give a label a fixed width without a wrap, or a labelled row or tile a fixed height: use a least height with a padding. The label wraps, its box grows, or another part gives way: a button drops to its icon, or the buttons go under the text. Give a text beside buttons a least width, so that it does not wrap at each word. A label stays with its control.
- Expect German, Dutch, and Polish texts to need about a third more space than English, and Tamil texts still more. To check a layout for long text, use Tamil first (it also has taller glyphs), then German and Polish. Japanese and Chinese have no spaces to wrap at.
- Each screen of the library window must work at two layout sizes and between them: 960 × 640 (the least size of the window), and a 1280 × 800 window divided by the zoom of Larger text (640 × 400 at 200 %). The size tests in `crates/ryn-ui-layout/tests/checks/accessibility.rs` cover only the screens that `walk_library_screens` and `walk_reader_and_settings` open.

## GPUI traps: size and position

- Make each row or card of a list a direct item of a flex column. In a plain `div()`, it takes the width of its longest line, so a long text can push its buttons out of the card.
- If a flex layout asks a GPUI text for its size without a width, `TextLayout::layout` returns the size of the previous layout. A text that was once narrow can then hold its parent narrow, with one letter on each line. In a flex row, give the box of a text `flex_1()` and `min_w_0()`, or a fixed width.
- GPUI text has no baseline: `items_baseline` lines up the lower edges of the boxes. If two texts of different sizes must share a baseline, use `items_start` and give both the same line height, as `ui::menu_row_aside` does.
- If a `flex_none` child has a negative margin and its flex parent is as wide as its content, Taffy 0.9 can give the parent a width of 0, and the next box slides over it. Set the negative margin on the outermost item instead, as `crates/ryn-ui/src/reader/go_to_page.rs` does.
- Inside an `overflow_y_scroll()` element, the layout counts the vertical padding of an `h_auto()` column twice, and a `flex_1()` spacer absorbs the surplus. Do not pad such a column at the top or bottom: use margins on its first and last child, or a last child of fixed height (`render_sidebar`).

## GPUI traps: shadows, opacity, and edges

- `theme::shadows` keeps the order of its list, and GPUI draws the last shadow on top. CSS draws the first one on top. If a board stacks shadows that overlap, reverse their order. The spread of a GPUI shadow does not enlarge its corner radius: for a ring with a gap, call `ui::gap_rings`.
- If the fill of a box is translucent, or the box has an `opacity`, give the box no shadow while it is in that state. GPUI also paints the shadow behind the box, where a browser paints none, so the fill looks grey. `Button::shadow_under` is an example.
- Do not use `opacity` of GPUI to copy a CSS `opacity` on an element with layers (a fill with an edge, a label, or a knob). GPUI applies it to each layer alone, so the lower layers show through. Compute the faded colours (`faded_primary`, `ui::switch_inactive`), or put the ground colour over the element (`ui::away_wash`).
- `overflow_hidden()` of GPUI cuts children at a rectangle and ignores `rounded`. If a child with a fill touches a corner of a rounded box, set the radius on the child too: the radius of the box less the width of its border. For the rows of a scrolled list, use `ui::row_wash`. For the foot of a sheet, use `sheet::foot`.
- If two fills touch at an edge that is not on a whole pixel, GPUI shows a thin line of the colour behind them. Round the edge to a pixel (`mark_row` in `crates/ryn-ui/src/input_mark.rs`), or fill the parent with one of the two colours (`picture_frame` in `crates/ryn-ui/src/settings/appearance.rs`).
- GPUI draws a div's own border on top of its children. If a child must cover the line of its container (a chosen tab over a hairline), do not use `border_b`: add the line as the first child, as `ui::tab_bar` does.

## Make and publish the design assets

- No script uploads the accent icons or the fonts of the scripts to the R2 bucket `readwyn-downloads`. `ryn-make-brand publish-icons OUT` writes the icons, whose keys are `icons/<sha256>`. `ryn-make-fonts scripts publish SOURCE_DIR OUT` writes the fonts to `OUT/fonts/`, and their keys are `fonts/<sha256>`. For each file:
  1. `PUT` it to `https://api.cloudflare.com/client/v4/accounts/<account>/r2/buckets/readwyn-downloads/objects/<key>` with `Cache-Control: public, max-age=31536000, immutable`, and for a font also `Content-Type: font/ttf`. The API token comes from `infrastructure/pulumi -C infrastructure/landing-page config get cloudflare:apiToken`.
  2. Download it from `https://downloads.readwyn.com/<key>` and compare its SHA-256.

  Do this before a build with the new table of the icons ships, and before you commit `crates/ryn-assets/src/script_fonts_table.rs`: the app downloads exactly the files that this table pins.
- No tool makes `crates/ryn-ui/assets/music/year-in-review.mp3`. To make it again from the Ogg file that `crates/ryn-ui/assets/music/README.md` names, run `oggdec -o loop.wav bluebonnet_in_b_major_looped_0.ogg` (package vorbis-tools), then `lame -b 64 -q 0 loop.wav year-in-review.mp3` (LAME 3.100). Use an encoder that writes the LAME tag: without its delay and padding values, the loop gets a gap.
