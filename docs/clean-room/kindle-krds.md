# Clean-room specification: the KRDS sidecar files of Kindle firmware 5 and later

This file describes the KRDS sidecar files that a Kindle with firmware 5 or later keeps in the `.sdr` folder of a book. These Kindle models have firmware 5 or later: Kindle Touch, Paperwhite, Voyage, Oasis, the basic Kindle from 2014, Scribe, and Colorsoft. A reader wrote this file under the clean-room rule (`docs/clean-room/README.md`). This file describes behavior only. This file contains no code of the projects that the reader studied.

The reader studied two projects. The two projects read and write these files. Neither project comes from Amazon. Amazon publishes no specification. Each statement below gives its source: the projects, the forum thread of their authors, or the real files that the reader examined. If the sources disagree or say nothing, this file says so.

## Record

### Project 1: krdsrw

- Project: krdsrw, https://github.com/midrare/krdsrw.
- Version: commit `55f7eef3d23003f79dd55b17d3e78b6a663789bb` (committed 2024-04-13), package version 0.1.0.
- Licence: MIT License, an OSI-approved licence. The licence text is the file `LICENSE.md` at the root of the repository. `pyproject.toml` names the same file and the classifier "OSI Approved :: MIT License". No file that the reader opened has a licence header of its own. No folder holds another licence file.
- Files that the reader read, at that commit:
  - `LICENSE.md`, `README.md`, `pyproject.toml`
  - `src/krdsrw/constants.py`, `src/krdsrw/basics.py`, `src/krdsrw/objects.py`, `src/krdsrw/__main__.py`
  - `src/krdsrw/cursor.py` (the list of its operations only)
  - `src/krdsrw/__init__.py`, `src/krdsrw/builtins.py`, `src/krdsrw/codegen.py`, `src/krdsrw/error.py` (the first lines only, to check for a licence header)
  - `src/krdsrw/.ignore`, `src/krdsrw/.tokeignore`, `src/krdsrw/.yapfignore`
  - `tests/objects_test.py` (the tests of positions, of the last-read record, and of whole files), `tests/basics_test.py` (the first lines only)
- Real files in the repository: `tests/the-tempest.yjf` and `tests/the-tempest.yjr` are sidecar files of a Kindle for the KFX book `tests/the-tempest.kfx`. `tests/the-tempest.epub` is the EPUB of the same book (Standard Ebooks). The reader decoded the two sidecar files with a throwaway decoder of its own, and compared positions in them with the text of the EPUB. The section "Observations in the real files" gives the results.

### Project 2: KRDS

- Project: KRDS, https://github.com/K-R-D-S/KRDS.
- Version: commit `9c8a0b0ec9cb6af72fba900a6f9b09f92de477de` (committed 2026-06-18).
- Licence: GNU General Public License version 3 (GPL-3.0), an OSI-approved licence. The licence text is the file `LICENSE` at the root of the repository. The only source file states "GPL v3" in its first lines.
- Files that the reader read, at that commit: `LICENSE`, `README.md`, `krds.py`. The reader also read the commit messages of the repository, and the change of the commits `9c8a0b0` and `b9fa983`.

### Other sources (documentation, no source code)

- MobileRead thread 322172, "KRDS - A parser for Kindle reader data store files", pages 1 to 4 (posts by jhowell, the first author of KRDS, and by tomsem, j.p.s, gesundheit, willemml, and PoP): https://www.mobileread.com/forums/showthread.php?t=322172.
- MobileRead posts https://www.mobileread.com/forums/showthread.php?p=3962798 and https://www.mobileread.com/forums/showthread.php?p=3921119 (names of the sidecar files, and what happens to copied files).
- Amazon's announcements of the Kindle Colorsoft and the Kindle Scribe Colorsoft (the highlight colours that a user can choose).

## Behavior

### Overview

A Kindle keeps the reading state of each book in a folder beside the book. The folder has the base name of the book file and the extension `.sdr`. If the format of a book is newer than MOBI 7, the Kindle keeps two files in this folder. Both files have one binary format. Its authors call this format KRDS (Kindle reader data store).

- The first file holds the values that change at each page turn: the last-read position, the furthest-read position, the page history, and the statistics of the reading timer.
- The second file holds the values that change less often: highlights, notes, bookmarks, the font and margin settings, the dictionary choice, the state of the synced position, and cached answers of services (Wikipedia, the next book in a series).

