+++
title = "Sync your reading progress between a Kobo and a Mac"
description = "Run Device → Readwyn before Readwyn → Device. A sync copies the sender’s progress even when it’s behind, so the wrong order can move the Kobo back."
date = 2026-10-31
updated = 2026-12-30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "sync", "reading"]
topic = "kobo"
order = 29
share = "mac-sync-done"
share_alt = "The Sync screen after Device → Readwyn: the card Readwyn → Device says Middlemarch no longer moves back"
reviewed = 2026-11-01
review_rounds = 5
+++

Sync in two steps, in this order: Device → Readwyn first, so the percent read and last-read date of each book come from the Kobo into your library, then Readwyn → Device, so whatever you read on the Mac goes back. Do it the other way round and the Kobo can jump back to wherever the Mac last left the book.

## What travels with progress

For every book that’s on the Kobo and in your library, a sync carries:

- **Progress**, with the last-read date. The Kobo keeps it as a whole percent.
- **Status.** “Reading” becomes reading on the Kobo and “Read” becomes finished. “To read”, “Next up”, and “Did not finish” all go over as unread, and an unread Kobo book comes back as “To read”.
- **Time read**, the time you spent in the book, from the Kobo to your library only (more in [Kobo time read](/blog/kobo-time-read/)).
- **Rating.** Readwyn has quarter stars and the Kobo whole ones, so a part of a star rounds up.

A book you’ve never opened on the Kobo has nothing to send to the library. Going the other way, it counts as unread at 0%, so any progress the library has goes over as a change.

## Why the order matters

A sync doesn’t look for the furthest point. It copies, so where the two sides differ, the sending side’s value replaces the other one, even when the sender is behind. So if the library says 18% and the Kobo says 22%, Readwyn → Device moves the Kobo back to 18%.

The review sheet is there to catch that. It shows each value with both sides, and on the Device → Readwyn tab the same book appears as “Update · Progress” with “18% → 22%”. Over on Readwyn → Device, the row warns you in plain words: “The Kobo is ahead. This moves it back to 18%. Run Device → Readwyn first to keep 22%.” A row whose receiving side changed more recently shows when, for example “changed here later, on 9 Oct”. Both kinds start unticked, so nothing goes backwards unless you tick it.

Once Device → Readwyn is applied, its card says “Up to date” and the Readwyn → Device card counts again. That card also names the books whose progress just came forward from the Kobo, so you can see they won’t be moved back.

{{<plate screen="sync-done" alt="The Sync screen after Device → Readwyn applied 7 changes. The card Readwyn → Device says: Counted again after the last sync: Middlemarch no longer moves back" caption="After Device → Readwyn, the other direction counts again" />}}

To stop the Kobo overwriting books you’ve finished, turn on “Keep finished books”. Device → Readwyn then leaves alone any book the library shows as 100% read: its status, progress, and time read. It can be set for one Kobo under “Options for this device”, for every device in Settings › E-readers, or for a single review in the review sheet.

## Progress from the Mac

Readwyn’s own reader records how far you’ve got as a whole percent of the book’s text, with the date. A book with no status, “To read”, or “Next up” turns into “Reading” at that point. Private reading records nothing, so there’s nothing new for a sync to send.

You can also set progress without opening the book. On the book screen’s Details tab, “Your reading” has a percent field and a “Set” button. The note under it says the reader will open at the start of that page. For a book that’s on the plugged-in Kobo, it adds that the Kobo gets the new value at the next Readwyn → Device sync.
