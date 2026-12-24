+++
title = "Bring your Kobo time read into your library"
description = "A Device → Readwyn sync copies the Kobo’s time read for each book into Readwyn, where Reading stats counts it under All time."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "reading-stats", "sync"]
topic = "kobo"
order = 30
share = "mac-book"
share_alt = "The book screen of Middlemarch: 22% read, about page 196, 7 h 40 min time read, and about 27 h left"
reviewed = 2026-11-01
review_rounds = 5
+++

Your Kobo already counts how long you’ve spent in each book, and a Device → Readwyn sync copies that total into your library. It then counts in the time read on the book screen, next to the progress, the page, and the time left. Nothing goes the other way: the Kobo keeps counting its own time. In Reading stats, the Kobo’s time only shows up under “All time”, because the Kobo doesn’t say which days you read.

{{<plate screen="book" alt="The book screen of Middlemarch: 22% read, about page 196 of 880, 7 h 40 min time read, about 27 h left, and a rating of four stars" caption="Time read on the book screen" />}}

Device → Readwyn lists every book whose time read differs, with both values, and you apply the ones you want. A book on the Kobo that your library doesn’t have is skipped.

## Two sources of time read

Each session in Readwyn’s own reader adds its time to the book, stamped with the day and hour it started. A sync from the Kobo is different: it brings the Kobo’s total for the book, which has no dates attached.

Readwyn keeps the two apart and shows their sum. Read a book for an hour in Readwyn and two hours on the Kobo, and its time read is three hours. A later sync replaces only the Kobo’s part, so nothing counts twice, and a second Kobo adds a part of its own. Your reading speed is worked out from the sessions in Readwyn’s reader, so a sync doesn’t change it.

## How it looks in Reading stats

“Stats” in the sidebar shows your reading for a week, a month, a year, or all time, as a bar for each day or month. Only time from Readwyn’s reader has a day attached, so that’s what the bars show, and the screen says so once: “Time from the Readwyn reader”.

“All time” adds the Kobo’s undated time on top, and the line under the chart spells out the split, for example: “1,105 h from the Readwyn reader by month, and 64 h from the e-reader without a date. The bars show the time with a date.” For each book, the undated part is its total time read minus the time Readwyn’s reader logged on actual days.

## When the two sides differ

The hours you read in Readwyn are safe from a sync, but the Kobo’s part is copied as it is, so it can go down, for example after you put the book on the Kobo again. The review sheet compares the Kobo’s last-read date with the one that an earlier sync brought. If the earlier one is newer, the row starts unticked.
