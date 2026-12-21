# The Text panel, the views, the bookmarks, and the files of the reader

This document gives the render tree of a chapter, the rules of the Text panel, the spacing of the page, the fonts of the reader, the view Scroll, the bookmarks, a book file from the desktop, and Quick Look. `docs/features.md` rows 11, 33, 35, and 36 tell what the reader does. The boards are `ReaderTextSimple`, `ReaderFonts`, `ReaderFontsAdded`, `ReaderSpacing`, `ReaderSepia`, `ReaderScroll`, `ReaderScrollContents`, `ReaderBookmarks`, `ReaderBookmarksEmpty`, `ReaderBookmarksRemove`, `ReaderBookmarkSpread`, `ReaderScrollBookmark`, `ReaderPrivateBookmarks`, `ComicReaderBookmarks`, `ComicReaderBookmarksEmpty`, `ComicReaderBookmarksRemove`, `ComicReaderPrivateBookmarks`, `ComicReaderBookmarkManga`, and `ComicReaderOpenedFileBookmarks` in `design/quire/`.

Maths in a book (the tree of a formula, its words, its parts, and its drawing) is in `docs/engine/maths.md`, with its board `ReaderMaths`.

In this document, "the user" is the person who reads. "The reader" is the screen that shows a book (`ReaderView`). "The page reader" is the screen that shows a comic (`ComicView`).

## The render tree of a chapter

`ryn_reader::tree::build_chapter` makes the render tree of a chapter (`ryn_api::RenderChapter`). The reader lays it out (`ryn_view::reader::layout`). A screen reader gets its structure (`docs/ui/accessibility.md`, "The structure of a page").

The doc comments of `ryn_api::RenderChapter`, `StyledRun`, and `ryn_api::Formula` (`crates/ryn-api/src/render.rs`) give the parts of the tree.

## The styles of a book

The reader keeps its own typography (a decision of the owner). A book does not set the font, the text size of the body, the line spacing, the page colour, or the colour of the text. The reader does not use the fonts that a book holds ("The fonts of the scripts"). A style that the user sets in the Text panel wins over a style of the book. The reader does not run the scripts of a book.

The reader reads the styles of the book that carry the form of the text (`crates/ryn-reader/src/css.rs`, `crates/ryn-reader/src/selector.rs`). `tools/book-styles` compares the reader with a browser on real books (`docs/reading/book-styles.md`). The tests of `crates/ryn-reader/src/tree_book_styles_tests.rs` and `crates/ryn-view/src/reader/layout_book_styles_tests.rs` give the behaviour of each property in detail.

The module docs of `crates/ryn-reader/src/selector.rs` and `crates/ryn-reader/src/css.rs` give the selectors and the cascade. `ryn_api::MAX_LETTER_SPACE` gives the letter space of a book, and `open_generated` of `crates/ryn-reader/src/tree.rs` gives the generated text.

- Blocks: the alignment, the alignment of the last line and of a line before a `br` (`text-align-last`, `TextBlock::align_last`), the indent of the first line, the margins and the padding of each side, the side margins of a `blockquote` (2 em on each side) and of a `figure` (2.5 em), as in a browser, unless the book gives its own, `width` and `max-width` (the smaller of the two, `COLUMN_EM`) with `margin: auto` (a centred block), `display` (`none`, `block`, `inline-block`, `inline`; an unknown value is skipped), `border` of each side, also from `border-style` and `border-<side>-style` (`BlockBorder`: the blocks of one element of a border share its box), `visibility: hidden` and `collapse` (the element does not show), `float` of a block or a picture, and `direction: rtl` (and `dir="rtl"`; `left` and `right` of `text-align` are sides of the page, also in a right-to-left text; `start` and `end` follow the direction of the text). A margin of an inline element becomes space in its line. A margin does not join through a border or a padding, as in a browser. Two boxes of a padding and a line are their joined margin apart between their lines. A margin in `em` is in the text size of its element. The margins of an `hr`, and of a rule of a `::before`, are the space above and below its rule. An `hr` of `width: 0`, or of borders of no style and no background, shows no line, as in a browser. The text of a paragraph after a block in it has no indent. An indent in `pt`, `px`, or `%` is a length of the page, as a margin is (`TextBlock::text_indent`).
- An element as wide as its text (`display: inline-block`, `inline-table`, or `table`, without a `width`): its blocks share one column, as wide as their widest line as the reader shows it, and at most its `max-width`. A list of `inline-block` is one box too. An `inline-block` goes where the text of its parent goes; a `table` goes by its auto margins. The margins of such a box do not join the margins around it or the margins in it, as in a browser. The box fits each of its lines with its indent, so a line keeps its indent down to 1 em of text; a block outside such a box keeps at least 4 em for its text.
- Text: italic, bold, small capitals, `text-decoration` (`underline`, `line-through`, and `overline`, also over the spaces between the words of one run, `Line::rule_gap`; `none` takes back the line of a `u`; the bottom border of an element in a line is a line under its text), `font-size` from 0.5 to 2.5 times the size of the parent (a keyword of a size is a size of the root, as in a browser; also in the shorthand `font`), `vertical-align` (a run raised by a line or more is the first part of a dropped line of a poem; `top` and `text-top` keep a `sup` raised and do not move other text), `text-transform`, and `white-space: pre` and `pre-line`. Only the white space of CSS collapses (space, tab, line break): a no-break space and a hair space stay.
- `all: initial`, `all: inherit`, `all: unset`, and `all: revert` take back each declaration of the rules before them and each default of the reader; `initial` gives the inherited properties their first values. `inherit` gives the element the side margins of its parent. A list item of another `display` than `list-item` has no marker.
- Line breaks: the doc comment of `TextBlock::lines_before` (`crates/ryn-api/src/render.rs`).
- Ruby (the readings of rare kanji): the doc comments of `StyledRun::ruby` (`crates/ryn-api/src/render.rs`) and `ruby_readings` (`crates/ryn-view/src/reader/layout.rs`).
- Lists: `list-style-type` (`none`, `disc`, `circle`, `square`, `decimal`, letters, Roman numbers, Greek letters), and the `type`, `start`, and `value` attributes. A list has the padding of a browser, 2.5 em (40 px): a `padding-left` of the book replaces it. A list in a list has no top and no bottom margin of the reader, as in a browser; a margin of the book stays. A marker of `list-style-position: inside` is the first text of its line, and it is no text of the book.
- Tables: the widths of the columns (from `col`, `td`, and `th`, else from the text of the cells, as a browser does; a column is at least as wide as its widest word, and the word stays whole in it, `FIT_SLACK`), `colspan`, `rowspan`, the alignment of the cells, `vertical-align: middle` of a cell, of its row, or of its row group, the space between the blocks of a cell, the width and the place of the table, the margins around it (`TableStyle::space`), and its borders: the `border` attribute, the `rules` attribute (`all`, `rows`, `cols`), and the CSS of the table and of its cells. The top and the bottom border of a row or a row group show only in a table of `border-collapse: collapse`, as in a browser. A line is 1 px, whatever its style and its width. A table whose cells have no padding of the book takes the small padding of a browser (0.1 em). A table of a book without styles keeps the old look: equal columns and a line between the rows. A table of the margins of the reader has 0.6 em on each side.
- Pictures: `width`, `height`, and `max-width` in em, px, or %, the `width` and `height` attributes, and the width of an `svg` that holds an `image`. A height in % is a part of the `height` of the parent. A picture in a line goes where the `text-align` that the book gives its line puts it. A picture under no alignment of the book, and a picture of `display: block`, is in the centre. A picture fits the column and the page, between the side margins of the blocks around it. An SVG picture larger than the window draws shows as a smaller copy of the same drawing (`ryn_formats::svg::shrink_svg`).
- Hidden: `display: none`, the `hidden` attribute, `epub:case` of an `epub:switch`, and an element moved off the page for a screen reader of a browser (`position` with an offset of -50 em or more, or `clip: rect(0 0 0 0)`).
- Lengths: a side margin or a side padding in % is a part of its containing block: the column of the default settings (`COLUMN_EM`), less the side margins of the blocks around it. An indent in % is a part of the width of the block itself. A block in a table cell takes the column of the default settings. A length is at most 16 em from zero. A table has at most 1000 columns, and a `colspan` or a `span` is at most 1000.

