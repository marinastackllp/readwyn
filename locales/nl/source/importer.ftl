## The warnings of an import from calibre: crates/ryn-importer. The report of the import
## shows them (the boards Import*.dc.html of design/quire/). Each warning about a book starts
## with the title of the book and its number in calibre: "Middlemarch (12): …". A warning
## about the whole library names the table or the column of the calibre database.

importer-format-skipped = { $title } ({ $id }): format { $format } is not supported and was skipped
importer-file-outside = { $title } ({ $id }): file { $path } is outside the calibre library and was skipped
importer-file-missing = { $title } ({ $id }): file { $path } is missing
# The book has two files of formats that Readwyn reads as one (for example a MOBI and an
# AZW3), and Readwyn keeps one file of each format. $file is the file that the import
# skipped, and $kept is the file that the book keeps.
importer-format-same = { $title } ({ $id }): file { $file } was skipped: the book keeps one file of its format, { $kept }
importer-file-repeated = { $title } ({ $id }): file { $path } is the same file as another format of the book and was skipped
importer-file-not-a-book = { $title } ({ $id }): file { $path } is not a { $format } book and was skipped
importer-cover-skipped = { $why ->
    [not-image] { $title } ({ $id }): cover.jpg is not an image
    [too-large] { $title } ({ $id }): cover.jpg is larger than { $size } MB and was skipped
    [outside] { $title } ({ $id }): cover.jpg is outside the calibre library and was skipped
    [not-a-file] { $title } ({ $id }): cover.jpg is not a file and was skipped
   *[missing] { $title } ({ $id }): cover.jpg is missing
}
# The book is on more than one Goodreads shelf that is a reading status ("read",
# "currently-reading"), and a book can be on only one. $shelves lists these shelves, and
# $kept is the status that the import kept.
importer-exclusive-shelves = { $title } ({ $id }): several exclusive shelves { $shelves }; kept { $kept }
importer-review-skipped = { $title } ({ $id }): the Goodreads review is larger than { $size } MB and was skipped
importer-description-cut = { $title } ({ $id }): the description is longer than { $size } MB and was cut
importer-description-skipped = { $title } ({ $id }): the description cannot be read and was skipped
importer-column-value-skipped = { $title } ({ $id }): the value of the custom column { $column } is too large and was skipped
importer-shelves-cut = { $title } ({ $id }): the book is on { $count } Goodreads shelves and keeps the first { $kept }
importer-book-number-changed = { $title } ({ $id }): the number in calibre is out of range, so the book gets the number { $number }
# The last warning of a book with more warnings than the report shows.
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }): 1 more warning about the book is not shown
   *[other] { $title } ({ $id }): { $count } more warnings about the book are not shown
}
importer-table-skipped = The table { $table } of the calibre database cannot be read; the import goes on without it
importer-column-skipped = The custom column { $column } of the calibre database cannot be read; the import goes on without it
# A column that the calibre database computes from an expression (a generated column): the import reads no such column.
importer-column-computed = The column { $column } of the table { $table } of the calibre database computes its values; the import goes on without it
# The error of a scan or an import: calibre or the computer stopped while calibre changed its
# database, and only calibre can end that change.
importer-library-unfinished = The calibre library was not read, because calibre stopped in the middle of a change. Open the library in calibre, then try again.
