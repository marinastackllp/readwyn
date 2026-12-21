## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = Biblioteka
library-add-books = Dodaj książki
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with the two ways to add books (LibraryAddMenu.dc.html).
library-add-books-more = Więcej sposobów dodawania książek
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = Wybierz pliki…
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = Importuj z calibre…
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = Importuj z Goodreads…
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = Otwórz
library-loading = Wczytywanie…
# The button of the 3D library, for a screen reader.
library-enter-3d = Wejdź do biblioteki 3D
library-try-again = Spróbuj ponownie
library-empty = Brak pasujących książek.
library-empty-on-device = Żadna książka z tej listy nie jest na urządzeniu.

### The toolbar, the sort, and the layout.

library-filter = Filtr
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] Filtr
    [one] Filtr, 1 włączony filtr
    [few] Filtr, { $count } włączone filtry
    [many] Filtr, { $count } włączonych filtrów
   *[other] Filtr, { $count } włączonego filtra
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = Półki i inteligentne półki, gatunki, tagi, autorzy, serie, języki i formaty
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = Sortowanie: { $key }
library-sort-by = Sortuj według
library-sort-newest = Najpierw najnowsze
library-sort-oldest = Najpierw najstarsze
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = Najpierw najbardziej przeczytane
library-sort-least-read = Najpierw najmniej przeczytane
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = Najpierw najwyżej oceniane
library-sort-lowest = Najpierw najniżej oceniane
library-sort-z-a = Od Z do A
library-sort-a-z = Od A do Z
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = Posortowano według daty dodania, najpierw najnowsze
library-group-series = Grupuj serie
library-group-series-line = Jeden kafelek dla każdej serii
library-layout-grid = Siatka
library-layout-list = Lista
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = Status czytania
library-tab-all = Wszystkie
library-tab-reading = W trakcie
library-tab-next-up = Następne
library-tab-to-read = Do przeczytania
library-tab-read = Przeczytane
library-tab-did-not-finish = Porzucone
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } po filtrowaniu
# The tabs of the library of another device.
library-offline-all = Wszystkie
library-offline-only = Dostępne offline
# The columns of the list.
library-column-title = Tytuł
library-column-author = Autor
library-column-status = Status
library-column-progress = Postęp
library-column-rating = Ocena
library-column-last-read = Ostatnio czytane
library-column-added = Dodano
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = posortowano, { $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = Widok
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = Wybiera kolejność książek i to, czy książki serii są pokazywane jako jedna grupa

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = bez statusu czytania
# The language of a book: "in Tamil".
library-book-language = język: { $language }
library-book-comic = Komiks
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = numer { $number } w serii { $series }
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }, { $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }, status: { $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = zaznaczona
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = pozycja { $index } z { $count }
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = Tutaj { $books } z { $size ->
    [one] { $size } książki
    [few] { $size } książek
    [many] { $size } książek
   *[other] { $size } książki
} serii
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }, przeczytane: { $read }
# A book of another computer that is kept on this computer, in its description.
library-book-kept = dostępna offline
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = tylko na urządzeniu { $device }
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = audiobook w przygotowaniu
library-book-audiobook-ready = audiobook gotowy
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = Klawisz Return otwiera kartę książki
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = Klawisz Return otwiera kartę serii
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = Seria { $series }
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = Ostatnio czytane: { $date }
library-book-not-read = Jeszcze nie czytano
library-book-added = Dodano: { $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }, { $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }, { $own }

### The search.