The reader does not show these styles of a book. `docs/reading/book-styles.md`, "The styles that stay different", gives each cause with its reason.

- `font-variant-numeric: oldstyle-nums`: the body text keeps the lining numbers of the reader font (a decision of the owner).
- The order of the words of a right-to-left line (Hebrew, Arabic), and the start of the last line of a justified right-to-left paragraph. This is a known limit, with no plan (a decision of the owner).
- The colour of the text and of the background, and `background-image`.
- Vertical centring with `display: flex` and a height of the page: the view Scroll has no page height.
- `writing-mode: vertical-rl`: the reader lays out horizontal lines only.
- A picture inside a line of text: the picture is a block of its own between two parts of its paragraph. A formula of MathML stays in its line ("The render tree of a chapter").
- The wrap of text around a floating picture: the picture goes to its side, and the text starts under it. A floating block of text (a label in a margin) takes its side, and the next block goes beside it. A floating block keeps its width down to 1 em; another block keeps at least 4 em for its text. A page ends below a float and the line at the bottom of its box (`Pager::page_number`).
- An inline float (a drop capital, a line number) stays in its line.
- The text of a fixed layout in SVG.
- `white-space: pre` without wrap: a long line wraps.
- Multiple columns.
- A cover picture taller than the page (the SVG cover of Project Gutenberg, 100 % wide and 100 % high): the picture fits in the page. A picture is at most 0.85 of the height of the page, also under `max-height: 100vh`.
- A table wider than the page (a log of 16 columns): the page has no horizontal scroll, so the columns share the page and long words break.

## The two levels

The Text panel has two levels. The panel always opens at the first level.

The first level shows only the size stepper, the five page colours, the four styles, and the row "Customize" with its summary ("Literata · Pages").

"Customize" opens the second level. The second level has a back button "Text", the title "Customize", "Reset to Classic" (with the name of the style of `ReaderSettings::style`), and the rows Font, Spacing, and Layout. Only one row is open at a time. A click on the open row closes it.

- Font: the tiles, "Add font…", and the help line. The summary is the short name of the font.
- Spacing: Line, Letters, and Words. If all three are normal, the summary is "Normal". Else the summary is "Custom".
- Layout: View (Pages, Scroll), Margins, and Page turn. The summary is the view. In the view Scroll, the row Page turn is dimmed and takes no click (`ReaderScroll`). While "Less motion" is on (`docs/ui/accessibility.md`), the reader turns each page with a fade, and a note under Page turn says "Less motion is on: pages fade." (`ReaderPageTurnLessMotion`). The row "Page turn" of Settings › Reading has the same note.

Settings › Reading shows what `SettingsReading.dc.html` shows: the font, the size, the line spacing, and the margins. The row Size shows the size in points after its slider ("19 pt"), as the stepper of the Text panel does. Both places write the same `ReaderSettings`. A change in Settings › Reading changes the values of the style, as a change in Customize does.

## Styles

`ReaderStyle::look` (`crates/ryn-api/src/reader_settings.rs`) gives the font, the spacing, and the margins of each style. `ReaderSettings::style` gives the chosen style and the selected tile, and `ryn_view::reader::text::reset_label` gives the button "Reset to Classic".

## Page colours

Settings › Reading sets the page colour too: a radio group of the five colours under the text size, the line spacing, and the margins (`SettingsReading.dc.html`, `settings::reading::page_colour_choice`). Tab reaches the chosen colour, and the arrow keys choose the colour after or before. App follows the scheme of the app. Its tile has the tooltip "Follows the light or dark look of the app", because the name alone does not say it. Light, Sepia, and Dark give their colours to the whole reader, with the accent of the app: the ground, the sheet, the bars, the panels, and the popovers. Sepia is Light with the tokens of `sepia` in `design/quire/tokens.json` over it (`.rd-win.sepia` in `design/quire/quire.css`, `Theme::sepia`). High contrast is pure black on pure white in the Light scheme of the app, and pure white on pure black in Dark (`ReaderHighContrast.dc.html`, `Theme::high_contrast`): a 1 px line of the ink edges the sheet and the popovers. "Stronger contrast" chooses it (`docs/ui/accessibility.md`). The Text panel is 360 px wide for the five tiles. The print of a page in the open book of the 3D library (`crates/ryn-ui/src/reader/print.rs`) is white paper in the ink of Light, for each page colour. Readwyn has no command that prints on paper.

## The text size

The doc comments of `ReaderSettings::DEFAULT_FONT_SIZE`, `ReaderSettings::font_size`, `ReaderSettings::default_screen_size`, `ReaderSettings::page_size`, `ReaderSettings::for_page`, `ReaderSettings::screen_size`, and `ReaderSettings::chosen_size_at` (`crates/ryn-api/src/reader_settings.rs`) give the default size and the zoom of Larger text. `ReaderView::step_text_size` and `ReaderView::default_text_size` (`crates/ryn-ui/src/reader/text.rs`) give the keys and the commands of the View menu.

## Spacing

