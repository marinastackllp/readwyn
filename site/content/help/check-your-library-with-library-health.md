+++
title = "Check your library with Clean up · Readwyn Help"
description = "Open Clean up to find the books that are in your library twice, the books with missing details or small covers, and the books whose files are broken."
weight = 10
[extra]
heading = "Check your library with Clean up"
area = "health"
+++

Open Clean up when your library has grown, or after an import from calibre. It lists the books that look like the same book and the books whose details or files need work, most of them with a way to fix it.

1. In the sidebar, click "Clean up" (on a Mac, Go › Clean Up opens it too). The number next to it counts the problems that it found.
2. Click "Duplicates" for the books that look like the same book, or "Checks" for the other problems. Each tab shows its count.
3. In "Checks", click a check in the list at the left, for example "Missing details". Its books show at the right, or "Nothing to fix." if it found none.
4. Read the line under each book: it says what is wrong, for example "No description, ISBN".
5. Click the button of the fix, for example "Edit details" or "Fix case…". Nothing changes until you save.
6. If a finding is not a problem for you, click "Ignore for this book". The book leaves the list, and the line under the check counts it as ignored.

{{<plate screen="health-checks" alt="Clean up with the tab Checks open: the checks in four groups at the left with their counts, and the books of Missing details at the right, each with Ignore for this book, Fetch details, and Edit details." caption="The checks at the left, the books of the chosen check at the right." system="help" w={1280} h={800} />}}

## The checks and their fixes

| Group | Check | What it finds | Fix |
|---|---|---|---|
| Details | "Missing details" | A book with no value in a field that you count, for example no description. | "Fetch details", "Edit details", or "Fetch missing details…" for all of them: see [Fill in the missing details of many books](@/help/fill-in-the-missing-details-of-many-books.md). |
| Details | "Small cover" | A cover less than 870 pixels high. | "Fetch a cover", "Edit details", or "Find better covers…": see [Replace small covers from Clean up](@/help/replace-small-covers-from-library-health.md). |
| Details | "Invalid ISBN" | An ISBN with the wrong length, a wrong check digit, or a number that no book has, such as "0000000000". | "Edit details" |
| Series | "Gap in a series", "Same number twice", "Series order", "Series in the title" | Missing or doubled numbers, numbers against the published dates, and series information in a title. | See [Fix gaps and mistakes in a series](@/help/fix-gaps-and-mistakes-in-a-series.md). |
| Names | "Capitalisation" | A title or an author all in capitals or all in lower case. | "Fix case…": see [Fix titles and authors written in capitals](@/help/fix-titles-and-authors-written-in-capitals.md). |
| Names | "One author, two spellings" | One author written two ways, for example "Austen, Jane" and "Jane Austen". | "Use one name…": see [Use one spelling for an author](@/help/use-one-spelling-for-an-author.md). |
| Files | "Did not convert", "Converted in part", "Broken EPUB", "DRM" | A file that did not convert, a file whose EPUB 3 copy leaves out a part of it, an EPUB that does not open or has missing or extra files, or an EPUB with DRM. | No button: see [Find the books whose file did not convert](@/help/find-the-books-whose-file-did-not-convert.md). |

Two books with the same valid ISBN show under "Duplicates", not under "Checks": see [Combine two copies of the same book](@/help/merge-two-copies-of-the-same-book.md).

## When the counts change

While Clean up shows a library of this computer, Readwyn reads the files of the library in the background. It says so with a line such as "Reading the files of the library: 1,204 left." Until that line goes, the counts of the checks, of "Duplicates", and of the sidebar can still change. Readwyn reads each file once, and again after an update that changes the checks. If a file does not read, for example because it is missing or the disk has a fault, the line says "1 file is not read yet. The checks leave it out." Readwyn tries that file again the next time that you open Clean up.

On the libraries of another computer, this computer does not read the files: the other computer reads them when Clean up opens on it. Until then, a line such as "66 files are not read yet." says how many files the checks leave out. "Small cover", "Broken EPUB", and "DRM" then show "–" instead of 0, and "Nothing found in the files read so far." instead of "Nothing to fix.", because the files that are not read can still have problems.

## Ignored findings

"Ignore for this book" is saved with the library. Every computer that shows this library ignores the finding too.

To see the ignored findings of a check, click the button under its findings that counts them, for example "Show 2 ignored". To bring a finding back, click "Show again" on it: the book goes back to the list of the check. "Hide ignored" closes the list.

## Long lists

"Duplicates" shows at most 200 groups, and a check shows its first 500 books. The line under the check then ends with "The first 500 show."

## If a button is missing

On the libraries of another computer, that computer gives you an access level. With the level Read you see Clean up, but not the buttons that change books: "Combine copies…", "Not duplicates", "Ignore for this book", "Show again", the fixes, and the fetches need the level Admin. With the level Guest, the sidebar does not show "Clean up".
