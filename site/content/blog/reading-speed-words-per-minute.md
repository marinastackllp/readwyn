+++
title = "Find your reading speed in words per minute"
description = "Readwyn works out your words per minute from your own page turns, starting from 250, and shows it as “Reading speed” in Stats."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["reading-stats", "reading"]
topic = "stats"
order = 90
share = "mac-stats"
share_alt = "Reading stats in Readwyn for October 2026, with a reading speed of 284 words per minute"
reviewed = 2026-11-01
review_rounds = 5
+++

Every library in Readwyn starts at 250 words per minute, and your own page turns take over from there, so there's no test to sit. “Reading speed” in Stats shows your words per minute for whichever range you've picked at the top of the screen.

{{<plate screen="stats" alt="Reading stats for October 2026: 21 h 46 min read, a bar for each day, and five figures, among them Reading speed 284 words per minute" caption="Reading speed among the figures of a month" />}}

## Which gaps become samples

Each gap between two page turns in the reader can become a sample. To count towards your speed, it has to:

- last 5 minutes or less, like any [recorded reading time](/blog/track-reading-time-automatically/)
- move forward in the book (going back adds no words)
- work out at 50 to 1,000 words per minute

Anything faster is a skim, a jump through the contents, or a jump to a search result; anything slower is a pause on one page.

Readwyn counts the words between where you were and where you are now, in reading order, in the book's own text. A page of short dialogue counts fewer words than a dense page of description.

## The formula

Each library works out its own speed from its own samples:

`(W + 250 × 10) / (T + 10)`

where `W` is the words and `T` the minutes of all your samples. The default of 250 words per minute counts as if you'd already read for 10 minutes at that pace. In practice:

- With no samples, the speed is 250, and the time-left estimates use that.
- Ten minutes at 350 words per minute gives 300.
- Ten hours at 350 gives 348.

So a few pages on the first day hardly move the figure, and a few hours of your own reading outweigh the default.

Stats uses the samples from the reading records that start in the range. If there aren't any, the figure shows “—” with the line “Not enough reading this week” (“this month” and “this year” for the other ranges, and “this time” under All time).

## What the speed is used for

It turns words into time. Under the pages, the reader shows what's left of the chapter, for example “18 min left in chapter”. The book screen estimates the rest of the book from its word count and the share you haven't read yet, for example “about 27 h”. A finished book shows no time left.

The word counts behind these estimates are Readwyn's own, made on your Mac with no online service.

## What stays out

Comics have pages rather than words. Their time still counts as time read, but their samples stay out of the words-per-minute figure, and they get a speed in [pages per minute](/blog/reading-stats-for-comics/) instead. Kobo time gives no samples either, since it arrives as one total per book, and private reading records nothing at all.