`TextSpacing::letter_em` and `TextSpacing::word_em` (`crates/ryn-api/src/reader_settings.rs`) give the steps Letters and Words. The doc comments of `Spacing`, `Spacing::of`, `Spacing::gaps`, and `Spaced` (`crates/ryn-view/src/reader/layout.rs`) give how the page adds the space. The font of a fragment in `crates/ryn-ui/src/reader/canvas.rs` turns the ligatures off for a text with a letter space.

## Japanese, Chinese, and Korean

The layout of the reader (`crates/ryn-view/src/reader/layout.rs`) breaks a line at a space, and inside a run of text without spaces at each place where `ryn_text::line_break::breaks_between` allows a break (`docs/ui/text.md`, "Line breaks").

The module doc of `crates/ryn-text/src/line_break.rs` gives the places of a break. `tokens`, `word_breaks`, and `word_range` (`crates/ryn-view/src/reader/layout.rs`) and `RunStyle::no_hyphenation` give how the reader uses them.

## Fonts

The eight tiles are Literata, Georgia, Palatino, Charter, Avenir, Helvetica, Atkinson Hyperlegible ("Atkinson"), and Lexend.

Georgia, Palatino, Charter, Avenir ("Avenir Next"), and Helvetica ("Helvetica Neue") are fonts of the system, not of the app. macOS has them. Linux and Windows often lack some of them, and then the text system shows the book in another font. The tile of a font that the computer lacks has the line "Not on this computer" in place of "Aa" (`LinuxReaderFonts.dc.html`, `.fo.miss`). The tile still chooses the font, so a setting that comes from a Mac stays. A font is on the computer if the text system knows its family, without regard to case (`ryn_view::settings::fonts::on_this_computer`). The app reads the families of the text system once (`ryn_ui::fonts::on_this_computer`). The bundled families and an added font always count. The styles Modern (Avenir) and Compact (Charter) do not say it.

Atkinson Hyperlegible and Lexend are bundled, under the SIL Open Font License (`crates/ryn-ui/assets/fonts/OFL-*.txt`). The licence of each font that the app binary embeds goes with the app: in `Readwyn.app/Contents/Resources/Licenses/` (`tools/make-app`) and in `/usr/share/doc/readwyn/fonts/` of the deb and rpm packages.

The comment of Atkinson Hyperlegible in `SOURCES` of `tools/make-fonts/src/main.rs` gives the bundled families, and `RunStyle::medium` (`crates/ryn-api/src/render.rs`) gives the weight 500 of a book.

## Added fonts

"Add font…" opens the open panel of the system. The user can pick several files. A TrueType font, an OpenType font, and a collection work. The font of the last file that loads becomes the font of the page.

- A font of the user is `ReaderFont::Added(id)`. The `id` comes from the family name, so all the files of a family are one tile. To get a bold and an italic, the user adds those files too. A face that the family lacks shows as the nearest face.
- The doc comments of `ryn_formats::font` (the module, `read_faces`, `reserved_family`), of `crates/ryn-assets/src/reader_fonts.rs` (the module, `add`, `remove`), and of `ReaderDoc::apply_add_font_files` and `FontsAdded` (`crates/ryn-view/src/reader/text.rs`) give the check of a file, the font that the core keeps, a family of the app, and a font that the text system refuses.
- The × on a tile removes the font without a question, because the user can add it again. If it is the font of the page, the page goes back to the font of the style. The text system cannot unload a font, so the font stays in memory until the app ends.
- If the settings name a font that is gone, the page uses Literata.

A font belongs to one Mac. The client calls the local core, as for the reader settings.

## The fonts of the scripts

A letter of Tamil, Japanese, Chinese, or Korean that the font of the page does not have draws with the font of its script: the Readwyn font or the font of the system, in the forms of the language of the app first (`docs/ui/components.md`, "The fonts of the scripts"). The serif faces of the script follow Literata and the fonts that the reader added; the faces of the UI follow the other families (Linux has one list for all fonts: the faces of the UI).

- The reader does not use the fonts that a book holds (`@font-face`): a book never has a font of its own for its text.
- A book whose language (`ReaderBook::language`) is Japanese, Chinese, Korean, or Tamil, on a computer without a font for its script, shows the offer of the font where the bar of Listen shows (`ReaderScriptOffer.dc.html`): "This book is in Japanese. Download the Japanese font (23.2 MB) to read it." with "Not now" and "Download", then the progress. The script of a Chinese book follows its tag: `zh-Hant`, `zh-TW`, `zh-HK`, `zh-MO`, and Cantonese (`yue`) are Traditional Chinese, the others Simplified Chinese (`ryn_view::languages::script_of_book`).
- The offer shows once for a script in a reader, and never after "Not now" (`language_offers_closed` of `settings.json` holds the language of the script). The bar of Listen hides it while it shows.
- At the end of the download, the book lays out again with the new font (`LayoutKey::fonts`, `crates/ryn-view/src/reader/model.rs`).

## The pages and the turn buttons

The doc comments of `TWO_PAGE_WIDTH`, `TURN_BUTTONS_WIDTH`, and `FOOTER_HEIGHT` (`crates/ryn-view/src/reader/geometry.rs`) give the measures. `ReaderModel::kept_offset`, `ReaderModel::end_of_text`, and `ReaderModel::at_end_of_book` (`crates/ryn-view/src/reader/place.rs`), `ReaderModel::click_target` (`crates/ryn-view/src/reader/click.rs`), and `ReaderModel::update_spread_layouts` (`crates/ryn-view/src/reader/pages.rs`) give the place and the turns. `ReaderBook::opened_from_device` (`crates/ryn-api/src/reader.rs`) and `ryn_api::reading_place::open_place` (`crates/ryn-api/src/reading_place.rs`) give the place from a device and its toast. `footer_percent` (`crates/ryn-view/src/reader/footer.rs`) gives the percent of the footer.

- In the view Pages, these inputs turn pages: the left and right arrow keys, Space, Page Up, Page Down, the two round turn buttons beside the sheet, clicks on the left or right part of the pages, and trackpad swipes. While no screen reader reads the window, Home and End (Go › Start of the Book, End of the Book) show the first and the last spread of the book (`ReaderModel::end_of_book`), Up and Down do nothing, and Go › Line Down and Line Up are off: the reader handles them only in the view Scroll. While a screen reader reads the window (`window.a11y_collecting()`), Up and Down move the caret of the screen reader by line, and Home and End move it to the start and the end of its line (`docs/ui/accessibility.md`, "The keyboard").
- The turn buttons show if the window is at least 832 px wide and the contents panel is closed. The smallest window of the app is 960 px wide.
- With the contents panel open, the sheet shows one page, and its column starts at 392 px or more, never under the panel (`geometry`).
  - If the closed column fits there, the page keeps it: no line and no page number change. At the right of the window (`kept_at_right`), the ground beside the panel can be under 32 px, or the panel can cover some padding.
  - Else the column is narrower while the panel is open (`ReaderContentsNarrow`), and the rows and the footer give the pages of that layout. After a choice, the footer gives the page of the closed layout.
