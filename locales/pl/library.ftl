library-title = Biblioteka
library-add-books = Dodaj książki
library-add-books-more = Więcej sposobów dodawania książek
library-add-choose-files = Wybierz pliki…
library-add-import-calibre = Importuj z calibre…
library-add-import-goodreads = Importuj z Goodreads…
library-browse-source = Przeglądaj { $source }
library-menu-open = Otwórz
library-loading = Wczytywanie…
library-enter-3d = Wejdź do biblioteki 3D
library-try-again = Spróbuj ponownie
library-empty = Brak pasujących książek.
library-empty-on-device = Żadna książka z tej listy nie jest na urządzeniu.

library-filter = Filtr
library-filter-spoken = { $count ->
    [0] Filtr
    [one] Filtr, 1 włączony filtr
    [few] Filtr, { $count } włączone filtry
    [many] Filtr, { $count } włączonych filtrów
   *[other] Filtr, { $count } włączonego filtra
}
library-filter-description = Półki i inteligentne półki, gatunki, tagi, autorzy, serie, języki i formaty
library-sort-button = Sortowanie: { $key }
library-sort-by = Sortuj według
library-sort-newest = Najpierw najnowsze
library-sort-oldest = Najpierw najstarsze
library-sort-most-read = Najpierw najbardziej przeczytane
library-sort-least-read = Najpierw najmniej przeczytane
library-sort-highest = Najpierw najwyżej oceniane
library-sort-lowest = Najpierw najniżej oceniane
library-sort-z-a = Od Z do A
library-sort-a-z = Od A do Z
library-sorted-default = Posortowano według daty dodania, najpierw najnowsze
library-group-series = Grupuj serie
library-group-series-line = Jeden kafelek dla każdej serii
library-layout-grid = Siatka
library-layout-list = Lista
library-status-tabs = Status czytania
library-tab-all = Wszystkie
library-tab-reading = W trakcie
library-tab-next-up = Następne
library-tab-to-read = Do przeczytania
library-tab-read = Przeczytane
library-tab-did-not-finish = Porzucone
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } po filtrowaniu
library-offline-all = Wszystkie
library-offline-only = Dostępne offline
library-column-title = Tytuł
library-column-author = Autor
library-column-status = Status
library-column-progress = Postęp
library-column-rating = Ocena
library-column-last-read = Ostatnio czytane
library-column-added = Dodano
library-column-sorted = posortowano, { $order }
library-layout-tabs = Widok
library-sort-description = Wybiera kolejność książek i to, czy książki serii są pokazywane jako jedna grupa

library-book-no-status = bez statusu czytania
library-book-language = język: { $language }
library-book-comic = Komiks
library-book-series = numer { $number } w serii { $series }
library-book-facts-and = { $facts }, { $fact }
library-book-spoken-status = { $book }, status: { $status }
library-book-selected = zaznaczona
library-book-place = pozycja { $index } z { $count }
library-book-series-group = Tutaj { $books } z { $size ->
    [one] { $size } książki
    [few] { $size } książek
    [many] { $size } książek
   *[other] { $size } książki
} serii
library-book-series-group-books = { $books }
library-book-series-group-read = { $group }, przeczytane: { $read }
library-book-kept = dostępna offline
library-book-only-on = tylko na urządzeniu { $device }
library-book-audiobook-making = audiobook w przygotowaniu
library-book-audiobook-ready = audiobook gotowy
library-book-opens-page = Klawisz Return otwiera kartę książki
library-series-opens-page = Klawisz Return otwiera kartę serii
library-series-item = Seria { $series }
library-book-last-read = Ostatnio czytane: { $date }
library-book-not-read = Jeszcze nie czytano
library-book-no-last-read = Ostatnio czytane: brak daty
library-book-added = Dodano: { $date }
library-filter-option-spoken = { $name }, { $books }
library-filter-language-spoken = { $name }, { $own }

