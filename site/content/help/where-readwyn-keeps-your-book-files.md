+++
title = "Where Readwyn keeps your book files · Readwyn Help"
description = "Readwyn copies each book file into its own library folder. Find that copy, see what happens to your own file, and know what to back up."
weight = 70
[extra]
heading = "Where Readwyn keeps your book files"
area = "adding-books"
+++

Readwyn copies each book file that you add into the folder of its library. Read this when you look for a file, tidy your own folders, or back up your books.

To open the data folder of a library:

1. Open Settings: press ⌘, on a Mac, Ctrl+, on Windows and Linux. Click the tab "Libraries".
2. In the row of the library, click the folder button: its tooltip says "Show in Finder" on a Mac, "Show in File Explorer" on Windows, or "Show in folder" on Linux. The file manager opens the data folder of that library.

To find the file of one book, see [Find the file of a book on your computer](@/help/find-the-file-of-a-book-on-your-computer.md).

## Your own file

Your file stays where it was, and Readwyn does not change it. Readwyn works with its own copy, so you can move or delete your file after the add. Readwyn never writes the details of a book into a file: a change in "Edit details" stays in the library.

## The folders of Readwyn

Each library has a data folder in the folder `Libraries` of the app folder:

- macOS: `~/Library/Application Support/readwyn/`. In the Mac App Store version: `~/Library/Containers/com.readwyn.Readwyn/Data/Library/Application Support/readwyn/`.
- Windows: `%LOCALAPPDATA%\Readwyn\`.
- Linux: `~/.local/share/readwyn/`. The folder `.local` is hidden in most file managers.

In the data folder, the book files and the covers are in the folder `blobs`. Each file has a name made from its content, not from its title, and Readwyn stores a file with the same content only once. Do not rename or change these files.

## A book that you remove

"Remove from library…" takes the book out of the library ([Remove a book from your library](@/help/remove-a-book-from-your-library.md)). Its files stay in the data folder until you click "Free space" for the library in Settings › Libraries. Free space deletes the removed books for good: see [Free the space of removed books](@/help/compact-a-library-to-free-space.md).

## Back up your books

- Back up the data folder of each library.
- Back up these items of the app folder too: the folder `My Words`, the folder `fonts` (the fonts that you added to the reader), and the file `owner-id`.
- Close Readwyn before the backup. If "Readwyn server" is on, it keeps the libraries open after Readwyn closes: turn it off in Settings › Other devices first, and turn it on again after the backup.
- Readwyn does not run or check backups for you.

## When you remove the app

On Linux, the removal of the package keeps the libraries and the settings in your home folder. On Windows, the removal of the app keeps the folders of Readwyn.
