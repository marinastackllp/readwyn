## The warnings of an import from calibre: crates/ryn-importer. The report of the import
## shows them (the boards Import*.dc.html of design/quire/). Each warning about a book starts
## with the title of the book and its number in calibre: "Middlemarch (12): …". A warning
## about the whole library names the table or the column of the calibre database.

importer-format-skipped = { $title } ({ $id }): formaat { $format } wordt niet ondersteund en is overgeslagen
importer-file-outside = { $title } ({ $id }): bestand { $path } staat buiten de calibre-bibliotheek en is overgeslagen
importer-file-missing = { $title } ({ $id }): bestand { $path } ontbreekt
# The book has two files of formats that Readwyn reads as one (for example a MOBI and an
# AZW3), and Readwyn keeps one file of each format. $file is the file that the import
# skipped, and $kept is the file that the book keeps.
importer-format-same = { $title } ({ $id }): bestand { $file } is overgeslagen, want het boek behoudt één bestand van dit formaat ({ $kept })
importer-file-repeated = { $title } ({ $id }): bestand { $path } is hetzelfde bestand als een ander formaat van het boek en is overgeslagen
importer-file-not-a-book = { $title } ({ $id }): bestand { $path } is geen boek in het formaat { $format } en is overgeslagen
importer-cover-skipped = { $why ->
    [not-image] { $title } ({ $id }): cover.jpg is geen afbeelding
    [too-large] { $title } ({ $id }): cover.jpg is groter dan { $size } MB en is overgeslagen
    [outside] { $title } ({ $id }): cover.jpg staat buiten de calibre-bibliotheek en is overgeslagen
    [not-a-file] { $title } ({ $id }): cover.jpg is geen bestand en is overgeslagen
   *[missing] { $title } ({ $id }): cover.jpg ontbreekt
}
# The book is on more than one Goodreads shelf that is a reading status ("read",
# "currently-reading"), and a book can be on only one. $shelves lists these shelves, and
# $kept is the status that the import kept.
importer-exclusive-shelves = { $title } ({ $id }): meerdere exclusieve planken { $shelves }; behouden: { $kept }
importer-review-skipped = { $title } ({ $id }): de Goodreads-recensie is groter dan { $size } MB en is overgeslagen
importer-description-cut = { $title } ({ $id }): de beschrijving is langer dan { $size } MB en is ingekort
importer-description-skipped = { $title } ({ $id }): de beschrijving kan niet worden gelezen en is overgeslagen
importer-column-value-skipped = { $title } ({ $id }): de waarde van de aangepaste kolom { $column } is te groot en is overgeslagen
importer-shelves-cut = { $title } ({ $id }): het boek staat op { $count } Goodreads-planken en behoudt de eerste { $kept }
importer-book-number-changed = { $title } ({ $id }): het nummer in calibre valt buiten het bereik, dus het boek krijgt het nummer { $number }
# The last warning of a book with more warnings than the report shows.
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }): nog 1 waarschuwing over het boek wordt niet getoond
   *[other] { $title } ({ $id }): nog { $count } waarschuwingen over het boek worden niet getoond
}
importer-table-skipped = De tabel { $table } van de calibre-database kan niet worden gelezen; de import gaat zonder deze tabel verder
importer-column-skipped = De aangepaste kolom { $column } van de calibre-database kan niet worden gelezen; de import gaat zonder deze kolom verder
# A column that the calibre database computes from an expression (a generated column): the import reads no such column.
importer-column-computed = De kolom { $column } van de tabel { $table } van de calibre-database berekent zijn waarden zelf; de import gaat zonder deze kolom verder
# The error of a scan or an import: calibre or the computer stopped while calibre changed its
# database, and only calibre can end that change.
importer-library-unfinished = De calibre-bibliotheek is niet gelezen, omdat calibre midden in een wijziging is gestopt. Open de bibliotheek in calibre en probeer het opnieuw.
