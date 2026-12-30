+++
title = "Track rereads: a history of every time you read a book"
description = "Readwyn keeps a reading history for each book: every read with its dates, its outcome, and its own rating, so a reread does not overwrite the first time you read it."
date = 2026-10-31
updated = 2026-12-30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["reading-stats", "reading"]
topic = "library"
order = 76
share = "mac-book"
share_alt = "The book screen of Middlemarch with its reading history: reading now, and a finished read with four stars"
reviewed = 2026-11-01
review_rounds = 5
+++

Every time you start a book again, Readwyn opens a new read instead of overwriting the old one. Each read keeps its own dates, how it ended (finished or not) and, if you finished it, the rating you gave it then. You'll find the whole history on the Overview tab of the book screen, newest read first.

## Where to see it

Open a book and look under “Reading history”, below the description and the shelves. Each line is one read:

- “Reading now” and the day you started: “Since 2 Oct 2026”
- “Finished”, with both dates (“12 Mar – 30 May 2019”) and that read's rating
- “Did not finish”, with its dates

Another Mac paired with Read or Admin access sees the same history, because the reads belong to the library. A Guest Mac doesn't see it.

{{<plate screen="book" alt="The book screen of Middlemarch. Under Reading history: Reading now, since 2 Oct 2026, and Finished, 12 Mar to 30 May 2019, with four stars" caption="A reread of Middlemarch, with the first read and its rating below it" />}}

## Starting a reread

Reads follow the book's status, so there's nothing separate to log. Click the status button on the book screen and choose “Reading”: if the book was finished, that starts its next read and leaves the earlier ones alone. Choosing “Read” ends it as finished. If the book isn't finished yet, the menu shows the date under “Read”: “Finished today, 17 Oct”. “Did not finish” ends the read as abandoned, and an abandoned read gets no rating.

## One rating for each read

Each finished read keeps the rating the book had when you finished it. Which read a later rating goes to depends on when it arrives:

- While the book stays finished, changing its rating changes the rating of the last read too, so you can finish a book today and rate it tomorrow.
- Once you start a reread, changing the stars leaves your earlier reads alone. The reread takes whatever rating the book has when you finish it.
- If a Goodreads or Kobo sync brings a finish and a rating at the same time, the rating goes to the read it finishes, and your earlier reads keep theirs.

Setting the rating itself (in quarter stars) is covered in [Ratings and reviews with a spoiler flag](/blog/ratings-and-reviews-with-spoiler-flag/).

## Reads from before Readwyn

A book imported from calibre comes with one read at most. The importer builds it from the book's Goodreads shelf and its Kobo last-read date, if your calibre library has those columns. A finished book arrives with one finished read, dated if there was a last-read date, and with the book's rating. A Goodreads sync adds finished reads with their dates too, so the history can go back years.

## Rereads in your stats

Stats count reads, not books. Finish a book twice in a year and **Books finished** counts it twice. **Average rating** is the mean over your rated finished reads, so a reread you liked less pulls it down without changing the rating of the first read. In [your year in books](/blog/year-in-books/), the fastest finish is measured from the start and finish dates of each read, and the highest rated book comes from the ratings of the reads.
