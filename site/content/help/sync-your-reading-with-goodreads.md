+++
title = "Sync your shelves, ratings, and reviews with Goodreads · Readwyn Help"
description = "Review each change between Readwyn and Goodreads, tick what to send and take, and sync your status, shelves, ratings, reviews, and dates read."
weight = 30
[extra]
heading = "Sync your shelves, ratings, and reviews with Goodreads"
area = "services"
+++

Sync with Goodreads when you want your status, shelves, ratings, reviews, and dates read to be the same in Readwyn and on Goodreads. Connect your account first: see [Connect your Goodreads account](@/help/connect-your-goodreads-account.md).

1. Click "Sync" in the sidebar. On a Mac, Go › Sync does the same.
2. Under "Reading services", click "Readwyn ⇄ Goodreads". The sheet "Review the sync" says "Reading your Goodreads shelves…" while Readwyn reads your account.
3. Look at both tabs: "Readwyn → Goodreads" and "Goodreads → Readwyn". Each book shows its changes, for example "Add · Rating" or "Update · Status".
4. Untick each change that you do not want to sync. The tick of a book ticks or unticks all its changes in that tab.
5. Click "Sync" with the count of the ticked changes, for example "Sync 9 changes". Keep Readwyn open until the sync ends.
6. Read the summary: "Sent to Goodreads", "Received from Goodreads", and "Left out" with the reason for each book. Click "Done".

{{<plate screen="sync" alt="The Sync screen: a connected Kobo at the top, then the two directions of a sync, each with its count of changes and its button to review them." caption="The sync with Goodreads starts from the Sync screen." system="help" w={1280} h={800} />}}

Nothing goes to Goodreads before you click "Sync". If nothing differs, the sheet says "Nothing to sync".

## What the sync carries

- The status, the shelves, the rating, the review with its spoiler flag, and the date read.
- The edition, if you have another edition of the book on Goodreads. See "Switch the edition on Goodreads" below.
- Not the progress. To send the progress of one book, see [Send your reading progress to Goodreads](@/help/send-your-reading-progress-to-goodreads.md). The review lists the books with the status "Reading" whose progress differs from the last progress sent, under "Progress · not part of the sync".
- Only an exclusive Goodreads shelf sets the status, for example "read" or "currently-reading". A normal shelf with a name like a status, for example "next-up", is left out: the sync neither sets the status from it nor brings it in as a shelf, and it stays on Goodreads.
- A status goes to Goodreads only if your account has an exclusive shelf with its name. Goodreads always has "to-read", "currently-reading", and "read". For "Next up" and "Did not finish", make the exclusive shelves "next-up" and "did-not-finish" on goodreads.com. Without them, the book keeps its status in Readwyn and its shelf on Goodreads.
- Goodreads gives Readwyn only the first 300 characters of a review. If Readwyn does not have the whole of a long review on Goodreads, your change of that review starts without a tick, with a warning: if you send it, the rest of the review on Goodreads is lost. To get the whole review into Readwyn, see [Import your reviews and shelves from Goodreads](@/help/import-your-reviews-and-shelves-from-goodreads.md).
- The date read is a day, in the time zone of this computer. Readwyn keeps it only for a book with the status "Read": the date of a book on another Goodreads shelf stays on Goodreads, and comes in when the book goes onto "read" there. A read book without a date read on Goodreads comes in without a date.
- Goodreads keeps whole stars. A rating of 3.5 stars goes there as 4 stars, and your 3.5 stars stay in Readwyn: the 4 stars never come back.

## Which side wins

Readwyn remembers the value of each field after each sync. At the next sync, a field that changed only in Readwyn goes to Goodreads, and a field that changed only on Goodreads comes into Readwyn. If a field changed on both sides, the newer change wins.

At the first sync of a book, a field that only Goodreads has comes into Readwyn, and each other field that differs goes to Goodreads. Each shelf goes to the side that does not have it.

A change that you did not tick stays out, and the next review shows it again. If a book changes in Readwyn while the sync runs, the change stays, and the next sync sends it.

## Changes that tick together

Goodreads changes some fields together, so one tick sends them together, with the note "Goodreads changes these together.":

- The status and the date read. When a book goes onto "read", Goodreads sets the date read to today if the book has none. If the book has no date read in Readwyn, the sync removes that date again.
- The review and its spoiler flag.
- For a book that is not on Goodreads yet ("Not on Goodreads yet"): the status with the rating, the review, the spoiler flag, and the date read. Goodreads puts a book with a new rating or review on "read", so the review of the sync shows the status "Read" for a book without a status. The book stays without a status in Readwyn.

## When the sync stops

If Goodreads refuses the access, asks Readwyn to slow down, or the connection goes, the sync stops at that book. The books before it keep what went. The book and each book after it stay as they were, and show under "Left out" with the reason. Try again later: the next review shows their changes again.

## What the sync never does

- It never removes a book from Goodreads, and it never takes a book off its exclusive shelf on Goodreads.
- It never sends the progress.
- It cannot keep the date of a review: Goodreads dates a new or changed review with the day that it gets it.

## How Readwyn finds a book on Goodreads

Readwyn uses the Goodreads ID of the book. A book without one, but with reading data such as a status, a rating, or a review, is found by its ISBN. If that search fails, the book shows under "Left out", and the next sync tries again.

If such a book has no ISBN, or Goodreads does not know its ISBN, the sync cannot match it and does not send it. The review of the sync gives the number of these books, for example "12 books could not be matched on Goodreads." To match a book, correct its ISBN in "Edit details", or [fetch its details](@/help/fetch-the-details-of-a-book-from-the-internet.md): they can bring its Goodreads ID.

The Goodreads ID or the ISBN can name another edition of a book that is already on your Goodreads shelves. Readwyn then uses the edition on your shelves, and the review shows the changes to that edition. It does not add a second edition. If two books in your library have the Goodreads IDs of two editions, each one keeps its own edition, and the sync adds the edition that is not on your shelves yet. If no shelf has an edition of the book, Readwyn uses the edition that the ISBN finds.

If two books in your library, such as two editions, are one book on Goodreads, only one of them syncs. The other one shows under "Left out".

Readwyn does not remove the second editions that an earlier sync added. Remove them on goodreads.com.

## Switch the edition on Goodreads

If the Goodreads ID of a book names one edition and your shelves have another one, the review says "Another edition is on Goodreads" and shows the change "Update · Edition". With its tick, the sync moves your Goodreads entry to the edition of the Goodreads ID. The entry keeps its status, shelves, rating, review, the day that you added it, and the dates of the last read. Without the tick, the entry stays on its edition, and the other changes go to it.

Goodreads keeps earlier reads and progress updates with the old edition, and Readwyn cannot move them. The review warns you for a book with a read on Goodreads. The change starts without a tick if you read the book now, if it has more than one read, or if the book synced before and Goodreads kept the other edition. If you switch back to the old edition on Goodreads, the earlier reads and progress updates show again.

To see or change the Goodreads ID of a book, open "Edit details". A book without a Goodreads ID gets no such change: Readwyn links it to the edition on your shelves.

## Why a sync takes time

Goodreads takes one request a second, so a large library takes some time. "Cancel" closes the review and changes nothing. While the sync runs, the sheet says "Syncing with Goodreads…" and cannot be closed.

## If you do not see "Readwyn ⇄ Goodreads"

If the account is not connected, the row has "Connect Goodreads" or "Add key…" instead. On a library that another computer shares with you, "Reading services" shows only with the level Admin.
