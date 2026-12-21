+++
title = "Look back on your year in books"
description = "From 1 December to 7 January, Readwyn's library offers a card-by-card story of your reading year, ending in a summary you can save as a PNG."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["reading-stats", "reading"]
topic = "stats"
order = 91
share = "mac-stats-year"
share_alt = "Reading stats in Readwyn for the year 2026, with 249 h read and 38 books finished"
reviewed = 2026-11-01
review_rounds = 5
+++

From 1 December to 7 January, the library shows a card called “Your 2026 in books” with a “See your year” button. It opens a short story of your reading year, one card at a time, from the hours you read to a summary you can save as an image. At any time of year, the “Year in review” section at the bottom of Stats lists each past year with a finished book or some time read, such as “2025 in books”, and opens its story. In December the current year joins the list.

## When the card appears

The dates go by your Mac's clock. In December the card covers the year that's still going; from 1 to 7 January it covers the year that has just ended. Its line gives the gist, for example “214 hours, 38 books, and your top author. A short story of your year.”

Opening the story or dismissing the card (the close button's tooltip says “Not now”) puts it away until next season. The card is tied to this Mac, even when the app is showing another Mac's libraries.

## The cards

The story fills the window, with “Your 2026 in books” at the top, one card in the middle, and “← → or Space to move · Esc to close” underneath. A bar of segments shows how many cards there are. The cards alternate between your accent colour and a plain panel, though the summary is always plain. In order:

1. **Totals.** Hours read, books finished, and their pages, with three covers.
2. **First and last.** The first and the last book you finished that year.
3. **Top author.** By time read, or by books finished if there's no time, with up to three covers.
4. **Top genre.** Its share of your reading time, with your top four genres as bars.
5. **Longest book.** The finished book with the most pages.
6. **Fastest finish.** The fewest days from starting a book to finishing it, counting both days.
7. **Highest rated.** Your highest rating of the year, and any other reads that got the same.
8. **Most highlighted.** The book you highlighted most that year, with one of the highlights.
9. **Longest streak.** Your longest run of days with at least 5 minutes read, drawn as dots.
10. **When you read.** Your busiest month and the hour you read most.
11. **My Words.** How many words you saved, with the first of the year and the book it came from.
12. **Summary.** The year's figures and five covers.

A card with nothing to show is skipped. A year with only one finished book has no First and last card, and a year without highlights has no Most highlighted.

The arrow keys, Space, a click on the card, and the turn buttons move through the story. Escape closes it.

## Saving the summary

The last card has “Save as image…”, which opens the macOS save panel with the name `Readwyn 2026 in books.png`, in Pictures. Readwyn paints the summary card at twice its size, 840 × 1280 pixels, as a PNG with transparent corners. That image is the only part of year in review that leaves your Mac, and only when you save it.

## Where the numbers come from

The story takes its figures from the Year range of Stats, so the Totals card counts the same hours, books, and pages as Stats does for the same libraries. The card rounds the hours down, so it can show one hour fewer than Stats.

{{<plate screen="stats-year" alt="Reading stats for 2026: 249 h read, a bar for each month, 38 books finished, 12,904 pages read, a streak of 7 days, a speed of 287 words per minute, and the covers of the books finished" caption="The Year range of Stats, which the story draws on" />}}

Which libraries count depends on where you open the story. The card in the library always takes in all your libraries together. From Stats, the story follows the [scope that Stats is set to](/blog/reading-stats-across-libraries/): the current library or “All libraries”.

Books finished include reads that came in with a calibre library or from Goodreads, so they can go back further than your time with Readwyn. The hours only count time from Readwyn's own reader.
