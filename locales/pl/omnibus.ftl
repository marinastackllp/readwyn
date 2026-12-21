## The merge of books into one book and the split of a book: crates/ryn-view/src/omnibus/,
## crates/ryn-ui/src/omnibus/, and the boards EpubMerge.dc.html and EpubSplit.dc.html of
## design/quire/. "shown" is a count with a group separator.

# A count of books and a count of pages, in the other texts.
omnibus-books = { $count ->
    [one] 1 książka
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}
omnibus-pages = { $count ->
    [one] 1 strona
    [few] { $shown } strony
    [many] { $shown } stron
   *[other] { $shown } strony
}
omnibus-more-actions = Więcej czynności
omnibus-cancel = Anuluj

### The merge sheet.

# The item of the "…" menu of the selection bar, and its second line.
omnibus-merge-menu = Scal w jedną książkę…
omnibus-merge-line = Nowa książka z zaznaczonych ({ $books })
omnibus-merge-needs-epub = Każda książka wymaga pliku EPUB
# The second line of the item while fewer than two books of the selection show.
omnibus-merge-needs-two = Zaznacz co najmniej dwie książki
# The status while the app reads the books.
omnibus-reading-books = Odczytywanie książek
omnibus-merge-title = Scal w jedną książkę
# The heading with more than two authors: "4 books · Ann, Bo and 2 other authors".
omnibus-heading-many-authors = { $books } · { $first }, { $second } i { $others ->
    [one] 1 inny autor
    [few] { $others } innych autorów
    [many] { $others } innych autorów
   *[other] { $others } innego autora
}
omnibus-books-in-order = Książki w kolejności
omnibus-move-up = Przenieś wyżej
omnibus-move-down = Przenieś niżej
omnibus-title = Tytuł
omnibus-authors = Autorzy
omnibus-add-author = Dodaj autora
omnibus-series = Seria
# The placeholder of the series.
omnibus-series-none = Brak
omnibus-number = Numer w serii
omnibus-change-cover = Zmień okładkę
omnibus-no-cover = Brak okładki
omnibus-cover-of = Okładka książki „{ $title }”
omnibus-cover-pages = Zaczynaj każdą książkę od jej okładki
omnibus-cover-pages-line = Każda książka otwiera się na własnej stronie okładki.
omnibus-remove-books = Usuń scalone książki
# The line under the switch. "go" means that the books leave the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-books-on = Wł.: scalane książki ({ $count }) znikają z biblioteki razem z zakreśleniami, postępem i lekturami.
omnibus-remove-books-off = Wył.: scalane książki ({ $count }) zostają razem z zakreśleniami, postępem i lekturami.
omnibus-summary = Nowa książka otrzyma jeden plik EPUB z pozycją spisu treści dla każdej książki.
omnibus-summary-pages = Nowa książka otrzyma jeden plik EPUB z pozycją spisu treści dla każdej książki. Szacowana objętość: { $pages }.
# The button: "Merge 3 books".
omnibus-merge = Scal { $books }
omnibus-title-needed = Nadaj nowej książce tytuł.
omnibus-number-invalid = Numer w serii nie jest liczbą. Wpisz liczbę, na przykład 2 lub 2.5.
# The status while the app merges.
omnibus-merging = Scalanie książek
omnibus-merged = Scalono { $books } w książkę „{ $title }”.

### The split sheet.

# The status while the app reads the contents.
omnibus-reading-contents = Odczytywanie spisu treści
omnibus-no-entry-to-split = Ta książka nie ma pozycji spisu treści, w której można ją podzielić.
omnibus-split-title = Podziel na książki
# "Check" means: tick the box of an entry in the contents.
omnibus-split-help = Zaznacz każdą pozycję, od której zaczyna się nowa książka. Książka sięga do następnej zaznaczonej pozycji. Każda nowa książka otrzymuje autorów tej książki i nie ma okładki.
# The placeholder of the title of a new book.
omnibus-part-title = Tytuł nowej książki
# The count of a checked entry: "Book 2 · ~120 pages".
omnibus-split-count = Książka { $number } · ~{ $pages }
omnibus-before-entry = Pozycja „{ $entry }” jest przed pierwszą zaznaczoną pozycją: nie trafi do żadnej nowej książki.
omnibus-before-text = Tekst przed pierwszą zaznaczoną pozycją nie trafi do żadnej nowej książki.
omnibus-before-entries = Pozycje przed pierwszą zaznaczoną pozycją nie trafią do żadnej nowej książki.
omnibus-remove-source = Usuń książkę źródłową
# The line under the switch. "goes" means that the book leaves the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-source-on = Wł.: książka „{ $title }” znika z biblioteki razem z zakreśleniami, postępem i lekturami.
omnibus-remove-source-off = Wył.: książka „{ $title }” zostaje razem z zakreśleniami, postępem i lekturami.
omnibus-new-books = { $count ->
    [one] 1 nowa książka.
    [few] { $shown } nowe książki.
    [many] { $shown } nowych książek.
   *[other] { $shown } nowej książki.
}
omnibus-note-source-goes = Książka źródłowa zostanie usunięta z biblioteki.
omnibus-note-source-stays = Książka źródłowa się nie zmienia.
# The button: "Split into 3 books".
omnibus-split = Podziel na { $books }
# The error if no entry is ticked. "Check" means: tick the box of an entry.
omnibus-check-an-entry = Zaznacz pozycję, aby rozpocząć nową książkę.
omnibus-part-title-needed = Nadaj tytuł książce, która zaczyna się od pozycji „{ $entry }”.
# The status while the app splits.
omnibus-splitting = Dzielenie książki
omnibus-made = Utworzono { $books } z książki „{ $title }”.
