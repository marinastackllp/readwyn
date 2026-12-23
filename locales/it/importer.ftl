## The warnings of an import from calibre: crates/ryn-importer. The report of the import
## shows them (the boards Import*.dc.html of design/quire/). Each warning about a book starts
## with the title of the book and its number in calibre: "Middlemarch (12): …". A warning
## about the whole library names the table or the column of the calibre database.

importer-format-skipped = { $title } ({ $id }): il formato { $format } non è supportato ed è stato saltato
importer-file-outside = { $title } ({ $id }): il file { $path } è fuori dalla biblioteca di calibre ed è stato saltato
importer-file-missing = { $title } ({ $id }): il file { $path } manca
# The book has two files of formats that Readwyn reads as one (for example a MOBI and an
# AZW3), and Readwyn keeps one file of each format. $file is the file that the import
# skipped, and $kept is the file that the book keeps.
importer-format-same = { $title } ({ $id }): il file { $file } è stato saltato: il libro conserva un solo file del suo formato, { $kept }
importer-file-repeated = { $title } ({ $id }): il file { $path } è lo stesso file di un altro formato del libro ed è stato saltato
importer-file-not-a-book = { $title } ({ $id }): il file { $path } non è un libro { $format } ed è stato saltato
importer-cover-skipped = { $why ->
    [not-image] { $title } ({ $id }): il file cover.jpg non è un’immagine
    [too-large] { $title } ({ $id }): il file cover.jpg supera { $size } MB ed è stato saltato
    [outside] { $title } ({ $id }): il file cover.jpg è fuori dalla biblioteca di calibre ed è stato saltato
    [not-a-file] { $title } ({ $id }): cover.jpg non è un file ed è stato saltato
   *[missing] { $title } ({ $id }): il file cover.jpg manca
}
# The book is on more than one Goodreads shelf that is a reading status ("read",
# "currently-reading"), and a book can be on only one. $shelves lists these shelves, and
# $kept is the status that the import kept.
importer-exclusive-shelves = { $title } ({ $id }): il libro è su più scaffali esclusivi { $shelves }; stato conservato: { $kept }
importer-review-skipped = { $title } ({ $id }): la recensione di Goodreads supera { $size } MB ed è stata saltata
importer-description-cut = { $title } ({ $id }): la descrizione supera { $size } MB ed è stata troncata
importer-description-skipped = { $title } ({ $id }): la descrizione non può essere letta ed è stata saltata
importer-column-value-skipped = { $title } ({ $id }): il valore della colonna personalizzata { $column } è troppo grande ed è stato saltato
importer-shelves-cut = { $title } ({ $id }): il libro è su { $count } scaffali di Goodreads e conserva i primi { $kept }
importer-book-number-changed = { $title } ({ $id }): il numero in calibre è fuori dall’intervallo consentito, quindi il libro riceve il numero { $number }
# The last warning of a book with more warnings than the report shows.
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }): 1 altra avvertenza sul libro non viene mostrata
    [many] { $title } ({ $id }): altre { $count } di avvertenze sul libro non vengono mostrate
   *[other] { $title } ({ $id }): altre { $count } avvertenze sul libro non vengono mostrate
}
importer-table-skipped = Impossibile leggere la tabella { $table } del database di calibre; l’importazione continua senza di essa
importer-column-skipped = Impossibile leggere la colonna personalizzata { $column } del database di calibre; l’importazione continua senza di essa
# A column that the calibre database computes from an expression (a generated column): the import reads no such column.
importer-column-computed = La colonna { $column } della tabella { $table } del database di calibre calcola i propri valori; l’importazione continua senza di essa
# The error of a scan or an import: calibre or the computer stopped while calibre changed its
# database, and only calibre can end that change.
importer-library-unfinished = La biblioteca di calibre non è stata letta, perché calibre si è interrotto nel mezzo di una modifica. Apri la biblioteca in calibre, poi riprova.
