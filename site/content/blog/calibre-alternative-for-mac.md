+++
title = "A calibre alternative for the Mac"
description = "What Readwyn does for a Mac user who comes from calibre: a one-time import, conversion to EPUB 3 with the original kept, its own reader, and Kobo sync."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["calibre", "getting-started"]
reviewed = 2026-11-01
review_rounds = 5
topic = "calibre"
order = 1
share = "mac-library"
share_alt = "The Readwyn library in the grid view, with covers and the Kobo card in the sidebar"
+++

Readwyn is an ebook library and reader for the Mac. If you’re coming from calibre, it imports your calibre library once, and [the ratings, identifiers and Kobo reading data come with it](/blog/what-the-calibre-import-keeps/). After that the books live in a Readwyn library, and you don’t need calibre to read them or to sync them with a Kobo.

## Bringing the library over

You start from “Import from calibre” on the welcome page, or from “Import from calibre…” in the library switcher or Settings › Libraries. A scan of the folder comes first, with the number of books, how much space they take and a rough time for the import. Then the books arrive in the background and you can carry on reading ([every step, with the screens](/blog/import-calibre-library/)). In the sheet’s own words: “Readwyn copies your calibre library once. calibre stays exactly as it is.”

## The library

You can see the books as a grid of covers, or as a list with columns for status, progress, rating, last read and date added. The status tabs (“Reading”, “Next up”, “To read”, “Read”, “Did not finish”) count the books in each. The Filter menu narrows them by shelf, author, series and language, and by comics or ebooks when a library has both. Titles in other scripts stay as they are: Kalki’s பொன்னியின் செல்வன் sits in the grid in Tamil.

{{<plate screen="library" alt="The Readwyn library in the grid view, with covers, the status tabs, and the Kobo card in the sidebar" caption="The library, with a Kobo connected" />}}

You can keep more than one library. Each has its own data folder, and the library switcher at the top of the sidebar lists them all with their book counts.

## Older formats get an EPUB 3 copy

Readwyn accepts EPUB, MOBI (with AZW3, combo files and PalmDOC), PDF, OEB 1.x packages, and the comic archives CBZ, CB7 and CBT. A book in an older format gets an EPUB 3 copy when it comes in. The original file stays untouched beside it, and the book’s Details tab lists both. Comics aren’t converted: they open in a page reader of their own.

A PDF is reflowed into paragraphs, headings and images, without the running headers, footers and page numbers. The conversion was tested on 50 Project Gutenberg PDFs, each checked against Gutenberg’s own EPUB 3 of the same book. Readwyn’s word error rate came to 8.68 %, against 10.37 % for calibre’s `ebook-convert --enable-heuristics`. (One dictionary is left out of that comparison, because calibre didn’t finish it within five minutes.) Readwyn was also faster on all 50 ([the full table](/blog/convert-pdf-to-epub-without-calibre/)). A scan with no text layer won’t convert, and nor will a PDF that needs a password.

## A reader of its own

“Read” opens the EPUB 3 in Readwyn’s own reader: two pages side by side in a wide window, highlights in four colours with notes, dictionary lookup, and find in the book. The Notebook gathers every book’s highlights, chapter by chapter. Because the reader records how long you read, the book screen can show the time left at your own reading speed.

## Kobo sync

Plug a Kobo in over USB. The first time, the Mac App Store version asks you to [give Readwyn access to it](/blog/kobo-access-mac-app-store/), and you select the device in Finder. After that the Sync screen shows two directions, “Device → Readwyn” and “Readwyn → Device”, each with a count of its changes. You review every change before anything is written, and Readwyn copies the device database to a backup before each write. A sync carries your highlights and notes, status, progress, rating and time read, your shelves, and the words you saved in My Words. “Send to device” sends the EPUB 3 as a KEPUB, unless you turn off “Convert EPUB to KEPUB when sending” in Settings › E-readers.

## Other computers

A second Mac can use the first Mac’s libraries. You pair it in Settings › Other devices, and each paired device gets a level: Guest, Read or Admin. Readwyn also runs on Linux, both [as a desktop app](/blog/ebook-manager-for-linux/) and [as a headless server](/blog/headless-ebook-server-on-linux/).