library-clear-search = Wyczyść wyszukiwanie
library-search-books = Książki
library-search-authors = Autorzy
library-search-series = Serie
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] ↑ ↓, aby się poruszać · Return, aby otworzyć · Esc, aby zamknąć
   *[other] ↑ ↓, aby się poruszać · Enter, aby otworzyć · Esc, aby zamknąć
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = { $count ->
    [0] Brak książek pasujących
    [one] 1 książka pasuje
    [few] { $shown } książki pasują
    [many] { $shown } książek pasuje
   *[other] { $shown } książki pasuje
} do „{ $query }” w tytułach, nazwiskach autorów i nazwach serii
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · pokaż tylko te
# A search that matches no book, for a screen reader, while a status tab other than All is
# chosen: the line, the tab, and the books that match in All. "No books match “Meditations”
# in titles, authors and series, in the tab Did not finish. 1 book matches in All."
library-search-none-tab = { $line }, na karcie „{ $tab }”. { $all ->
    [0] Na karcie „Wszystkie” też nie pasuje żadna książka.
    [one] Na karcie „Wszystkie” pasuje 1 książka.
    [few] Na karcie „Wszystkie” pasują { $shown } książki.
    [many] Na karcie „Wszystkie” pasuje { $shown } książek.
   *[other] Na karcie „Wszystkie” pasuje { $shown } książki.
}
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }, wynik { $place } z { $count }
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }. Klawisze strzałek w dół i w górę przechodzą po wynikach, klawisz Return otwiera kartę książki
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }. Klawisze strzałek w dół i w górę przechodzą po wynikach, klawisz Return pokazuje tylko te książki
library-search-spoken-book = { $title }, książka
library-search-spoken-book-sub = { $title }, { $sub }, książka
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }, { $kind ->
    [author] autor
   *[series] seria
}, { $books }

### The Filter panel.

library-filter-title = Filtr
# The count of the filters that are on: "2 on".
library-filters-on = Włączone: { $count }
library-clear-all = Wyczyść wszystko
library-new-smart-shelf = Nowa inteligentna półka
library-filter-shelf = Półka
library-filter-genre = Gatunek
library-filter-tag = Tag
library-filter-author = Autor
library-filter-series = Seria
library-filter-language = Język
library-filter-format = Format
library-filter-no-tag = Brak tagu o tej nazwie.
library-filter-no-author = Brak autora o tym nazwisku.
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }. Widoczni autorzy: { $shown } z { $total }. Wpisz tekst, aby znaleźć pozostałych.
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }. Widoczne tagi: { $shown } z { $total }. Wpisz tekst, aby znaleźć pozostałe.
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = { $index } z { $count }
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = 1 z { $count }, klawisze strzałek w lewo i w prawo przechodzą do pozostałych
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = 1 z { $count }, klawisze strzałek w górę i w dół przechodzą do pozostałych
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = { $kind ->
    [shelf] Zaznaczone półki są
    [tag] Zaznaczone tagi są
   *[author] Zaznaczeni autorzy są
} na początku
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = inteligentna półka
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = Wybrano 1
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = Nic nie wybrano
library-filter-any-series = Dowolna seria
library-show-all-shelves = Pokaż wszystkie półki ({ $count })
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = Edytuj inteligentną półkę „{ $name }”
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
library-filter-more-tags = { $count ->
    [one] { $shown } z 1 tagu · wpisz tekst, aby znaleźć więcej
    [few] { $shown } z { $total } tagów · wpisz tekst, aby znaleźć więcej
    [many] { $shown } z { $total } tagów · wpisz tekst, aby znaleźć więcej
   *[other] { $shown } z { $total } tagu · wpisz tekst, aby znaleźć więcej
}
library-filter-more-authors = { $count ->
    [one] { $shown } z 1 autora · wpisz tekst, aby znaleźć więcej
    [few] { $shown } z { $total } autorów · wpisz tekst, aby znaleźć więcej
    [many] { $shown } z { $total } autorów · wpisz tekst, aby znaleźć więcej
   *[other] { $shown } z { $total } autora · wpisz tekst, aby znaleźć więcej
}
# The button that shows every genre: "All 14".
library-all-genres = Wszystkie { $count }
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = Tylko książki na urządzeniu { $name }
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = Na { $name }
library-on-the-device = Na urządzeniu
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = Wyślij na { $maker }
library-send-to-device = Wyślij na urządzenie
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = Wyślij
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = Półka: { $value }
library-chip-author = Autor: { $value }
library-chip-series = Seria: { $value }
library-chip-language = Język: { $value }
library-chip-format = Format: { $value }
library-chip-genre = Gatunek: { $value }
library-chip-tag = Tag: { $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = Wyświetlono { $shown } (łącznie { $books }):
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line } { $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = karta „{ $tab }”
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = Usuwa ten filtr

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $books } z { $size }
library-with-read = { $count } · przeczytane: { $read }
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = { $books } z { $size } książek tutaj
library-series-page-here = { $books } tutaj
library-series-start = Rozpocznij „{ $title }”
library-series-continue = Czytaj dalej „{ $title }”
library-series-read-again = Przeczytaj ponownie „{ $title }”
# The books of a series that the library does not have.
library-series-gap-book = Tom { $number }
library-series-gap-books = Tomy od { $from } do { $to }

