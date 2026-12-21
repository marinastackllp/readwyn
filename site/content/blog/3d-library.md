+++
title = "Walk through your books in a 3D library"
description = "Readwyn can show your library as a room you walk through: the four sizes of room, the controls, how books are ordered on the shelves, and how to read a book from a shelf."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["organizing", "large-libraries", "linux"]
topic = "library"
order = 80
share = "mac-library-3d-walk"
share_alt = "The grand hall of the 3D library, with book rooms opening off both sides"
reviewed = 2026-11-01
review_rounds = 5
+++

Press ⇧⌘L in the library and your books become a room you can walk through, every one of them on a shelf. You walk with W, A, S and D, look around with the mouse, and click a book to take it out. It works on macOS and on Linux.

## Enter the library

Next to the grid and list buttons above your books there's a third one with an arch, “Enter the library”. The View menu has “Enter the Library” as well. If the library is empty, the button is dimmed and its tooltip says “Add books to fill your library”.

The 3D library fills the window, with a small bar at the top left: “‹ Library”, the size of the room, the number of books, the search and “?”. Until the first frames are ready you see “Opening your library…”. A scene of 10,000 books appeared 0.79 to 0.92 s after ⇧⌘L when its lighting came from the cache, and after 1.89 s without it (the release app in a virtual Mac, with the library already loaded). The limit is 2 seconds. The light follows the app's scheme: daylight with Light, and dusk with the lamps lit with Dark.

{{<plate screen="library-3d-walk" alt="The grand hall of the 3D library: a long hall with tall windows, armchairs on a rug, reading tables, and doorways to book rooms on both sides" caption="The grand hall of a library of 10,000 books" />}}

## The four sizes of room

How big the room is depends on how many books you have:

| Room | Books |
|---|---|
| Reading nook | 1 to 200 |
| Home library | 201 to 1,200 |
| Gallery library | 1,201 to 5,000 |
| Grand hall | 5,001 and more |

The nook is a single built-in bookcase by a window, with an armchair. The home library is a room with one wall of shelves and a ladder. The gallery library is one long room lined with shelves on both sides, and the grand hall has book rooms opening off it; 10,000 books fill about 70 bays in 9 rooms. Shelves are only built for the books you have, so the extra floor space of a bigger size is for walking around, not for empty bays.

When the library grows into the next size up, a card tells you: “Your library has outgrown the gallery library. Welcome to the grand hall.” You can also give a library a bigger room than its count calls for, in Settings › Libraries.

## The controls

- W, A, S, D, and the up and down arrows walk. The left and right arrows turn.
- Shift walks faster. Space jumps.
- C crouches to the low shelves. V rises on tiptoe for the high ones.
- A click locks the pointer and shows a crosshair. The mouse, or one finger on the trackpad, turns the view.
- “/” opens the search. “?” shows the controls again.
- Esc frees the pointer. With the pointer free, Esc or ⌘[ goes back to the library screen.

“Look speed” in Settings › 3D library sets how fast the view turns.

## Find a book

Books are shelved by genre family, then genre, then author surname. An author's series stays together as one block in series order, and the blocks and standalone books run by year of first publication. Signs over the rooms name their genres.

Press “/” to search titles, authors and series. You get the first 8 matches, each with its section, and Return glides you over to the book and takes it out. Clicking a sign or a line of a directory glides you there too.

If a book is in the wrong section, click “Edit details” on its book screen and pick a genre under “Section in the 3D library”.

## Take a book out

Put the crosshair on a book and click. It slides out into your hand, and a panel shows its family and genre, title, authors, series, year, pages, and status with progress.

{{<plate screen="library-3d-book" alt="A book taken out of a shelf, held with its cover forward, and a panel with Fiction, Literary fiction, the title, the author, the year, the pages, the status To read, and the buttons Read and Details" caption="A book out of its shelf, with its panel" />}}

“Details” opens the book screen; “Put back”, Esc or a movement key returns the book to its shelf. “Read” doesn't open the reader straight away. First you carry the book to the nearest reading table, desk, or side table by an armchair and sit down. The book opens at the page where you stopped (or at the start, for a new book), and then the reader takes over. With no table nearby, the book opens in your hand. If you don't want to wait for the walk, a click, Return or Esc skips straight to the reader.

Leave the reader and you're back where you were standing, with the book on its shelf again.

## Markers on the shelves

You can tell a book's state from the shelf. The book you're reading stands 4 cm forward with a ribbon hanging below it, and the longer the ribbon, the further you've got. An unread book has a paper slip sticking out of its top. A finished book has no marker. Next up books get their slip in the app's accent colour.
