+++
title = "Reading stats across all your libraries"
description = "The “All libraries” switch in Readwyn's Stats adds up the reading time, finished books, and streak of all your libraries together."
date = 2026-10-31
updated = 2026-12-24
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["reading-stats", "organizing", "large-libraries", "other-macs"]
topic = "stats"
order = 94
share = "mac-stats"
share_alt = "Reading stats in Readwyn for October 2026, with Home library and All libraries at the top right"
reviewed = 2026-11-01
review_rounds = 5
+++

Stats has a scope switch at the top right, with the current library's name on one side and “All libraries” on the other. Pick “All libraries” and every figure on the screen counts across all of them. The switch only appears once you have more than one library; Settings › Libraries › “Create library…” makes another.

{{<plate screen="stats" alt="Reading stats for October 2026, with the range Week, Month, Year, and All time at the top, and Home library and All libraries at the top right" caption="The scope at the top right: one library or all of them" />}}

## What changes with the scope

Whichever range you pick, “All libraries” changes these figures:

- **Time read** adds up the time from Readwyn's reader in every library.
- **Books finished** counts finished reads everywhere, and the covers mix the books of all your libraries, latest first.
- **Streak** counts a day once your reading across the libraries comes to 5 minutes.
- **By hour of the day** and **By day of the week** add the time of every library.
- **Top authors, genres, and series** add up the time and the books from every library.

Clicking a book opens its book screen in its own library. Clicking an author, a genre, or a series opens the library filtered to it.

Each library still keeps its own books, reading data, and reading speed; the scope only adds them up for display. A [year in review](/blog/year-in-books/) counts only the library that is open, whatever the scope.

## Libraries on another Mac

“All libraries” means every library of the Mac you're browsing. If the app shows another Mac's libraries through Readwyn server, the scope adds up that Mac's libraries, not the ones on your own Mac. Stats needs Read access, so a Mac paired with Guest access has no Stats in its sidebar.

## Fast with a large library

Readwyn keeps the reading data of each library in memory until that library changes. Switching the range or the scope then recounts from memory without going back to the database, and the combined view of all libraries is kept the same way.

The target is 100 ms per count, even with 60,000 books. In a test library of 60,000 books with 20,000 finished reads over 15 years, a release build on an M5 Mac counted each range in 1.5 to 6.5 ms (22 October 2026, measured in the backend without drawing the screen). The first count after a change took 50 ms, and a year in review 11 ms.
