# EPUB merge and split

The user joins several books into one book (an omnibus), and cuts one book into several books (an omnibus into its novels). Row 31 of `docs/features.md` gives the summary for users. This document gives the rules.

The boards of the sheets are `design/quire/EpubMerge.dc.html` and `design/quire/EpubSplit.dc.html`.

The source of the rules is the EPUB 3 specification. Readwyn does not re-implement another program. EpubMerge and EpubSplit of calibre are other projects: the clean-room rule (`docs/clean-room/README.md`) applies, and the implementer did not read their code.

## Terms

| Term | Meaning |
|---|---|
| Source book | A book that a merge or a split reads. |
| New book | A book that a merge or a split adds to the library. |
| Reading EPUB | The EPUB that the reader opens: the converted EPUB 3 of a file group, else the EPUB original. |
| Book entry | An entry of the table of contents of a merged book that names one source book. |
| Part | The content of a split book from one checked entry to the next checked entry. |
| Front page | The cover, the title page, or the dedication of a source book, as the guide of the package document (types `cover`, `title-page`, `dedication`) or the landmarks of the navigation document (`cover`, `titlepage`, `dedication`) name it. |
| Canonical text | The text that the rules of `ryn_formats::CANONICAL_RULES` give (`docs/storage.md`, "Highlight anchors"). |

## Common rules

- Merge and split read the reading EPUB of each source book. A book without an EPUB does not merge or split. A comic does not merge or split.
- A new book has a new EPUB 3 as its original. It records no link to its source books, and the book screen does not say where it came from.
- A new book gets a new package UUID (`urn:uuid:` with a random version 4 UUID). Two merges of the same books give two different files.
- A new book starts without highlights, notes, progress, reads, status, shelves, or rating. The source books keep theirs.
- Each new book goes through the rules of `docs/security.md`, "Files that the app writes from a book": no script, form, frame, event attribute, or URL that leaves the book stays. A document that the rules do not change keeps its bytes.
- One write holds the records of the new books and, if the user asks for it, the removal of the source books (`docs/storage.md`, "Write order"). The records are the records of "Add books": `book_added`, `format_added` (EPUB), the languages, the series, the cover, the word count, the page count, and the voice. A merge or a split adds no record kind.
- If the authors of a new book are empty, the record gives "Unknown". If the title is empty, the record gives "Untitled".
- A sheet belongs to the library of its books: "Merge" and "Split" go to that library. Book IDs belong to one library. A switch of the library closes an open sheet, and a sheet whose read of the books or of the contents answers after a switch does not open.

The doc comments of `crates/ryn-convert/src/omnibus/` give the other common rules: the module doc (the content documents keep their bytes, and the canonical text stays), `Source::read` (the comments in its body), `deobfuscate_fonts`, and `check_drm` (`crates/ryn-convert/src/opf.rs`) (obfuscated fonts, DRM), and `Source::split_href` (a `#` in a file name).

## Merge

### The sheet

- "Merge into one book…" is in the "…" menu of the selection bar (`design/quire/EpubMergeBar.dc.html`), before "Fetch missing details…" (`docs/library/health.md`, "Bulk fetches"). `ViewState::selection_merges` and `merge_line` (`crates/ryn-view/src/omnibus/`) give when the item is off and its reason (`omnibus-merge-needs-epub`, `omnibus-merge-needs-two`), and the books of a selected series tile.
- The "…" menu of the book screen has "Merge with other books…" after "Split into books…", for the same books as the split: an Admin, and a book with an EPUB that is not a comic (`BookMenu.dc.html`). `ViewState::merge_with_others`, `ViewState::selection_shows_merge_hint`, and `merge_hint` (`crates/ryn-view/src/omnibus/state.rs`, `crates/ryn-view/src/many/`) give the selection of the book and the bar with the hint (`EpubMergeStart.dc.html`). A second selected book gives the bar of the selection, and the hint ends. Clear, Escape, and a click on a book end the selection. The library keeps its search and its filters: a book that they hide is not in the list, and the bar does not show.

`MergeForm`, `MergeCover`, and `MergeForm::request` (`crates/ryn-view/src/omnibus/mod.rs`) give the order of the books, the first values of the sheet, and the number of a series. `ryn_api::merge_defaults` gives the default title and authors.

### The file

The doc comment of `merge` (`crates/ryn-convert/src/omnibus/merge.rs`) gives the folders, the items, the spine, the table of contents, and the cover. `Source::read` keeps an image or a font that the manifest does not list, as the item `unlisted-<n>`, and `metadata` (`crates/ryn-convert/src/omnibus/mod.rs`) gives the metadata. The page count of the merged book comes from its word count (`docs/features.md` row 6). `MergeBook::title` and `MergeBook::cover` (`crates/ryn-convert/src/omnibus/merge.rs`) give the label of each book entry and the image of each cover page; `merge_books_now` (`crates/ryn-omnibus/src/omnibus.rs`) gives them the stored title and the stored cover of each book.

### Cover pages

The doc comment of `merge`, and `MergeOptions::cover_pages`.

## Split

### The sheet

- "Split into books…" is in the "…" menu of the book screen (`design/quire/EpubSplitMenu.dc.html`). It shows for a book with an EPUB that is not a comic.

`SplitForm::new`, `SplitForm::rows`, `SplitForm::toggle`, and `SplitForm::before_line` (`crates/ryn-view/src/omnibus/mod.rs`), `SplitOutline::words_of` and `SplitOutline::pages` (`crates/ryn-api/src/omnibus.rs`), and `OutlineEntry` and `outline` (`crates/ryn-convert/src/omnibus/split.rs`) give the tree, the checked entries, the front pages, the entries that cannot start a book, and the count of pages. The board `design/quire/EpubSplit.dc.html` gives the text of the sheet: each new book gets the authors of the source book, and no cover. With "Remove the source book" on, the library shows after the split (`ViewState::apply_split_now`).

### The file

The doc comments of `split`, `piece`, `resolve_in`, `document_properties`, `write_part`, and `part_toc` (`crates/ryn-convert/src/omnibus/split.rs`).
