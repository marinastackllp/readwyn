+++
title = "Track your book series and find the gaps in them"
description = "Turn on Group series in the Sort menu and each series becomes one tile with a page that marks the numbers you don't have. Library health lists the gaps between books."
date = 2026-11-24
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["organizing", "metadata"]
topic = "library"
order = 83
share = "mac-library"
share_alt = "The Readwyn library in the grid view, with covers and the Kobo card in the sidebar"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-24T13:00:00Z"
+++

Open the Sort menu above your books (its button reads “Sort:” and the current order, for example “Sort: Date added”) and turn on “Group series”. Each series with two or more books becomes one tile, a stack of its first three covers, with a line such as “5 of 6 · 2 read”: five books of the series show (on the “All” tab with no filter or search, that's every one you have), the series runs to six, and you've finished two of those five. Click the tile and the page of the series lists every number in order, with an empty place marked “Not in this library” wherever a number is missing. For every gap between two books you own, in every series at once, open “Library health” in the sidebar and choose the check “Gap in a series”. Library health doesn't report a missing first book, since nothing comes before it. The page of its series shows the empty place.

Readwyn works all of this out from the series name and the number in each book's details, so a series is only as complete as those two fields.

## The page of a series

Take Anthony Trollope's [Chronicles of Barsetshire](https://en.wikipedia.org/wiki/Chronicles_of_Barsetshire), six novels from *The Warden* (1855) to *The Last Chronicle of Barset* (1867). Say your library has books 1, 2, 3, 5 and 6, and you've read the first two. The page shows a line like “Anthony Trollope · 5 of 6 books here · 2 read”, then the books in order with a mark on each finished one, and an empty place at number 4, where *Framley Parsonage* would go.

The button at the top opens the right book in the reader. While you're partway through one, it reads “Continue Doctor Thorne”. Before you've started, it's “Start The Warden”. If you've finished some and are reading none, it starts the first book after the last one you finished, skipping any you gave up. When nothing is left, it offers “Read The Warden again”.

The page always shows the whole series as your library has it, even when a filter has narrowed the tile. The back button returns you to the library at the same scroll position.

## How Readwyn counts a series

The “6” in “5 of 6” isn't the length of the series as the publisher sees it. It's the books you have plus every missing whole number from 1 up to your highest number. If you own books 1, 2 and 4, the series counts as four books long, with one gap at 3. A missing last book leaves no trace, because nothing comes after it, so check a [reading-order list](/blog/find-the-reading-order-of-a-series/) when you suspect the series goes on.

A few numbers are treated differently:

- A book numbered 1.5 gets a place of its own between 1 and 2. It isn't a gap, and it doesn't fill one: if you lack book 1, book 1 still shows as missing.
- A prequel numbered 0, or anything under 1, comes first and leaves no empty place.
- A run of more than three missing numbers shows as one place, such as “Books 4 to 9”. Shorter runs get a place for each number while the page has room for them.
- If the lowest number is above 4, Readwyn assumes the numbers don't count from 1 (a series numbered by year, say) and shows no empty places before it. The tile then gives no size and reads “2 books · 1 read”. A number above 9,999 also leaves the series without a size.

## Every gap in the library

The page answers for one series. “Library health” checks them all. Its Checks section has a Series group of four checks:

| Check | What it finds |
|---|---|
| Gap in a series | A missing whole number with books on both sides. The finding sits on the book after the gap and reads like “The Expanse: no book 3”. |
| Same number twice | Two books with one number, unless they're already a duplicate group. |
| Order against dates | A book that came out in an earlier year than a book with a lower number. |
| Series in the title | A book with no series whose title ends in something like “(Book 3)” or “, Book 3”. |

A gap has no fix button, since the fix is getting the book. If you know the gap is real (the publisher skipped a number, or you never intend to read it), “Ignore for this book” takes the finding off the list on every Mac that shares the library. “Series in the title” has “Move to series…”, which takes “Leviathan Wakes (The Expanse, Book 1)” apart into the title “Leviathan Wakes”, the series “The Expanse”, and number 1, and shows you the change before it saves. On a Mac that connects to a library with read access only, the panel shows the findings without these buttons.

## Fixing the numbers

Some gaps aren't gaps at all, only a wrong number, such as one taken from another edition. Open the book and press ⌘E, and Edit details has the series and its number side by side. To number a whole series, sort the library the way you want the numbers to run, select the books of the series, and use “Number in order” from 1 in the sheet for [many books at once](/blog/edit-metadata-of-many-books/).

To see just one series in the ordinary grid, pick it under Series in the [Filter menu](/blog/filter-library-by-language-series-author-format/).
