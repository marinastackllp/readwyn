+++
title = "Keep comics and ebooks in one library"
description = "Readwyn keeps comics, manga, and graphic novels in the same library as your ebooks: how to add them, filter by kind, send them to a Kobo, and read them on another Mac."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["comics", "organizing"]
topic = "comics"
order = 56
share = "mac-comic-book"
share_alt = "The book screen of a comic in the Home library of Readwyn"
reviewed = 2026-11-01
review_rounds = 5
+++

Comics, manga, and graphic novels go into the same Readwyn library as your ebooks, and the Filter menu splits them apart when you want only one kind. A CBZ, CB7, or CBT shows up among your books with its cover, and “Read” opens it in the page reader instead of the ebook reader.

## Adding comics next to your books

Comics go in the same way ebooks do, calibre import included, and Readwyn tells the formats apart by what's inside each file. An ebook in an older format then gets an EPUB 3 copy, but a comic is never converted: its archive stays the only file it has.

If an archive has a [`ComicInfo.xml`](/blog/comicinfo-xml/), the title, authors, series, and cover come from it.

{{<plate screen="comic-book" alt="The book screen of a comic in the Home library of 412 books: the cover, the title, the authors, 10 pages, CBZ, Continue reading, the progress, the time read, and the time left" caption="A comic in the same library as the ebooks" />}}

## The book screen

A comic gets the same book screen as an ebook, with its status, shelves, rating, review, and reading history. A few things differ:

- The page count is exact, from the archive (“10 pages”, “p. 5 of 10”), where an ebook shows an estimate from its word count, such as “~p. 196 of 880”.
- The Details tab says which way the pages turn, [left to right or right to left](/blog/read-manga-right-to-left-on-mac/), where an ebook's gives its word count.
- There's no Highlights tab.

## Filter by kind

When a library holds both, the Filter menu gets a “Format” section with “Comics” and “Ebooks”, each with its count. A library with only one kind of book doesn't show the section.

## Progress and stats

Progress, status, time read, and reading history work exactly as they do for an ebook, and the time you spend on a comic [counts in Stats](/blog/reading-stats-for-comics/). Comics have a reading speed of their own, in pages per minute, so they don't move your words-per-minute figure.

## Other devices

“Send to device” puts every comic on a Kobo as a CBZ. A CB7 or CBT goes as its [reading copy](/blog/open-cb7-and-cbt-comics/), a new container around the same page images.

When another Mac opens this Mac's libraries through Readwyn server, its page reader opens the comics too. They aren't available offline there, though, because the offline copy of a book is an EPUB.

A phone or tablet gets them through a reader app such as [Panels](/blog/read-comics-in-panels/) or [Chunky](/blog/read-comics-in-chunky/). With Readwyn server on and “Share with reader apps (OPDS)” switched on in Settings › Other devices › Reader apps, the catalogue offers each comic as its original archive, with the media type of its format, for download over your home network.
