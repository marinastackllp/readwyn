# The reader, comics, dictionaries, and reading stats

Read this file if you change the reader, book styles, maths, the page reader of comics, Look Up, My Words, the reading time, the stats, or year in review.

The reader shows an open book. `crates/ryn-reader/src/` parses an EPUB into blocks with styled runs (`tree.rs`, `css.rs`, `selector.rs`), and `crates/ryn-view/src/reader/` makes the lines and the pages.

Start in `layout.rs`, `pages.rs`, and `continuous.rs` (the view Scroll) of `crates/ryn-view/src/reader/`. The bookmarks, the highlights, the find, and full screen are in the same folder. `crates/ryn-ui/src/reader/` draws them.

- `crates/ryn-reading/src/` holds the open books for the core.
- `crates/ryn-search/src/lib.rs` has the matching rules of the find.
- `crates/ryn-math/src/` parses and speaks MathML.
- `crates/ryn-view/src/opened/` handles a book file from the desktop.
- `tools/book-styles` compares the styles of real books with a browser.

For Quick Look, read `docs/information/mac-app.md`. For a new control, read `docs/information/interface.md` and `docs/information/accessibility.md`.

## Decisions of the owner

- The owner decided that typography belongs to the reader and the user, not to the book. Do not extend `crates/ryn-reader/src/css.rs` so that a book sets its font, body text size, line spacing, page colour, or text colour. Do not load fonts from a book. If a choice in the Text panel and a book style disagree, the choice of the user wins.
- The owner decided that a book does not choose the shape of the digits: body text always shows the lining digits of the reader font. The reader ignores `font-variant-numeric: oldstyle-nums`. Do not add the property to `crates/ryn-reader/src/css.rs`.
- The owner accepts that the reader has no bidirectional text layout, and plans no work on it. The reader places the words of a Hebrew or Arabic line from left to right, so the line reads backwards. The last line of a justified right-to-left paragraph starts at the left. A change of CSS cannot repair this: a repair needs the Unicode bidirectional algorithm in the line layout, the selection, and the hit tests (`crates/ryn-view/src/reader/layout.rs`).
- The owner decided that Readwyn has no search of the text of all the books of a library. Find looks only in the open book. The reason is the size of the index: a query can match inside a word, so the index must hold a position for each character, which is about 26 bytes per word.

## Book styles: what is a fault, and what is not

- The reader executes no script of a book. If a book uses a script to show or hide text, the reader and a browser differ there. Do not treat that difference as a fault to repair.
- After `book-styles compare`, a reviewer judges each crop of a book. A difference is a finding only if the reader loses a style of the publisher. The reader's own typography (font, body size, line spacing, colours) is never a finding. Fix a cause if it changes or hides a meaning, even in one book, or if it occurs in at least 3 books.
- These differences from a browser are accepted limits of the reader layout. If `tools/book-styles` shows one, leave it:
  - There is no vertical text (`writing-mode`, for example `vertical-rl`).
  - Text does not wrap around a floating picture.
  - An inline float (a drop capital, a line number) stays in its line.
  - A picture stays in its line only if it comes after text of its paragraph and is at most 3 em high. Each other picture in a line splits its paragraph into two blocks. Each other picture in a table cell does not show.
  - The SVG text of a fixed-layout book differs.
  - A long `white-space: pre` line wraps, because the page would cut it.
- The reader deliberately ignores vertical centring that a book makes with `display: flex` and a full-page height: a chapter in the view Scroll has no page height to centre in.
- `crates/ryn-view/src/reader/layout.rs` limits a picture to 0.85 of the page height (`config.height * 0.85`), to leave room for the caption on the same page. Do not raise the limit to the full page.

## Maths

- Some voices pronounce a lone lowercase variable of a formula as a word, for example "a" as the English article. This is accepted: `crates/ryn-math/src/speech.rs` gives the plain letter. Do not respell the letter to correct one voice.

## The page for a screen reader

- While a screen reader reads, `crates/ryn-ui/src/reader/continuous.rs` gives it the whole chapter as one document, also for a very long chapter. The owner kept this on 2026-12-03, although Orca 46 reads the full text at each caret move: on a busy computer, fast presses of Down can repeat one line and miss the next. Do not split the document or cut it to the visible pages to repair this.
- AccessKit 0.25 knows a formula only as a whole (`Role::Math`): it offers no role and no property for a numerator, a root, or a script. For this reason `give_part` in `crates/ryn-ui/src/reader/canvas_a11y.rs` gives each part of a formula as a plain group.
- Table, row, and cell nodes in the document of the page cannot make Orca announce the cell of the caret: Orca takes the caret only from the object with the Text interface, which is the whole document. The AT-SPI interfaces Table and TableCell (absent in accesskit_unix 0.24.1) would not help. This is why `ReaderModel::spoken_caret_entry` speaks the cell itself.
- Orca 46 uses its default script for Readwyn, and that script has no H (headings) or K (links) keys. Do not make Readwyn identify itself as a web browser to get them: this limit is accepted. Tab and the flat review of Orca reach the page structure.

