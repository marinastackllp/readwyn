# The styles of real books: Readwyn and a browser side by side

`tools/book-styles` (the binary `book-styles`) shows how the reader shows the styles of real books. It lays out each chapter of a book twice, in one column of 560 px:

- with the reader: the render tree of `ryn_reader::ReaderDoc::chapter`, laid out with `ryn_view::reader::layout` in the view Scroll, and painted with `ryn_ui::reader::snapshot::paint`. It opens no window and does not use `RYN_CAPTURE`. `ryn_ui::reader::snapshot::PaintMeasure` measures the text with the faces of the painter.
- with headless Chrome: the XHTML of the chapter with the CSS of the book, and a user sheet over it (`tools/book-styles/src/browser.rs`, `user_css`). The user sheet sets the font (Literata), the text size (19 px), the line spacing (31/19), black text, and no page colour, as the reader does. The reader keeps its own typography (`docs/reading/reader.md`, "The styles of a book"), so these settings are not differences.

## The books

`corpus/book-styles.json` lists the books. Each book has its `id`, its `source`, its `url` (or the `file` of a book of `corpus/`), its `sha256`, its `licence`, and its `styles` (what `book-styles describe` finds in it: poetry, drama, tables, letters, and more). The list has Standard Ebooks books chosen for their styles, the IDPF epub3-samples, and the EPUB books of `corpus/`.

`book-styles fetch` downloads the books that are missing into `.tools/books/styles/`, one at a time, and checks the SHA-256 of each. The books stay out of git. A book with an empty `sha256` gets the SHA-256 of its first download. `--accept` takes the new SHA-256 of a new release of a book. Standard Ebooks limits the downloads of one address (HTTP 429): the tool waits 8 s after each download and waits 120 s before it tries again.

## The commands

Each command takes the IDs of the books, else every book of the list. An ID can also be the path of an EPUB file. The output goes to `target/book-styles/ID/`, not to git.

| Command | Output |
| --- | --- |
| `readwyn` | `NNN.readwyn.png` for each chapter, `chapters.json` (the lines, blocks, images, and rules of the reader), and the extracted book in `epub/` |
| `browser` | `NNN.browser.png` and `NNN.browser.json` (the computed styles of each element) for each chapter |
| `compare` | `review/`: crops of the styled elements, the reader on the left and the browser on the right, and `review/index.md` |
| `crop ID NNN TEXT` | `NNN.crop.png`: the part of `NNN.readwyn.png` around the first line with TEXT, for a check of one fix |
| `check` | fails if a chapter has no pair of images, or if the two images of a pair have different widths |
| `time` | the time of the render trees of all chapters (`ReaderDoc::chapter`) |
| `describe EPUB...` | the styles of each book, for its line of the list |

Run `readwyn` and `time` in a Linux work container: `tools/readwyn-linux box`. If the container has no Chrome, run `browser` on a computer with Chrome. `compare` needs the output of both.

## The review

A reviewer agent reads `review/index.md` and the crops of one book. It records each difference of a style of the publisher: the chapter, the element, what the reader shows, what the browser shows, the CSS, its cause, and its harm (a lost meaning or a lost look). A difference of the typography of the reader is not a finding. Each cause of 3 books or more, and each cause that loses a meaning, needs a fix (`docs/reading/reader.md`, "The styles of a book").

## The styles that stay different

These causes stay, with their reason (`docs/reading/reader.md`, "The styles of a book").

