+++
title = "Ratings and reviews with a spoiler flag"
description = "Rate a book in quarter stars, write a review that saves as you type, and flag its spoilers before Readwyn sends it to Goodreads."
date = 2026-10-31
updated = 2026-12-30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["reading", "sync", "kobo"]
topic = "library"
order = 81
share = "mac-library-list"
share_alt = "The library in the list view, with the status, progress, and rating of each book"
reviewed = 2026-11-01
review_rounds = 5
+++

Both the rating and the review of a book live on the Review tab of its book screen. Stars go in quarters, the review saves itself as you type, and a “Contains spoilers” checkbox flags it. The rating is stored with the read you finished, so a second read gets one of its own; [Track rereads](/blog/track-rereads/) explains how.

## Rating a book

On the book screen, your rating sits at the right of the panel with your progress, above the words “your rating”. Click it to open the Review tab, where a click at the right edge of a star sets the full star, and a click further left sets a quarter, a half or three quarters of it. With the focus on the stars, each press of an arrow key changes the rating by a quarter star. “Clear rating” takes the rating away again.

The text beside the stars spells it out: “3½ of 5”, or “Not rated” before you've chosen.

## Writing a review

Type straight into the Review tab. About a second after you stop, Readwyn saves the text, and only if it actually changed. The tab says “Saved as you type” and keeps a word count.

If the review gives the plot away, click “Contains spoilers”. The flag travels with the review when it goes to Goodreads.

## Where ratings show up

{{<plate screen="library-list" alt="The library in the list view: a row for each book with its cover, title, author, status, progress, rating, last read date, and date added" caption="The Rating column of the list view" />}}

The list view has a Rating column, and “Sort” can order the library by rating. The Stats screen shows your average rating, and year in review picks out your highest rated book of the year.

## Bringing ratings in, and sending them out

The [calibre import](/blog/what-the-calibre-import-keeps/) keeps the ratings and reviews you had there.

A Goodreads sync carries the rating and the review, spoiler flag included. The Review tab says when yours goes next (“Goes to Goodreads with the next Readwyn ⇄ Goodreads sync.”) and when the Goodreads copy last changed: “The Goodreads review was last updated 30 May 2019.”

A Kobo sync copies the rating from whichever side you sync from. The Kobo has whole stars only, so a part of a star rounds up.

## Removing a book

“Remove from library…” takes the review with it. The alert warns you first: “Its files, 14 highlights and your review go too.”
