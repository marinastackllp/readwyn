# PDF conversion to EPUB 3

Readwyn converts each PDF to EPUB 3 at import, as row 14 of `docs/features.md` states. The conversion reflows the text of the pages into paragraphs, headings, images, and a table of contents.

A PDF has no canonical text of its own, so the guarantees of section 4 of `docs/conversion/ebook.md` do not apply to PDF. This file defines the measures that replace them, the corpus that proves them, and the baseline that they are compared with. `docs/conversion/pdf-report.md` gives the summary of the results, and `pdf-report` prints one line for each book.

## 1. Terms

| Term | Meaning |
|---|---|
| Corpus | The 50 PDFs of section 3. |
| Reference edition | The Project Gutenberg EPUB 3 of the same ebook number as the corpus PDF. |
| Reference text | The canonical text of the reference edition, between the `*** START OF` and `*** END OF` lines. |
| Converted text | The canonical text of the converted EPUB 3, between the same lines. If the converted EPUB 3 does not have these lines, the whole text. |
| Baseline | The better of two calibre runs for one book, as section 4 defines it. |
| Canonical text | The text that the rules of `ryn_formats::CANONICAL_RULES` give. |

## 2. Clean-room rules

- The converter follows the clean-room rule (`docs/clean-room/README.md`). calibre and poppler are projects that this work re-implements. Nobody who wrote or reviewed the converter read their source code.
- The converter is written from the PDF specification (ISO 32000), the ITU-T T.4 and T.6 specifications (CCITT fax images), and real files.
- calibre (`ebook-convert`) makes the baseline as a black box.
- Readwyn does not need calibre, poppler, or any other external program at runtime. The converter has no dependency with a GPL, LGPL, or AGPL licence.

## 3. Corpus

- `corpus/pdf/` holds 50 PDFs from gutenberg.org, each as `corpus/pdf/<slug>-pg<N>.pdf`, and its reference edition next to it as `corpus/pdf/<slug>-pg<N>.epub`. Both are private files.
- Each PDF has a text layer and a reference edition with the same ebook number.
- `corpus/pdf/manifest.json` lists each book. `corpus/pdf/MANIFEST.md` gives the diversity counts (languages, page bands, layout groups, producers) with their targets, and the search that chose the books.

## 4. Baseline

- `tools/pdf-baseline` writes `corpus/pdf/baseline.json`. The doc comment of `tools/calibre-baseline/src/lib.rs` gives the two calibre runs of each PDF, the choice of the baseline run, the time limit of 5 minutes, the baseline of a book that calibre does not convert in time (the engine `none`), and the form of the file. The tests read this file, so they do not need calibre.
- A conversion that takes longer than 5 minutes is not usable at import, for calibre or for Readwyn.

## 5. Measures

The measures compare the converted text with the reference text, and the baseline in the same way.

