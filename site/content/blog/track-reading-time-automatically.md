+++
title = "Track your reading time automatically"
description = "Readwyn counts every gap of up to 5 minutes between page turns in its reader, and shows the total on the book screen and in Stats."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["reading-stats", "reading", "kobo"]
topic = "stats"
order = 89
share = "mac-book"
share_alt = "The book screen of Middlemarch in Readwyn, with 22% read, 7 h 40 min time read, and about 27 h left"
reviewed = 2026-11-01
review_rounds = 5
+++

There's no timer to start or stop. Open a book in Readwyn's reader and turn pages as you normally would. Any gap of up to 5 minutes between two page turns counts as reading, and a longer one counts for nothing. The total shows on the book's screen as “time read”, and Stats charts it by day and by hour.

## How a session is counted

A session runs from the moment you open a book in the reader until you close it. Each new spread the reader shows is a page turn, and Readwyn times the gaps between them. A gap over 5 minutes usually means you were away, or the window was in the background, so none of it is kept. The last stretch, from the final page turn to closing the book, follows the same rule. Times are rounded to whole seconds.

Closing the book saves the session. If you keep reading, Readwyn also saves after every 10 minutes of counted reading, so a crash can't cost you more than 10 minutes. Each record keeps the moment it started, which is how Stats knows the day and the hour.

## Where you see it

On the book screen, the time read sits between your estimated page and the estimate of what's left.

{{<plate screen="book" alt="The book screen of Middlemarch: 22% read, about page 196 of 880, 7 h 40 min time read, about 27 h left, and a rating of four stars" caption="The time read and the time left on the book screen" />}}

Stats adds it up for the range you choose at the top of the screen, with a bar for each day of a week or a month and a bar for each month of a year. “Time from the Readwyn reader”, at the right of the range's title, tells you where the bars come from.

The same page turns also give your [reading speed](/blog/reading-speed-words-per-minute/): a forward gap that works out at 50 to 1,000 words per minute becomes a sample. Comics follow the same rules for time, though their [speed and time left work in pages rather than words](/blog/reading-stats-for-comics/).

## When nothing is recorded

- **Private reading.** “Read privately” (⌥⌘R) in the “…” menu of the book screen saves no time read, no progress, and no dates.
- **A Guest Mac.** Every book opens in private reading there.
- **Reading offline.** If the Mac that holds the library can't be reached and the book opens from its copy on this Mac, no time is recorded.

## Kobo time and other Macs

A Kobo keeps its own reading time for each book, and a sync from the device replaces Readwyn's figure with the Kobo's. That time has no date, so Stats only adds it under All time, where the line under the chart says how much of it is undated.

If you read on a laptop from a desktop Mac's library, the time is measured on the desktop, from the page turns that the laptop's reader sends. Each Mac gets a session of its own, so opening or closing the book on one doesn't end the session on the other.
