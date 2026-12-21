+++
title = "Reading stats for comics, which have no word count"
description = "How Readwyn counts the time you spend on a comic, estimates the time left in pages per minute, and keeps comics out of your reading speed in words."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["comics", "reading-stats"]
topic = "comics"
order = 57
share = "mac-comic-book"
share_alt = "The book screen of a comic in Readwyn, with 40% read, p. 5 of 10, 9 min time read, and about 6 min left"
reviewed = 2026-11-01
review_rounds = 5
+++

Time in the page reader counts just as [time in the ebook reader](/blog/track-reading-time-automatically/) does: it adds to the comic's time read and to Stats. What changes is the unit. With no words to count, Readwyn works in pages, and the time left is the pages still to go at a speed in pages per minute that it learns from the comics in your library.

## How the time read is counted

Readwyn times the gaps between page turns, and each new spread on the screen counts as a turn.

- A gap of 5 minutes or less counts in full.
- A longer gap counts for nothing, since you'd most likely stepped away.
- The final gap, from the last turn to closing the comic, follows the same rules.

The time is saved when you close the comic and after every 10 minutes of reading, so a crash costs you 10 minutes at most. Private reading records no time, for comics as for ebooks.

{{<plate screen="comic-book" alt="The book screen of the comic The Lantern Keeper: 40% read, p. 5 of 10, 9 min time read, about 6 min left, and a rating of four stars" caption="The time read and the time left of a comic" />}}

## Your speed in pages per minute

A gap where you moved forward measures your speed if it works out at 0.5 to 30 pages a minute. Gaps outside that range still count as time read; they just don't feed the speed.

Your comics speed is `(P + 2 × 10) / (T + 10)` pages per minute, where `P` is the pages and `T` the minutes of every comic sample in the library. With no samples yet, it's 2 pages a minute. That default weighs as much as 10 minutes of reading, so your first few pages nudge it, and hours of reading settle it.

Comic samples never touch your [speed in words per minute](/blog/reading-speed-words-per-minute/), and ebook samples never touch your speed in pages.

## The time left

The footer of the page reader shows it, for example “6 min left”. It's the pages from the current one to the end, at your comics speed. Comics have no chapters, so this is always the time to the end of the book, and the last page or spread shows no time at all.

The book screen gives a time left as well, for the pages you haven't read yet at the same speed. A finished comic doesn't have one.

## Comics in Stats

- **Time read.** Time in the page reader counts in every range (Week, Month, Year, All time) and in the charts by hour and by weekday.
- **Books finished.** A finished comic counts as a finished book.
- **Pages of finished books.** A finished comic adds its exact page count.
- **Words.** Comics have none. The line under Pages of finished books only counts the books that have a word count, for example “391,000 words in 3 of 4 books”.
- **Reading speed.** In words per minute, so comics don't appear in it.
