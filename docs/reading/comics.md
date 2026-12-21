# Comics

Readwyn keeps comics, manga, and graphic novels in the same libraries as the ebooks (`docs/features.md` row 26). This document gives the rules of the comic archives, the page reader, the reading time of a comic, and the send to a Kobo. `docs/storage.md` gives the records and the cache files. The design is on the boards `ComicReader`, `ComicReaderOne`, `ComicReaderSpread`, `ComicReaderManga`, `ComicReaderFitWidth`, `ComicReaderZoom`, `ComicReaderCorrupt`, the bookmark boards of `docs/reading/reader.md`, `ComicBook`, `ComicBookDetails`, `ComicLibraryFilter`, and `ComicImportError` in `design/quire/`.

Readwyn re-implements what other comic readers do. The work used clean-room methods only (`docs/clean-room/README.md`): the public documentation of the ComicInfo format (the schema `ComicInfo.xsd` v2.0 and its documentation by the Anansi Project), the ZIP, 7z, and TAR formats, self-made files, and other programs as black boxes.

In this document, "the user" is the person who reads. "The page reader" is the screen that shows a comic (`ComicView`).

## Formats

| Format | What it is | Readwyn |
|---|---|---|
| CBZ | A ZIP archive of page images | Reads it (`zip` crate). |
| CB7 | A 7-Zip archive of page images | Reads it (`sevenz-rust2` crate, decompression only: LZMA, LZMA2, copy). |
| CBT | A TAR archive of page images | Reads it (`tar` crate). |
| CBR | A RAR archive of page images | Does not read it. The Open Source Initiative did not approve the licence of the RAR decoder (unrar). |

`crates/ryn-formats/src/comic/` reads the archives. The doc comment of `ryn_formats::detect_format` gives which file is a CBZ, a CB7, or a CBT.

## Pages

- The doc comments of `crates/ryn-formats/src/comic/` give the pages of an archive: which entry is a page (`is_page_name` in `order.rs`), the reading order (`natural_cmp` in `order.rs`), the size of a page (`image_size` and `HEAD_LIMIT` in `image.rs`), a corrupt page of the size 0 by 0 (`scan` in `mod.rs`), and the name of an entry (`normalize_entry_name` in `order.rs`). The doc comment of `ComicPage::spread` (`crates/ryn-api/src/comic.rs`) gives a double-page spread, and the doc comment of `SkipReason::NoPages` (`crates/ryn-api/src/book_files.rs`) gives an archive without a page image.
- The page reader shows a placeholder with the file name of a corrupt page. The other pages still open.

## Limits

An archive can declare small entries that decompress to much more (a decompression bomb). `docs/security.md`, "Files from outside", gives the trust boundary and the rule for the pages that the scan of a CB7 keeps in memory.

- The doc comments of `crates/ryn-formats/src/comic/` give the limits of an archive and their reasons: the read of an entry (the module doc of `archive.rs`), `MAX_PAGE_BYTES`, `MAX_ARCHIVE_BYTES`, `MAX_COMPRESSION_RATIO`, and `RATIO_SLACK_BYTES` in `mod.rs`, `INFO_LIMIT`, `MAX_WAITING_BYTES`, and `MAX_TAR_NAME_BYTES` in `archive.rs`, the copy (`write_cbz` in `mod.rs`), and a false end record of a ZIP archive (the module doc of `zip_source.rs`). The module doc of `crates/ryn-formats/src/image_end.rs` gives the end of an image.
- The cover, a page that the page reader reads, the reading copy, and the waiting pages of a CB7 hold the image only, up to its end (`ryn_formats::image_end`). A page without such an end keeps all of its bytes.
- The doc comments of `check_page`, `MAX_PAGE_PIXELS`, and `MAX_PAGE_DECODED_BYTES`, and the comment of an animated page (`crates/ryn-reading/src/comics.rs`), give the pages that the page reader gets. `docs/security.md`, "Files from outside", gives the rules.
- The pages folder of an open comic keeps at most `MAX_PAGE_FILES` page files, the newest first. The reader asks again for a page whose file went.

## Page names

The doc comments of `normalize_entry_name` (`crates/ryn-formats/src/comic/order.rs`) and `shift_jis_backslashes` (`crates/ryn-formats/src/comic/archive.rs`) give the name of a page: the clean text rule, a backslash as a folder separator, and a ZIP name in CP437 or Shift-JIS. The placeholder of a page, a bookmark, and the reading position show the name.

## ComicInfo.xml

