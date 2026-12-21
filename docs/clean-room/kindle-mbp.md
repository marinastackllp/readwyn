# Clean-room specification: the Kindle `.mbp` annotation file

This file describes how calibre reads the `.mbp` file of a classic Kindle (firmware 1 to 4: Kindle 1, Kindle 2, Kindle DX, Kindle Keyboard, Kindle 4). This file also describes what the calibre Kindle driver does with the files beside a book. A reader wrote this file under the clean-room rule (`docs/clean-room/README.md`). This file describes behavior only. This file contains no code of calibre.

## Record

- Project: calibre, https://github.com/kovidgoyal/calibre.
- Version: commit `fb66fe243b2af0fa3229f83a190c6ade30366b23` of the branch `master` (committed 2026-11-03).
- Licence: GNU General Public License version 3 (GPL-3.0), an OSI-approved licence. The licence text is the file `LICENSE` at the root of the repository. The file `COPYRIGHT` at the root gives GPL-3 for all files (`Files: *`) and again for the Kindle device folder. Each file below states "GPLv3" in its first lines. No file or folder that the reader opened states another licence.
- Files that the reader read, at that commit:
  - `LICENSE`
  - `COPYRIGHT`
  - `src/calibre/devices/kindle/bookmark.py`
  - `src/calibre/devices/kindle/driver.py`
  - `src/calibre/devices/kindle/apnx.py`
  - `src/calibre/devices/usbms/driver.py` (the parts that send and delete books)
  - `src/calibre/devices/usbms/device.py` (the parts that make the device path of a book and of its annotation file)
  - `src/calibre/devices/usbms/deviceconfig.py` (the part that gives the default path template)
  - `src/calibre/library/save_to_disk.py` (the lines of the default path templates only)
  - `src/calibre/ebooks/metadata/mobi.py` (the helper that reads a range of bytes of a file)
  - `src/calibre/gui2/actions/annotate.py`
  - `src/calibre/gui2/device.py` (the part that runs the annotation fetch as a job)
