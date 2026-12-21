+++
title = "Bring the books on your e-reader into Readwyn · Readwyn Help"
description = "A sync covers only the books that are in your open library. Add the books that are on your Kobo or Kindle, so that their progress and highlights sync."
weight = 20
[extra]
heading = "Bring the books on your e-reader into Readwyn"
area = "e-readers"
+++

A sync covers only the books that are both on the e-reader and in the library that is open in Readwyn. If your library is empty, or if you put books on the e-reader with another program, do this first: until then, the progress and the highlights of these books stay on the e-reader.

1. [Connect the e-reader](@/help/connect-your-kobo-or-kindle.md) and click "Sync" in the sidebar.
2. Under the two cards, find the line "3 books on Kobo Clara 2E are not in Home library", and click "Show". The list gives each book with its author, its format, its size, and how far you read it on the device.
3. If you kept these books in calibre, [import your calibre library](@/help/import-your-calibre-library.md): Readwyn then matches the books that calibre put on the e-reader.
4. For other books, click "Add books" at the top of the library and choose their files ([Add book files to your library](@/help/add-book-files-to-your-library.md)). On a Kindle, the book files are in the folder `documents` of the drive.
5. Open the Sync screen again. The books that came in leave the list, and the next sync covers them.

{{<plate screen="sync-device-only" alt="The Sync screen with the list of three books on a Kobo that are not in the library, each with its format, size, and progress on the device." caption="The books on the device that the open library does not have." system="help" w={1280} h={800} />}}

## How Readwyn knows that two books are the same

Readwyn matches a book on the e-reader to a book of your library in this order:

1. A book whose file on the device Readwyn already knows: a book that it sent, or that an earlier sync matched.
2. A book that calibre sent: calibre keeps a list of the books that it put on the device, and an import from calibre keeps the link to it.
3. The same title, with an author that does not disagree. A book with the same title by another author is another book.

## One library at a time

A sync uses the library that is open. The Sync screen names it: "Bring progress, status, rating, time read, highlights, notes, shelves and My Words from the Kobo into Home library." If your books are in another library, [switch to that library](@/help/switch-to-another-library.md), then open the Sync screen again.

## What happens to these books until then

- A sync never adds books to the device and never deletes books from it.
- The review of a sync lists the highlights and the progress of these books under "Left out", with the reason "Not in this library."
- The books stay on the e-reader as they are.
