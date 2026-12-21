# Ebook conversion to EPUB 3

Readwyn converts each book in an older ebook format to EPUB 3 at import. The original file stays unchanged. `crates/ryn-convert` holds the converters. `crates/ryn-formats/src/palm.rs` is the one reader of the Palm database and of the MOBI headers (its module doc). `ryn_convert::CONVERTER_VERSION` gives which files convert again after a new version. For example, an EPUB 2 that converter 3 converted keeps a converted EPUB 3 that shows its hidden text. The owner decided to leave such books as they are: Readwyn does not convert them again.

This file defines the conversions, the guarantees of each conversion, the corpus that proves them, and the tests. Row 14 of `docs/features.md` gives the summary for users.

Section 9 defines the other direction: the MOBI 6 writer, which makes a file for a Kindle e-reader from an EPUB.

`docs/conversion/epub-merge-split.md` defines the merge of EPUB books into one EPUB 3 book and the split of one EPUB book into EPUB 3 books (`ryn_convert::omnibus`).

## 1. Terms

| Term | Meaning |
|---|---|
| Original file | The file that the user added to the library, in its own format. |
| Converted EPUB 3 | The EPUB 3 that Readwyn makes from the original file. |
| File group | The original file and the converted EPUB 3 of one book. |
| Combo file | One file that holds a MOBI 6 book and a KF8 book, separated by a `BOUNDARY` record. |
| AZW3 | A standalone KF8 file. |
| As-is file | A file found on Project Gutenberg, MobileRead, or a similar site, and used without change. |
| Writer | A third-party tool that writes MOBI 6, AZW3, or combo files from an EPUB. |
| Round trip | EPUB → writer → Readwyn conversion → converted EPUB 3. |
| Run | One conversion of one file. |
| Canonical text | The text that the rules of `ryn_formats::CANONICAL_RULES` give. |

## 2. Output format

- The output is EPUB 3.
- The output also holds an NCX.

## 3. Conversions and corpus

Readwyn has 19 conversions. The corpus in `corpus/` holds a set of real books for each conversion. Its files are private files (`docs/build-and-test.md`, "The private files"). `corpus/manifest.json` lists each file, its download URL, and the evidence for its class. `corpus/SEARCH.md` records the search for the rows with fewer books than the target.

### 3.1 As-is files

`corpus/SEARCH.md`, "Counts", gives the class, the target, and the books found of rows 1 to 14. `COUNTS` of `crates/ryn-convert/tests/corpus.rs` gives the number of books that each test expects.

- The corpus has no books with DRM.
- Best effort: the search did not find the target number of public-domain books for this row. The tests expect the number found.
- The OPF of EPUB 2.0 and of EPUB 2.0.1 can both say `version="2.0"`. If the OPF does not show the version, the file is classified by other evidence. `corpus/manifest.json` records the evidence for each file.
- The converters also handle MOBI 1, 2, and 3, OEB 1.0, and OEB 1.2. The corpus has no real book to prove these conversions.

### 3.2 Parts of the combo files

Rows 15 and 16 are the MOBI 6 part and the KF8 part of each combo file of row 9 (`crates/ryn-convert/tests/combo_parts.rs`).

### 3.3 Round trips

Rows 17 (EPUB → MOBI 6 → EPUB 3), 18 (EPUB → AZW3 → EPUB 3), and 19 (EPUB → combo file → EPUB 3) take each writer of section 3.4 that writes the middle format. `kindling-cli` gives its MOBI 6 as the MOBI 6 part of its combo file.

- Rows 17, 18, and 19 use the same 10 source EPUBs.
- The 10 source EPUBs are a mix of EPUB 2 and EPUB 3. They have footnotes, images, tables, poetry, deep tables of contents, and a non-Latin script. The Tamil source EPUB comes from archive.org, because Project Gutenberg has no Tamil books.
- Each source EPUB goes through each writer of the row.

### 3.4 Writers

