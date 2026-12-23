## The warnings of an import from calibre: crates/ryn-importer. The report of the import
## shows them (the boards Import*.dc.html of design/quire/). Each warning about a book starts
## with the title of the book and its number in calibre: "Middlemarch (12): …". A warning
## about the whole library names the table or the column of the calibre database.

importer-format-skipped = { $title } ({ $id }): format { $format } nie jest obsługiwany i został pominięty
importer-file-outside = { $title } ({ $id }): plik { $path } jest poza biblioteką calibre i został pominięty
importer-file-missing = { $title } ({ $id }): brak pliku { $path }
# The book has two files of formats that Readwyn reads as one (for example a MOBI and an
# AZW3), and Readwyn keeps one file of each format. $file is the file that the import
# skipped, and $kept is the file that the book keeps.
importer-format-same = { $title } ({ $id }): plik { $file } został pominięty: książka zachowuje jeden plik danego formatu, { $kept }
importer-file-repeated = { $title } ({ $id }): plik { $path } to ten sam plik co inny format książki i został pominięty
importer-file-not-a-book = { $title } ({ $id }): plik { $path } nie jest książką w formacie { $format } i został pominięty
importer-cover-skipped = { $why ->
    [not-image] { $title } ({ $id }): plik cover.jpg nie jest obrazem
    [too-large] { $title } ({ $id }): plik cover.jpg jest większy niż { $size } MB i został pominięty
    [outside] { $title } ({ $id }): plik cover.jpg jest poza biblioteką calibre i został pominięty
    [not-a-file] { $title } ({ $id }): cover.jpg nie jest plikiem i został pominięty
   *[missing] { $title } ({ $id }): brak pliku cover.jpg
}
# The book is on more than one Goodreads shelf that is a reading status ("read",
# "currently-reading"), and a book can be on only one. $shelves lists these shelves, and
# $kept is the status that the import kept.
importer-exclusive-shelves = { $title } ({ $id }): kilka wykluczających się półek: { $shelves }; zachowano: { $kept }
importer-review-skipped = { $title } ({ $id }): recenzja Goodreads ma ponad { $size } MB i została pominięta
importer-description-cut = { $title } ({ $id }): opis ma ponad { $size } MB i został skrócony
importer-description-skipped = { $title } ({ $id }): opisu nie można odczytać i został pominięty
importer-column-value-skipped = { $title } ({ $id }): wartość własnej kolumny { $column } jest zbyt duża i została pominięta
importer-shelves-cut = { $title } ({ $id }): książka jest na { $count } półkach Goodreads, zachowano pierwsze { $kept }
importer-book-number-changed = { $title } ({ $id }): numer w calibre jest poza zakresem, więc książka otrzymuje numer { $number }
# The last warning of a book with more warnings than the report shows.
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }): nie pokazano 1 kolejnego ostrzeżenia dotyczącego książki
    [few] { $title } ({ $id }): nie pokazano { $count } kolejnych ostrzeżeń dotyczących książki
    [many] { $title } ({ $id }): nie pokazano { $count } kolejnych ostrzeżeń dotyczących książki
   *[other] { $title } ({ $id }): nie pokazano { $count } kolejnego ostrzeżenia dotyczącego książki
}
importer-table-skipped = Nie można odczytać tabeli { $table } bazy danych calibre; import przebiega bez niej
importer-column-skipped = Nie można odczytać własnej kolumny { $column } bazy danych calibre; import przebiega bez niej
# A column that the calibre database computes from an expression (a generated column): the import reads no such column.
importer-column-computed = Kolumna { $column } tabeli { $table } bazy danych calibre oblicza swoje wartości; import przebiega bez niej
# The error of a scan or an import: calibre or the computer stopped while calibre changed its
# database, and only calibre can end that change.
importer-library-unfinished = Biblioteka calibre nie została odczytana, ponieważ program calibre zatrzymał się w trakcie wprowadzania zmiany. Otwórz bibliotekę w calibre, a potem spróbuj ponownie.
