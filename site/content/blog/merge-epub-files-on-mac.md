+++
title = "How to merge EPUB files into one book on a Mac"
description = "Select the books in Readwyn, open “…” in the selection bar and choose “Merge into one book…”. You get one EPUB 3 with a contents entry for each book."
date = 2126-01-01
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "organizing"]
topic = "formats"
order = 24
share = "mac-library"
share_alt = "The Readwyn library in the grid view, with covers and the Kobo card in the sidebar"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2126-01-01T00:00:00Z"
+++

In Readwyn, select the books in the library (⌘-click each one, or Shift-click a run of them), click “…” in the selection bar that appears at the foot of the library, and choose “Merge into one book…”. A sheet opens where you put the books in order and give the new book its title, authors, series and cover. The button at the bottom counts the books (“Merge 3 books”), and when you click it the library gains one new book whose EPUB 3 holds all of them, with a contents entry for each. Until that click nothing changes: “Cancel” or Escape closes the sheet and leaves the library as it was.

## Which books can be merged

You need at least two, and each one needs an EPUB to read from. That can be an EPUB you added, or the EPUB 3 that Readwyn made when it converted a MOBI or another older format (see [converting MOBI to EPUB on a Mac](/blog/open-mobi-file-on-mac/#converting-a-mobi-to-epub)). If one of the selected books has no EPUB, or is a comic, the menu item stays greyed out with the line “Each book needs an EPUB” under it.

A book with DRM won't merge either. The merge stops with an error: Readwyn treats any encryption in the file other than font obfuscation as DRM. If you're not sure about a file, [checking an EPUB for DRM](/blog/tell-if-epub-has-drm/) takes a minute.

Selecting several books is the same selection that [editing the details of many books](/blog/edit-metadata-of-many-books/) uses, so ⌘A works too: it selects every book that the current filters and search show.

## The merge sheet

“Books, in order” lists the books in the order the library shows them. Each row has “Move up” and “Move down” buttons, and that order becomes the reading order of the new book.

The title fills itself in. If every book belongs to the same series, Readwyn uses the series name followed by the lowest and the highest number, so the first three Expanse novels give The Expanse 1 to 3 (the app writes the range with a dash). If the lowest and highest number are the same, the title carries one number. Otherwise it joins the titles: “A & B” for two books, “A, B & C” for three. Reorder the books and the default title follows, until you type one of your own.

The authors start as every author of every book, in order, each named once. The series field starts empty; fill it in if the omnibus itself belongs to a series, and if you leave “Number in series” blank it gets number 1.

The cover starts as the cover of whichever book is first in the list, and it follows the first book when you reorder, until you pick one yourself. “Change cover” offers the cover of each book and “No cover”.

Two switches sit under the fields:

- “Start each book with its cover” (on by default) puts a page with that book's cover before each book's text. A book that has no cover gets no such page.
- “Remove the merged books” (off by default) takes the separate books out of the library in the same step. The line under it spells out the result: “Off: the 3 books stay, with their highlights, progress, and reads.”

The foot of the sheet says “The new book gets one EPUB with a contents entry for each book.” and adds the total length in pages once it knows each book's page count.

## What the new EPUB looks like inside

An EPUB is a ZIP archive of web pages, style sheets and images tied together by a package document ([EPUB 3.3, section 1.2](https://www.w3.org/TR/epub-33/#sec-intro-spec-org)). Two books can easily both contain a `chapter1.xhtml` or a `style.css`, so Readwyn gives each book a folder of its own, `book-1/`, `book-2/` and so on, with that book's files under it at their old paths. No path collides, every relative link still works, and each book keeps its own stylesheet, so one book's fonts and margins don't spill into the next.

An image or font with the same bytes in two books is stored once, at the place of the first book that has it, and the later books' links point there. The package document is `content.opf` at the root of the archive. The pages themselves keep their bytes: Readwyn rewrites only a start tag whose link has to point somewhere new.

The table of contents has one entry per book, labelled with the title that book has in your library, and that book's own chapters sit underneath it. Click the entry and you land on the book's cover page, or on its first page of text if there's no cover page. The older NCX contents file is written too, with the same entries.

The cover pages are files called `cover-1.xhtml`, `cover-2.xhtml` and so on, each holding only the image. If a book already opens on a page that is just its cover, it keeps that page and doesn't get a second one. If you switch the option off, Readwyn removes such a page from the start of each book instead.

Two more changes are easy to miss. The merged book gets a fresh identifier, a random UUID, so merging the same books twice gives two different files. And any obfuscated fonts are made plain. The EPUB specification says the obfuscation key [is derived from the book's unique identifier](https://www.w3.org/TR/epub-33/#obfus-keygen), so a font scrambled for the old identifier would come out as garbage under the new one.

The merged book has no page list from the publisher. Its page count comes from its word count, as it does for any book without one.

## What stays with the original books

Highlights, notes, reading progress, past reads, status, shelves and rating belong to the books you merged, and they stay there. The new book starts with none of them, and its book screen doesn't record which books it was made from. If you turn on “Remove the merged books”, the old books and everything attached to them go in the same step. Leave it off if you want to keep them.

When the merge finishes, the app says so: “Merged 3 books into” and the title you gave it.

## Checked against EPUBCheck

The merged and split EPUBs of Readwyn's test corpus go through [EPUBCheck](/blog/check-epub-with-epubcheck/) 5.4.0, which reports no error that the source books didn't already have. Only one source book in that corpus has errors of its own, and a merge can't repair what was broken in the original. A merge of two books, cut apart again at the two book entries, also gives back two books whose text equals the text of the originals.

That last point matters if you change your mind, though only the text comes back. A merged book can be cut up again with “Split into books…” in the “…” menu of its book screen, where each contents entry has a checkbox and a checked entry starts a new book ([splitting an EPUB into several books](/blog/split-epub-into-multiple-books/)). Each book that comes out has the merged book's authors and no cover, and it starts with no highlights or progress, so leave “Remove the merged books” off until you're sure.
