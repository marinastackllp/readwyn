+++
title = "Find the books on your Kobo that are not in your library"
description = "Readwyn’s Sync screen lists the books on your Kobo that aren’t in your library, with format, size and how far you read. Import them, or leave them alone."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "organizing"]
topic = "kobo"
order = 35
share = "mac-sync"
share_alt = "The Sync screen of a Kobo, with the line 3 books on Kobo Clara 2E are not in this library"
reviewed = 2026-11-01
review_rounds = 5
+++

They’re on the Sync screen. Connect the Kobo, open “Sync”, and below the two direction cards a single line counts the Kobo books that your library doesn’t have, for example “3 books on Kobo Clara 2E are not in this library”. Click “Show” and you get the list: each book with its author, its format, its size, and how far you’ve read it on the Kobo.

{{<plate screen="sync" alt="The Sync screen of a Kobo Clara 2E. Under the direction cards, the line 3 books on Kobo Clara 2E are not in this library, with Show" caption="The books on the Kobo that the library does not have" />}}

Under the count, a second line adds: “A sync skips them. Import them to read them here and to sync them.” The button “Import…” beside it copies the books that you tick into the open library and leaves the Kobo as it is ([bring the books on your e-reader into Readwyn](/help/bring-the-books-on-your-e-reader-into-readwyn/)). Books with copy protection can’t come in, and the list says which ones those are.

A book you’ve opened on the Kobo shows something like “KEPUB · 1.1 MB · 62% read on the device”. One you never opened says “EPUB · 2.0 MB · not opened”. That makes the list a quick way to find books that reached the Kobo some other way and never came into Readwyn.

## How a book counts as matched

Readwyn matches each book on the Kobo to the library. A book that Readwyn sent itself is easy, because the library recorded where it put it. A book that calibre sent is listed in `metadata.calibre`, the file calibre keeps on the Kobo, and Readwyn’s calibre import keeps each book’s calibre identity, so those match too. Any other book, including one whose calibre file is missing or damaged, is matched by its title, and by its first author too when several books in the library share that title. A book that none of these match is counted in that line.

## What a sync does with them

Nothing, until you import them. A sync covers only books that are on the Kobo and in the library. Highlights, notes and reading progress from the others don’t come into the library, and if one of them has reading data or highlights, the review lists it under “Left out” with the reason “Not in this library.” Words you saved in such a book stay on the Kobo, and they appear under “Left out” too.

A sync never deletes these books or their highlights from the Kobo, even with the merge option off.

The reverse case shows up in the review too: a book the library recorded on the Kobo that isn’t there any more, with “Not on the device. Send it from its book page first.” To put it back, [send it to the Kobo again](/blog/send-books-to-kobo-from-mac/).

The count covers only the library in the window. With [several libraries](/blog/more-than-one-ebook-library/), switch at the top of the sidebar to check another.