library-clear-search = Wyczyść wyszukiwanie
library-search-books = Książki
library-search-authors = Autorzy
library-search-series = Serie
library-search-hint = { $system ->
    [mac] ↑ ↓, aby się poruszać · Return, aby otworzyć · Esc, aby zamknąć
   *[other] ↑ ↓, aby się poruszać · Enter, aby otworzyć · Esc, aby zamknąć
}
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library-search-line = { $count ->
    [0] Brak książek pasujących
    [one] 1 książka pasuje
    [few] { $shown } książki pasują
    [many] { $shown } książek pasuje
   *[other] { $shown } książki pasuje
} do „{ $query }” w tytułach, nazwiskach autorów i nazwach serii
library-search-name-line = { $books } · pokaż tylko te
library-search-spoken = { $words }, wynik { $place } z { $count }
library-search-spoken-keys-book = { $result }. Klawisze strzałek w dół i w górę przechodzą po wynikach, klawisz Return otwiera kartę książki
library-search-spoken-keys-name = { $result }. Klawisze strzałek w dół i w górę przechodzą po wynikach, klawisz Return pokazuje tylko te książki
library-search-spoken-book = { $title }, książka
library-search-spoken-book-sub = { $title }, { $sub }, książka
library-search-spoken-name = { $name }, { $kind ->
    [author] autor
   *[series] seria
}, { $books }

library-filter-title = Filtr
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
library-filter-find-author-cut = { $find }. Widoczni autorzy: { $shown } z { $total }. Wpisz tekst, aby znaleźć pozostałych.
library-filter-find-tag-cut = { $find }. Widoczne tagi: { $shown } z { $total }. Wpisz tekst, aby znaleźć pozostałe.
library-filter-chip-place = { $index } z { $count }
library-filter-chip-first = 1 z { $count }, klawisze strzałek w lewo i w prawo przechodzą do pozostałych
library-filter-check-first = 1 z { $count }, klawisze strzałek w górę i w dół przechodzą do pozostałych
library-filter-checked-first = { $kind ->
    [shelf] Zaznaczone półki są
    [tag] Zaznaczone tagi są
   *[author] Zaznaczeni autorzy są
} na początku
library-filter-smart-shelf = inteligentna półka
library-filter-one-chosen = Wybrano 1
library-filter-none-chosen = Nic nie wybrano
library-filter-any-series = Dowolna seria
library-show-all-shelves = Pokaż wszystkie półki ({ $count })
library-edit-smart-shelf = Edytuj inteligentną półkę „{ $name }”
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
library-all-genres = Wszystkie { $count }
library-only-on-device = Tylko książki na urządzeniu { $name }
library-on-device = Na { $name }
library-on-the-device = Na urządzeniu
library-send-to = Wyślij na { $maker }
library-send-to-device = Wyślij na urządzenie
library-send-short = Wyślij
library-chip-shelf = Półka: { $value }
library-chip-author = Autor: { $value }
library-chip-series = Seria: { $value }
library-chip-language = Język: { $value }
library-chip-format = Format: { $value }
library-chip-genre = Gatunek: { $value }
library-chip-tag = Tag: { $value }
library-showing = Wyświetlono { $shown } (łącznie { $books }):
library-showing-spoken = { $line } { $filters }
library-showing-tab = karta „{ $tab }”
library-filter-chip-description = Usuwa ten filtr

library-series-of = { $books } z { $size }
library-with-read = { $count } · przeczytane: { $read }
library-series-page-of = { $books } z { $size } książek tutaj
library-series-page-here = { $books } tutaj
library-series-start = Rozpocznij „{ $title }”
library-series-continue = Czytaj dalej „{ $title }”
library-series-read-again = Przeczytaj ponownie „{ $title }”
library-series-gap-book = Tom { $number }
library-series-gap-books = Tomy od { $from } do { $to }

