+++
title = "Fix gaps and mistakes in a series · Readwyn Help"
description = "Find the series with a missing book, two books with one number, numbers against the published dates, and series information in a title, and correct them."
weight = 70
[extra]
heading = "Fix gaps and mistakes in a series"
area = "health"
+++

The checks under "Series" find series whose numbers do not add up, and titles that hold the series. Open them after an import, or when the books of a series show in the wrong order.

1. In the sidebar, click "Clean up", then "Checks", and click a check under "Series".
2. "Gap in a series" lists the book after the gap and names the missing numbers, for example "The Expanse: no book 3". It has no fix: if you do not have that book, click "Ignore for this book".
3. "Same number twice" names the other book with the number, for example "Book 4 of Discworld, as “Mort”". Click "Edit details" and correct "Number in series".
4. "Series order" names the books, for example "Book 4 came out in 2010, before book 2 (2012)". Click "Edit details" and correct the number or the published date.
5. "Series in the title" finds a title such as "Leviathan Wakes (The Expanse, Book 1)". Click "Move to series…" in the row of the book, check the two changes, the title and the series, and click "Save 2 changes".

## What "Move to series…" does

It takes the series out of the title and puts it in the series of the book: "Leviathan Wakes (The Expanse, Book 1)" becomes the title "Leviathan Wakes" in the series "The Expanse", book 1.

If the title does not name the series, for example "Caliban's War (Book 2)", the sheet has nothing to change. Type the series in "Edit details" on the page of the book.

## If the buttons are missing

On the libraries of another computer, "Ignore for this book", "Edit details", and "Move to series…" need the level Admin. With the level Read, each finding shows without these buttons.

## What the checks leave out

- "Gap in a series" counts only the whole numbers of a series: a book 2.5 does not count.
- Two books with the same number that look like the same book show under "Duplicates", not under "Same number twice".
- "Series order" compares the years of the published dates only.
- "Series in the title" looks only at the books that have no series.
