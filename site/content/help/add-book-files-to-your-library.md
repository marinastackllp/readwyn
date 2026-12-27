+++
title = "Add book files to your library · Readwyn Help"
description = "Add EPUB, MOBI, AZW3, PDF, OEB, and comic files from your computer to a Readwyn library, and see what came in."
weight = 10
[extra]
heading = "Add book files to your library"
area = "adding-books"
+++

Do this when you have book files on your computer, for example in your Downloads folder. If you use calibre, [import your calibre library](@/help/import-your-calibre-library.md): an import goes into a new library or into one of your libraries.

1. Click "Add books" at the top of the library, or press ⌘O on a Mac and Ctrl+O on Windows and Linux. In an empty library, you can also click "Choose files…" on the page "Welcome to Readwyn".
2. In the file dialog, go to the folder that holds your books. The dialog opens in your Downloads folder, or in the folder of the books that you added last.
3. Select one or more book files. Readwyn adds files, not a folder: open the folder and select the files in it.
4. Click "Add".
5. While Readwyn adds the files, the message at the bottom of the window counts them, for example "Adding book 3 of 12", with a bar that fills. A file in an older format shows "Converting book 3 of 12 to EPUB 3" while Readwyn makes its EPUB 3 copy. You can go on using Readwyn meanwhile.
6. Read the message that says what came in, for example "Added 2 books to Home library. 1 file skipped." Click "Dismiss" to close it.

{{<plate screen="added" alt="The library after an add: the two new books come first, the line Sorted by date added, newest first, shows beside Filter and Sort, and the message says Added 2 books to Home library. 1 file skipped." caption="New books come first, with a ring around each one." system="help" w={1280} h={800} />}}

The small arrow next to "Add books" opens a menu with the same "Choose files…", with "Import from calibre…", and with "Import from Goodreads…" (see [Import your reviews and shelves from Goodreads](@/help/import-your-reviews-and-shelves-from-goodreads.md)). While an e-reader is connected, the menu also has [the import of its books](@/help/bring-the-books-on-your-e-reader-into-readwyn.md). The last item, "Browse Readwyn Classics", opens a page with free classic books: see [Download books from Readwyn Classics](@/help/download-books-from-readwyn-classics.md). On a Mac, File › Add Books… does the same as the button. Windows and Linux have no menu bar: use the button or Ctrl+O.

## What you see after the add

The library shows all your books, newest first. The line "Sorted by date added, newest first" shows beside "Filter", "Sort", and the view buttons, and each new book has a ring. "Filter", "Sort", and the view buttons still work. The search and the filters clear.

This stays while the message shows. When it ends, or when you choose another tab, search, or filter, your earlier sort comes back. If you choose a sort, that sort stays.

## What Readwyn does with your files

- Readwyn copies each file into its own library folder. Your file stays where it was, and Readwyn does not change it ([Where Readwyn keeps your book files](@/help/where-readwyn-keeps-your-book-files.md)).
- Readwyn reads the title, the authors, and the other details from the file. An author that the file writes "Last, First", for example "Thoreau, Henry David", comes in as "Henry David Thoreau".
- A MOBI, AZW3, PDF, OEB, or EPUB 2 file gets an EPUB 3 copy for reading ([Which book files Readwyn can add](@/help/which-book-files-readwyn-can-add.md)).

## A file that did not come in

- "1 already in the library": the library has a file with exactly the same content. Readwyn does not add it again.
- A file that looks like a book of your library does not come in at once. Readwyn asks you what to do with it ([Add a book that you already have](@/help/add-a-book-that-you-already-have.md)).
- A comic archive without page images is skipped: "Skipped “no-pages.cbz”: it has no page images."
- A file that Readwyn cannot read is named with its reason, for example "notes.pdf failed:" and the reason.

## A book with a poor title

If a file has no title, Readwyn makes one from the file name. For example, "the-first-six-books-of-euclid-pg21076" becomes "The first six books of euclid". A book without an author shows "Unknown author" on its page.

To correct the details, see [Correct the details of a book](@/help/correct-the-details-of-a-book.md). Clean up lists the books with missing details: see [Fill in the missing details of many books](@/help/fill-in-the-missing-details-of-many-books.md).

## A book file that you opened from your file manager

A double click on a book file in Finder (macOS) or in the file manager (Linux) opens it in Readwyn if Readwyn is the default app for its type. If another app is the default, for example for a PDF, right-click the file and choose Readwyn under "Open With". On Windows, choose Readwyn under "Open with" in File Explorer.

If the book is in no library, the reader shows "Not in your library" and the button "Add to" with the name of your library, for example "Add to Home library". Until you click it, Readwyn saves nothing: "Your place is not saved until you add this book". After the add, you stay at the same place, and Readwyn saves it from then on.

## The libraries of another computer

If you [use the libraries of another computer](@/help/use-the-libraries-of-another-computer.md) (the app says "another device"), adding books needs the Admin level on that device. Without it, the library has no "Add books" button, and a drop of files shows "This computer can’t add books" ("This Mac can’t add books" on a Mac).