The doc comments of `choose_comic_info` and `is_comic_info_name` (`crates/ryn-formats/src/comic/order.rs`), `parse_comic_info` (`crates/ryn-formats/src/comic/info.rs`), and `ryn_formats::comic::metadata`, `kept_and_cover`, and `cover_of_page` (`crates/ryn-formats/src/comic/mod.rs`) give the `ComicInfo.xml` that gives the metadata, a malformed file, the value of each element, the cover, and the pages of the type `Deleted`.

- The page count of the book is the number of pages in the reading order: an exact count, not an estimate. A comic has no word count.

## Import

- "Add books", a drop, and the calibre importer accept CBZ, CB7, and CBT.
- A comic does not convert to EPUB 3 (`Cache::files_to_convert`), and the book screen shows "Read" for it (`BookRow::readable`).
- `count_comic_pages` (`crates/ryn-add/src/import.rs`) gives what the calibre importer adds to the metadata of calibre for a comic, and the page list and the reading copy that it writes.

## The page reader

- "Read" opens a comic in the page reader (`Backend::open_comic`). The page reader asks for the image of each page with `Backend::comic_page`. The backend extracts the page to a cache file. `OPEN_LIMIT` (`crates/ryn-reading/src/comics.rs`) gives the comics that stay open and their pages folders. The extraction of a page does not hold the other open comics.
- A page whose extraction failed shows the placeholder. When the spread changes, the page reader asks for the page again.
- The top bar has the back button with the title, the series and its number in the middle, the pill "Right to left" for a comic that reads from right to left, and at the right the fit control, "Bookmarks", the bookmark button (`docs/reading/reader.md`, "Comics"), and "Full screen" (`ComicReader.dc.html`, `ComicReaderManga.dc.html`). In private reading, the middle has the pill of private reading (`ComicReaderPrivateBookmarks.dc.html`). A zoom other than the fit adds a button with the zoom, which goes back to the fit (`ComicReaderZoom.dc.html`). Under 720 px the middle title does not show. The comic title of the back button keeps its whole width up to 160 px (`bar::back_least`): "Bookmarks" drops its label, and the series title gets narrower, or goes if less than 100 px is left for it, before the comic title gets narrower. The fit control has no form without its labels, and a translation can make it much wider than English (Tamil). The book reader keeps its book title the same way: Contents, Find, Text, and Listen drop their labels first. The page reader has no Contents, Find, or Text, because a comic has no text features, no dictionary lookup, and no highlights.
- The pages area is between the top bar and the footer. The pages fit a box 16 px inside the area at the top and the bottom, and 72 px at each side. In a window under 832 px, the side space is 24 px. 832 px is the narrowest window in which the reader shows its turn buttons (`docs/reading/reader.md`, "The pages and the turn buttons").
- "Full screen" hides the bars, and the pages area is the whole window (`ComicReaderFullScreen.dc.html`). The bars come back at the edges of the screen, as in the reader (`docs/reading/reader.md`, "Full screen").
- A window of at least 1000 px shows two pages side by side, unless the setting "always one page" is on. This is the rule of the reader (`docs/reading/reader.md`, "The pages and the turn buttons"). The doc comment of `ryn_api::spreads` gives the pages of each spread. A double-page spread shows across the full width.
- The two pages of a spread have one height and touch at the spine (`ComicReaderSpread.dc.html` gives the shade and the shadow). A page that gives no size takes the aspect of the nearest page with a size that is not a double-page spread, else 2:3.
- A comic that reads from right to left shows the earlier page at the right. The left arrow key, the left turn button, and a swipe to the right go to the next page. The progress track fills from the right.
- "Fit page" (the default) shows the whole spread. "Fit width" shows one page as wide as the box, and the page scrolls up and down.
- Cmd+= (or Cmd++) and Cmd+- zoom in and out by a factor of 1.25, from the fit (100 %) to 400 %. Cmd+0 goes back to the fit. A pinch on the trackpad zooms (the GPUI patch "the pinch of the trackpad", `vendor/gpui/READWYN.md`). A scroll with ⌘ (Ctrl on Linux and Windows, `Modifiers::secondary`) zooms too: one step of 1.25 for each notch of the wheel (60 px of a smooth scroll), in for a scroll up, and it does not pan or turn the page (`ComicState::scroll_pages`). The middle of the view stays in the middle.
- A zoomed page or a tall page scrolls with the trackpad, the scroll wheel, a drag, and the up and down arrow keys (80 px for each key press). 6 px scroll indicators show at the right edge and, for a page wider than the area, at the bottom edge. A page that fits turns with a swipe of 60 px, to the side or up and down: a swipe up shows the next page. A tall page takes the scroll up and down, and a swipe to the side still turns it.
- These inputs turn pages: Space, Page Down, Shift+Space, Page Up, the left and right arrow keys, the round turn buttons 16 px from the edges of the pages area (in a window of at least 832 px, also with one page), and a click on the left or right third of the pages (with the setting "turn with a click on the side"). The thirds are the thirds of the page or the spread that shows, not of the pages area, and the ground beside the pages belongs to the third on its side (`ComicState::side_click`). So a click on the right part of one page in a wide window turns it. The second click of a double-click does not turn: a double-click turns one page at most (`ComicState::side_turn`). Escape and the back button close the comic.
- The footer has the progress track without ticks. A press or a drag on the track goes to that page. The footer gives the pages, the percent, and the time left (`ComicReader.dc.html`). The last page or spread shows no time left. In private reading, the right of the footer says where the saved place stays, or that nothing is saved (`ComicReaderPrivateBookmarks.dc.html`).
- A page that can't be shown is a box of the size of the page with the broken-image icon, a message, and the file name (`ComicReaderCorrupt.dc.html`).
- The page reader extracts the pages of the spread and two pages before and after it. It draws the next and the previous pages unseen, so that their images decode ahead. Its image cache keeps at least 8 decoded pages (`images::RecentImages::with_keep`). Over that number, the cache drops a page that the last two frames did not draw.

