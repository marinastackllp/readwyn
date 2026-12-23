## The warnings of an import from calibre: crates/ryn-importer. The report of the import
## shows them (the boards Import*.dc.html of design/quire/). Each warning about a book starts
## with the title of the book and its number in calibre: "Middlemarch (12): …". A warning
## about the whole library names the table or the column of the calibre database.

importer-format-skipped = { $title } ({ $id }): Das Format { $format } wird nicht unterstützt und wurde übersprungen
importer-file-outside = { $title } ({ $id }): Die Datei { $path } liegt außerhalb der calibre-Bibliothek und wurde übersprungen
importer-file-missing = { $title } ({ $id }): Die Datei { $path } fehlt
# The book has two files of formats that Readwyn reads as one (for example a MOBI and an
# AZW3), and Readwyn keeps one file of each format. $file is the file that the import
# skipped, and $kept is the file that the book keeps.
importer-format-same = { $title } ({ $id }): Die Datei { $file } wurde übersprungen: Das Buch behält eine Datei seines Formats, { $kept }
importer-file-repeated = { $title } ({ $id }): Die Datei { $path } ist dieselbe Datei wie ein anderes Format des Buchs und wurde übersprungen
importer-file-not-a-book = { $title } ({ $id }): Die Datei { $path } ist kein Buch im Format { $format } und wurde übersprungen
importer-cover-skipped = { $why ->
    [not-image] { $title } ({ $id }): cover.jpg ist kein Bild
    [too-large] { $title } ({ $id }): cover.jpg ist größer als { $size } MB und wurde übersprungen
    [outside] { $title } ({ $id }): cover.jpg liegt außerhalb der calibre-Bibliothek und wurde übersprungen
    [not-a-file] { $title } ({ $id }): cover.jpg ist keine Datei und wurde übersprungen
   *[missing] { $title } ({ $id }): cover.jpg fehlt
}
# The book is on more than one Goodreads shelf that is a reading status ("read",
# "currently-reading"), and a book can be on only one. $shelves lists these shelves, and
# $kept is the status that the import kept.
importer-exclusive-shelves = { $title } ({ $id }): mehrere exklusive Regale { $shelves }; behalten: { $kept }
importer-review-skipped = { $title } ({ $id }): Die Goodreads-Rezension ist größer als { $size } MB und wurde übersprungen
importer-description-cut = { $title } ({ $id }): Die Beschreibung ist länger als { $size } MB und wurde gekürzt
importer-description-skipped = { $title } ({ $id }): Die Beschreibung kann nicht gelesen werden und wurde übersprungen
importer-column-value-skipped = { $title } ({ $id }): Der Wert der benutzerdefinierten Spalte { $column } ist zu groß und wurde übersprungen
importer-shelves-cut = { $title } ({ $id }): Das Buch ist in { $count } Goodreads-Regalen und behält die ersten { $kept }
importer-book-number-changed = { $title } ({ $id }): Die Nummer in calibre liegt außerhalb des gültigen Bereichs, daher erhält das Buch die Nummer { $number }
# The last warning of a book with more warnings than the report shows.
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }): 1 weitere Warnung zum Buch wird nicht angezeigt
   *[other] { $title } ({ $id }): { $count } weitere Warnungen zum Buch werden nicht angezeigt
}
importer-table-skipped = Die Tabelle { $table } der calibre-Datenbank kann nicht gelesen werden; der Import läuft ohne sie weiter
importer-column-skipped = Die benutzerdefinierte Spalte { $column } der calibre-Datenbank kann nicht gelesen werden; der Import läuft ohne sie weiter
# A column that the calibre database computes from an expression (a generated column): the import reads no such column.
importer-column-computed = Die Spalte { $column } der Tabelle { $table } der calibre-Datenbank berechnet ihre Werte; der Import läuft ohne sie weiter
# The error of a scan or an import: calibre or the computer stopped while calibre changed its
# database, and only calibre can end that change.
importer-library-unfinished = Die calibre-Bibliothek wurde nicht gelesen, weil calibre mitten in einer Änderung beendet wurde. Öffne die Bibliothek in calibre und versuche es dann erneut.
