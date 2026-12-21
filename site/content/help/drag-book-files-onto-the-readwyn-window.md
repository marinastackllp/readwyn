+++
title = "Drag book files onto the Readwyn window · Readwyn Help"
description = "Add books by dragging their files from your file manager onto the Readwyn window, and see before you drop which files Readwyn adds."
weight = 20
[extra]
heading = "Drag book files onto the Readwyn window"
area = "adding-books"
+++

Drag files when your file manager is already open next to Readwyn. A drop adds the books in the same way as "Add books".

1. Open the folder with your books in your file manager: Finder on a Mac, File Explorer on Windows, or the file manager of your desktop on Linux.
2. Select the book files, and drag them over the Readwyn window.
3. Read the panel that shows over the window, for example "Drop to add 2 books to Home library". It lists your files and marks each file that Readwyn does not add "Skipped".
4. Release the files over the window.
5. Readwyn goes to the library and scrolls to the first new book. Each book that you dropped pulses, also a book that was already in the library.

{{<plate screen="drop" alt="Two book files and a document file are dragged over the library: the panel says Drop to add 2 books to Home library and marks the document Skipped." caption="Before you drop, Readwyn shows what it will add." system="help" w={1280} h={800} />}}

After the drop, the message and the library look as after "Add books" ([Add book files to your library](@/help/add-book-files-to-your-library.md)).

## When the window does not take the files

The panel says why, and a drop then does nothing:

- "Readwyn can't add these files": no file is a book file that Readwyn reads ([Which book files Readwyn can add](@/help/which-book-files-readwyn-can-add.md)). A folder does not count: open the folder and drag the files in it.
- "Open a library to add books": no library is open. Create a library or import one from calibre first.
- "Save or cancel your changes first": the sheet of "Edit details" has changes that you did not save.
- "This Mac can’t add books" on a Mac, "This computer can’t add books" on Windows and Linux, with "Adding books needs the Admin level on" and a device name under it: you use the libraries of another computer without the Admin level.

Press Esc to close the panel.