- Real files: the reader also examined five `.mbp` files of a classic Kindle (the owner's device, a read-only mount) and the MOBI record 0 of one book on it, to confirm the layout. The section "Observations in real files" marks what comes from these files and not from calibre.

## Behavior

### Overview

A classic Kindle keeps the reading state of a MOBI book (`.azw`, `.mobi`, `.prc`) and of a text book (`.txt`) in a second file beside the book. The second file has the same base name as the book and the extension `.mbp`. The second file holds the last-read position, highlights, notes, and bookmarks. calibre reads this file in the "fetch annotations" action. calibre does not write this file. calibre does not change this file.

For a Topaz book (`.tpz`, `.azw1`), the Kindle keeps the same kind of state in a `.tan` file. For a PDF book, the Kindle uses a `.pdr` file. These two formats are not part of this specification.

### Byte order and units

- Every number in an `.mbp` file is big-endian.
- calibre reads 4-byte unsigned numbers, except where this file says otherwise.
- A "position" is a 4-byte unsigned number. calibre divides a position by the text length of the book to get a percentage. Therefore, calibre treats a position as a count in the same unit as the text length field of the MOBI book: bytes of the uncompressed text of the book.

### The container: a Palm database

An `.mbp` file is a Palm database (PDB). The header has the usual Palm layout. The offsets are from the start of the file.

| Offset | Size | Field | Read by calibre |
|---|---|---|---|
| 0x00 | 32 | Database name, padded with zero bytes | No |
| 0x20 | 2 | Attributes | No |
| 0x22 | 2 | Version | No |
| 0x24 | 4 | Creation date | Yes: the timestamp of the file |
| 0x28 | 4 | Modification date | No |
| 0x2C | 4 | Last backup date | No |
| 0x30 | 4 | Modification number | No |
| 0x34 | 4 | Offset of the application info block | No |
| 0x38 | 4 | Offset of the sort info block | No |
| 0x3C | 4 | Type: the ASCII bytes `BPAR` | No (not checked) |
| 0x40 | 4 | Creator: the ASCII bytes `MOBI` | No (not checked) |
| 0x44 | 4 | Unique ID seed | No |
| 0x48 | 4 | Offset of the next record list | No |
| 0x4C | 2 | Number of records | No (see below) |
| 0x4E | 8 × N | Record list, one entry of 8 bytes for each record | Only the first entry |

Each entry of the record list has 8 bytes: the offset of the record from the start of the file (4 bytes), the record attributes (1 byte), and the unique ID of the record (3 bytes).

calibre uses the header in this way:

- The timestamp is the 4-byte number at 0x24. calibre reads the timestamp as seconds since 1970-01-01 00:00 UTC (the Unix epoch), not as seconds since 1904 (the classic Palm epoch). calibre shows the date part of the timestamp only, in the local date format. calibre uses the timestamp as the date of the last reading.
- The offset of the first record is the 4-byte number at 0x4E. calibre takes the first record as the BPAR record. calibre does not check the tag of the record, the type, or the creator.
- calibre reads the 4 bytes at 0x4A as a number of entries. calibre does not use the value. (These 4 bytes are the low half of the next-record-list field and the 2-byte record count.)
- calibre does not use the record list to find the other records. calibre walks the records one after the other in the file, from the BPAR record on (see "The walk").

### Records: tag and length

Every record that calibre reads starts with an 8-byte record header:

| Offset in the record | Size | Field |
|---|---|---|
| 0 | 4 | Tag: four ASCII bytes, for example `BPAR`, `DATA`, `BKMK` |
| 4 | 4 | Length of the content that follows, in bytes. The 8 bytes of the record header are not in this length. |

The content starts at offset 8 of the record. The next record starts at offset 8 + length. In this file, "content offset" is an offset from the start of the content. In this file, "record offset" is an offset from the start of the record (content offset + 8).

### The BPAR record

The BPAR record is the first record. The BPAR record holds the last-read position.

| Record offset | Content offset | Size | Field |
|---|---|---|---|
| 0x00 | — | 4 | Tag `BPAR` |
| 0x04 | — | 4 | Length of the content |
| 0x0C | 0x04 | 4 | Last-read position |

calibre reads no other field of the BPAR record. After the BPAR record, calibre goes to record offset 8 + length. That offset is the first record after the BPAR record.

### DATA records

A DATA record has the tag `DATA`. calibre puts each DATA record in one of three kinds:

1. Empty: the length is 0. The record has no content.
2. Annotation header: the length is not 0, and the first 4 bytes of the content are the ASCII bytes `EBAR`. The 4-byte number at record offset 0x34 (content offset 0x2C) is the position of the annotation.
3. Text: the length is not 0, and the content does not start with `EBAR`. The whole content is text in UTF-16, big-endian, without a byte order mark. calibre decodes all `length` bytes as text.

calibre reads no other field of an annotation header.

The meaning of a text record comes from the kind of the record just before it:

| Record before the text record | Meaning of the text |
|---|---|
| Annotation header | Highlight: the text is the highlighted text of the book |
| Empty DATA record | Note: the text is the note that the user typed |
| A text record, or no DATA record | calibre makes no entry from it |

The position of a highlight or a note is the position of the most recent annotation header that calibre read before it. For a highlight, that annotation header is the record just before the highlight. For a note, that annotation header is the annotation header before the empty record. Thus, the file stores a note as an annotation header, then an empty DATA record, then the text record of the note. The file stores a highlight as an annotation header, then the text record of the highlighted text.

If no text record follows an annotation header, the annotation header makes no entry. If no text record follows an empty record, the empty record makes no entry.

### BKMK records

A BKMK record has the tag `BKMK`. calibre reads two positions from it:

| Record offset | Content offset | Size | Field |
|---|---|---|---|
| 0x08 | 0x00 | 4 | Start position |
| 0x10 | 0x08 | 4 | The position that calibre treats as the end position. calibre matches it against the positions of highlights and notes. |

calibre does not read the 4 bytes at content offset 0x04 or any later field.

For each BKMK record, calibre does one of three things, in this order of tests:

1. If a highlight or a note exists at the matched position (content offset 0x08), calibre moves that entry to the start position. The location number of the entry then comes from the start position.
2. Else, if the matched position equals the last-read position of the BPAR record, calibre ignores the record. This record is the marker of the last-read position, not a user bookmark.
3. Else, calibre makes a bookmark entry. The bookmark has no text. Its location number comes from the matched position. calibre stores the bookmark under the matched position minus 1, so that a bookmark at the same position as a highlight sorts just before the highlight and does not replace it.

### The walk

calibre reads the records after the BPAR record in two phases:

1. While the tag of the next record is `DATA`, calibre reads the DATA record and goes to the next record.
2. Then, while the tag of the next record is `BKMK`, calibre reads the BKMK record and goes to the next record.

calibre stops at the first record whose tag is not the tag of the phase. calibre reads nothing after that record. Thus, calibre expects all DATA records first, then all BKMK records. calibre ignores a DATA record after a BKMK record, a record with another tag, and every record after such a record. If the file ends, the tag read comes out short, and the walk stops without an error.

### Entries and their keys

calibre keeps the entries in a map from a position (the key) to an entry. An entry has a type (highlight, note, or bookmark), a location number, and a text (none for a bookmark).

- calibre puts a highlight or a note under the position of its annotation header.
- A later entry with the same key replaces the earlier entry, of any type.
- If a BKMK record moves a highlight or a note to its start position, the moved entry replaces an entry that already has that key.
- If the start position equals the matched position, the entry is lost: calibre puts the entry under the same key and then removes that key.
- After an entry moves, a later BKMK record with the same matched position no longer finds the entry. If the matched position of that record is not the last-read position, that record then makes a bookmark.
- calibre does not remove duplicates in any other way.

calibre lists the entries in ascending order of their keys.

### Location numbers

calibre converts a position into a Kindle "location" number with this rule: divide the position by 150, drop the fraction, and add 1. Thus, positions 0 to 149 are location 1, positions 150 to 299 are location 2, and so on.

calibre uses this rule for the last-read location, for highlights, for notes, and for bookmarks.

### The length of the book and the percentage read

To find the book file of the `.mbp` file, calibre replaces the text `.mbp` in the path of the `.mbp` file with a dot and the format of the book in the library (`azw`, `mobi`, `prc`, or `txt`). calibre replaces every occurrence of `.mbp` in the path, not only the last one.

calibre reads the length of the book from the book file in this way:

1. calibre reads the 2-byte record count at offset 76 (0x4C) of the Palm header of the book.
2. calibre finds record 0 through the first entry of the record list of the book (offset 78, 0x4E). Record 0 ends where record 1 starts. If the book has one record only, record 0 ends at the end of the file.
3. calibre reads the 4-byte big-endian number at offset 4 of record 0. In a MOBI book, this number is the field of the PalmDOC header that gives the length of the uncompressed text. This number is the length of the book.

calibre does not check that the file is a MOBI file. A `.txt` book has no Palm header. Therefore, the number that calibre reads from a `.txt` book has no meaning, or the read fails.

The percentage read is 100 × last-read position ÷ length of the book, as a fraction, capped at 100. calibre shows the percentage as a whole number. calibre drops the fraction (5.9 shows as 5).

If the book file is missing, cannot be read, has a record count of 0, or is too short, the length is 0. If the length is 0, the percentage is 0.

### What calibre shows and stores

For each book, calibre makes a block of HTML with:

1. The date of the timestamp, the last-read location, and the percentage read.
2. One item for each entry, in key order: the location number and the type. A highlight also shows its text in italics. A note also shows its text in plain type. A bookmark shows no text.

calibre puts the note and highlight text into the HTML without escaping. If a text contains HTML markup, the HTML block holds that text as markup.

calibre stores the block in the comments of the book in its library. If the comments already hold an earlier annotation block, or the divider line that calibre puts before such a block, calibre cuts the comments at the first of these and adds the new block. If other comments stay, calibre puts a horizontal rule before the block. calibre skips a book that has its catalog tag or its clippings tag. calibre also adds the `.mbp` file itself to the book as a format of the book.

The file `My Clippings.txt` in the `documents` folder of a storage volume is a separate source. calibre adds this file as a text format to one library book for the clippings. If that book does not exist, calibre makes it. calibre does not read the clippings file for `.mbp` books.

### How calibre finds the `.mbp` file of a library book

- If a library book has at least one of the formats `azw`, `mobi`, `prc`, or `txt`, calibre uses an `.mbp` file for that book. If the book has more than one of these formats, calibre takes any one of them. The choice is not defined.
- calibre does not use the path where the book is on the device. calibre makes the path again from the current path template of the device and the metadata of the library book, with the extension `.mbp`. If the name of the file on the device differs from what the template gives now (other metadata, another template, a book that the Kindle downloaded), calibre does not find the `.mbp` file.
- calibre makes this path with a placeholder file name whose extension is a fixed word. calibre then replaces every occurrence of that word in the whole path with `mbp`. If a title or an author contains the same word, that word changes too, and the path is then wrong.
- calibre tries the `documents` folder of the main memory first, then the `documents` folder of each card. calibre uses the first path that exists.
- A book without an `.mbp` file gets no entry. calibre does not report it.

### Errors and edge cases

- If the `.mbp` file is missing, the book gets no annotations (see above).
- calibre reads each field with an exact size. If a field is past the end of the file, the read gives fewer bytes and fails. This rule applies to the timestamp, the offset of the first record, the length and the last-read position of the BPAR record, the length of a DATA or BKMK record, the position of an annotation header, and the positions of a BKMK record.
- If the length of a text record runs past the end of the file, calibre decodes the bytes that exist. If their count is odd, or if the text has an unpaired UTF-16 surrogate, the decode fails.
- If a note (an empty record, then a text record) comes before any annotation header, the note has no position, and the read fails.
- calibre does not check a length against the field that it reads. An annotation header whose content is shorter than 0x30 bytes still gives a position: calibre reads the 4 bytes at record offset 0x34, which then belong to the next record.
- If a file has 0 records, calibre still reads the 4 bytes at 0x4E as the offset of the BPAR record. The value has no meaning.
- If a record tag is unknown, the walk stops (see "The walk").
- A DATA record with the length 0 is a kind of its own (empty). This record is the marker that turns the next text record into a note.
- If a failure occurs while calibre reads one `.mbp` file, calibre does not catch the failure for that book. The fetch job of the whole device fails, and no book gets annotations from that fetch.

### Observations in real files

These facts come from five `.mbp` files of one classic Kindle (four books sent over USB and the built-in user's guide), not from calibre:

- The database name is a short form of the book title with `_PAR` added, padded with zero bytes to 32 bytes.
- The creation date and the modification date are equal. Their values are plausible Unix times (years 2012 and 2019). These values agree with the Unix epoch that calibre uses. The last backup date is 0.
- Type `BPAR`, creator `MOBI`, attributes 0, version 0.
- 2 zero bytes follow the record list. The BPAR record starts right after them (at 0x60 with 2 records). The record list has the records in file order. The unique IDs of the records are not in file order.
- Every record is in the record list. The records follow each other without gaps. Therefore, the walk of calibre and the record list give the same records.
- The BPAR record has 56 bytes of content. Its first 4 bytes are all 0xFF. The last-read position is at content offset 0x04, as calibre reads it.
- A book that has no annotations has 2 records: the BPAR record and one annotation header. The position of that annotation header equals the last-read position.
- An annotation header has the ASCII bytes `EBVS` at content offset 0x0C, after `EBAR` at content offset 0x00.
- In the user's guide, the file stores a note as: annotation header, empty record, annotation header with the same position, empty record, text record. calibre gets one note from this sequence.
- In the user's guide, a BKMK record holds three positions in its first 12 bytes of content: a start position, a larger position (probably the end), and the position of the annotation header (the field that calibre matches). Two BKMK records have the same third position. calibre moves the note with the first BKMK record. calibre makes a bookmark from the second BKMK record.
- The user's guide book is a MOBI file (`BOOKMOBI`). Its PalmDOC text length (offset 4 of record 0) is larger than every position in its `.mbp` file.

### Worked examples

This file constructs the bytes below from the layout. This file does not copy the bytes from a real file. Each byte is in hexadecimal. "…" stands for bytes that calibre does not read. These bytes are zero here.

#### Example 1: the header, the BPAR record, and the percentage

An `.mbp` file with 5 records. The record list takes 5 × 8 = 40 bytes from 0x4E to 0x75. Then 2 zero bytes follow, so the BPAR record starts at 0x78.

```
0x24: 5F 5E 10 00                     creation date
0x3C: 42 50 41 52 4D 4F 42 49         "BPAR" "MOBI"
0x4C: 00 05                           5 records
0x4E: 00 00 00 78 00 00 00 00         record 0 at 0x78
0x78: 42 50 41 52 00 00 00 38         "BPAR", content length 56
0x80: FF FF FF FF 00 00 4E 20 …       content; last-read position at content 0x04
```

- Timestamp: 0x5F5E1000 = 1,600,000,000 seconds = 2020-09-13 (UTC).
- Last-read position: 0x4E20 = 20,000.
- Last-read location: 20,000 ÷ 150 = 133.33; drop the fraction: 133; add 1: location 134.
- The first record after the BPAR record starts at 0x78 + 8 + 56 = 0xB8.
- The book file: record 0 has `00 06 1A 80` at offset 4, so the length of the book is 400,000. Percentage: 100 × 20,000 ÷ 400,000 = 5.0, shown as 5.
- If the length of the book is 15,000, the percentage is 133.3, capped at 100.

#### Example 2: a highlight that a BKMK record moves

Three records at 0xB8, in this order:

```
0xB8:  44 41 54 41 00 00 00 30         "DATA", content length 48
0xC0:  45 42 41 52 …                   "EBAR": an annotation header
0xEC:  00 00 5D C0                     record offset 0x34: position 24,000
0xF0:  44 41 54 41 00 00 00 0A         "DATA", content length 10
0xF8:  00 48 00 65 00 6C 00 6C 00 6F   UTF-16BE text "Hello"
0x102: 42 4B 4D 4B 00 00 00 0C         "BKMK", content length 12
0x10A: 00 00 5D 8A                     start position 23,946
0x10E: 00 00 5D E8                     not read by calibre
0x112: 00 00 5D C0                     matched position 24,000
```

- The annotation header has content length 48 (0x30), so the position at record offset 0x34 is the last 4 bytes of its content. The next record starts at 0xB8 + 8 + 48 = 0xF0.
- The DATA record at 0xF0 is a text record. The record before it is an annotation header. The DATA record at 0xF0 is a highlight with the text "Hello" at position 24,000 (location 24,000 ÷ 150 = 160, + 1 = 161).
- The BKMK record matches 24,000. calibre moves the highlight to the start position 23,946. Location: 23,946 ÷ 150 = 159.64, drop the fraction: 159, add 1: location 160.
- Result: one highlight, "Hello", key 23,946, location 160.

#### Example 3: a note, a bookmark, and the last-read marker

The same BPAR record as in example 1 (last-read position 20,000). The records after it:

```
DATA, length 48, "EBAR" …, position 00 00 75 30 at record offset 0x34   annotation header, position 30,000
DATA, length 0                                                          empty
DATA, length 4, 00 4F 00 6B                                             text "Ok"
BKMK, length 12, 00 00 AF C8, 00 00 AF C8, 00 00 AF C8                  matched position 45,000
BKMK, length 12, 00 00 4E 20, 00 00 4E 20, 00 00 4E 20                  matched position 20,000
```

- "Ok" follows an empty record, so it is a note. Its position is the position of the last annotation header: 30,000. Location: 30,000 ÷ 150 = 200, + 1 = 201.
- The first BKMK record matches 45,000. No highlight or note has that key. 45,000 is not the last-read position. calibre makes a bookmark under the key 44,999. Location: 45,000 ÷ 150 = 300, + 1 = 301.
- The second BKMK record matches 20,000, the last-read position. calibre ignores it.
- Result, in key order: note "Ok" at location 201 (key 30,000); bookmark at location 301 (key 44,999). The last-read location is 134.

#### Example 4: a note that the start position removes

The records are as in example 3, but the first BKMK record has the start position 30,000 and the matched position 30,000. The matched position finds the note. calibre puts the note under the start position, which is the same key. calibre then removes that key. The note is lost. The result has no entry for it.

### The files of a book on the device

These rules of the calibre Kindle driver apply to the classic Kindles.

#### Recognition

- calibre recognizes a Kindle by the USB vendor ID 0x1949. The Kindle 1 has the product ID 0x0001. The Kindle DX has 0x0003. The Kindle 2 and the later classic models have 0x0002 or 0x0004. The same driver also accepts 0x0324, a product ID of a later model.
- The Kindle 1 driver supports annotations. The Kindle 1 driver sends no page file and no cover thumbnail.
- calibre does not take a file inside a folder whose name ends with `.sdr` as a book.

#### Where calibre puts a sent book

- calibre puts a sent book in the folder `documents` of the main memory or of the card.
- The path below `documents` comes from the path template of the device. The path can have subfolders. By default, the template gives a folder named by the author sort of the book. In that folder, the template gives a file named by the title, a space, a hyphen, a space, and the authors. calibre makes missing folders. calibre replaces a file that exists at that path.
- The real files of the owner's Kindle follow this form: `documents/<author>/<title> - <author>.mobi`, with the `.mbp` and `.apnx` files beside the book, with the same base name.

#### The page file (`.apnx`)

calibre writes an `.apnx` page file after it sends a book, if all these conditions are true:

- The device is not a Kindle 1.
- The option to send page numbers is on. This option is on by default.
- The extension of the sent file is `.azw`, `.mobi`, `.prc`, or `.azw3`.
- The book file is a MOBI file: its Palm type and creator read `BOOKMOBI`. If the book file is not a MOBI file, calibre does not write the page file.
- An `.apnx` file does not already exist at the target path, or the option to replace an existing `.apnx` file is on. That option is on by default.

The page file goes beside the book with the same base name and the extension `.apnx`. Exception: if the product ID is greater than 0x0003 and the main memory has any folder whose name ends with `.sdr`, the page file goes into the folder `<base name>.sdr` beside the book. calibre checks for such a folder once, when the device connects. If the folder `<base name>.sdr` does not exist, calibre makes it.

If calibre cannot make the page file (for example, the page count comes out as 0), calibre logs the error and the send continues.

#### What calibre deletes with a book

If calibre deletes a book from the device, calibre does these steps:

1. calibre deletes the book file.
2. On the Kindle 2 and later models, except the Kindle DX: calibre deletes the cover thumbnail of the book from `system/thumbnails` and from the folder `amazon-cover-bug` on the main memory, if they exist. (The classic Kindle of the owner has no `system/thumbnails` folder.)
3. For each sidecar extension, calibre deletes both `<path without the book extension><extension>` and `<full path of the book><extension>`, if they exist. calibre deletes a folder with all its contents.
   - The sidecar extensions of every Kindle: `.mbp`, `.tan`, `.pdr`, `.ea`, `.apnx`, `.phl`.
   - The Kindle 2 and later models (and the Kindle DX) also have: `.mbp1`, `.mbs`, `.sdr` (a folder), `.han`.
4. calibre deletes the folder of the book, and then each parent folder in turn, as long as the folder is empty. calibre stops at the first folder that is not empty. calibre does not stop at `documents`: if `documents` becomes empty, calibre deletes it too.

calibre does not delete `My Clippings.txt`. calibre does not change `My Clippings.txt`.

## Check

Checked on 2026-11-03 by a checker that did not read the source code. The specification follows the rules of "Clean-room specifications" in `docs/clean-room/README.md`.

Checked again on 2026-11-09 by a checker that did not read the source code, after a rewrite in ASD-STE100 English. The rewrite adds no information, loses none, and changes no fact.
