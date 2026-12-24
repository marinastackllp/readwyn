+++
title = "Send a book to your Kobo or Kindle · Readwyn Help"
description = "Copy a book from your Readwyn library to a connected Kobo or Kindle, and learn what the e-reader gets and when it shows the book."
weight = 30
[extra]
heading = "Send a book to your Kobo or Kindle"
area = "e-readers"
+++

Send a book when you want to read it on your e-reader. A sync never puts books on the device: only "Send to device" does.

1. [Connect the e-reader](@/help/connect-your-kobo-or-kindle.md) and click "Library" in the sidebar.
2. Point at the cover of a book that is not on the device, and click "Send to Kobo" (or "Send to Kindle") over the foot of the cover. In the list view, click "Send" in the column of the device.
3. Or right-click the book in the library (on a Mac, also Control-click), or click the "…" button on the [page of the book](@/help/open-the-page-of-a-book.md), and choose "Send to device". The name of your e-reader shows under the item.
4. Readwyn copies the book at once and says "Copied to the device. Eject the device so it adds the book." In the library grid, its cover now has the mark of the device.
5. Send the other books in the same way, one at a time.
6. [Eject the e-reader](@/help/eject-your-kobo-or-kindle.md) and unplug it. The e-reader then adds the books.

{{<plate screen="library-on-device" alt="The library grid with a device mark on the covers of books on the Kobo, and the button Send to Kobo over a cover that is not on it." caption="“Send to Kobo” shows over a book that is not on the device." system="help" w={1280} h={800} />}}

{{<plate screen="book-menu" alt="The open menu of the … button of a book, with Send to device again and Remove from device, each with the name of the Kobo." caption="The “…” menu of a book that is on the Kobo." system="help" w={1280} h={800} />}}

## What the e-reader gets

- A Kobo gets the EPUB of the book as a KEPUB, Kobo's own format, in the folder `Books`. With the option "Convert EPUB to KEPUB when sending" off, it gets the EPUB without the KEPUB conversion. See [Choose KEPUB or EPUB for your Kobo](@/help/choose-kepub-or-epub-for-your-kobo.md).
- A Kindle gets the book converted to MOBI, in the folder `documents`. The Kindle lists it under "Books", or under "Documents" if you send Kindle books as personal documents. See [Choose books or personal documents for your Kindle](@/help/choose-books-or-personal-documents-for-your-kindle.md).
- For a book that you added as MOBI, AZW3, or PDF, Readwyn sends the EPUB 3 that it made from that file.
- A comic goes to a Kobo as a CBZ. A comic does not go to a Kindle: "Not copied: a Kindle does not read comics. The device did not change."
- The book carries the details of your library: the title, the authors, and the language, and on a Kobo also the series, the publisher, and the description.
- On a Kobo, the cover is the cover inside the book file. A cover that you changed in Readwyn does not go to the Kobo.
- A send never writes over the file of another book. If another book has the same title and author, the new file gets a number, for example "Homer - The Odyssey (2)".

## The e-reader adds the book after the eject

A Kobo adds a book to its list only when it leaves USB mode, after the eject. Until then, the card in the sidebar says "Eject to add 1 book", the Sync screen counts the book apart ("1 sent, added after you eject"), and Readwyn → Device waits. So if you also want to sync, sync first, then send the books, then eject.

## Send a book again

If a book is on the device, the "…" menu says "Send to device again". After you change the details of a book in Readwyn, the e-reader keeps the old details until you send the book again.

If the new copy has the same format as the book on the e-reader, it replaces that book. So Readwyn asks first: "Send “Middlemarch” to Kobo Clara 2E again?" The e-reader can lose the highlights, the notes, and the reading progress of the book that Readwyn does not have yet.

If another program put the book on a Kindle as a MOBI file, and you read it there, the question says so. The send then deletes the old highlights, notes, and reading progress of the book on the Kindle, because their places do not fit the new copy. What Readwyn already has stays in your library. A send that does not ask, for example `readwyn-cli device send`, keeps such a book and puts the new copy beside it.

If the book on the e-reader is in another format than the new copy, for example KFX, AZW3, or PDF on a Kindle, the question says that the book stays there with its highlights, notes, and reading progress. The send then puts a second copy beside it, and later syncs read only that copy. So sync first if you have new highlights in the old copy.

- Click "Sync first, then send" to keep them. Readwyn runs Device → Readwyn for this book, and sends the book only after that sync. If the sync does not complete, Readwyn sends nothing, and the message says why. The sync with an e-reader is experimental in the beta.
- Click "Send without syncing" if you do not need them, or "Cancel" to keep the book on the e-reader as it is.

- On a Kobo, a book whose file changed only in its details keeps its place, its highlights, and its collections on the Kobo.
- On a Kindle, the new file takes the place of a MOBI file that Readwyn sent, and the Kindle keeps its place and its highlights in the book.
- If nothing changed, Readwyn writes nothing and says "The book is already on the device."

## Many books at once

The selection bar of many books has no send. Send each book from its cover or from its page.