| Measure | Definition |
|---|---|
| Word error rate | The word-level edit distance (substitutions, deletions, insertions) divided by the number of reference words. Words are split by Unicode word boundaries (UAX #29); each word is in NFC. Words are compared exactly, case included. |
| Paragraph-break F1 | The F1 score of the paragraph breaks. A break is the start or the end of a block element, and the start of each document. A reference break maps to the output word that the alignment gives for the first aligned reference word at or after it. It matches if the output has a break before that word. Each output break matches once. If neither text has a break, the score is 1. |
| Heading recall | The share of the `h1`–`h3` headings of the reference text that are headings in the output: more than half of the words of the heading are aligned with the same word inside an output heading (`h1`–`h6`). For this measure, two words are the same if they differ only in case or in the apostrophe (`'`, `’`, or `‘`). |
| TOC coverage | For a PDF with an outline: the share of the outline entries with a destination that are in the output table of contents and point within 200 characters of the start of the destination's text. An outline entry matches the next unused output entry with the same label (whitespace collapsed, case ignored). The destination's text is the first three lines after the destination: the lines of its page whose baseline is at or below the destination's top, within 1 point, then the lines of the next two pages. A line that is only a page number does not count. The entry points to the text if the first six words of one of these lines (case ignored) start within 200 characters of the position of the output entry. |
| Image coverage | The share of the image XObjects drawn on the pages (each object once) that are in the output. A `DCTDecode` image must be byte-identical to an output image. Another image must have the same pixels as an output image: the same size, and the same RGBA values after Readwyn's own decoding of the PDF image. An image that Readwyn cannot decode (`JPXDecode`, `JBIG2Decode`) counts, and nothing matches it. |

- The word alignment of the measures is the alignment of `crates/ryn-pdf-eval/src/align.rs` (its module doc comment).
- A mean over the corpus counts only the books where both Readwyn and the baseline have the measure. Heading recall needs a reference heading (`h1`–`h3`). TOC coverage needs an outline entry with a destination. Image coverage needs an image XObject that a page draws.

## 6. Conversion

The converter reads these parts of a PDF:

- Text with position: the CTM, the text matrix, the font size, character and word spacing, horizontal scaling, rise, and the glyph widths (`Widths`, `W`, the `FontMatrix` of a Type3 font, and approximate widths for a standard font without metrics). The text of a code comes from the `ToUnicode` CMap, else the encoding: the `Differences`, the base encoding, the built-in encoding of an embedded Type1 font program, or the `cmap` and the glyph names of an embedded TrueType font program (`FontFile2`).
- Glyph names that follow the Adobe naming conventions map to text, including accented letters (`udieresis`) and the `G41`-style names of Windows printer drivers.
- A spacing accent drawn over a letter (TeX's way) becomes a composed letter. Letter-spaced words (German emphasis) are joined. The ligature characters of the Alphabetic Presentation Forms block become their letters.
- Images: `DCTDecode` stays as it is. `FlateDecode` and `LZWDecode` (with predictors), `ASCIIHexDecode`, `ASCII85Decode`, `RunLengthDecode`, and `CCITTFaxDecode` (Group 3 and Group 4) become PNG. The colour spaces are Gray, RGB (`CalGray` and `CalRGB` count as these), CMYK, Lab, ICC-based, Indexed, Separation, and DeviceN. `Decode` arrays and stencil masks apply, and soft masks become alpha. Inline images convert too. An image with at most 256 colours becomes a palette PNG with 1, 2, 4, or 8 bits a pixel. An `Indexed` image keeps its packed indices and its palette. `JPXDecode` and `JBIG2Decode` images do not convert: the conversion notes record each one. `docs/security.md` gives the limits on the images of one conversion.

The layout and the flow:

- Reading order: spans make lines. A smaller span above or below a line is a superscript or a subscript of it. A large initial letter joins its word. A column gutter splits the page into columns read one after the other. A line across the gutter ends a band. A gutter needs long lines of text on both sides, so a table is not read as columns. Only the text in the rotation of most of the text of a page counts.
- The converter removes running headers, running footers, and page numbers. A page number in brackets (a transcriber's mark of a page of the printed book) stays at the page break. The converter removes page numbers in the margin beside the text.
- Lines join into paragraphs across pages and columns. A paragraph breaks at a change of size, a larger gap, an indent, a line that ends early (the first word of the next line would fit), a table row, and each line of verse. In a document without indents, a paragraph also breaks after a short line that ends a sentence. A paragraph also breaks at a list item or a dialogue line that starts with a bullet or a dash, if the line before it ends short.
- A line whose parts are more than two ems apart is a table row. Consecutive rows make an HTML table with a cell for each part. A row of a text and a page number is an entry of an index or a table of contents, and stays a paragraph. The converter removes leader dots in a table of contents.
- In a column set with hanging indents (a bibliography, an index), an entry starts at the left edge.
- A hyphen at a line end joins the word, except where `join_hyphen` (`crates/ryn-convert/src/pdf/flow.rs`) keeps it.
- A footnote is a group of smaller lines at the bottom of a column, apart from the text above them. The first line of the group starts with a mark. Footnotes and images at the bottom of a page follow the paragraph that runs on over the page break.
- Headings: `mark_headings` (`crates/ryn-convert/src/pdf/flow.rs`) gives the short blocks that are headings, and their levels by size.
- A block that an outline entry points to is also a heading by the rule of `promote_heading` (`crates/ryn-convert/src/pdf/mod.rs`).
- Italic, bold, monospace, superscripts, and subscripts come from the fonts and the positions.
- The table of contents comes from the outline. A PDF without an outline gets one from its headings. Link annotations become links to the block at their destination, or to their web address.
- Chapters start at the targets of the top-level outline entries, else at the top headings. `MAX_CHAPTERS` and `CHAPTER_SIZE` (`crates/ryn-convert/src/pdf/mod.rs`) limit the chapters. Each chapter repeats the title within the cap of `docs/security.md`.
- Cover: `COVER_SHARE` (`crates/ryn-convert/src/pdf/mod.rs`).
- "Add books" reads the same metadata as the converter (`ryn_formats::pdf`): a PDF gives no publication date, and `split_authors` gives the authors of the field `/Author`.
- The output is deterministic: the same PDF gives the same bytes.
- Out of scope: OCR, encrypted PDFs, and drawing a page as an image. A PDF without text (for example a scan) does not convert.

## 7. Integration

- The file group is the original PDF and the converted EPUB 3 (`docs/storage.md`). The reader opens the converted EPUB 3. "Send to device" sends the converted EPUB 3.
- If a PDF does not convert, the book keeps the original only, and Readwyn records the reason, as row 14 of `docs/features.md` says.

## 9. Quality conditions

All of these conditions are true. `docs/conversion/pdf-report.md` gives the numbers.

1. `corpus/pdf/` holds 50 PDFs and their reference editions, and `corpus/pdf/MANIFEST.md` shows the diversity counts of section 3.
2. `corpus/pdf/baseline.json` exists, and `tools/pdf-baseline` makes it again.
3. Over the whole corpus, Readwyn's total word error rate is less than or equal to the baseline's.
4. Over the whole corpus, Readwyn's mean paragraph-break F1, mean heading recall, mean TOC coverage, and mean image coverage are each greater than or equal to the baseline's.
5. For each book, Readwyn's word error rate is no more than 0.5 percentage points above the baseline's.
   On at least 45 of the 50 books, Readwyn's word error rate is less than or equal to the baseline's.
6. `epubcheck` reports no errors for any of the 50 converted EPUB 3 files.
7. Two conversions of the same PDF give byte-identical EPUB 3 files.
8. For each book, Readwyn's conversion time (release build, on the host) is less than calibre's time for the baseline run.
9. `crates/ryn-pdf-eval/tests/pdf_corpus.rs` checks conditions 3–7 and passes. The test also opens each converted EPUB 3 in the Readwyn reader and lays out each chapter. `pdf-report` writes the result of condition 8 to `docs/conversion/pdf-report.md`.