### The welcome screen.

library-welcome = Witaj w aplikacji { -brand-name }
library-welcome-lead = Twoje książki, Twoje zakreślenia i Twój czytnik w jednym miejscu. Zacznij od książek, które już masz.
library-welcome-add = Dodaj książki
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
library-welcome-add-line = Pliki EPUB, MOBI, AZW3, PDF i OEB oraz komiksy CBZ, CB7 i CBT. Starsze formaty otrzymują do czytania kopię EPUB 3.
library-welcome-choose = Wybierz pliki…
library-welcome-import = Importuj z calibre
library-welcome-import-line = Zachowuje okładki, serie, tagi, oceny, recenzje, półki z serwisu Goodreads oraz Twoje dane z czytnika Kobo. Jednorazowo, a biblioteka calibre pozostaje bez zmian.
library-welcome-remote = Użyj bibliotek z innego urządzenia
library-welcome-remote-line = { $system ->
    [mac] Twoje książki są na innym urządzeniu; czytaj je także na tym Macu.
   *[other] Twoje książki są na innym urządzeniu; czytaj je także na tym komputerze.
}
library-welcome-drop = Możesz też upuścić pliki książek w dowolnym miejscu tego okna.
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }, { $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }. { $line }

### The import from calibre and the jobs.

library-scan-none = Nie znaleziono książek
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
library-scan = Znaleziono: { $books }, { $size }
library-estimate-short = Import tej biblioteki potrwa mniej niż minutę.
library-estimate-minutes = { $minutes ->
    [one] Import tej biblioteki potrwa około 1 minuty.
    [few] Import tej biblioteki potrwa około { $minutes } minut.
    [many] Import tej biblioteki potrwa około { $minutes } minut.
   *[other] Import tej biblioteki potrwa około { $minutes } minuty.
}
library-estimate-hours = { $hours ->
    [one] Import tej biblioteki potrwa około 1 godziny.
    [few] Import tej biblioteki potrwa około { $hours } godzin.
    [many] Import tej biblioteki potrwa około { $hours } godzin.
   *[other] Import tej biblioteki potrwa około { $hours } godziny.
}
library-estimate-hours-minutes = Import tej biblioteki potrwa około { $hours ->
    [one] 1 godziny
    [few] { $hours } godzin
    [many] { $hours } godzin
   *[other] { $hours } godziny
} { $minutes ->
    [one] 1 minuty
    [few] { $minutes } minut
    [many] { $minutes } minut
   *[other] { $minutes } minuty
}.
# The button that starts the import from calibre, without a count. A verb.
library-import = Importuj
# The same button with the count: "Import 1,204 books".
library-import-books = Importuj: { $books }
# The progress of a job: "12 of 1,204".
library-done-of-total = { $done } z { $total }
library-import-headline = Importowanie { $done } z { $total } { $count ->
    [one] książki
    [few] książek
    [many] książek
   *[other] książki
}
# The book that the import copies now.
library-import-now = teraz: { $title }
library-import-now-copying = teraz: { $title }, kopiowanie
library-import-now-converting = teraz: { $title }, konwertowanie pliku { $format } na EPUB 3
library-import-note = Książki pojawiają się poniżej w miarę importowania. Podczas importu możesz czytać i synchronizować.
library-stop-import = Zatrzymaj import
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = Pozostało mniej niż minuta
library-left-about = Pozostało ok. { $time }
library-time-minutes = { $minutes } min
library-time-hours = { $hours } godz.
library-time-hours-minutes = { $hours } godz. { $minutes } min
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · pozostało: { $time }
library-stack-left-short = { $progress } · pozostało mniej niż minuta
# The line of the switcher of the libraries during an import.
library-importing = Importowanie · { $progress }
# The toast of a step of the background that failed: the step, then $reason, the message of
# the error ("The disk is full. Make space on the disk, then try again.") or
# core-job-stopped-unexpectedly.
library-job-failed = { $kind ->
    [import] Import z calibre zatrzymał się.
    [compact] Zwalnianie miejsca zatrzymało się.
    [covers] Wyszukiwanie okładek zatrzymało się.
   *[details] Wyszukiwanie szczegółów zatrzymało się.
} { $reason }
library-import-stopped = Zatrzymano import. Do biblioteki „{ $library }” zaimportowano { $done } (wszystkich: { $books }).
library-imported = Zaimportowano do biblioteki „{ $library }”: { $books }.
library-import-problems = { $count ->
    [one] 1 książka miała problemy.
    [few] { $count } książki miały problemy.
    [many] { $count } książek miało problemy.
   *[other] { $count } książki miało problemy.
}
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-problems = { $count ->
    [one] Problemy miała jeszcze 1 książka.
    [few] Problemy miały jeszcze { $count } książki.
    [many] Problemy miało jeszcze { $count } książek.
   *[other] Problemy miało jeszcze { $count } książki.
}
library-compact-stopped = Zatrzymano zwalnianie miejsca. Nic się nie zmieniło.
library-compacted = Zwolniono miejsce w bibliotece „{ $library }”.
library-covers-stopped = Zatrzymano wyszukiwanie okładek.
library-covers-ended = Zakończono wyszukiwanie okładek.
library-details-stopped = Zatrzymano wyszukiwanie szczegółów.
library-details-ended = Zakończono wyszukiwanie szczegółów.