## Comics

A comic is a CBZ, CB7, or CBT archive of page images. It has no text.

- `crates/ryn-formats/src/comic/` reads the archive: the pages and their order, `ComicInfo.xml`, and the cover. Start in `mod.rs`.
- `crates/ryn-reading/src/comics.rs` has the page list, the reading copy of a CB7 or a CBT, and the pages that the page reader asks for.
- `crates/ryn-api/src/comic.rs` has the types and the reading direction.
- `crates/ryn-view/src/comic/` has the state, the layout, and the actions of the page reader. `crates/ryn-ui/src/comic/` draws it.
- `crates/ryn-cli/src/comics.rs` has the commands.
- `crates/ryn-device-sync/src/send_to_device.rs` sends a comic to a Kobo as a CBZ. `kindle_send.rs` and `tolino_send.rs` in the same folder skip a comic.

## Dictionary lookup and My Words

The reader looks up the text at a position in a paragraph, and My Words keeps the saved terms.

- `crates/ryn-dict/src/` has the dictionaries and the lookup. Start in `lib.rs` (the traits `Dictionary` and `Lexicon`) and `lookup.rs`. The sources are `macos.rs` (the macOS Dictionary) and `wordnet/` (Open English WordNet).
- `crates/ryn-words/src/` has the saved terms (`words.rs`), and the order and the downloads of the dictionaries (`dictionaries.rs`). Its types are in `crates/ryn-api/src/words.rs` and `crates/ryn-api/src/dict.rs`.
- `crates/ryn-view/src/reader/lookup.rs` and `crates/ryn-ui/src/reader/lookup.rs` have the lookup of the reader.
- `crates/ryn-ui/src/notebook/words.rs` shows My Words.
- `crates/ryn-device-sync/src/word_sync.rs` syncs the words with a device.

### Add a dictionary source

- If a new source in `crates/ryn-dict` implements `Dictionary` directly, not through `Lexicon`, its `look_up` must go through `lookup::on_shown_text`, and its `entry` must clean the term with `lookup::shown`. Otherwise a soft hyphen or a word joiner in the book cuts the word, and the page marks only a part of it. No check covers a new source.

## Reading time, stats, and year in review

This area measures the time that the user reads, shows the reading stats, and plays year in review: a story of cards for one year. `crates/ryn-reading/src/reading_time.rs` records the reading sessions, and `crates/ryn-store/` keeps them. `crates/ryn-stats/` counts them: `src/figures.rs` for the figures of a range, `src/review.rs` for the cards of a year. The calls are in `StatsCalls` (`crates/ryn-api/src/calls.rs`), and the model of the time left is in `crates/ryn-api/src/reading_time.rs`. The state and the layout of the cards are in `crates/ryn-view/src/stats/` (`card.rs`, `story_cards.rs`). The screens are in `crates/ryn-ui/src/stats/`: `screen.rs` is Stats, `story.rs` is year in review, and `review_image.rs` is the image of the summary.

### Cards of year in review

- The owner decided that the boards of year in review with a grid of covers (`YearReviewSummary*`, `LinuxYearReviewSummary`, `YearReviewAuthor`, `YearReviewRated`) keep their older cover layout. For the rows, sizes, and place of these covers, follow `summary_grid` and `card_grid` (`crates/ryn-view/src/stats/card.rs`) and `GridPlace` (`crates/ryn-ui/src/stats/story.rs`). Do not judge a capture of these covers by its board, and do not correct the board.
- A card never shortens a name or a figure. If the text is wider than its line, it wraps between words, and the card grows if necessary. This rule applies to each new card in `crates/ryn-ui/src/stats/story.rs`: the tests check only the figures of the summary card.

### Reading time

- Pages read while the server of another computer is away add no reading time on purpose. The client sends the waiting `Queued::Position` changes all at once after the reconnect, and the server measures each interval by its own clock at arrival (`turn_page` in `crates/ryn-reading/src/reading_time.rs`). These intervals are too short to measure reading.
