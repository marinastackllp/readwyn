+++
title = "Bring the books on your e-reader into Readwyn · Readwyn Help"
description = "Import the books on your Kobo or Kindle into your library, then bring their progress and highlights with a sync."
weight = 20
[extra]
heading = "Bring the books on your e-reader into Readwyn"
area = "e-readers"
+++

Import the books that are on your Kobo or Kindle into the library that is open in Readwyn. You can then read them here, and a sync brings their progress and highlights: a sync covers only the books that are on both sides. Readwyn copies the books. It writes nothing to the e-reader and deletes nothing from it.

1. [Connect the e-reader](@/help/connect-your-kobo-or-kindle.md).
2. If your library is empty, click "Import from Kobo Clara 2E" on the welcome page. If it has books, click the small arrow next to "Add books" and choose "Import from Kobo Clara 2E…". The Sync screen has the same import: "Import…" beside the line "3 books on Kobo Clara 2E are not in Home library".
3. The sheet lists the books that the library does not have, all ticked. Clear the tick of each book that you do not want. "All books" sets or clears every tick.
4. Click the button, for example "Import 12 books", and keep the e-reader connected. You can read while the import runs. "Stop import" stops after the current book, and the books that are in stay.
5. Read the notice at the end. It says how many books came in, and names the books that did not, with the reason.
6. Click "Bring progress and highlights…". Readwyn opens the [review of the sync](@/help/sync-your-reading-with-your-kobo-or-kindle.md), and you choose what comes over.

If you kept these books in calibre, [import your calibre library](@/help/import-your-calibre-library.md) instead: it also has your series, tags, and ratings. Readwyn then matches the books that calibre put on the e-reader.

{{<plate screen="import-device" alt="The sheet Import from Kobo Clara 2E: four books, three of them ticked, each with its cover, author, size, and progress, and under them a book that cannot come in because it has copy protection." caption="The books on the e-reader that the open library does not have." system="help" w={1280} h={800} />}}

## Books that cannot come in

The end of the list names them, each with its reason:

- "Has copy protection": the shop locked the file to its own devices and apps, for example most books of the Kobo or Kindle shop. Readwyn does not open such a file.
- "Needs a password": the file is a PDF that opens only with a password.
- "Only in the cloud, not on the e-reader": a book of your shop account that you did not download to the e-reader.
- A format that Readwyn does not read, for example KFX or TXT.
- "Its file is gone from the e-reader" or "Its file is damaged".

A book that is in your library already is not in the list, also if Readwyn sent it as a KEPUB or a MOBI file. If a file looks like another edition of a book that you have, Readwyn asks what to do: see [Add a book that you already have](@/help/add-a-book-that-you-already-have.md).

## How Readwyn knows that two books are the same

Readwyn matches a book on the e-reader to a book of your library in this order:

1. A book whose file on the device Readwyn already knows: a book that it sent, or that an earlier sync matched.
2. A book that calibre sent: calibre keeps a list of the books that it put on the device, and an import from calibre keeps the link to it.
3. The same title, with an author that does not disagree. A book with the same title by another author is another book.

## One library at a time

The import and the sync use the library that is open. The Sync screen names it: "Bring progress, status, rating, time read, highlights, notes, shelves and My Words from the Kobo into Home library." If your books are in another library, [switch to that library](@/help/switch-to-another-library.md), then open the Sync screen again.

## The books that you do not import

- A sync skips them. It never adds books to the device and never deletes books from it.
- The review of a sync lists the highlights and the progress of these books under "Left out", with the reason "Not in this library."

{{<plate screen="sync-device-only" alt="The Sync screen with the list of three books on a Kobo that are not in the library, each with its format, size, and progress on the device." caption="The books on the device that the open library does not have." system="help" w={1280} h={800} />}}
