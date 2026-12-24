+++
title = "See the time that you read on a Kobo or a Kindle · Readwyn Help"
description = "Find the time that you read on a Kobo in Stats, and learn why it shows only in All time and on the page of each book."
weight = 20
[extra]
heading = "See the time that you read on a Kobo or a Kindle"
area = "stats"
+++

A Kobo keeps the time that you read each book, but not the days on which you read. If you read mostly on a Kobo, use this page to find that time in Stats.

1. [Sync your Kobo with Readwyn](@/help/sync-your-reading-with-your-kobo-or-kindle.md), or [import a calibre library](@/help/import-your-calibre-library.md) that has your Kobo data. Each book then gets the time read of the Kobo.
2. Click "Stats" in the sidebar, then click "All time".
3. Read the time at the top of the chart. It adds the time from the Kobo to the time from the Readwyn reader.
4. Read the line under the chart, for example "1,130 h from the Readwyn reader by month, and 64 h from the e-reader without a date." If all your time comes from the Kobo, the place of the chart says it.
5. To see the time of one book, [open the page of the book](@/help/open-the-page-of-a-book.md). Its time read is the time in the Readwyn reader and the time from the Kobo together. If you read the book on two Kobos, it adds the time of each.

{{<plate screen="stats-all-kobo" alt="Stats in All time with 64 hours read, and in place of the chart a line that says the 64 hours come from the e-reader without a date." caption="All time counts the time from the Kobo." system="help" w={1280} h={800} />}}

## A Kobo that keeps no time read

If the Sync screen lists "Time read" under "Not available on this Kobo", your Kobo keeps no time read, and Stats gets none from it. This happens on a Kobo with firmware older than 4.0, and on a Kobo whose database comes from firmware 3.19, also after later updates.

## Why Week, Month, and Year show less

The bars and the time of a week, a month, or a year need a day for each minute. Time from a Kobo has no day, so only "All time" counts it. In a week, a month, or a year without time from the Readwyn reader, the line under the chart says: "The time from the Kobo has no dates, so only All time counts it."

The same rule applies to these parts of Stats:

- "Top authors", "Top genres", and "Top series" in a week, a month, or a year count only the time from the Readwyn reader. Choose "By books finished" to rank by the books that you finished on any device.
- "Streak", "Reading speed", "By hour of the day", and "By day of the week" count only reading in the Readwyn reader.
- "When you read" and the longest streak of year in review count only reading in the Readwyn reader. The hours of the story are an estimate from the books that you finished on any device: see [Look back at your year in books](@/help/look-back-at-your-year-in-books.md).

## What a Kobo does count

A book that you finish on a Kobo gets the status "Read" when you sync the Kobo. It then counts in "Books finished", its page count counts in "Pages of finished books", and its rating counts in "Average rating".

## A Kindle

A Kindle keeps no time read and no status in a file that Readwyn can read. So Stats counts no time from a Kindle. To count a book that you finished on a Kindle, [set its status](@/help/mark-a-book-as-reading-or-read.md) to "Read" in Readwyn.