| Cause | Reason |
| --- | --- |
| `font-variant-numeric: oldstyle-nums` | The numbers of the body text are the typography of the reader (the owner). |
| Vertical centring with `display: flex` inside `@supports` | The centring needs the height of a page. The view Scroll has no page height. The rules of rank 16 apply; only the centring stays. |
| `writing-mode: vertical-rl` | The reader lays out horizontal lines only. Vertical text is a new feature of the layout, not a style. |
| A picture inside a line of text | `ryn_api::Inline` has no kind for a picture. The picture is a block between the two parts of its paragraph, and the second part has no indent. |
| The wrap of text around a floating picture | The picture goes to its side, and the text starts under it. A wrap needs lines of two widths in one block. |
| An inline float (a drop capital, a line number) | It stays in its line: the reader has no float inside a line. |
| The SVG text of a fixed layout | A fixed layout is out of the reader of reflowable books. |
| A cover picture taller than the page | The SVG of the cover is 100 % wide and 100 % high: a browser shows it as wide as the window and about 940 px high. A page of the reader cannot show a picture taller than itself, so the picture fits in the page. |
| A table wider than the page | The browser lets a table of 16 columns run 1502 px wide. A page of the reader has no horizontal scroll: the columns share the page, and long words break. |
| A picture or a table in a table cell | A cell holds text blocks only (`RenderBlock::Table`, `rows: Vec<Vec<Vec<TextBlock>>>`). A cell of pictures or of tables needs a new kind of `ryn_api` cell. The text of a nested table stays in its cell. |
| `font-size: medium` and the other keywords of a size | `medium` is the text size of the reader, not the 16 px of a browser: the body text size is the typography of the reader ("The styles of a book"). |
| `white-space: pre` without a wrap | A long line wraps: a line wider than the page would be cut. |
| An `inline-block` inside a line of text (a stacked fraction, a root sign of a formula in HTML) | `ryn_api::Inline` has no kind for a box inside a line. The box is a block of its own between the parts of its line; the order of the text stays. |
| The underline of a link of the style of a browser | The reader marks a link with its own link colour, a part of its typography. A `text-decoration` of the book shows (`a[href] { text-decoration: underline }` of Project Gutenberg). |
| A heading above 2.5 times the body size | The reader limits a size to 0.5 to 2.5 times the body size ("The styles of a book"). |
| The fallback text of a `video` or an `audio` | The reader plays no video and no audio, so it shows the fallback text of the book, as a reading system without them must. |
| The text that a script of the book shows or hides | The reader runs no script of a book (`docs/security.md`). |
| The centred caption of a `figure` where the book gives no `text-align` | The reader centres a `figcaption` at 0.9 of the body size, its own typography of a caption. A `text-align` of the book wins. |
| The order of the words of a right-to-left line (Hebrew, Arabic) | The reader lays out each line from left to right: the words of a Hebrew line are in the order of their characters, so the line reads backwards. The order needs the Unicode bidirectional algorithm in the layout, the selection, and the hit tests of a line: a feature of the layout, not a style of the book (a Hebrew book without CSS shows the same). The last line of a justified right-to-left paragraph starts at the left for the same cause. A known limit, with no plan (the owner). |
| `position: absolute` | The reader has pages of its own size, so a place on the page of a browser has no meaning: the picture stays in the flow of the text. |
| A length above 16 em | The reader limits a length to 16 em (`MAX_EM` in `crates/ryn-reader/src/css.rs`), also a vertical space. No lost meaning: the half line starts at 15 em. |
| A picture taller than 0.85 of the page | The reader keeps a picture at 0.85 of the height of the page, so its caption fits on its page. No lost meaning. |
| A negative margin | The reader takes no margin below 0. No lost meaning: the signature is one line lower. |
| The style of a `::marker` and of the text of an `::after` | The reader gives the text of a `::before` or an `::after` the style of its element, and a marker its own style. No lost meaning. |
| The side margin of an element in a line after its text | A margin of an element in a line is room before its text only ("The styles of a book"). No lost meaning. |
| A type selector in upper case in XHTML | The reader matches a tag without its case, as HTML does; XHTML is case-sensitive, so a browser skips the rule. The rows have a thin line above and below them. No lost meaning. |
| A `max-height` in `vh` of a picture | The reader keeps a picture at 0.85 of the height of the page; it does not read `vh`. No lost meaning: the picture is larger. |
| The margins of a heading of the style of a browser | A heading without margins of the book has the margins of the reader, a part of its typography. No lost meaning. |
| The marker of a list item that a link in the same chapter targets | The reader draws the marker of a note that a link of its chapter targets as the label of a note: small and in the link colour. No lost meaning: the number stays. |
| Side margins that leave no column (`margin-left: 50%; margin-right: 50%`) | The browser gives a column of 0 px with one word on each line. The reader keeps its least column of about 8 em. No lost meaning: the text stays readable. |
| Italic small capitals | The reader draws small capitals as the capitals of the face at 0.78 of the size, also in italic. The capitals of Literata Italic slant little, so the italic small capitals look almost upright. The browser uses the small capitals of the font. No lost meaning. |
