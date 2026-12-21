+++
title = "Reading time from two Macs, counted once"
description = "How Readwyn measures the time you read on two paired Macs in one place, with no second total on the laptop, and what happens to it when the connection drops."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["other-macs", "reading-stats"]
reviewed = 2026-11-01
review_rounds = 5
topic = "devices"
order = 88
share = "mac-stats"
share_alt = "Reading stats for October 2026: 21 h 46 min read, a bar for each day, and the books finished"
+++

When you read on two paired Macs, Readwyn measures all your reading time in one place: on the Mac that holds the libraries, say your desktop. The reader on your laptop only tells the desktop which page it's showing, and the desktop does the timing. The laptop keeps no total of its own, so there's no second figure to add on top.

## One figure for each book

A book has one time read, and its book screen shows the same figure on [either Mac](/blog/share-ebook-library-between-two-macs/). Reading on the desktop itself and reading on the laptop add to that same figure.

{{<plate screen="book" alt="The book screen of Middlemarch: 22 percent read, about page 196 of 880, 7 h 40 min time read, about 27 h left, and a rating of four stars" caption="Time read is one figure for the book, on every Mac" />}}

## What counts

Time is measured between page turns. A gap of 5 minutes or less counts in full. A longer one counts for nothing, since you'd most likely left the book. The stretch from the last page to closing the book follows the same rule.

Each Mac keeps its own reading session for a book. Closing the book on the laptop leaves the desktop's session open, and the other way round. A book you left open on the desktop adds nothing while you read on the laptop: after 5 minutes without a page turn there, that whole stretch is dropped.

The time is saved when you close the book, and every 10 minutes of reading while it stays open, so a crash costs you 10 minutes at most.

Private reading never counts, because it saves no position, and that covers everything read on a [Guest Mac](/blog/read-guest-admin-access-levels/).

## When the connection drops

If the laptop leaves the network without closing its books, the desktop notices within about 15 seconds, ends the laptop's sessions, and saves their time. The time up to the drop is kept, and nothing is added for the time the laptop was gone.

A short drop needn't stop you reading. Once the connection is back, the session starts again on the desktop, so the time after the reconnect counts and the outage still doesn't.

Reading from an [offline copy](/blog/keep-book-offline-on-laptop/) while the desktop is out of reach records no time. Your page turns wait on the laptop and reach the desktop later, in one burst. They move your place in the book but add nothing to your time.

## Stats on either Mac

Stats shows the time from Readwyn's own reader, and says so: “Time from the Readwyn reader”. Both Macs count the same records. Only one thing depends on the Mac showing the stats, and that's its time zone. A day starts at midnight in that Mac's time zone, even when the libraries live on the other Mac.

{{<plate screen="stats" alt="Reading stats for October 2026: 21 h 46 min read, a bar for each day, a daily average of 59 min, and the line Time from the Readwyn reader" caption="Stats count the same records on every Mac" />}}

Your reading speed comes from the same records: the words you read forward in each counted gap, as long as the pace falls between 50 and 1,000 words per minute. Pages read on either Mac feed one speed, and the [time left](/blog/how-long-to-read-a-book/) of each book uses it.