The writers are external tools. `tools/fetch-tools` installs them (its header comment).

| Writer | MOBI 6 | AZW3 | Combo file | Source |
|---|---|---|---|---|
| calibre `ebook-convert` | `--mobi-file-type old` | Yes | `--mobi-file-type both` | `/opt/homebrew/bin/ebook-convert` (calibre 9.15.0) |
| `kindling-cli` | Split from its combo file | `kindling-cli build input.epub -o OUT --no-validate` (default output format) | `kindling-cli build input.epub -o OUT --legacy-mobi --no-validate` | `ciscoriordan/kindling` 0.45.6, macOS arm64 |
| `leotaku/mobi` | No | Yes | No | Go library; `tools/leotaku-mobi` is the wrapper |

The rules for a writer:

1. Each writer is a binary on the host.
2. A download of a new writer needs the owner's approval.
3. A writer is accepted if it runs from the command line without the owner's input. A writer that needs a browser is not accepted.
4. A wrapper around another writer does not count as a separate writer.
5. Two or three writers for each format are enough.
6. Mobipocket `mobigen.exe` is not used.

All three writers of the table are accepted.

## 4. Guarantees

### 4.1 Each run

Each run meets all these conditions:

- The canonical text of the converted EPUB 3 equals the text of the original file exactly. No character is lost or added.
- Each internal link of the original file (for example `filepos` and `kindle:pos:fid`) resolves to the same text position in the converted EPUB 3.
- Each table-of-contents entry of the original file is in the converted EPUB 3 and points to the same text position.
- Each image and each font of the original file is in the converted EPUB 3, byte-identical. This holds also for an image or a font that the manifest of an EPUB 2 does not list (`opf::unlisted_resources`), and for a file outside the folder of the package file: its ZIP entry has the resolved path, so `../Text/ch2.xhtml` from `OEBPS/` is the entry `Text/ch2.xhtml`.
- A file whose name holds `#`, `?`, or `:` (`C#.xhtml`, `Plate 1: The Island.png`) stays in the converted EPUB 3: the manifest and each reference encode them in the path as `%23`, `%3F`, and `%3A` (`ryn_parse::percent::encode_file_path`). A `:` that is not encoded would make the first segment of a relative reference a URL scheme, and the reader would not look for the file in the book. A reference that is not encoded is split at the first `#` before which a file of the package ends.
- The cover is marked as the cover. For an EPUB 2, the cover is the image item whose ID `<meta name="cover">` names, else the first image item whose path is the content of that `meta`. An image whose name only ends with the content (`rear-cover.jpg` for `cover.jpg`) is not the cover.
- The CSS of a `style` element keeps the `>` of a child selector as it is (`ryn_parse::escape::write_style`): only `&`, `<`, and a `>` after `]]` become references. The Readwyn reader decodes the references of a `style` element before it reads the rules, so a `;` of a reference never cuts a selector.
- The converted EPUB 3 hides the text that the original hides. The cleaner of the converters keeps `hidden` on each element and writes it as `hidden="hidden"`, because every value hides text. It keeps `aria-hidden` with the value `true` or `false`, and `open` on a `details`. If the cleaner unwraps an element that hides text, it puts the children in a `span` with the same attributes. If the cleaner splits an inline element around a block, each block that leaves the element gets the same attributes. The canonical text keeps the hidden text.
- Each EXTH field that Readwyn understands is in the OPF.
- `epubcheck` reports zero errors.
- The converted EPUB 3 opens in the Readwyn reader.
- The KEPUB conversion of the converted EPUB 3 succeeds.
- The converted EPUB 3 is readable in the Readwyn reader. `corpus/READABILITY.md` records the screenshot review of every run.

### 4.2 Corrupt files

- If a file is corrupt, the conversion gives an error or a book. It does not crash. If it gives an error, import keeps the original file without a converted EPUB 3, and Readwyn records the reason.
- If the KF8 part of a combo file is corrupt, the conversion uses the MOBI 6 part and says so in its notes.
- A file with DRM, or a file of an unknown format, gives an error.