- A book opens at its stored reading position. A book with a progress above 0 % and below 100 % but no stored position opens at that share of its text (`ryn_api::reading_place::place_at_share`), so "Continue reading" continues. This rule applies also to a book with the status Read. A book at 100 % opens at its start, also with a stored position: its main button is "Read again" (`BookRow::read_to_end`, `BookStatusFinished.dc.html`).
- The first spread of the book has no Previous, and the last spread has no Next.
- A click on the side turns the page only if the setting "turn with a click on the side" is on.
- A press or a drag on the progress track goes to that place of the book.

### The place of a picture

The canonical text gives an image the offset of the text after it (`ImageBlock::offset`, `crates/ryn-api/src/render.rs`).

`scaled` (`crates/ryn-ui/src/reader/snapshot.rs`), `with_offsets`, and `page_holding` (`crates/ryn-view/src/reader/layout.rs`) give the picture and its page.

## The page counts

### The page starts of a book

`ReaderModel::page_starts_to_keep` (`crates/ryn-view/src/reader/pages.rs`) gives the page starts that the reader keeps.

## Links and footnotes

`ClickTarget` (`crates/ryn-view/src/reader/click.rs`), `LinkAction::of` (`crates/ryn-view/src/reader/place.rs`), and `ReaderView::follow_link` (`crates/ryn-ui/src/reader/place.rs`) give what a click on a link does. `ReaderModel::footer_end_text` (`crates/ryn-view/src/reader/footer.rs`) and the footer of `crates/ryn-ui/src/reader/bar.rs` give the address in the footer. `open_note` and `NOTE_SCALE` (`crates/ryn-reader/src/tree.rs`) give the printed footnote, and `Marker::note`, `NOTE_LABEL_SIZE`, and `NOTE_LABEL_ROOM` (`crates/ryn-view/src/reader/layout.rs`) give its label. `ReaderModel::wash_note` (`crates/ryn-view/src/reader/place.rs`) gives the wash of "Go to the note".

