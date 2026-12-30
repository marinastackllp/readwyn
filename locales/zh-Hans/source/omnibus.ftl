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

omnibus-merge-menu = Merge into one book…
omnibus-merge-line = A new book from the { $books }
omnibus-merge-needs-epub = Each book needs an EPUB
omnibus-merge-needs-two = Select two or more books
omnibus-reading-books = Reading the books
omnibus-merge-title = Merge into one book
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
omnibus-series-none = None
omnibus-number = Number in series
omnibus-change-cover = Change cover
omnibus-no-cover = No cover
omnibus-cover-of = The cover of { $title }
omnibus-cover-pages = Start each book with its cover
omnibus-cover-pages-line = Each book opens on its own cover page.
omnibus-remove-books = Remove the merged books
omnibus-remove-books-on = On: the { $count } books go, with their highlights, progress, and reads.
omnibus-remove-books-off = Off: the { $count } books stay, with their highlights, progress, and reads.
omnibus-summary = The new book gets one EPUB with a contents entry for each book.
omnibus-summary-pages = The new book gets one EPUB with a contents entry for each book. About { $pages }.
omnibus-merge = Merge { $books }
omnibus-title-needed = Give the new book a title.
omnibus-number-invalid = The number in the series is not a number. Enter a number, for example 2 or 2.5.
omnibus-merging = Merging the books
omnibus-merged = Merged { $books } into “{ $title }”.

omnibus-reading-contents = Reading the contents
omnibus-no-entry-to-split = This book has no contents entry to split at.
omnibus-split-title = Split into books
omnibus-split-help = Check each entry that starts a new book. A book runs to the next checked entry. Each new book gets the authors of this book, and no cover.
omnibus-part-title = Title of the new book
omnibus-part-checked-spoken = Checked. Tab goes to the title of the new book.
omnibus-split-count = Book { $number } · ~{ $pages }
omnibus-before-entry = { $entry } comes before the first checked entry: it is in no new book.
omnibus-before-text = The text before the first checked entry is in no new book.
omnibus-before-entries = The entries before the first checked entry are in no new book.
omnibus-remove-source = Remove the source book
omnibus-remove-source-on = On: { $title } goes, with its highlights, progress, and reads.
omnibus-remove-source-off = Off: { $title } stays, with its highlights, progress, and reads.
omnibus-new-books = { $count ->
    [one] 1 new book.
   *[other] { $shown } new books.
}
omnibus-note-source-goes = The source book goes.
omnibus-note-source-stays = The source book does not change.
omnibus-split = Split into { $books }
omnibus-check-an-entry = Check an entry to start a new book.
omnibus-part-title-needed = Give the book of “{ $entry }” a title.
omnibus-splitting = Splitting the book
omnibus-made = Made { $books } from “{ $title }”.
omnibus-contents-not-loaded = The contents of the book did not load. { $reason }
omnibus-not-merged = The books were not merged. { $reason }
omnibus-not-split = The book was not split. { $reason }