### 4.3 Round trips

A writer can lose content. MOBI 6 drops most CSS and limits tables. Writers re-encode images. A round trip compares the converted EPUB 3 with the source EPUB by these rules:

- The canonical text is exactly equal, except for the known exceptions below.
- Each table-of-contents entry and each link points to the same target.
- Each image is the same image. If the writer re-encoded the image, the images are compared as pictures, not byte by byte.
- If a writer dropped something, it is the writer's loss, not Readwyn's. The writer's output file does not have the dropped content either.

The known exceptions are changes that a writer makes to the text:

| Exception | Writer and format |
|---|---|
| A "Table of Contents" page with the entries of the table of contents, at the end of the book. | calibre: MOBI 6, AZW3, and combo files |
| The case of letters changes, because text in small capitals or with `text-transform` is written in upper case. | calibre: MOBI 6 |
| Text is in composed Unicode form (NFC), for example Tamil `ெ` + `ௗ` as `ௌ`. | calibre: MOBI 6 |

## 5. Implementation rules

- The converters are written from format documentation (for example the MobileRead wiki) and from real files.
- Follow the clean-room rule (`docs/clean-room/README.md`): the implementer does not read calibre code. The implementer can run calibre as a black box, for example to check what calibre does with an odd file.

## 6. Import and storage

- Readwyn converts at import.
- Readwyn stores both files of the file group: the original file and the converted EPUB 3.
- When a library opens, each book in an older format without a converted EPUB 3 gets one next to its original file.
- The conversion keeps the same chapters, and the same canonical text in each chapter. An anchor made in one file of a file group is then valid in the other file.
- Placement rule 1 of `docs/storage.md` accepts the content hash of each file of the book's file group.

## 8. Tests

- Rust tests check each condition of this file.
- The readability check of section 4.1 is not a Rust test. `tools/readwyn-vm read-capture` captures two spreads of each run in the VM, and an agent reads the PNGs.
- A Rust test can run an external tool, for example `epubcheck` or a writer of section 3.4. The tool's result decides the test.

## 9. EPUB → MOBI 6 for Kindle e-readers

`ryn_convert::epub_to_mobi6` writes a MOBI 6 file from an EPUB, for every Kindle. The doc comments of `crates/ryn-convert/src/mobi_out.rs` give the rules of each part below: the module doc, `MobiMeta`, `MobiMeta::from_epub`, `kind`, `Props`, `prepare_image`, `record0`, `assemble`, and `text_records`. "Send to device" does not call `MobiMeta::from_epub` (`crates/ryn-device-sync/src/kindle_send.rs`). It takes `MobiMeta::uid` (the low 32 bits of the book ID) and `MobiMeta::created` (the date added, in seconds) from the library row, sends no ASIN, no publisher, and no description, and takes `MobiMeta::content_type` from the setting "Send Kindle books as" (`docs/devices/kindle.md`, "Sending books").

### 9.1 The text

The module doc of `crates/ryn-convert/src/mobi_out.rs` (the invariant of the canonical text), and `MobiSection`.

### 9.2 What the writer keeps and drops

`kind`, `Writer::block_attributes`, and `Props` of `crates/ryn-convert/src/mobi_out.rs`.

### 9.3 Links and the guide

The module doc of `crates/ryn-convert/src/mobi_out.rs`, and `Package::guide`.

### 9.4 Images and the cover

The `Kind::Image` arm of `Writer::start` (the images of the text), `prepare_image`, `MAX_IMAGE`, `fitting_jpeg`, and `Package::cover_path` of `crates/ryn-convert/src/mobi_out.rs`.

### 9.5 The container

`assemble`, `database_name`, `record0`, `text_records`, `MAX_TEXT`, and `MAX_STYLE_RULES` of `crates/ryn-convert/src/mobi_out.rs`. The writer refuses a book past these limits (`docs/security.md`).
