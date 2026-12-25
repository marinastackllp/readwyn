+++
title = "Sync your reading with your Kobo or Kindle · Readwyn Help"
description = "Bring your progress, highlights, and notes from your Kobo or Kindle into Readwyn, and send what you did in Readwyn back to the e-reader."
weight = 50
[extra]
heading = "Sync your reading with your Kobo or Kindle"
area = "e-readers"
+++

Sync after you read on your e-reader, so that Readwyn has your place and your highlights. Sync again before you read on the e-reader, so that it has what you did in Readwyn. A sync has two directions, and you see every change before Readwyn writes anything.

The sync with an e-reader is experimental in the beta: the Sync screen and the review show the tag "Experimental". Before each write, Readwyn saves a copy of the files of the e-reader that the write changes (see [Change the settings of your e-readers](@/help/change-the-settings-of-your-e-readers.md)).

1. [Connect the e-reader](@/help/connect-your-kobo-or-kindle.md). The Sync screen shows the cards "Device → Readwyn" and "Readwyn → Device", each with its count of changes.
2. On the card "Device → Readwyn", click "Review 8 changes" (the number is your number of changes). The sheet "Review the sync" lists each change, book by book.
3. Untick each change that you do not want. The box of a book ticks or unticks all its changes.
4. Click "Apply 7 changes" (the number of ticked changes). The message says "Applied 7 changes from Kobo Clara 2E."
5. On the card "Readwyn → Device", which has counted its changes again, click "Review 4 changes", check the list, and click "Apply 4 changes". The message says "The device database is backed up." (on a Kindle, "The Kindle’s files are backed up.")
6. [Eject the e-reader](@/help/eject-your-kobo-or-kindle.md) before you unplug it.

{{<plate screen="review" alt="The sheet Review the sync for Device → Readwyn, with changes of progress, time read, highlights, notes, and words, each with a check box." caption="Each change has its own box. Nothing is written until you apply." system="help" w={1280} h={840} />}}

If the cards say "No book is on both sides yet", there is nothing to sync: a sync does not copy books. Click "Open library" and [send a book to the e-reader](@/help/send-a-book-to-your-kobo-or-kindle.md) first.

You can run only one direction, or start with either. If you read on both sides, run "Device → Readwyn" first: [Choose what a sync keeps on each side](@/help/choose-what-a-sync-keeps-on-each-side.md) tells why.

## What a sync carries

- With a Kobo: progress, reading status, rating, highlights and notes with their colours, My Words, and shelves as collections, in both directions. Time read comes from the Kobo only. Some older Kobo firmware lacks a part: the Sync screen lists it under "Not available on this Kobo".
- Each card of the Sync screen names what its direction carries, for example "Bring progress, status, rating, time read, highlights, notes, shelves and My Words from the Kobo". A part that the e-reader lacks is not named. The review lists every change.
- With a Kindle: less. See [Send books to a Kindle and sync it](@/help/send-books-to-a-kindle-and-sync-it.md).
- A sync covers the books of the open library that are on the device. It never adds books to the device and never removes books from it.

## Read the review

- "Update · Progress", "18% → 22% · ~p. 196": the value on the target now, then the value after the sync.
- "Add · Highlight" and "Add · Note" show the text of the highlight and the note.
- "Keep · Word" or "Keep · Shelf" is not a change: it shows what merging keeps on the target. The count of the book says so, for example "1 change · 1 kept by merging".
- "changed here later, on 9 Oct": the target changed this value after the source did.
- "Left out · these don’t sync" lists what the sync does not carry, each with the reason. For example "Not on the device. Send it from its book page first." If the sync leaves out a whole part of the device, such as highlights that cannot be read or changed safely, the part has its own line, for example "Highlights". Its changes are not in the list and not in the count.
- "Finds the place of 3 highlights": an earlier sync brought these highlights without their place in the book, and this sync adds it. You can click "Apply" for this line alone.
- The two directions are tabs at the top of the sheet. A tab opens the review of its direction.

## After the sync

- Your highlights and notes are in the Notebook, book by book.
- Each book shows its new progress. The reader opens the book at the place of the progress that came from the e-reader.
- After Readwyn → Device, a Kobo opens a KEPUB at the start of the chapter of its new progress.
- "Recent syncs", at the foot of the Sync screen, lists each sync that you applied, with what it changed and what it left out.
- After a sync that wrote collections to a Kindle, the message ends with "Restart the Kindle to see the collections."
- After one direction, its card says "Up to date" and "Review again". The other card counts its changes again.
- Before a sync writes to the e-reader, Readwyn saves a copy of the e-reader's database or files on your computer. See [Change the settings of your e-readers](@/help/change-the-settings-of-your-e-readers.md), "Backups".

{{<plate screen="sync-done" alt="The Sync screen after Device → Readwyn: its card says Up to date, and the card Readwyn → Device has counted its changes again." caption="After one direction, the other counts its changes again." system="help" w={1280} h={800} />}}