## Position and progress

- The reading position of a comic names the page that shows last in the spread (`ReadingPosition::chapter` and `offset`; `docs/storage.md`, "Comics", gives the fields). The page reader finds the page by its name, else by its index.
- The doc comment of `ryn_api::comic_percent` gives the progress. If the user goes back to the cover, the page reader stores 0 percent, so the comic opens on the cover again. The cover does not make a book "Currently reading". Each later page does, also at 0 percent in a comic of more than 100 pages.
- The doc comments of `ryn_api::place_page` and `BookRow::read_to_end` give the page where the page reader opens. The book screen still names the last page of a comic at 100 %.
- `comic_facts` (`crates/ryn-reading/src/comics.rs`) and `ComicFacts` (`crates/ryn-api/src/comic.rs`) give the page of `BookDetail::comic`. The book screen does not make a page from the percent. The book screen shows that page ("p. 12" of 24) in the reading well and in the Details tab, "24 · from the archive" for the pages, and the row "Reading" ("Left to right", or "Right to left · from ComicInfo.xml") in place of the word count. A comic has no Highlights tab.
- The library filter has the section "Format" with "Comics" and "Ebooks", each with its count (`Filter::kind`, `Facets::kinds`). A library with one kind of book has no section.

## Reading time

The time read and the time left work as for an ebook (`docs/reading/time.md`), with pages in place of words. `COMIC_SAMPLE_RANGE`, `comic_speed`, and the comment of a comic in `time_left` (`crates/ryn-reading/src/reading_time.rs`), and `ryn_api::reading_time::pages_per_minute`, give the samples, the speed of comics, and the time left in the page reader:

- A page, as `docs/reading/time.md` counts it, is a call of `Backend::set_reading_position`. The page reader makes this call for each new spread. An interval counts by the rules of an ebook.
- The book screen shows the pages that are not read yet (`100 − percent read`) at the speed of comics.

## Kobo

- "Send to device" sends a comic as a CBZ: a CBZ as it is, and a CB7 or a CBT as its reading copy. The reading copy is a CBZ whose page images are byte-identical to the original up to the end of each image ("Limits"). A Kobo reads a CBZ natively.
- The device path is `Books/<first author> - <title>.cbz` (`ryn_kobo::comic_device_path`). A comic without an author has the author `Unknown`. The library records the path like the path of an EPUB.
- Readwyn writes no row to `KoboReader.sqlite` on a send. The Kobo firmware adds the row of the book when the Kobo leaves USB mode. Until then, the device listing of Readwyn shows the comic as a book of the library by its recorded path.

## Kindle

"Send to device" skips a comic for a Kindle, with its reason (`send_to_kindle`, `crates/ryn-device-sync/src/kindle_send.rs`).

## Readwyn server

`Backend::open_comic` and `Backend::comic_page` are calls at the Guest level (`docs/engine/server.md`). The OPDS catalogue of reader apps (`docs/features.md` row 25) gives a comic as its archive, with the type of its format. On another Mac, `comic_page` gives the path of the page file on the server, and the client fetches a copy of it. A comic is not available offline, because the offline copy of a book is an EPUB.
