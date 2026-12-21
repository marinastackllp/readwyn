+++
title = "Filter your library by language, series, author, or format"
description = "How Readwyn's Filter menu narrows a library by shelf, genre, tag, author, series, language, or comics versus ebooks, and how the filters combine with search."
date = 2026-10-31
authors = ["Siddharth Venu"]
updated = 2026-11-10
draft = false

[extra]
tags = ["organizing", "languages"]
topic = "library"
order = 77
share = "mac-library-filter"
share_alt = "The Filter menu of the library, with shelves, authors, and languages"
reviewed = 2026-11-01
review_rounds = 5
+++

The “Filter” menu above your books narrows the library by shelf, genre, tag, author, series, language, or format (“Comics” or “Ebooks”), and it has a switch for the books on your connected Kobo. Each filter you turn on shows up as a chip above the books (the Kobo switch is the exception), and the badge on “Filter” says how many are on. The line before the chips counts what's left: “Showing 4 of 412 books”.

{{<plate screen="library-filter" alt="The library with the Filter menu open: the shelf Victorian and the author George Eliot are ticked, the languages English, Tamil, French, and German are listed with their counts, and the switch Only books on Kobo Clara 2E is off" caption="Two filters on: a shelf and an author" />}}

## What's in the menu

- **Shelf.** Two shelves with their counts (more, if you've ticked more). A link such as “Show all 9 shelves” opens the rest.
- **Genre.** Up to six chips, each with its count: the genres with the most books first and “Other” last. A link such as “All 14” shows the rest. One genre is on at a time.
- **Tag.** The tags of your books, as Edit details shows them: three rows with their counts, and “Find a tag” for the others, which shows up to eight matches. Tick more than one and you see the books with any of them.
- **Author.** The three authors with the most books, each with its count. Type a name into “Find an author” and up to eight matches appear.
- **Series.** A drop-down of your series. Unlike the shelf, tag, and author lists, it takes one series at a time; “Any series” clears it.
- **Language.** Each language is named in itself: “English”, “தமிழ்”, “Français”, “Deutsch”. The chips use the same names.
- **Format.** “Comics” and “Ebooks” with their counts, shown only when the library has [both kinds](/blog/comics-and-ebooks-in-one-library/).
- **The connected device.** “Only books on Kobo Clara 2E”, with how many of your books are on it.

“Clear all” turns everything off at once.

## How filters combine

Tick two shelves and you see books on either shelf. Add an author as well and only that author's books on those shelves remain. Each choice shows as its own chip, such as “Shelf: Victorian” or “Author: George Eliot”.

The status tabs follow along. With “Author: George Eliot” on, “All 4” and “Read 1” count only her books. The numbers inside the Filter menu don't change, though: they always count the whole library.

## Search and sort

Search looks at titles, authors and series, and ignores case. As you type, a list drops down with the matching books first, then matching authors and series with their books. Press Return on an author or a series in the results and it becomes a filter chip; the search box clears.

“Sort” then orders whatever is showing by date added, rating, last read, percent read, or title. Sort by “Last read” with the latest first and the books you're in the middle of come to the top.

## Genre, from the menu or from Stats

Every book has one primary genre, and that's the genre the menu filters by. The chips use the names of Readwyn's own list of genres, such as “Literary fiction”. If every book in the library is “Other”, the menu leaves the Genre section out.

The Stats screen sets the same filter. Click a genre among the top genres there and the library opens with just that filter, shown as a chip such as “Genre: Literary fiction”. Authors and series work the same way from Stats.

## Speed with 10,000 books

Even with 10,000 books, turning the shelf, author, series or language filter on or off took 15 to 67 ms to show the result, measured in a virtual Mac on a [test library of that size](/blog/large-ebook-library-on-mac/). Searches, sorts and status tabs took up to 71 ms. Each figure is the slowest of three runs, against a target of 100 ms.
