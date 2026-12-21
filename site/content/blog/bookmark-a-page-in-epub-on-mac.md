+++
title = "How to bookmark a page in an EPUB on a Mac"
description = "In the Readwyn reader, press ⌘D or click the bookmark button at the right end of the top bar. The Bookmarks tab of Contents lists every bookmark of the book."
date = 2026-11-24
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "reading", "reader-settings"]
topic = "reading"
order = 51
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-24T13:00:00Z"
+++

Press ⌘D while the page is open in the Readwyn reader, or click the bookmark button, the last control at the right end of the top bar. A ribbon in your accent colour appears at the top of the page, and the button fills in. Press ⌘D again, or click the filled button, and the bookmark goes. The tooltip tells you which of the two will happen: “Add bookmark · ⌘D” or “Remove bookmark · ⌘D”. On Linux the key is Ctrl+D.

## Which page gets the bookmark

With two pages side by side, the bookmark goes on the left page, the page whose number the footer shows. In the Scroll view, where the book is one long column, it marks the first line of text under the top bar, and the ribbon stands beside that line and moves with it.

Readwyn doesn't store a page number. It stores a place in the text: the chapter and how far into the chapter's text you are. So a bookmark stays on the same words when you change the font, the size, the spacing, the margins or the window, or switch between Pages and Scroll. If a new layout moves a bookmarked passage onto the right page of a spread, the ribbon shows there. And if one page ends up holding two bookmarks, a click on the filled button removes both, so the button is never left filled after a click.

## Finding your bookmarks again

Open “Contents” in the top bar. The panel has two tabs, Contents and Bookmarks, and the second one carries a count once the book has a bookmark. While the book stays open, the panel opens at the tab you used last.

Each row gives:

- the chapter path, or the book title for a place before the first chapter,
- the page, such as “p. 47”, in the layout you're reading now,
- the first two lines of text at the place,
- the date you set it: “Today”, “Yesterday”, “2 Oct”, or “2 Dec 2025” for another year.

The rows are in reading order, not the order you made them. The row of the page on screen says “this page”. Click a row to go there; the panel closes. Hold the pointer over a row and a × appears at its lower right, which removes the bookmark straight away, without asking. A book with none says “No bookmarks yet” and “Press ⌘D to mark this page.” (“this place” in the Scroll view).

Comics in Readwyn have bookmarks too, with the same ⌘D and the same ribbon. Their list opens from a “Bookmarks” button and shows a small picture of each marked page.

## Where they're kept

A bookmark belongs to the book in your library, not to the file. If you read from another Mac that's paired with your library at the [Read level](/blog/read-guest-admin-access-levels/) or higher, you can set and remove bookmarks there too, and a change made while the first Mac is out of reach waits until it's back ([one library, two Macs](/blog/library-on-desktop-mac-read-on-laptop/)). If you [merge two copies of a book](/blog/find-and-merge-duplicate-books/), the bookmarks of the copy that goes move to the one you keep. A bookmark whose chapter the kept file doesn't have still shows in the list, last, with no page; you can remove it.

Remove a book from the library and its bookmarks go with it.

Bookmarks you make on a Kobo stay on the Kobo: Readwyn's Kobo sync takes highlights and notes from the device, not its dog-ears, so a page you marked there doesn't become a bookmark in the library ([Kobo highlights on a Mac](/blog/export-kobo-highlights-on-mac/)).

## When the button is off

[Private reading](/blog/read-a-book-privately/) saves nothing, bookmarks included. The button is dimmed, its tooltip reads “No bookmarks in private reading”, and ⌘D does nothing. Bookmarks you made before still show, with their ribbons, and you can jump to them, but their rows have no × because removing one would be a change.

An EPUB you double-click in Finder that isn't in any library yet opens too, but nothing about it is saved until you add it: the button is dimmed, its tooltip reads “Add the book to a library to keep a bookmark”, and ⌘D does nothing.

## In Apple Books

If the EPUB is in Apple's Books app instead, Apple's [guide to reading books on a Mac](https://support.apple.com/guide/books/read-books-ibks5f526382/mac) says to move the pointer to the top of the page and click the Bookmark button; it's solid on a page that already has one, and a second click removes it. A Show Bookmarks button lists them all. The guide gives no keyboard shortcut. Apple's [iCloud page for Books](https://support.apple.com/guide/books/icloud-read-listen-devices-ibks86dab303/mac) puts the sync of bookmarks to your other Apple devices under Books > Settings > General, “Collections, bookmarks, and highlights”.