jhowell gives this split in the forum thread. The two real files of krdsrw confirm this split. The first file (`.yjf`) holds the timer, the furthest-read position, the page history, and the last-read position. The second file (`.yjr`) holds the font settings, the synced-position flag, the annotations, and the cached service answers.

### Which extension belongs to which book format

The extension of a sidecar file follows the internal format of the book. The extension of a sidecar file does not follow the extension of the book file. jhowell lists these pairs (the first file, then the second file):

| Book format | First file (page-turn data) | Second file (annotations and settings) |
|---|---|---|
| KF8 (`.azw3`) | `.azw3f` | `.azw3r` |
| KFX | `.yjf` | `.yjr` |
| MOBI 7 (`.azw`, `.mobi`) | `.mbs` | `.mbp1` |
| PDF | `.pdt` | `.pds` |
| Topaz (`.azw1`) | `.tas` | `.tal` |

- PoP reported that the PDF files have the same signature as the other files. The sources do not decode the positions of PDF files (see "Positions in PDF books").
- The sources do not mention the extension `.pdtr`. Its content is not known.
- The file `.mbp` without the digit is the older annotation format of firmware 1 to 4. This format is not KRDS. `docs/clean-room/kindle-mbp.md` covers it.
- A KFX book from the Amazon store can have the extension `.azw`. Such a book is still KFX inside. Its sidecar files are `.yjf` and `.yjr`.

### The names of the folder and the files

- The folder name is the book file name without its extension, plus `.sdr`. Forum users report this: the highlights of a copied book show again only if the book file and the `.sdr` folder have the same name apart from the extension.
- Inside the folder, each sidecar file has a base name and one of the extensions above. For a side-loaded book, forum users report the base name of the book. For a book from the Amazon store, forum users report base names with a suffix. The suffix is a book ID and a number that depends on the Amazon account (for example the form "title, underscore, book ID, user ID" before the extension). If the device keeps the same account, the suffix stays the same.
- Rule for a parser of these files: find the files by extension inside the folder. Do not build the expected name from the book name.

### The container

A KRDS file is a sequence of typed values. Each value starts with one type byte. The type byte sets the size and the meaning of the bytes that follow. The file has no index. The file has no field with the length of the whole file.

#### Signature and header

| Offset | Size | Content |
|---|---|---|
| 0 | 8 | The signature: the bytes `00 00 00 00 00 1A B1 26`. |
| 8 | 9 | A long value (type byte `02`) with the value 1: `02 00 00 00 00 00 00 00 01`. |
| 17 | 5 | An int value (type byte `01`): the number of top-level entries. |
| 22 | – | The top-level entries, one after the other. |

- The meaning of the value 1 is not known. Both projects require it. KRDS reads it as any typed value and requires the value 1. krdsrw requires a long with the value 1. A writer writes the long form above. The real files have this form.
- Each top-level entry is a named object (see "Named objects"). The name of the object is the name of the entry, for example `lpr`.
- The file ends right after the end byte of the last top-level entry. The file has no checksum, no trailer, and no padding. The real file `the-tempest.yjf` is 688 bytes long. Its last byte is the end byte of its last entry.
- KRDS treats two top-level entries with the same name as an error. KRDS reports bytes after the last entry as an error. KRDS keeps the entries that it read.

#### Value types

