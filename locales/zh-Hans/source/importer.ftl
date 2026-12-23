importer-format-skipped = { $title } ({ $id }): format { $format } is not supported and was skipped
importer-file-outside = { $title } ({ $id }): file { $path } is outside the calibre library and was skipped
importer-file-missing = { $title } ({ $id }): file { $path } is missing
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
importer-exclusive-shelves = { $title } ({ $id }): several exclusive shelves { $shelves }; kept { $kept }
importer-review-skipped = { $title } ({ $id }): the Goodreads review is larger than { $size } MB and was skipped
importer-description-cut = { $title } ({ $id }): the description is longer than { $size } MB and was cut
importer-description-skipped = { $title } ({ $id }): the description cannot be read and was skipped
importer-column-value-skipped = { $title } ({ $id }): the value of the custom column { $column } is too large and was skipped
importer-shelves-cut = { $title } ({ $id }): the book is on { $count } Goodreads shelves and keeps the first { $kept }
importer-book-number-changed = { $title } ({ $id }): the number in calibre is out of range, so the book gets the number { $number }
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }): 1 more warning about the book is not shown
   *[other] { $title } ({ $id }): { $count } more warnings about the book are not shown
}
importer-table-skipped = The table { $table } of the calibre database cannot be read; the import goes on without it
importer-column-skipped = The custom column { $column } of the calibre database cannot be read; the import goes on without it
importer-column-computed = The column { $column } of the table { $table } of the calibre database computes its values; the import goes on without it
importer-library-unfinished = The calibre library was not read, because calibre stopped in the middle of a change. Open the library in calibre, then try again.
