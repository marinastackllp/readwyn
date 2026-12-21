+++
title = "Browse your comics in Chunky from your home library"
description = "Browse your Readwyn comics in Chunky over OPDS: each series in issue order, shelves of comics only, and the books you’re reading now."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["opds", "reader-apps", "comics", "phones"]
topic = "opds"
order = 63
share = "mac-comic-book"
share_alt = "The book screen of the comic The Lantern Keeper, with its pages, shelves, and reading history"
reviewed = 2026-11-01
review_rounds = 5
+++

What Chunky shows of your comics comes from the details you keep in Readwyn, because it reads them through Readwyn’s OPDS catalogue. Get the series and numbers right and every series lists its issues in order. Shelves do the rest: Chunky sees each one as a list of its own.

To connect it, switch on the catalogue under “Reader apps” in Settings › Other devices, add a reader app called “Chunky”, and type the address, user name, and password from the next sheet into Chunky. Each comic then downloads as the CBZ, CB7, or CBT archive you added. The Mac side is the same for every app, and [the KOReader walkthrough](/blog/opds-catalogue-for-koreader/) shows it screen by screen. KOReader is also the app Readwyn tested with; Chunky hasn’t been tried.

## Series in issue order

By series lists your series by name. Open one and its issues come by number, not by title, so issue 2 sits before issue 10.

Readwyn reads the series and number from `ComicInfo.xml` when you add a comic, if the archive has one:

- `Series` and `Number` give the series and the issue number. A `Number` that isn’t a number becomes 1.
- `Title` gives the title. Without one, Readwyn uses the series and number, such as “The Lantern Keeper #1”, or the series alone. With neither, it falls back to the file name.

If a comic has no `ComicInfo.xml`, or the number is wrong, fix it yourself: “Edit details” on the book screen has fields for the series and its number.

{{<plate screen="comic-book" alt="The book screen of the comic The Lantern Keeper by Mira Okafor and Tomas Lindqvist: 2024, 10 pages, English, CBZ of 1.2 MB, with Continue reading, 40% read, page 5 of 10, the shelves Favourites and Book club, and the reading history" caption="A comic in the library, with its shelves" />}}

## Shelves of nothing but comics

Recently added and All books mix comics and ebooks, because your Readwyn library keeps them together. Shelves are where you separate them. By shelf lists every shelf, and each one opens as a list of its own, sorted by title. Put your comics on a shelf called “Comics”, or make one shelf per publisher, and Chunky gets lists with nothing else in them.

## What you’re reading now

Each reader app has a “Currently reading” checkbox, off by default. Tick it next to Chunky in the list of reader apps and Chunky gets a Currently reading list: everything with the status Reading, most recently read first. Your progress stays behind on the Mac, and so do your ratings and reviews.

The list follows the status, not the kind of book, so an ebook you’re halfway through shows up there next to your comics.