All numbers are big-endian. All integers are signed (two's complement), except the length of a string.

| Type byte | Value | Bytes after the type byte |
|---|---|---|
| `00` | Boolean | 1 byte: `00` false, `01` true. |
| `01` | Int | 4 bytes, signed. |
| `02` | Long | 8 bytes, signed. |
| `03` | String | A presence byte, then (if present) a 2-byte unsigned length and the UTF-8 bytes. See "Strings". |
| `04` | Double | 8 bytes, IEEE 754 binary64. |
| `05` | Short | 2 bytes, signed. |
| `06` | Float | 4 bytes, IEEE 754 binary32. |
| `07` | Byte | 1 byte, signed. |
| `09` | Char | 1 byte. See below. |
| `FE` | Begin of a named object | A name (a string without its type byte), then the values of the object. |
| `FF` | End of a named object | Nothing. |

- The type byte `08` is not used. No other type byte is known.
- `FE` and `FF` are −2 and −1 as signed bytes.
- Char: KRDS reads one byte and decodes it as UTF-8. krdsrw reads one unsigned byte. One of the size tables of krdsrw gives 2 bytes for a char. No real file that the reader saw has a char. Treat a char as one byte.
- Boolean: KRDS rejects a byte other than `00` and `01`. krdsrw reads any byte other than `00` as true. A writer writes only `00` and `01`.

#### Strings

A string value has this layout:

1. The type byte `03`.
2. A presence byte. `01` means "no string": nothing follows. `00` means that a string follows.
3. If the presence byte is `00`: a 2-byte unsigned big-endian length, then that number of bytes of UTF-8 text. The length counts bytes, not characters.

- A string that is present can have the length 0. This string is an empty string. An empty string is a different encoding from "no string". Both encodings occur in the real files: `next.in.series.info.data` holds the bytes `03 00 00 00` (an empty string), and the country and device of `fpr` hold `03 01` (no string).
- Both projects read "no string" as an empty text. krdsrw remembers which of the two encodings it read. krdsrw writes the same encoding again. With this behavior, krdsrw writes the real `.yjr` file back byte for byte. A writer must keep the encoding of each string that it does not change. For a new string with text, use the present form. willemml reports in the forum thread that the Kindle accepted the encoding of empty strings that his writer chose. The post does not say which encoding.
- A string holds at most 65,535 bytes of UTF-8. The sources do not say what the Kindle does with a longer note. A writer must not write a longer string. A writer must cut the text at a character boundary at or before 65,535 bytes.

#### Named objects

A named object groups values under a name:

1. The byte `FE`.
2. The name: a presence byte `00`, a 2-byte length, and the UTF-8 bytes of the name. The name has no type byte `03` before it. A name never has the "no string" encoding. A name is never empty.
3. The values of the object, each with its own type byte. A value can be another named object.
4. The byte `FF`.

The object has no count of its values. The end byte alone ends the object. Every value has a type byte. Therefore, a parser can find the end of any object without knowing its name: the parser reads values until the next type byte is `FF`. KRDS reads all objects in this way first and gives them a meaning afterwards. The newest change of KRDS (`9c8a0b0`, for firmware 5.18) depends on this behavior: if an object has more values than KRDS expects, KRDS keeps the extra values and goes on with the next object.

#### Lists and maps inside an object

The format has no list type and no map type. An object that holds a list or a map holds an int count, then the elements. The count and the elements are plain values inside the object:

- A list of numbers: an int count, then that number of typed values.
- A list of objects: an int count, then that number of named objects. In the real files, all objects of one list have the same name.
- A map with string keys (used by `EndActions`, `StartActions`, `ReaderMetrics`, `Wikipedia`, `Translator`, `dict.prefs.v2`): an int count, then that number of pairs. Each pair is a string key and one value of a simple type (boolean, byte, char, short, int, long, float, double, or string).
- A map with int keys (used by `annotation.cache.object`): an int count, then that number of pairs. Each pair is an int key and one named object.

An empty list is an int count of 0 with nothing after it.

#### Times

A time is a long that counts milliseconds since 1970-01-01T00:00:00Z. The value −1 means "no time". Example from the real file: the creation time 1701678319282 is 2023-12-04T08:25:19.282Z. krdsrw writes any negative time as −1.

### The entries that matter for a sync

The names in this section are the names that the Kindle writes into the files.

#### `lpr`: the last-read position (first file)

`lpr` holds the position where the user stopped. `lpr` has two forms:

- The old form: one string value, the position.
- The current form: a byte value (type `07`) with a version number, then a string value with the position, then a long value with the time of the position.

The type byte of the first value tells the forms apart: `03` is the old form, `07` is the current form. The real file has version 2. KRDS accepts the version 2 and lower versions. KRDS rejects a higher version. krdsrw writes the version 2 or the version that it read, whichever is higher. If the time is unknown, krdsrw writes the old form. If a writer changes an existing `lpr`, the writer keeps the form that it read. For a new `lpr`, the writer writes the current form with version 2.

The time can be −1 (no time).

#### `fpr`: the furthest-read position (first file)

`fpr` holds the furthest position that the user reached. `fpr` has five values in this order:

1. A string: the position.
2. A long: the time, in milliseconds (−1: no time).
3. A long: a time-zone offset (−1: none). The sources do not give its unit.
4. A string: a country (can be "no string").
5. A string: a device (can be "no string").

In the real file, the time and the offset are −1. In the real file, the country and the device are "no string". krdsrw also accepts an `fpr` that stops after any of the first four values.

#### `updated_lpr` and `sync_lpr` (second file)

- `updated_lpr` has the five values of `fpr`. jhowell says that the second file holds the synced reading position. The sources do not say more about `updated_lpr`. No real file that the reader saw has `updated_lpr`. The country and the device suggest that `updated_lpr` holds a position that came from another device.
- `sync_lpr` holds one boolean. The real `.yjr` file has true. The sources do not give its meaning.

#### `erl`

`erl` holds one string: a position. The sources do not give its meaning.

#### `page.history.store` (first file)

An int count, then that number of objects named `page.history.record`. Each record holds a string with a position and a long with a time. The real file has three records with increasing times.

#### The reading percentage

No entry holds the percentage of the book that the user read. Two entries hold numbers that look like a percentage but are not percentages:

- `book.info.store` holds a long and a double. KRDS describes them as the number of words that are known in the book and the share of the book that those words cover. In the real file, they are 161997 and 8.508….
- The timer objects (`timer.model`, below) hold a double that sums the percentages of the timed reading sessions.

A parser computes the reading progress from the last-read position and the length of the book.

#### `annotation.cache.object` (second file): highlights, notes, and bookmarks

This object holds all annotations of the book. Its values:

1. An int: the number of annotation groups.
2. For each group: an int with the annotation type, then one named object `saved.avl.interval.tree`.

The object `saved.avl.interval.tree` holds an int count and then that number of annotation objects. All annotation objects of one group have the name that belongs to the type of the group:

| Type | Object name | Kind |
|---|---|---|
| 0 | `annotation.personal.bookmark` | Bookmark |
| 1 | `annotation.personal.highlight` | Highlight |
| 2 | `annotation.personal.note` | Note (typed text) |
| 3 | `annotation.personal.clip_article` | Clipped article (tomsem: number not confirmed) |
| 10 | `annotation.personal.handwritten_note` | Handwritten note (Scribe; also Active Canvas notes) |
| 11 | `annotation.personal.sticky_note` | Sticky note (Scribe) |
| 13 | `annotation.personal.underline` | Underline (Scribe only, added 2025) |

- The types 4 to 9 and 12 are not known. tomsem expects a third marking style as type 12 in a later firmware.
- krdsrw knows only the types 0 to 3. KRDS knows all types of the table.
- The groups are not in the order of their types. The real `.yjr` file has the groups in the order 1, 2, 0: highlights (28), notes (23), bookmarks (5).
- The real file has no empty group. The sources do not say whether the Kindle writes a group with the count 0. If a writer removes the last annotation of a group, the writer must choose between an empty group and no group. The sources do not settle this choice (see "Open questions").

#### The annotation object

Each annotation object (of every type in the table) holds these values in this order:

1. A string: the start position.
2. A string: the end position.
3. A long: the creation time, in milliseconds.
4. A long: the change time (the time of the last change), in milliseconds.
5. A string: the template (see below).
6. Only in some types, one more string:
   - Note (type 2): the text of the note.
   - Handwritten note (type 10): a reference to the handwriting in the notebook of the book. tomsem matched this reference with a symbol of the pen strokes of a Print Replica page.
   - Sticky note (type 11): a reference to the sticky note in the notebook.
7. Newer firmware (5.18 and later) can add more values after these values. The sources do not decode them.

Rules:

- The template string: every annotation in every real file of the sources holds the same three characters. The characters are the digit 0, the character U+FFFC (OBJECT REPLACEMENT CHARACTER), and the digit 0. Their UTF-8 bytes are `30 EF BF BC 30`, so the whole value is `03 00 00 05 30 EF BF BC 30`. jhowell does not know the meaning of the template. A writer keeps the template of an existing annotation. A writer writes this value for a new annotation.
- A highlight has no colour value in the layout that the sources decode. The Colorsoft lets the user choose a highlight colour. Amazon names yellow, pink, blue, and orange. The Scribe Colorsoft adds green and dark grey. The sources do not say where the Kindle stores the colour. If a colour value exists, it is one of the unknown values after the template on newer firmware. Find the colour value in real files of a colour Kindle before reading or writing a colour.
- A note is a separate annotation in the note group. A note is not a field of a highlight. In the real file, the end position of every note is equal to the end position of a highlight. The start position of the note is inside that highlight, at the start of its last word. The highlight stays in the highlight group. The real file has 28 highlights and 23 notes, so some highlights have no note.
- A bookmark has the same start and end position. In the real file, it is the position of the start of a page: four of the five bookmarks have the offset 0 in their KFX section.
- The real file has the same creation time and change time on every annotation.
- The order of the annotations in a group is not the order of the positions and not the order of the times. The reader tested two orders: the breadth-first order and the depth-first order of a binary search tree that the positions make in file order. The order of the annotations is neither of these two orders. Both projects keep the order as read and add a new annotation at the end. The sources do not say whether the Kindle needs a specific order.

### Positions

A position is always a string value. Its text has one of these forms.

#### Positions in KFX books

The text has two parts with a colon between them: an encoded section position, a colon, and a decimal number.

- The first part is the standard Base64 encoding (the alphabet with `+` and `/`) of 9 bytes. 9 bytes give 12 Base64 characters, with no `=` padding.
  - Byte 0: a version. The version is always `01`. krdsrw rejects other versions.
  - Bytes 1 to 4: the section ID of the KFX content (KFX calls it the eid), unsigned 32-bit little-endian.
  - Bytes 5 to 8: the offset in that section, unsigned 32-bit little-endian.
- The second part is the book position: the position in the whole book, as a decimal number without a sign and without leading zeros.
- Both numbers count the same unit: one position for each Unicode character of visible text, and one position for each image (jhowell). Neither number counts markup bytes.
- If the section is not known, the text of a position has no Base64 part: krdsrw then writes the decimal number alone. krdsrw writes −1 for an unknown book position.

Observations in the real files:

- The end position of a highlight or a note is exclusive: it points to the first character after the marked text. Example: the KFX section 4429 holds the cell text "And most chirurgeonly." (22 characters). A note there runs from the offset 9 to the offset 21. The word "chirurgeonly" has the offsets 9 to 20. The period is at the offset 21. A second note (section 2477, the line "To most ignoble stooping.") runs from the offset 16 to the offset 24. The word "stooping" has the offsets 16 to 23.
- The book position and the section offset move together inside one section. In section 4429, the offset 4 is the book position 34456 and the offset 21 is the book position 34473.
- A highlight can span two sections. The start and the end of such a highlight have different section IDs. A highlight from section 2476, offset 0 (book position 10777) to section 2477, offset 24 (book position 10845) covers 68 positions: the 44 characters of the line of section 2476 and 24 characters of the next line. No position stands for the line break between two sections. The 44 characters of that line in the EPUB include two U+FEFF characters. If the KFX book keeps them (the reader did not decode the KFX file), the count includes such invisible format characters.

To write a KFX position, a writer needs the section ID, the offset in the section, and the book position. All three values come from the KFX book itself (its content sections and their text). This file does not describe the KFX book format.

#### Positions in KF8 (AZW3) books

The text is one decimal integer. jhowell says that the integer is an offset in the raw HTML content of the book, that is in the text of the book after decompression, as the KF8 unpacking tools produce it. The integer counts bytes of that text, not characters (jhowell contrasts the KFX positions, which count "visible unicode characters instead of raw HTML bytes"). The sources do not say whether the end of a highlight is exclusive in KF8. The KFX observation above suggests that the end of a KF8 highlight is exclusive. A writer must confirm this with a real file.

#### Positions in MOBI 7 books

The text starts with a decimal offset of the same kind as in KF8. jhowell found more information in these positions. jhowell did not decode this information. A parser takes the leading integer. A writer keeps a MOBI 7 position that it does not change, as text. A writer writes a new MOBI 7 position only after real files show the full form.

#### Positions in PDF books

PoP's sample shows positions as integers separated by spaces (for example eight integers). The sources do not decode them. A parser must keep them as opaque text.

### Other entries

If a writer keeps every entry as read, the writer does not need to understand these entries. The table gives the values that the sources decode, so that a parser can skip or show them. If the two projects disagree, the table says so.

| Entry | Values |
|---|---|
| `font.prefs` | A string (the typeface; `_INVALID_` and a language-tagged font name in the real file), then eight ints (line spacing, size, alignment, and four insets), then one more int. Then, if present, in this order: an int (bold), a string (a side-loaded font), an int (a custom font index), a string (a font for MOBI 7 books), a boolean (restore the user font after a MOBI 7 book), a string (a reading preset). A Scribe adds one more value. |
| `reader.state.preferences` | A `font.prefs` object, four ints (margins), and a boolean. |
| `dictionary` | A string. |
| `language.store` | A string (the language) and an int. |
| `fixed.layout.data` | Three booleans. |
| `whisperstore.migration.status` | Two booleans. krdsrw decodes this entry. KRDS does not decode this entry, and keeps its values as a raw list. |
| `next.in.series.info.data`, `buy.asin.response.data`, `price.info.data` | One string each, with JSON text (empty in the real file). |
| `EndActions`, `StartActions`, `ReaderMetrics`, `Wikipedia`, `Translator`, `dict.prefs.v2` | A map with string keys. |
| `apnx.key` | Two strings (an ASIN and a content type), a boolean, a list of ints, three ints, and a string (the page map). |
| `book.info.store` | A long and a double (see "The reading percentage"). |
| `timer.model` | Three longs (a version, the total reading time in milliseconds, and the total number of words), a double (a total percentage), and a `timer.average.calculator` object. |
| `timer.average.calculator` | Two lists of doubles, a list of `timer.average.calculator.distribution.normal` objects (each a long and two doubles), and a list of `timer.average.calculator.outliers` objects (each a list of doubles). |
| `timer.data.store`, `timer.data.store.v2` | A boolean, a `timer.model` object, a version, and (in `v2` only) an int. The projects disagree on the type of the version (long or int). Keep the type byte as read. |
| `purchase.state.data` | A state and a time. KRDS reads the state as a string. krdsrw reads the state as an int. |
| `periodicals.view.state` | Two values. KRDS reads two strings. krdsrw reads a string and an int. |
| `sharing.limits` | Not decoded. |
| `clock.data.store`, `lpu`, `pdf.contrast`, `tpz.line.spacing`, `XRAY_OTA_UPDATE_STATE`, `XRAY_SHOWING_SPOILERS`, `XRAY_SORTING_STATE`, `XRAY_TAB_STATE` | One value each, not decoded further. |

The real `.yjf` file has these entries in this order: `timer.model`, `fpr`, `book.info.store`, `page.history.store`, `whisperstore.migration.status`, `lpr`. The real `.yjr` file has: `font.prefs`, `sync_lpr`, `next.in.series.info.data`, `annotation.cache.object`, `Wikipedia`, `ReaderMetrics`. Neither order is alphabetical.

### What a writer must keep

- Keep every top-level entry, in the order as read. Change only the values that the sync changes. Add a new top-level entry at the end. Add 1 to the top-level count.
- Keep the exact encoding of every value that the writer does not change: its type byte (a number stays a short, an int, or a long as it was), and "no string" against an empty string.
- Keep the values that the writer does not understand, inside known objects too: the unknown values after the template of an annotation, the extra values of `font.prefs` on a Scribe, and the unknown annotation groups (types 3, 10, 11, 13, and any other).
- Keep the form and the version of `lpr` (see `lpr`).
- Update every count: the top-level count, the group count of `annotation.cache.object`, and the count of each `saved.avl.interval.tree`.
- Give a new annotation the template value above, a creation time and a change time in milliseconds, and positions of the form of the book (KFX or KF8).
- Write a whole new file to a temporary name and rename it. The sources do not describe partial writes.

### What the sources say about the Kindle accepting a file

- The file has no checksum. Nothing in the format protects the file against a change.
- willemml tested the editing of annotations with his own writer. willemml reports that this editing works on the Kindle. willemml also reports that his writer gives files that are equal byte for byte to the input in his tests.
- krdsrw reads the real `.yjr` file and writes it back byte for byte.
- For a book from the Amazon store, the sidecar files are a local cache of annotations that Amazon also keeps on its server. A forum user reports this: after the Kindle connected again, the Kindle replaced the copied sidecar files with smaller ones, and the highlights from the server replaced the old highlights. jhowell says that no method forces the Kindle to send the cached annotations of copied files to the server. A user can make the Kindle upload an annotation by changing it on the Kindle.
- If the user deletes a book from the Amazon store on the Kindle, the Kindle also deletes its `.sdr` folder. For a side-loaded book, the folder stays.
- The sources do not say when the Kindle reads the sidecar files (for example at the opening of the book). The sources do not say whether the Kindle writes them again when the book closes. The sources do not say what the Kindle does with a file that it cannot read. The sources do not give the minimum set of entries of a new file. If no sidecar file exists, the Kindle makes its own when it opens the book. No source tests a new file that a writer made.

### Edge cases

- If the signature is wrong, or if the value after the signature is not 1, the file is not a KRDS file. Both projects stop.
- If a type byte is unknown, the size of the value is not known, so a parser cannot go on. Both projects stop. Treat the file as unreadable, and do not write it.
- A truncated file has a value, a string, or an object that ends before its last byte, or an object without its end byte. If a file is truncated, KRDS stops with an error about missing bytes. Treat the file as unreadable, and do not write it.
- If an entry name is unknown, a parser can read the object without knowing the name, because every value has a type byte. KRDS keeps the values of an unknown object as a raw list. krdsrw fails on an unknown top-level name. A parser keeps the object and its values for the write.
- If an object has more values than expected (firmware 5.18), KRDS keeps the extra values. A parser keeps them for the write.
- If an object has fewer values than expected, krdsrw accepts this for `fpr` and `updated_lpr` and for the late values of `font.prefs`. KRDS accepts this for the late values of `font.prefs` only. In all other cases, KRDS keeps the raw values of the object.
- If an annotation group has an unknown type, KRDS keeps the whole `annotation.cache.object` as raw values. A parser keeps the group for the write and reads the known groups.
- If the object name of an annotation does not belong to the type of its group, KRDS treats it as an error. A parser skips the annotation in the view and keeps it for the write.
- An empty list has a count of 0 and no elements.
- Empty strings and "no string": see "Strings". A note text with the "no string" encoding reads as an empty note.
- If bytes follow the last top-level entry, KRDS reports them and keeps the entries. A writer does not write them.
- If two top-level names are the same, KRDS treats them as an error.

### Worked examples

The examples show the bytes in hexadecimal. The times are 1791201600000 (2026-10-05T12:00:00Z, the bytes `00 00 01 A1 0B EF 62 00`) and 1791201810000 (2026-10-05T12:03:30Z, the bytes `00 00 01 A1 0B F2 96 50`).

#### Example 1: a last-read position in a KFX book

The position: section 1500 (`DC 05 00 00` little-endian), offset 37 (`25 00 00 00`), book position 48213. The 9 bytes `01 DC 05 00 00 25 00 00 00` encode in Base64 as `AdwFAAAlAAAA`. The position text is `AdwFAAAlAAAA:48213` (18 bytes).

```
FE                                      begin of a named object
00 00 03 6C 70 72                       name: present, 3 bytes, "lpr"
07 02                                   byte value: version 2
03 00 00 12                             string: present, 18 bytes
41 64 77 46 41 41 41 6C 41 41 41 41     "AdwFAAAlAAAA"
3A 34 38 32 31 33                       ":48213"
02 00 00 01 A1 0B EF 62 00              long: 1791201600000
FF                                      end of the object
```

Read: the last-read position is section 1500, offset 37, book position 48213, set at 2026-10-05T12:00:00Z.

The same entry for a KF8 book at the byte offset 123456 of its text:

```
FE 00 00 03 6C 70 72 07 02
03 00 00 06 31 32 33 34 35 36           string "123456"
02 00 00 01 A1 0B EF 62 00 FF
```

The old form of `lpr` holds the position string only: `FE 00 00 03 6C 70 72 03 00 00 06 31 32 33 34 35 36 FF`.

#### Example 2: a highlight in a KFX book

The highlight runs from section 2040, offset 12 (book position 30112) to section 2040, offset 58 (book position 30158, exclusive): 46 characters. The start bytes `01 F8 07 00 00 0C 00 00 00` give `AfgHAAAMAAAA`. The end bytes `01 F8 07 00 00 3A 00 00 00` give `AfgHAAA6AAAA`.

```
FE 00 00 1D                             begin, name of 29 bytes:
61 6E 6E 6F 74 61 74 69 6F 6E 2E 70     "annotation.personal.highlight"
65 72 73 6F 6E 61 6C 2E 68 69 67 68
6C 69 67 68 74
03 00 00 12 41 66 67 48 41 41 41 4D     start: "AfgHAAAMAAAA:30112"
41 41 41 41 3A 33 30 31 31 32
03 00 00 12 41 66 67 48 41 41 41 36     end: "AfgHAAA6AAAA:30158"
41 41 41 41 3A 33 30 31 35 38
02 00 00 01 A1 0B EF 62 00              creation time
02 00 00 01 A1 0B EF 62 00              change time
03 00 00 05 30 EF BF BC 30              template
FF                                      end
```

A complete second file (`.yjr`) that holds only this highlight (198 bytes):

```
00 00 00 00 00 1A B1 26                 signature
02 00 00 00 00 00 00 00 01              long 1
01 00 00 00 01                          one top-level entry
FE 00 00 17 61 6E 6E 6F 74 61 74 69     begin "annotation.cache.object"
6F 6E 2E 63 61 63 68 65 2E 6F 62 6A
65 63 74
01 00 00 00 01                          one group
01 00 00 00 01                          type 1: highlights
FE 00 00 17 73 61 76 65 64 2E 61 76     begin "saved.avl.interval.tree"
6C 2E 69 6E 74 65 72 76 61 6C 2E 74
72 65 65
01 00 00 00 01                          one annotation
(the 105 bytes of the highlight above)
FF                                      end of "saved.avl.interval.tree"
FF                                      end of "annotation.cache.object"
```

The last three bytes of the file are `FF FF FF`: the end of the highlight, of `saved.avl.interval.tree`, and of `annotation.cache.object`.

#### Example 3: a note in a KFX book

The user adds the note "Siehe Grüße" to the last word of the highlight of example 2. The note runs from section 2040, offset 52 (book position 30152) to the end of the highlight (offset 58, book position 30158). The user made the note at 2026-10-05T12:03:30Z. The note text has 11 characters and 13 bytes of UTF-8 ("ü" and "ß" take two bytes each).

```
FE 00 00 18                             begin, name of 24 bytes:
61 6E 6E 6F 74 61 74 69 6F 6E 2E 70     "annotation.personal.note"
65 72 73 6F 6E 61 6C 2E 6E 6F 74 65
03 00 00 12 41 66 67 48 41 41 41 30     start: "AfgHAAA0AAAA:30152"
41 41 41 41 3A 33 30 31 35 32
03 00 00 12 41 66 67 48 41 41 41 36     end: "AfgHAAA6AAAA:30158"
41 41 41 41 3A 33 30 31 35 38
02 00 00 01 A1 0B F2 96 50              creation time
02 00 00 01 A1 0B F2 96 50              change time
03 00 00 05 30 EF BF BC 30              template
03 00 00 0D 53 69 65 68 65 20 47 72     note: 13 bytes, "Siehe Grüße"
C3 BC C3 9F 65
FF                                      end
```

In the file, this object goes into a group of type 2 (notes), in its own `saved.avl.interval.tree`. The highlight stays in the group of type 1. The group count of `annotation.cache.object` becomes 2.

#### Example 4: decoding a position from the real file

The real `.yjf` file of krdsrw has the `lpr` bytes `FE 00 00 03 6C 70 72 07 02 03 00 00 11` then the 17 bytes `AdYDAAAAAAAA:2082` then `02 00 00 01 8C 67 54 8F 24 FF`. The Base64 part decodes to `01 D6 03 00 00 00 00 00 00`: version 1, section 982, offset 0. The book position is 2082. The time 1702540644132 is 2023-12-14T07:57:24.132Z.

### Open questions

The sources leave these questions open. Settle them with real files of a Kindle (a copy of a device image), not with the projects:

- Where the Colorsoft stores the highlight colour, and what the extra values of firmware 5.18 hold.
- Whether the Kindle needs the annotations of a group in a specific order, and whether it accepts a group with the count 0.
- Whether the end position of a KF8 highlight is exclusive, as in KFX.
- The full form of MOBI 7 and PDF positions, and the content of `.pdtr`.
- When the Kindle reads and writes the sidecar files, and whether it overwrites a file that changed while the book was open.
- The minimum entries of a new file that the Kindle accepts.

## Check

Checked on 2026-11-03 by a checker that did not read the source code. The specification follows the rules of "Clean-room specifications" in `docs/clean-room/README.md`.

Checked again on 2026-11-09 by a checker that did not read the source code, after a rewrite in ASD-STE100 English. The rewrite adds no information, loses none, and changes no fact.
