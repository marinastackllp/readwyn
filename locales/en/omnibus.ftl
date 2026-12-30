## The merge of books into one book and the split of a book: crates/ryn-view/src/omnibus/,
## crates/ryn-ui/src/omnibus/, and the boards EpubMerge.dc.html and EpubSplit.dc.html of
## design/quire/. "shown" is a count with a group separator.

# A count of books and a count of pages, in the other texts.
omnibus-books = { $count ->
    [one] 1 book
   *[other] { $shown } books
}
omnibus-pages = { $count ->
    [one] 1 page
   *[other] { $shown } pages
}
omnibus-more-actions = More actions
omnibus-cancel = Cancel

### The merge sheet.

# The item of the "…" menu of the selection bar, and its second line.
omnibus-merge-menu = Merge into one book…
omnibus-merge-line = A new book from the { $books }
omnibus-merge-needs-epub = Each book needs an EPUB
# The second line of the item while fewer than two books of the selection show.
omnibus-merge-needs-two = Select two or more books
# The status while the app reads the books.
omnibus-reading-books = Reading the books
omnibus-merge-title = Merge into one book
# The heading with more than two authors: "4 books · Ann, Bo and 2 other authors".
omnibus-heading-many-authors = { $books } · { $first }, { $second } and { $others ->
    [one] 1 other author
   *[other] { $others } other authors
}
omnibus-books-in-order = Books, in order
omnibus-move-up = Move up
omnibus-move-down = Move down
omnibus-title = Title
omnibus-authors = Authors
omnibus-add-author = Add author
omnibus-series = Series
# The placeholder of the series.
omnibus-series-none = None
omnibus-number = Number in series
omnibus-change-cover = Change cover
omnibus-no-cover = No cover
omnibus-cover-of = The cover of { $title }
omnibus-cover-pages = Start each book with its cover
omnibus-cover-pages-line = Each book opens on its own cover page.
omnibus-remove-books = Remove the merged books
# The line under the switch. "go" means that the books leave the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-books-on = On: the { $count } books go, with their highlights, progress, and reads.
omnibus-remove-books-off = Off: the { $count } books stay, with their highlights, progress, and reads.
omnibus-summary = The new book gets one EPUB with a contents entry for each book.
omnibus-summary-pages = The new book gets one EPUB with a contents entry for each book. About { $pages }.
# The button: "Merge 3 books".
omnibus-merge = Merge { $books }
omnibus-title-needed = Give the new book a title.
omnibus-number-invalid = The number in the series is not a number. Enter a number, for example 2 or 2.5.
# The status while the app merges.
omnibus-merging = Merging the books
omnibus-merged = Merged { $books } into “{ $title }”.

### The split sheet.

# The status while the app reads the contents.
omnibus-reading-contents = Reading the contents
omnibus-no-entry-to-split = This book has no contents entry to split at.
omnibus-split-title = Split into books
# "Check" means: tick the box of an entry in the contents.
omnibus-split-help = Check each entry that starts a new book. A book runs to the next checked entry. Each new book gets the authors of this book, and no cover.
# The placeholder of the title of a new book.
omnibus-part-title = Title of the new book
# The spoken description of an entry after Return on its name: it is ticked now, and the title
# field stands in the place of the name.
omnibus-part-checked-spoken = Checked. Tab goes to the title of the new book.
# The count of a checked entry: "Book 2 · ~120 pages".
omnibus-split-count = Book { $number } · ~{ $pages }
omnibus-before-entry = { $entry } comes before the first checked entry: it is in no new book.
omnibus-before-text = The text before the first checked entry is in no new book.
omnibus-before-entries = The entries before the first checked entry are in no new book.
omnibus-remove-source = Remove the source book
# The line under the switch. "goes" means that the book leaves the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-source-on = On: { $title } goes, with its highlights, progress, and reads.
omnibus-remove-source-off = Off: { $title } stays, with its highlights, progress, and reads.
omnibus-new-books = { $count ->
    [one] 1 new book.
   *[other] { $shown } new books.
}
omnibus-note-source-goes = The source book goes.
omnibus-note-source-stays = The source book does not change.
# The button: "Split into 3 books".
omnibus-split = Split into { $books }
# The error if no entry is ticked. "Check" means: tick the box of an entry.
omnibus-check-an-entry = Check an entry to start a new book.
omnibus-part-title-needed = Give the book of “{ $entry }” a title.
# The status while the app splits.
omnibus-splitting = Splitting the book
omnibus-made = Made { $books } from “{ $title }”.
# The error of the sheet that splits a book.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
omnibus-contents-not-loaded = The contents of the book did not load. { $reason }
# The error of the sheet that merges books into one.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
omnibus-not-merged = The books were not merged. { $reason }
# The error of the sheet that splits a book.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
omnibus-not-split = The book was not split. { $reason }