- The colour of a link of the book: `Palette::link` (`crates/ryn-ui/src/reader/mod.rs`).
- A link inside the book and "Go to the note" of a footnote keep the place before the jump, as a search does (`docs/reading/search.md`, §3, "A search never loses the place of the user"): the footer offers "Back to p. 196" and "Stay here", ⌘[ (Alt+← on Linux and Windows) goes back to the place and closes nothing, and the stored reading position stays at the place until the user goes back, clicks "Stay here", or turns back onto it. A place that is kept already stays: after a search and then a link, "Back to" names the place before the search.
- A link that leaves the book (`ryn_api::web_link_address`, `LinkTarget::web`) looks and works as the other links: the link colour, a Tab stop, and a link node for a screen reader, with the address as its description (`ReaderWebLink.dc.html`). Another scheme gives no link: the text stays plain.
- `ryn_view::reader::links::page_links` gives the links of a page. Return on a link that has the focus does what a click does. `docs/ui/accessibility.md`, "Links and footnotes", gives the keyboard and the screen reader.
- The layout draws the head of a group of notes: the doc comment of `place_notes_head` (`crates/ryn-view/src/reader/layout.rs`).

## A screen reader that reads on

While a screen reader reads the window, the page gives it the text of the whole chapter, and the reader turns to the page of the line that it reads (`docs/ui/accessibility.md`, "Continuous reading"). The counting of the pages then lays out the chapter of the spread in full also in the view Pages, also after a jump into it, when each page count is known already (`ReaderPages::whole_chapter`). A turn that the screen reader asks for is a turn of the settings, as a key gives it: the reading position is stored, and the book opens there again. The caret of the screen reader and the place that the footer says stay while the screen reader turns the pages; a turn or a jump of the reader puts the caret at the start of the new spread and says the new place. Exception: on Linux, a turn with → or ← keeps the caret where it is (`ReaderView::arrow_turn`, `ReaderModel::begin_turn_with`). Orca says one character for a caret move after these keys, so the owner decided to drop that move on Linux. A caret key then goes on from the start of the new spread.

## Read-along audio

A book with read-along audio (EPUB 3 media overlays) plays its own narration in Listen (`docs/reading/listening.md`, "Listening in the reader"). The boards are `ReaderNarration.dc.html` and `ReaderNarrationVoice.dc.html`.

### The narration of a book

The module doc of `crates/ryn-formats/src/overlay.rs`, `Epub::overlay_files`, and `place_clips` give the parts of a narration.

- `docs/security.md` gives the limits of the SMIL files, the clips, and the audio.

### The audio

The module doc of `crates/ryn-formats/src/audio.rs` gives the formats and the decode of a clip. `BookNarration` (`crates/ryn-listening/src/narration.rs`) gives the rate and the last audio file.

### Listening to the narration

`ryn_tts::narrator::Narration` (`crates/ryn-tts/src/narrator.rs`) gives the parts and the pauses, and `ListenState::narration` (`crates/ryn-api/src/listen.rs`) gives the mark. `BookDetail::narrated` (`crates/ryn-api/src/book.rs`) and `KnownNarrations` (`crates/ryn-listening/src/narration.rs`) give the detail of a book with a narration.

- The narration plays in Listen, with the player bar, its controls, the speed, the time left in the chapter, and the page that follows.
- The narration is the default. While the narration plays, the voice chip says "Narration". The menu of the voice chip of a book with a narration has "Narration · From the book" first, then the voices of the book's language. A voice of the menu goes on from the place in that voice and becomes the voice of the book (Edit details › Voice). "Narration" goes on from the place with the narration and sets the voice of the book to Automatic.
- A decision of the implementer: a voice of listening that the user chose for the book (the voice chip, or the Voice field of Edit details) wins over the narration. It wins only if it can read on this computer: a ready voice of the language of the book (`docs/reading/listening.md`, section 6). The voice of a book is a record of the library, so another computer of the library can have chosen a voice that this computer does not have, and the user can remove the download of a voice. Then the narration plays, and the reader offers no download. Automatic, and a system voice that only speaks looked-up words, keep the narration. So the choice stays with the book, and the user has one place to change it.
- A book with a narration needs no voice: listening starts with no voice downloaded, and the reader offers no download.
- The narration plays from the EPUB file that the reader reads, on this computer: a book of the server of this Mac, or a file outside the libraries. For a book of another Mac, it plays only from the copy of a book that reads offline (`docs/engine/server.md`). Readwyn does not download a book to listen to it. Without the file, the voice reads the book.

## The shapes of the pages

The module doc of `crates/ryn-ui/src/reader/shapes.rs` gives the preparation of the spreads next to the one that shows.

## The view Scroll

`ReaderSettings::view` (`crates/ryn-api/src/reader_settings.rs`) gives the setting.

In the view Scroll, the book is one column on one sheet, from the top bar to the footer. The two-page spread, the page-turn animations, the turn buttons, the running head, and the page number under the text are off. The setting "always one page" has no effect. Comics keep their page reader. The print of the 3D library stays page based: it prints the page at the top of the view and the page before it.

### The sheet

`scroll_geometry` (`crates/ryn-view/src/reader/geometry.rs`) gives the sheet, its padding, and the room of the contents panel. `ReaderView::render_scroll_bar` (`crates/ryn-ui/src/reader/flow.rs`) gives the scroll indicator.

### Only what is near the view

The module doc of `crates/ryn-view/src/reader/flow.rs`, `ReaderModel::fill_column` and `COLUMN_MARGIN` (`crates/ryn-view/src/reader/flow.rs`), `ReaderModel::forget_far_chapters` (`crates/ryn-view/src/reader/pages.rs`), `CountedChapter` (`crates/ryn-view/src/reader/model.rs`), `folio::estimated_page` (`crates/ryn-view/src/reader/folio.rs`), `ReaderView::paginate_slice` (`crates/ryn-ui/src/reader/pages.rs`), `COLUMN_IMAGES` (`crates/ryn-ui/src/reader/mod.rs`), and `ReaderView::render_column` (`crates/ryn-ui/src/reader/flow.rs`) give what the column lays out, keeps, and draws.

- A chapter above the place must be laid out in full, because the pages of a chapter come from its start. The column stops at the first line of the chapter until the slices have the chapter above it, normally in less than a second after a jump. The column also stops at the last page that is laid out, until a slice lays out more of the book.

`crates/ryn-app/tests/perf.rs` measures the frames of the column with native wheel events ("Reader, view Scroll" in `docs/engine/performance.md`). The target is that of the other scrolled lists: 16.7 ms. The wait for a drawable of the guest is not part of the target, because page turns have it too.

### Moving the column

| Input | Move |
|---|---|
| Trackpad | Its pixels. |
| Mouse wheel | Its lines, at the line height of the body text. A wheel over the footer moves the column too. |
| Up, Down | 3 lines. |
| Space, Shift-Space, Page Down, Page Up, Right, Left | The height of the view less 2 lines, at once and without an animation. The two lines keep the eye on its place. |
| Home, End | The start and the end of the book. |
| A press or a drag on the progress track | The place under the pointer, at the release, as in the view Pages. |

The column stops at the start and at the end of the book, with a full view at the end. ⌘↑ and ⌘↓ go to the start and the end of the book in both views. The view Pages handles Up, Down, Home, and End as "The pages and the turn buttons" gives. A click on the side of the window moves nothing in the view Scroll, because a click there is on the text.

### The place

- The place is the first line at or under the top of the view. At the end of the book, the place is the end of the text of the last chapter, also if the page at the top of the view is in an earlier chapter (a short last chapter, as "About the author"). A jump (Contents, a link, a find match, "Show in book", a stored position) puts its line at the top of the view. The first line of a chapter shows with the space above the chapter. So a place that opens again shows the same line at the same height.
- A new font, size, spacing, margin, or view, and a narrower window, keep the place (`ReaderModel::kept_offset`, `crates/ryn-view/src/reader/place.rs`).
- A new note moves a few words. The column keeps its page and its distance.
- The view Scroll stores the place when its column is at rest: the doc comment of `COLUMN_REST` (`crates/ryn-ui/src/reader/mod.rs`).
- The percent and the place of the footer follow each frame. At the end of the column, they show the last page of the book and 100 %, also if the page at the top of the view is an earlier one. A jump to the end of the column (⌘↓, the contents, a link) is not the end of the book: the footer and the stored place give the line at the top of the view, until a scroll moves the column ("The pages and the turn buttons").

### Text in the column

`ReaderModel::text_chapter` (`crates/ryn-view/src/reader/place.rs`), and `EDGE_TICK`, `edge_speed`, and `Column::within_chapter` (`crates/ryn-view/src/reader/flow.rs`), give the chapter of the text and a drag at an edge.

- A drag stays in the chapter of its press. A selection is a range of one chapter, and `AnnotationAnchor` has one `chapter` with `start` and `end` in the canonical text of that chapter. So a highlight, a note, and the selection popover hold one chapter, also in the view Pages. A selection across two chapters needs a new form of the anchor.
- A drag goes on over the bars, over a panel, beside the sheet, and outside the window. A pointer outside the view counts at the nearest line in the view.
- A move of the column closes the popovers, the footnote, and the selection, as a page turn does. A move during a drag keeps the selection.

## Full screen

Full screen shows the pages without the bars (`ReaderFullScreen.dc.html`). The reader and the comic reader have it. The rules are in `ryn_view::reader::full_screen`. The window side is in `crates/ryn-ui/src/reader/full_screen.rs`.

### Start and end

`FullScreen::leave` (`crates/ryn-view/src/reader/full_screen.rs`) gives the end of full screen.

- The button "Full screen" is the last button of the top bar, after the bookmark. The bar of a book file outside the libraries has no such button, so the chip "Not in your library" keeps its room ("A book file from the desktop"). The key still works there. Its key is ⌃⌘F on macOS and F11 on Linux and Windows (`crate::menus::FULL_SCREEN_KEY`). On Linux and Windows, View › Full Screen of the menus has the same key. On macOS, the system gives the menu View its own command "Enter Full Screen".
- The button and the key make the window full screen, and the bars hide. If the window is full screen already, only the bars hide.
- Escape on the page ends full screen. Escape first closes what is open (a panel, a popover, the find bar), as outside full screen. The book stays open. Only Escape outside full screen closes the book.
- After the button or the key, the page has the keyboard focus. So the next Escape ends full screen.

### The pages

`GROUND_TOP` and `GROUND_BOTTOM` (`crates/ryn-view/src/reader/full_screen.rs`) give the ground.

- The comic reader in full screen gives its pages the whole window (`ComicReaderFullScreen.dc.html`). The pages keep their own margin of 16 px.
- A change of the size of the pages is a new layout. The place stays.

### The bars

`FullScreen::pointer` and `HIDE_AFTER` (`crates/ryn-view/src/reader/full_screen.rs`) give when a bar shows and hides.

- In full screen, a bar shows over the page, on the ground (`ReaderFullScreenTop.dc.html`, `ReaderFullScreenBottom.dc.html`). The pages do not move when a bar shows or hides.
- On macOS, the pointer at the top edge of the screen also shows the menu bar and the title strip of the window, over the top of the window: 62 px on a screen without a notch (`Window::full_screen_top_cover`, a patch of `vendor/gpui`). The top bar has that much ground above its controls, so the controls show under them. The pointer over the ground counts as over the top bar.
- The bars that stay in full screen: `full_screen_holds` of the reader (`crates/ryn-ui/src/reader/bars.rs`) and of the comic reader (`crates/ryn-ui/src/comic/mod.rs`). A shortcut that opens one of them (⌘F, ⇧⌘H) shows the top bar.
- A hidden bar in full screen: the doc comment of `FullScreenUi::place_bars` (`crates/ryn-ui/src/reader/full_screen.rs`).
- The popovers keep the limits of the bars: a popover stays between the room of the top bar and the room of the footer, so a bar that shows does not cover it.

### The pointer

`POINTER_REST` (`crates/ryn-view/src/reader/full_screen.rs`) gives when the pointer hides and shows.

### What a screen reader hears

- A screen reader hears the start and the end of full screen (`reader-full-screen-spoken`, `reader-full-screen-left`).

## Bookmarks

A bookmark marks a place in a book. The bookmark button is the last control of the top bar. ⌘D (Ctrl+D on Linux) does what the button does. The tooltip is "Add bookmark · ⌘D" or "Remove bookmark · ⌘D".

### The place

`ReaderDoc::bookmark` (`crates/ryn-reader/src/lib.rs`) gives the texts that a bookmark keeps.

- A bookmark keeps a `ReadingPosition`: the chapter path and the canonical-text offset. So a new font, size, spacing, margin, window, or view moves no bookmark. Each layout finds the page that holds the offset. `docs/storage.md`, "Bookmarks", gives the record.
- In the view Pages, a bookmark marks the start of the page. In a spread of two pages, it marks the left page: the page of the stored reading position and of the page number in the footer.
- In the view Scroll, a bookmark marks the first line at the top of the view (`mark_place`, `crates/ryn-view/src/reader/bookmarks.rs`).
- A bookmark keeps no page number, because a page number belongs to a layout. The row shows the page of the current layout, as the rows of Contents do. Until the page counts reach it, the row shows no page. So the rows of the two views show the same bookmarks, with the page numbers of the view that shows.

### What shows

- A page shows the ribbon (`ReaderBookmarks`) if it holds the offset of a bookmark. The first page of a chapter also holds an offset before its first line. A bookmark on the right page of a spread (from another layout) shows there. The ribbon turns with its page, also in a curl turn (`PageArt::ribbon`). A print shows no ribbon.
- The ribbon in the view Scroll: the doc comment of `column_ribbon_right` (`crates/ryn-view/src/reader/bookmarks.rs`).
- The button and the rows of a bookmark that shows: the doc comment of `shown_bookmarks` (`crates/ryn-ui/src/reader/bookmarks.rs`).

### The contents panel

The contents panel (`ryn_view::reader::geometry::CONTENTS_WIDTH`) has the tabs Contents and Bookmarks, and Highlights (`ReaderModel::has_highlights_tab`). The count follows "Bookmarks" and "Highlights" while the list has an item. "Find a chapter" belongs to the tab Contents. The panel opens at the last tab of the book that is open. ← and → go round all the tabs.

The tab Highlights (`ReaderHighlights.dc.html`): `ReaderModel::highlight_rows` (`crates/ryn-view/src/reader/contents.rs`) gives its rows and their pages, and `ReaderView::toggle_highlights` (`crates/ryn-ui/src/reader/contents.rs`) gives its keys.

- Up and Down move between the rows. Return or a click shows the highlight (`ReaderView::show_highlight`, `crates/ryn-ui/src/reader/contents.rs`).
- Under the rows are "Export", a menu with "Markdown…" and "Plain text…" (the same file as the Notebook, `crates/ryn-ui/src/notebook/export.rs`), and "Open in Notebook", which closes the book and shows it in the Notebook (`LibraryWindow::notebook_from_reader`).
- Without a highlight, the tab shows the empty state (`ReaderHighlightsEmpty.dc.html`), or the line of private reading, and no foot.

The tab Bookmarks lists the bookmarks in reading order (`ReaderBook::set_bookmarks`).

- A row shows the chapter path (the book title before the first entry of the table of contents), the page, two lines of the text (a place without text has none), and the date (`ReaderBookmarks`). The date is "Today", "Yesterday", "2 Oct", or "2 Dec 2025" in another year, in the time zone of this computer (on Linux and Windows too).
- Each row has a quiet remove button at all times (`ReaderBookmarks`, `ReaderBookmarksRemove`): a click removes the bookmark. Private reading shows none.
- The empty list is `ReaderBookmarksEmpty`. In the view Scroll, it says "this place" in place of "this page".
- A book can have a bookmark in a chapter that it does not have. A merge of duplicates moves the bookmarks of the other book (`docs/library/health.md`), and a new file of the book can have other chapters. The row shows no page, and a click goes nowhere. The user can remove the bookmark.

### Private reading

`ReaderPrivate.dc.html` says that nothing is saved. So the button is off: it shows dimmed, takes no click, and has its own tooltip. ⌘D does nothing.

A bookmark that exists still shows (`ReaderPrivateBookmarks`): the ribbon, the filled button (dimmed), and the list. A click on a row still goes there. The rows have no ×, because a removal is a change. The empty list says "Private reading saves no bookmark."

A Guest Mac reads privately, so it has the same button. A book outside every library (`ReaderOpenedFile`) saves nothing either. Its board shows the button off, with its own tooltip (see "A book file from the desktop").

### Comics

The page reader has bookmarks. They work as the bookmarks of a book wherever a comic allows it. `crates/ryn-ui/src/comic/bookmarks.rs` draws them. It shares the ribbon, the button, the empty list, and the side panel with the reader.

The module doc of `crates/ryn-ui/src/comic/bookmarks.rs` gives the button, the ribbon, and the list.

- A bookmark of a comic marks a page. It keeps the place in the form of the reading position of a comic (`docs/reading/comics.md`, "Position and progress"; `ComicBook::marked_page`). So a new fit, zoom, window, or the setting "always one page" moves no bookmark. The bookmark keeps no chapter path and no text.
- In a spread of two pages, a bookmark marks the first page in reading order (`ComicState::begin_toggle_bookmark`, `crates/ryn-view/src/comic/bookmarks.rs`). The stored reading position stays the last page of the spread.
- Esc closes the list first, then the comic. If the menu "Add to" is open, Esc closes that menu first.
- Private reading and a Guest Mac work as in a book: the button is off, and a bookmark that exists still shows (`ComicReaderPrivateBookmarks`). Its row goes to the page and has no ×. The empty list says "Private reading saves no bookmark."
- A comic file outside every library has the button of a book file: off, with its tooltip (`ComicReaderOpenedFile`). The list says so too (`ComicReaderOpenedFileBookmarks`). After the add, the page reader shows the bookmarks of the book, and the button is on.
- A comic has no copy on this Mac. While the other Mac is away, the pages that the page reader already shows stay on the screen. The client makes the bookmark with its ID and its time, and the bookmark waits in the queue (`docs/engine/server.md`). A removal waits too.

## A book file from the desktop

A double click on a book file in Finder or in the file manager opens it in Readwyn, at a cold start and with the app running. The boards are `ReaderOpenedFile`, `ReaderOpenedFileLibraries`, `ReaderOpenedOtherLibrary`, `ReaderOpenedFileNoAdd`, `ReaderOpenedFileSelect`, `ReaderOpenedFileBookmarks`, `ComicReaderOpenedFile`, and `LibraryFileNotOpened` in `design/quire/`.

| The file is | What happens |
|---|---|
| In the current library | The book opens at the saved place, with no message. |
| In one other library | Readwyn switches to that library, opens the book at the saved place, and shows a toast that names the library (`ReaderOpenedOtherLibrary`). |
| In several libraries | If the current library has the book, the current library wins, without a message. Otherwise the library where the user read the book last wins, with the toast. If no library has a last-read time, the first of `Backend::libraries` wins: the list of the sidebar. |
| Outside every library | The book opens at once, outside every library. Nothing is saved until the user adds it. |

### The exact file

A library has the book only if it has that exact file: the same bytes. The check is the duplicate check of "Add books" (`Cache::book_with_blob`). Another edition, also with the same title, has other bytes. It counts as a book outside every library, and the review of "Add books" handles it at the add.

### Which libraries count

- The libraries that count are the libraries that the window shows (`Backend::libraries`). While the app shows another Mac, these are the libraries of that Mac, because the window can switch only to them. A library of this Mac then counts for nothing.
- `Backend::book_with_file` gives the Mac that it asks and its level.
- `holder` (`crates/ryn-reading/src/open_file.rs`) gives a library that does not answer. The user gets the book at once and does not wait for one timeout for each library.
- The last-read time is `BookRow::last_read` of each library that has the file, through `Backend::book`. A Guest gets no reading values, so for a Guest Mac the first of the list wins.

### A file outside every library

The reader does not treat a file as a library. `Backend::open_file` opens the file in the core of this Mac, also while the app shows another Mac. `Client` calls the local core for each call of a file. `Wired` answers these calls with an error. The reader holds a `Source`: a library, or a `FileId`. A call that changes reading data needs a library (`ReaderView::in_library`), so no such call exists for a file.

- The module doc of `crates/ryn-reading/src/open_file.rs` gives the copy and the hash in one read, and the files of `opened-files/`. The copy keeps the name of the file. So the reader goes on if the disk or the network volume with the file is no longer there, and a file that changes on its disk changes nothing. In the App Sandbox, the access of the system is needed only for this one read.
- All of this runs on a background thread, with the toast "Opening the book…". The window stays as it was until the answer comes.
- `open_book`, `open_comic`, and `title_of` (`crates/ryn-reading/src/open_file.rs`) give the book, the comic, and the title of a file. So a MOBI, an AZW3, and a PDF read as the converted EPUB 3 of a library does, with the same chapter paths. The scan of a comic stays in memory.

### What the reader shows

- The top bar has "Library" as the back button (the tooltip is "Back to the library"), the title and the chip "Not in your library" in the middle, the add button, Contents, Find, Text, and the bookmark button. The page reader has the same parts around its fit control (`ComicReaderOpenedFile`).
- The title and the chip in a narrow window: the doc comments of `chip_fits`, `title_fits`, `file_room`, and `center_room` (`crates/ryn-ui/src/reader/source.rs`).
- The footer ends with a line that says that the place is not saved until the user adds the book (`ReaderOpenedFile`). Without an add button, the line is shorter (`ReaderOpenedFileNoAdd`).
- Each file starts at its first page. Nothing keeps its place, so a second open starts there again.
- A file works as private reading, with its own messages. The reader stores no position, no time left, and no reading time. So no record, no blob, no cover cache, no stats, and no recent list come from it. A test counts the records of the log (`crates/ryn-core/tests/checks/open_file.rs`).

| Control | What it does in a file |
|---|---|
| Bookmark button | Off, as on the boards: no click, and its own tooltip. ⌘D does nothing. The tab Bookmarks says so too (`ReaderOpenedFileBookmarks`). |
| Selection | The popover has "Add the book to keep highlights", Copy, and Find in the book (`ReaderOpenedFileSelect`). The word menu has no highlight and no My Words items. |
| Lookup | It works, because a dictionary reads no book. It has no button to save the word. |
| Find | It works: `Backend::search_file` and `Backend::file_contexts` search the open file. |
| Contents | It works: the table of contents is in `ReaderBook`. |
| Text | It works. Reading settings belong to this Mac, not to a book, so a change stays. |
| Speech of a looked-up term | It works, with the voice of the app, because a file has no stored voice. |

### Adding

- The add button says "Add to" and the name of the current library. With several libraries, it has an arrow. A click on the arrow opens the menu "Add to": each library with its book count, and a check on the current library. A choice adds to that library. Esc and a click outside close the menu.
- The button adds the copy through `Backend::add_books`, so the name of the file stays. The review of matching books handles a file that looks like a book of the library. The review sheet opens over the reader. In the App Sandbox and on another Mac, the copy goes the way of each add.
- After the add, the reader stays open at the same place: `ReaderView::attach` changes its source, and the first stored position follows at once. The bar becomes the bar of a book in a library. Back goes to the book screen. The toast says "Added to Home library." A choice of another library makes that library the current library.
- If the review ends with Skip, the reader stays as it was. If the add fails, the toast says "Could not add the book." with the reason in the error colour, and the reader goes on.
- "Add to that book" of the review joins the file to a book of the library. The reader opens that book anew at its saved place. This is also true when the book reads the same chapters or the same pages (a CBZ and a CB7 of one scan): a book with a stored place never takes the place of the file, so the first stored position does not overwrite the progress of the book. Only a book without a stored place (a new book) keeps the place of the file in place.

### Who can add

Adding books needs the Admin level (`docs/engine/server.md`, "Levels"). The level belongs to the connection. So on a Mac at the level Read or Guest, no library can take the book, and the bar has no add button. While the Mac with the libraries cannot be reached, the bar has no add button either. The menu lists each library that answers `library_stats`. If no library can take the book, the bar has no add button, and the footer has the short line.

### Choices

- The first start: the first run has one empty library, "My library" (`docs/features.md`, row 9). So a file at a first start opens as a file outside every library, with "Add to My library". Back shows the Welcome page, as the app without a file does. An app without any library has no add button.
- Several files at once: the first file opens, in the order that the system gave them. A toast says how many files did not open. A reader holds one book, and a queue of files would need a screen of its own.
- A file while the reader shows another book: the file opens first. If it opens, the first book closes as Back closes it, and it saves its place. If it does not open, the first book stays.
- A file while a sheet is open: the reader opens over the sheet, as the reader always draws over the window. The sheet keeps its state and shows again after the reader closes. The exception is the review of "Add books", because the reader would need the same sheet for its own add. A toast then asks the user to finish the review and open the file again.
- A second open of the same file or of the book that shows opens no second reader: the window comes to the front. For a file outside the libraries, the core compares the hash, so a copy of the file under another name counts too.
- A file while the 3D library shows: the window leaves the 3D library first, as a drop does.
- `.zip` is no document type. The app reads an OEB package in a ZIP file, but every ZIP file would then open in Readwyn. "Add books" still takes such a file. `.pdb` and `.oeb` have the rank Alternate.

### A file that does not open

The toast says what happened, and the app stays as it was (`LibraryFileNotOpened`). Over a reader it is the toast of the reader. Else it is the toast of the window, in the error colour. A damaged file, another kind of file, or a PDF without text, a folder, a named pipe or a device, a file over 4 GB, a file that is gone, no right to read, and another read error each have their own text (`locales/en/core.ftl`).

`docs/security.md`, "Rules for every boundary", gives the rules of the path.

### The toast of the reader

`source::toast` (`crates/ryn-ui/src/reader/source.rs`) gives the toast of the reader.

### The system

`macos/Info.plist` has `CFBundleDocumentTypes`, all with the role Viewer, and `UTImportedTypeDeclarations` for the types that macOS does not have. PDF has the rank Alternate: Preview keeps PDF, and the user can still choose Readwyn in Open With. `macos/Info.plist` gives the rank of each other type (`LSHandlerRank`).

- The open of a book file from the system: the doc comment of `OPEN_URLS` (`crates/ryn-ui/src/lib.rs`).
- macOS counts the background server as Readwyn too (`docs/engine/server.md`, "The background server"), so a file can reach that process. The process hands the file to the app in the same way as a `readwyn://` address: `Server::request_show_all`, or a new instance with `--open URL`.

`docs/platforms/linux.md`, "A book file from the file manager", gives the part of Linux.

The Quick Look of a book file is in "Quick Look", at the end of this document.

## Quick Look

On macOS, Space on a book file in Finder shows its cover, its details, and its first lines. The boards are `FinderQuickLook`, `FinderQuickLookComic`, and `FinderQuickLookNoCover`. Linux has no Quick Look, so this part is for macOS only.

### The form of the extension

The header comment of `macos/preview/ReadwynPreview.m` gives the form of the extension, and the comment of `preferredContentSize` gives its size.

### What shows

The header comment of `macos/preview/ReadwynPreview.m` gives what the view draws. `Preview::rows` (`crates/ryn-quicklook/src/lib.rs`) gives the rows, and each value comes from the file itself.

### The formats

| Format | Quick Look |
|---|---|
| EPUB (`org.idpf.epub-container`) | The extension. |
| MOBI, AZW, AZW3, PRC (`com.readwyn.kindle-book`) | The extension. |
| CBZ, CB7, CBT (`com.readwyn.comic-archive`) | The extension. |
| PDB (`com.readwyn.palm-book`), OEB (`com.readwyn.oeb-book`) | The extension. |
| PDF (`com.adobe.pdf`) | The Quick Look of the system. It stays, because it shows the pages and a details view cannot show more. PDF also stays with Preview as its default app (see "The system"). If a file named `.epub` is a PDF by its bytes, the extension reports an error. |

macOS has no preview of EPUB of its own, so the extension wins for EPUB. Without the extension, the panel shows the generic preview. The icons of Finder stay with the system.

The list `QLSupportedContentTypes` names exact types. A type that conforms to one of them does not count. If another app declares its own type for an extension (for example for `.cbz`) and the system chooses that type for the file, the file gets the generic preview. `mdls -name kMDItemContentType FILE` shows the type of a file.

### The first lines

`ryn_quicklook::first_lines` (`crates/ryn-quicklook/src/lines.rs`) gives the first lines and where they end.

- A book without such lines, and a book whose text does not read (a book with DRM), has no first lines. The horizontal line above the first lines does not show, and the column ends after the rows.

### A comic

A comic has the board `FinderQuickLookComic`: the doc comment of `details` (`crates/ryn-quicklook/src/lib.rs`).

### No cover, and a damaged file

`kMaxBodyHeight` (`macos/preview/ReadwynPreview.m`) gives the height of the body. `usable_cover` and the module doc of `crates/ryn-quicklook/src/lib.rs` give the drawn cover, and `PreviewError` (`crates/ryn-quicklook/src/lib.rs`) gives a file without a preview.

### Open with Readwyn

The system panel has its own open button in its bar, at the place of the button of the board. The button names the default app of the file. It says "Open with Readwyn" for each format where Readwyn is the default app, for example MOBI, AZW3, and the comics. For an EPUB, Books is the default app until the user changes it, so the button says "Open with Books". A right click on the button lists the other apps of the file, with Readwyn. A choice there opens the book in Readwyn as a double click does.

The extension draws no button of its own: its sandbox does not let it open an app (`lsopen`).

The entitlement `com.apple.security.temporary-exception.sbpl` could allow `lsopen`. The extension does not use it. The Mac App Store does not take it, and it would widen the sandbox of the process that parses files from outside. The board shows the bar of the system, with the button of a file whose default app is Readwyn.

### Light and Dark

The view follows the appearance of the system, and it changes without a new read. The colours are `--win`, `--ink`, `--ink-2`, `--line`, and `--cover-blank` of the Light and the Dark scheme: `ryn_quicklook::colours`, which a test compares with `design/quire/tokens.json`. The shadows of the cover are `--sh-cover`.

### The fonts

The extension bundles its fonts in `Contents/Resources/fonts/`, with the OFL licences. The comment of `font` in `macos/preview/ReadwynPreview.m` gives which face draws which text. The title is `LiterataDisplay-Medium`, with the letter spacing of `.btitle` in the advances of the face (`TRACKING` of `tools/make-fonts/src/main.rs`): the extension sets no letter spacing of its own.

