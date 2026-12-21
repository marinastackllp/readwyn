+++
title = "Remove a book from your Kobo or Kindle · Readwyn Help"
description = "Delete a book from a connected Kobo or Kindle with Readwyn, and keep the book, its highlights, and your reading in your library."
weight = 100
[extra]
heading = "Remove a book from your Kobo or Kindle"
area = "e-readers"
+++

Remove a book from the e-reader when you finished it or need the space. The book stays in your Readwyn library. A sync never removes books: only "Remove from device" does.

1. Right-click the book in the library (on a Mac, also Control-click), or click the "…" button on the [page of the book](@/help/open-the-page-of-a-book.md). Choose "Remove from device", under "Send to device again".
2. Or click the tab "Details": under "Files", the row "On the device" has "Remove from device".
3. Readwyn asks first: "Remove “Middlemarch” from Kobo Clara 2E?" (with your book and your e-reader). The e-reader loses the highlights, the notes, and the reading progress of the book that Readwyn does not have yet.
4. Click "Sync first, then remove" to keep them: Readwyn runs Device → Readwyn for this book, and removes the copy only after that sync. Click "Remove without syncing" if you do not need them, or "Cancel" to keep the copy.
5. The message says "Removed the book from Kobo Clara 2E." (with the name of your e-reader). If the sync does not complete, Readwyn removes nothing, and the message says why.
6. [Eject the e-reader](@/help/eject-your-kobo-or-kindle.md). A Kobo takes the book off its list when it leaves USB mode.

{{<plate screen="book-details" alt="The Details tab of a book, with the row On the device: KEPUB, Kobo Clara 2E, sent 2 Oct 2026, and the button Remove from device." caption="The file on the device, in the Details tab of the book." system="help" w={1280} h={800} />}}

## What goes and what stays

- On a Kobo, Readwyn deletes only the book file. The Kobo takes the book off its list after the eject.
- On a Kindle, Readwyn deletes the book file and the files beside it that keep the place and the highlights of that book. A file that it shares with another book file stays.
- In Readwyn, the book, its highlights, its notes, and your reading stay, as Readwyn has them. "Sync first, then remove" brings what only the e-reader has into Readwyn first. The sync with an e-reader is experimental in the beta. If you send the book to a Kobo again later, "Readwyn → Device" can give it your place and your highlights again.
- [Removing a book from your library](@/help/remove-a-book-from-your-library.md) does the reverse: the copy on your e-reader stays.

## While the Kobo is still adding books

After you send books and before the eject, a Kobo has not added them yet. Then you can remove only a book that the Kobo has not added. To remove another book, eject the Kobo, let it finish, and connect it again. The message names the files that the Kobo has not added yet. If a file stays there after the Kobo finished, the Kobo does not add it: move it off the Kobo.
