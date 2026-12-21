+++
title = "How to split an EPUB into multiple books"
description = "Open the book in Readwyn, choose “Split into books…” from the “…” menu, and tick each contents entry that should start a new book. Each part becomes its own EPUB 3."
date = 2126-01-01
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "organizing"]
topic = "formats"
order = 25
share = "mac-book"
share_alt = "The book screen of Middlemarch, with about 880 pages, 22 percent read, and about 27 hours left"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2126-01-01T00:00:00Z"
+++

Open the book's screen in Readwyn, click the “…” button (its tooltip says “More actions”) and choose “Split into books…”, the item with the second line “A new book for each part”. A sheet lists the book's table of contents with a checkbox before each entry. Every entry you tick starts a new book, which runs until the next ticked entry or the end of the file. Click “Split into 3 books” (the number follows your ticks) and the new books join your library, each with an EPUB 3 of its own.

## Reading the sheet

The sheet shows the contents as a tree. Entries with children have a small arrow, and their children stay folded until you open it, so a three-novel omnibus first looks like three lines rather than ninety chapters. If two or more top-level entries have entries under them, like the three novels with their chapters, they arrive already ticked. The cover, the title page and the dedication never do, when the book's guide or landmarks name them. In a book whose contents list only chapters, nothing is ticked, and the split button stays off until you tick an entry. An entry whose checkbox is greyed out points to nothing in the book's reading order, so it can't start a book.

A ticked entry turns into a title field, filled with the entry's label, and shows a running estimate such as “Book 2 · ~110 pages”. The pages are the words from that entry to the next ticked one, divided by 250 and rounded up, the same [page estimate](/blog/count-words-in-ebook/#from-words-to-pages) that Readwyn gives a book from its word count. That line is the quickest way to catch a mistake: if one book claims ~900 pages and the next ~4, a tick is in the wrong place.

You can tick an entry at any depth. A split point doesn't have to fall at the start of a file inside the EPUB, either. If the entry points into the middle of a chapter document, the cut happens at that element.

If text comes before your first tick, a line under the tree says so. With one top-level entry ahead of it, the line names that entry: “Prelude comes before the first checked entry: it is in no new book.” With several, it reads “The entries before the first checked entry are in no new book.”, and with text but no top-level entry, “The text before the first checked entry is in no new book.” Anything ahead of your first tick, such as a title page or an introduction, is left out. If it has its own entry in the contents and you want it, tick that entry as a book of its own.

Two ticks at the same place would make an empty book. If you click the split button with two such entries ticked, the split stops with an error that names both, for example “Book I” and “Chapter I” start at the same place. Open the sheet again and tick only one of them.

At the foot, “Remove the source book” is off. Left off, the omnibus stays in the library with its highlights, progress and reads. Turned on, it goes, and the library shows after the split. Either way, a toast gives the count and the source title, in the form “Made 3 books from” followed by the title.

## What each new book gets

Each new book has the source book's authors and languages, the title you typed, and a fresh identifier. It has no cover, so you may want to add one with “Edit details…”. It also starts clean: no highlights, notes, progress, reading status or shelves, and nothing in the library records which book it came from.

Inside the file, the new book holds only its own chapters and the images, stylesheets and fonts that those chapters use. Where a cut falls inside a document, the part on each side keeps the document's path, and the second part repeats the opening tags of the elements that enclose the cut, so the book's CSS still applies. The text itself isn't rewritten. Cutting at a paragraph or heading keeps the words exactly as they were. Cutting inside a line, at a link anchor in the middle of a sentence, puts a paragraph break where the original had none.

The table of contents of each new book is its slice of the original, and every book gets one, because [EPUB 3.3](https://www.w3.org/TR/epub-33/#sec-nav-content-req) says the navigation document “MUST include exactly one `toc nav` element”. If an entry points to a chapter that went to a different book, it gives its place to its own children. Links that cross into another of the new books lose their target, since that chapter is no longer in the file.

One case is easy to miss. Some EPUBs mark files with [`linear="no"`](https://www.w3.org/TR/epub-33/#attrdef-itemref-linear), which the standard describes as auxiliary content that reading apps can open out of sequence, such as notes or answer keys. If such a file ends up in a new book with no chapter linking to it, Readwyn adds it to the reading order so its text doesn't become unreachable.

## Books that won't split

“Split into books…” only appears for a book that has an EPUB and isn't a comic. If no entry of the book's table of contents can start a book, the sheet doesn't open, and a message says “This book has no contents entry to split at.” The post on [why an ebook has no table of contents](/blog/ebook-has-no-table-of-contents/) explains where that list lives.

Encryption other than font obfuscation is DRM, and the split stops with an error. Obfuscated fonts are different: [the standard](https://www.w3.org/TR/epub-33/#obfus-keygen) derives the obfuscation key from the book's unique identifier, and each new book has a new one, so Readwyn writes those fonts plain.

On a Mac connected to another Readwyn server, splitting needs the Admin level.

If you want to see for yourself that the files are sound, run [EPUBCheck](/blog/check-epub-with-epubcheck/) on one of the new books. Across the test books Readwyn's own checks use, EPUBCheck 5.4.0 found no error in a split book that the source book didn't already have. And a [merge of two books](/blog/merge-epub-files-on-mac/), split again at the two entries that the merge made for the books, gives back the exact text of each.
