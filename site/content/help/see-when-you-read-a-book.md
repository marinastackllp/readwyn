+++
title = "See when you read a book, and record a reread · Readwyn Help"
description = "Find the dates of each read of a book in its reading history, and record a reread so that your earlier reads stay."
weight = 50
[extra]
heading = "See when you read a book, and record a reread"
area = "book-page"
+++

Readwyn keeps a history of reads for each book: when you started, when you finished, and your rating of that read. Use it to see when you read a book, and to record a book that you read again.

1. Open the page of the book. The tab "Overview" shows "Reading history" under the shelves, with the latest read first.
2. To start a reread of a finished book, click "Status: Read" and choose "Reading". A new line "Reading now" starts with the date of today.
3. When you finish the book again, click the status button and choose "Read". The line changes to "Finished" with the dates of the start and the end of this read.
4. Give the new read its rating on the tab "Review". See [Rate and review a book](@/help/rate-and-review-a-book.md).

On a book at 100 %, "Reading" says "Starts a new read · progress to 0%": the progress of the book goes to 0 %, and the reader opens the book at its start. A status that comes from a sync with your e-reader or a reading service keeps the progress.

## Where the dates come from

- A status that you set in Readwyn: "Reading" starts a read, and "Read" or "Did not finish" ends it. The date is the day on which you set the status.
- A rating that you give to a book without a status: the book gets the status "Read". If it has no finished read, it gets one without a date.
- A calibre library that you imported: a book that was read in calibre gets one read, with the date that calibre has as its end and no start date. calibre keeps only one date for a book, so earlier reads do not come.
- A sync with a reading service or an e-reader: a book that you finished there gets a finished read, with its rating if it has one.

Readwyn has no field to type another date for a read. If you finished a book long ago, set the status "Read" anyway: the read then has the date of today.

## Earlier reads stay

A reread does not change the earlier reads. Each line keeps its dates and its rating. A line that says "Did not finish" is a read that you stopped, and it has no rating.
