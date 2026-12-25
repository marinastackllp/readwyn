+++
title = "Change the cover of a book · Readwyn Help"
description = "Give a book a better cover: an image file, a pasted image, the cover in the book file, or a cover from Open Library or Google Books."
weight = 70
[extra]
heading = "Change the cover of a book"
area = "book-page"
+++

Change the cover when a book has no cover, a small cover, or the wrong one.

1. [Open the page of the book](@/help/open-the-page-of-a-book.md), and click "Edit details".
2. Under the cover, click "Change cover".
3. Choose "Choose an image…" (⌘O on a Mac, Ctrl+O on Windows and Linux) or "Paste image" (⌘V on a Mac, Ctrl+V on Windows and Linux). You can also choose "Use the cover in the book file", or a source under "Fetch a cover": "From Open Library" or "From Google Books".
4. Check the new cover. It shows "New cover" with "Undo", and a fetched cover also shows its size and the size of the cover now, for example "882 × 1,200, now 320 × 500".
5. Click "Save" with the count of your changes, for example "Save 1 change".

{{<plate screen="covers-fetch" alt="The Edit details sheet with a new cover from Open Library, the line New cover · Open Library with Undo, and the sizes 882 × 1,200, now 320 × 500." caption="A fetched cover shows its size next to the size of the current cover." system="help" w={1280} h={800} />}}

To take the cover away, choose "Remove cover" in step 3. A book without a cover shows a drawn cover with its title.

## Which cover to keep

A source under "Fetch a cover" asks only that source, and the sheet says "Fetching a cover" while it works. "Fetch a cover" always shows the cover that it found, also a smaller one, and you decide. If the found cover is not as tall as the current cover, the sheet says "Smaller than the current cover." Click "Undo" to keep the current cover.

{{<plate screen="covers-fetch-smaller" alt="The Edit details sheet with a new cover from Open Library of 320 × 500, the current cover of 882 × 1,200, and the warning Smaller than the current cover." caption="A new cover that is not as tall as the current cover has a warning." system="help" w={1280} h={800} />}}

"Fetch details" is different ([Fetch the details of a book from the internet](@/help/fetch-the-details-of-a-book-from-the-internet.md)): it proposes a cover only if the book has no cover, or if the new cover is taller and you did not choose the current cover yourself. It takes the tallest cover of Open Library and Google Books. Of two covers of the same height, the cover of Open Library wins.

Readwyn downloads a fetched cover once and keeps it with the book. It does not load the cover from the internet again.

## Which images work

A JPEG, PNG, or GIF image stays as it is. A TIFF, WebP, or BMP image becomes a PNG. An SVG image becomes a PNG of its drawing. If Readwyn shows the libraries of another computer, it makes an image of more than 16 MB smaller.

The library shows every cover at the shape of a book page (2:3). A cover of another shape fills that shape, and its edges are cut off.

## If "Fetch a cover" finds the wrong book or nothing

- Open Library and Google Books search with the title and the authors in the sheet, also before you save. Correct the title or the authors, then fetch the cover again.
- "Open Library has no cover for this book." means that the source found no cover. Try the other source, or use an image file.
- "Open Library is busy. Try again in a few minutes." means that the source gets too many requests now.
- "Readwyn could not reach Open Library. Check the internet connection." means that the request did not reach the source.

## Many books

To look for taller covers for many books at once, see [Find better covers for many books](@/help/find-better-covers-for-many-books.md). No cover changes until you review what it found.
