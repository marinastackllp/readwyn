+++
title = "Manage ebooks on a Mac without calibre installed"
description = "After the one-time import, Readwyn doesn’t need calibre: how you add books, convert them, edit their details and send them to a Kobo with Readwyn alone."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["calibre", "organizing", "getting-started"]
reviewed = 2026-11-01
review_rounds = 5
topic = "calibre"
order = 9
share = "mac-library-list"
share_alt = "The Readwyn library in the list view, with the status, the progress, the rating, the last read date and the date added of each book"
+++

You don’t need calibre on the Mac at all. Readwyn reads your calibre library once, during the import, and never reads or writes calibre’s `metadata.db` after that, so keeping calibre or deleting it is up to you. Adding books, converting them, editing their details and sending them to a Kobo all happen in Readwyn.

## Bringing the old library over

The import sheet says it plainly, right under its title: “Readwyn copies your calibre library once. calibre stays exactly as it is.” The books can go into [a library of their own or into the empty one you start with](/blog/import-calibre-into-new-or-first-library/), and in the Mac App Store version you [pick the calibre folder yourself first](/blog/import-calibre-mac-app-store/). [What the calibre import keeps](/blog/what-the-calibre-import-keeps/) lists everything that comes across.

No calibre library? Start with “Add books” instead.

## Adding books

Click “Add books” at the top of the library and pick the files, or drag them in from Finder. While the files hover over the window, an overlay names the number of books and the library, and marks any file it can’t take as “Skipped”. Afterwards a message says what came in, for example “Added 2 books to Home library. 1 file skipped.”, and each new book gets an accent ring.

It takes EPUB, MOBI (also AZW3, combo files and PalmDOC), PDF, OEB 1.x packages (a ZIP with a package file), and the comic archives CBZ, CB7 and CBT. Titles come from the metadata in each file and keep their own script, Tamil for example.

## Converting to EPUB 3 and keeping the original

A book in an older format gets an EPUB 3 copy as it’s added. The conversion is Readwyn’s own, and the original file is never touched: the Details tab lists both, the original and the EPUB 3 “For reading” with the date it was converted. Books with DRM aren’t converted.

{{<plate screen="book-details" alt="The Details tab of Middlemarch: the original MOBI file, the EPUB 3 converted from the MOBI for reading and the KEPUB on a Kobo Clara 2E, each with Show in Finder or Remove from device" caption="The original, the EPUB 3 for reading and the copy on the Kobo" />}}

With a PDF, the conversion reflows the text into paragraphs, headings and images, and drops running headers, footers and page numbers. There’s more on this in [turning a PDF into a reflowable EPUB](/blog/convert-pdf-to-epub-without-calibre/).

## Editing a book’s details

“Edit details” on the book screen, or ⌘E, opens a sheet with the cover and identifiers on the left and the fields on the right, from the title and authors to the published date, genres, tags and description. Nothing changes until you choose “Save”, and each changed field shows “Was” with the old value, plus “Undo”. To edit many books at once, select them with ⌘-click or Shift-click and choose “Edit details…” in the selection bar.

In the sheet for one book, “Fetch details” asks Open Library and Google Books for the description, genres, page count, missing identifiers and cover. Each fetched field names its source, and the fetch never adds tags.

## Sorting and finding

Books show as a grid of covers or as a list with status, progress, rating, last read date and date added. You can sort by date added, rating, last read, percent read or title; with “Last read”, the books you’re reading come first.

{{<plate screen="library-list" alt="The library in the list view: Middlemarch, Tomorrow and Tomorrow and Tomorrow, and a Tamil title are reading, with their progress; other books follow with the date added" caption="The list view, sorted by last read" />}}

The Filter menu narrows by shelf, author, series, language and format, and search matches titles, authors and series as you type.

## Sending books to a Kobo

Plug the Kobo in over USB and choose “Send to device” on the book page. The EPUB goes across as a KEPUB, because “Convert EPUB to KEPUB when sending” in Settings › E-readers is on by default. Reading data comes back through the Sync screen, and if calibre used to manage that Kobo, [run Device → Readwyn first](/blog/leave-calibre-keep-kobo-reading-history/) so the progress on the Kobo isn’t moved back.
