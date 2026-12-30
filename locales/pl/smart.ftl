smart-field-status = Status
smart-field-pages = Liczba stron
smart-field-language = Język
smart-field-author = Autor
smart-field-genre = Gatunek
smart-field-rating = Ocena
smart-field-last-read = Ostatnio czytane
smart-field-date-added = Data dodania
smart-field-tag = Tag
smart-field-shelf = Półka
smart-field-series = Seria
smart-field-format = Format
smart-condition-is = jest
smart-condition-is-not = nie jest
smart-condition-contains = zawiera
smart-condition-is-under = jest poniżej
smart-condition-is-over = jest powyżej
smart-condition-in-last-days = w ciągu ostatnich
smart-condition-not-in-last-days = nie w ciągu ostatnich
smart-condition-not-rated = nie ma oceny
smart-condition-never = nigdy

smart-title-new = Nowa inteligentna półka
smart-title-edit = Edytuj inteligentną półkę
smart-sheet-line = Książki same dołączają do tej półki i same ją opuszczają.
smart-title-shelf = Edytuj półkę
smart-sheet-line-hand = Na tę półkę dodajesz książki ręcznie.
smart-name = Nazwa
smart-name-placeholder = Nazwij tę półkę
smart-name-taken = Półka o tej nazwie już istnieje. Wybierz inną nazwę.
smart-matching-before = Książki, które spełniają
smart-matching-after = z tych reguł
smart-match-all = wszystkie
smart-match-any = co najmniej jedną
smart-matching-spoken =
    Książki, które spełniają { $matching ->
        [all] wszystkie
        [any] co najmniej jedną
       *[other] { $matching }
    } z tych reguł
smart-rule-field-spoken = Reguła { $number }, pole: { $value }
smart-rule-condition-spoken = Reguła { $number }, warunek: { $value }
smart-rule-value-spoken = Reguła { $number }, wartość: { $value }
smart-choice-description = Otwiera menu z opcjami
smart-rule-value-field-spoken = Reguła { $number }, wartość
smart-remove-rule-spoken = Usuń regułę { $number }
smart-add-rule = Dodaj regułę
smart-rule-unknown = Tę regułę utworzyła nowsza wersja aplikacji { -brand-name }. Nie pasuje do niej tutaj żadna książka.
smart-rule-days-unit = { $count ->
    [one] dnia
    [few] dni
    [many] dni
   *[other] dnia
}
smart-value-none = Na razie brak
smart-no-status = Bez statusu
smart-placeholder-days = Liczba
smart-placeholder-pages = Liczba stron
smart-placeholder-status = Wybierz status
smart-placeholder-language = Wybierz język
smart-placeholder-genre = Wybierz gatunek
smart-placeholder-rating = Wybierz ocenę
smart-placeholder-shelf = Wybierz półkę
smart-placeholder-format = Wybierz format
smart-placeholder-author = Imię i nazwisko
smart-placeholder-tag = Tag
smart-placeholder-series = Seria
smart-rating-stars = { $count ->
    [one] { $stars } gwiazdka
    [few] { $stars } gwiazdki
    [many] { $stars } gwiazdek
   *[other] { $stars } gwiazdki
}
smart-rating-stars-half = { $whole ->
    [one] { $stars } gwiazdki
    [few] { $stars } gwiazdki
    [many] { $stars } gwiazdki
   *[other] { $stars } gwiazdki
}
smart-save = Zapisz
smart-create = Utwórz półkę
smart-cancel = Anuluj
smart-delete = Usuń półkę…

smart-panel-no-rules = Nie ma jeszcze reguł
smart-panel-no-rules-line = Dodaj regułę, aby zobaczyć, które książki pasują.
smart-panel-none-complete = Żadna reguła nie jest jeszcze kompletna
smart-panel-none-complete-line = Dokończ regułę, aby zobaczyć, które książki pasują.
smart-panel-counting = Liczenie…
smart-panel-failed = Nie można teraz policzyć książek.
smart-panel-failed-line = Spróbuj ponownie za chwilę.
smart-panel-no-match = Brak pasujących książek
smart-panel-match = { $count ->
    [one] 1 książka pasuje
    [few] { $shown } książki pasują
    [many] { $shown } książek pasuje
   *[other] { $shown } książki pasuje
}
smart-panel-not-complete = { $count ->
    [one] Jedna reguła nie jest kompletna. Jeszcze się nie liczy.
    [few] { $count } reguły nie są kompletne. Jeszcze się nie liczą.
    [many] { $count } reguł nie jest kompletnych. Jeszcze się nie liczą.
   *[other] { $count } reguły nie jest kompletnych. Jeszcze się nie liczą.
}
smart-panel-finishing-leaves = Gdy ukończysz jedną z nich, opuści tę półkę.
smart-no-match = Książka dołącza do tej półki, gdy tylko zacznie pasować.
smart-no-match-unknown = { $system ->
    [mac] Ta półka wymaga spełnienia każdej reguły, a ten Mac nie może odczytać jednej z nich. Zaktualizuj aplikację { -brand-name } albo zmień regułę.
   *[other] Ta półka wymaga spełnienia każdej reguły, a ten komputer nie może odczytać jednej z nich. Zaktualizuj aplikację { -brand-name } albo zmień regułę.
}

smart-delete-title = Usunąć półkę „{ $name }”?
smart-delete-message = { $count ->
    [0] Twoje książki zostają w bibliotece.
    [one] Książka zostaje w Twojej bibliotece.
    [few] { $shown } książki zostają w Twojej bibliotece.
    [many] { $shown } książek zostaje w Twojej bibliotece.
   *[other] { $shown } książki zostaje w Twojej bibliotece.
} { $system ->
    [mac] Znika tylko ta półka, na każdym Macu.
   *[other] Znika tylko ta półka, na każdym komputerze.
} Tego nie można cofnąć.
smart-delete-hand-message = { $count ->
    [0] Twoje książki zostają w bibliotece i znikają z tej półki
    [one] Książka zostaje w bibliotece i znika z tej półki
    [few] { $shown } książki zostają w bibliotece i znikają z tej półki
    [many] { $shown } książek zostaje w bibliotece i znika z tej półki
   *[other] { $shown } książki zostaje w bibliotece i znika z tej półki
}, { $system ->
    [mac] na każdym Macu
   *[other] na każdym komputerze
}. Tego nie można cofnąć.
smart-delete-confirm = Usuń półkę
smart-not-saved = Nie zapisano półki. { $reason }
smart-not-deleted = Nie usunięto półki. { $reason }