### The library of another device and the status card.

library-unreachable = Nie można połączyć się z urządzeniem { $name }.
library-unreachable-text = Książki dostępne offline nadal się otwierają. Twój postęp i zakreślenia trafią na urządzenie { $name }, gdy znów będzie dostępne. { -brand-name } ponawia próbę co 30 sekund.
# The Sync button while the other device cannot be reached.
library-sync-needs = Synchronizacja wymaga urządzenia { $name }
library-sending-to = Wysyłanie na urządzenie { $name }
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = { $sent } z { $count ->
    [one] 1 zmiany
    [few] { $shown } zmian
    [many] { $shown } zmian
   *[other] { $shown } zmiany
} offline
# The levels are names of server-level-*.
library-access-request = Prosi o poziom dostępu „{ $level }”. Teraz ma poziom „{ $current }”.
library-pair-request = Prosi o dostęp do Twoich bibliotek. Otrzyma poziom dostępu „{ $level }”; możesz go zmienić w Ustawieniach.
library-libraries-on = Biblioteki na urządzeniu { $name }
library-connection-to = Połączenie z urządzeniem { $name }…
library-libraries = { $count ->
    [0] Nie ma jeszcze bibliotek
    [one] 1 biblioteka
    [few] { $shown } biblioteki
    [many] { $shown } bibliotek
   *[other] { $shown } biblioteki
}
# The books of a library that are available offline: "12 offline".
library-offline-count = Offline: { $count }