library-welcome = Witaj w aplikacji { -brand-name }
library-welcome-lead = Twoje książki, Twoje zakreślenia i Twój czytnik w jednym miejscu. Zacznij od książek, które już masz.
library-welcome-add = Dodaj książki
library-welcome-add-line = Pliki EPUB, MOBI, AZW3, PDF i OEB oraz komiksy CBZ, CB7 i CBT. Starsze formaty otrzymują do czytania kopię EPUB 3.
library-welcome-choose = Wybierz pliki…
library-welcome-import = Importuj z calibre
library-welcome-import-line = Zachowuje okładki, serie, tagi, oceny, recenzje, półki z serwisu Goodreads oraz Twoje dane z czytnika Kobo. Jednorazowo, a biblioteka calibre pozostaje bez zmian.
library-welcome-remote = Użyj bibliotek z innego komputera
library-welcome-remote-line = { $system ->
    [mac] Twoje książki są na innym komputerze; czytaj je także na tym Macu.
   *[other] Twoje książki są na innym komputerze; czytaj je także na tym komputerze.
}
library-welcome-drop = Możesz też upuścić pliki książek w dowolnym miejscu tego okna.
library-welcome-spoken = { $name }, { $line }
library-welcome-add-spoken = { $place }. { $line }

library-scan-none = Nie znaleziono książek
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
library-import = Importuj
library-import-books = Importuj: { $books }
library-done-of-total = { $done } z { $total }
library-import-headline = Importowanie { $done } z { $total } { $count ->
    [one] książki
    [few] książek
    [many] książek
   *[other] książki
}
library-import-now = teraz: { $title }
library-import-now-copying = teraz: { $title }, kopiowanie
library-import-now-converting = teraz: { $title }, konwertowanie pliku { $format } na EPUB 3
library-import-note = Książki pojawiają się poniżej w miarę importowania. Podczas importu możesz czytać i synchronizować.
library-stop-import = Zatrzymaj import
library-left-short = Pozostało mniej niż minuta
library-left-about = Pozostało ok. { $time }
library-time-minutes = { $minutes } min
library-time-hours = { $hours } godz.
library-time-hours-minutes = { $hours } godz. { $minutes } min
library-stack-left = { $progress } · pozostało: { $time }
library-stack-left-short = { $progress } · pozostało mniej niż minuta
library-importing = Importowanie · { $progress }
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
library-import-more-warnings = { $count ->
    [one] Jeszcze 1 problem.
    [few] Jeszcze { $count } problemy.
    [many] Jeszcze { $count } problemów.
   *[other] Jeszcze { $count } problemu.
}
library-compact-stopped = Zatrzymano zwalnianie miejsca. Nic się nie zmieniło.
library-compacted = Zwolniono miejsce w bibliotece „{ $library }”.
library-covers-stopped = Zatrzymano wyszukiwanie okładek.
library-covers-ended = Zakończono wyszukiwanie okładek.
library-details-stopped = Zatrzymano wyszukiwanie szczegółów.
library-details-ended = Zakończono wyszukiwanie szczegółów.

library-unreachable = Nie można połączyć się z urządzeniem { $name }.
library-unreachable-text = Książki dostępne offline nadal się otwierają. Twój postęp i zakreślenia trafią na urządzenie { $name }, gdy znów będzie dostępne. { -brand-name } ponawia próbę co 30 sekund.
library-connection-unread = { -brand-name } nie może otworzyć Twoich bibliotek
library-connection-unread-text = { $system ->
    [mac] { -brand-name } do tego czasu niczego nie zmieni. Możesz też użyć bibliotek na tym Macu.
   *[other] { -brand-name } do tego czasu niczego nie zmieni. Możesz też użyć bibliotek na tym komputerze.
}
library-connection-unread-here = { $system ->
    [mac] Użyj bibliotek na tym Macu
   *[other] Użyj bibliotek na tym komputerze
}
library-sync-needs = Synchronizacja wymaga urządzenia { $name }
library-sending-to = Wysyłanie na urządzenie { $name }
library-sending = { $sent } z { $count ->
    [one] 1 zmiany
    [few] { $shown } zmian
    [many] { $shown } zmian
   *[other] { $shown } zmiany
} offline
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
library-offline-count = Offline: { $count }
