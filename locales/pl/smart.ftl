## Smart shelves: crates/ryn-ui/src/smart/, crates/ryn-view/src/smart/, the words of the
## rules of crates/ryn-api/src/smart.rs, and the boards LibrarySmartShelf*.dc.html of
## design/quire/.

### The fields and the conditions of a rule (crates/ryn-api/src/smart.rs).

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
# The conditions follow the field: "Rating is over 3".
smart-condition-is = jest
smart-condition-is-not = nie jest
smart-condition-contains = zawiera
smart-condition-is-under = jest poniżej
smart-condition-is-over = jest powyżej
smart-condition-in-last-days = w ciągu ostatnich
smart-condition-not-in-last-days = nie w ciągu ostatnich
smart-condition-not-rated = nie ma oceny
smart-condition-never = nigdy

### The sheet of a smart shelf (crates/ryn-view/src/smart/, crates/ryn-ui/src/smart/).

smart-title-new = Nowa inteligentna półka
smart-title-edit = Edytuj inteligentną półkę
# The line under the title.
smart-sheet-line = Książki same dołączają do tej półki i same ją opuszczają.
# The title of the sheet of a shelf by hand, which the pencil of the shelf in the Filter
# menu opens (LibraryShelfEdit.dc.html). The sheet has only the name.
smart-title-shelf = Edytuj półkę
# The line under the title of the sheet of a shelf by hand: the user put each book on it.
smart-sheet-line-hand = Na tę półkę dodajesz książki ręcznie.
smart-name = Nazwa
smart-name-placeholder = Nazwij tę półkę
smart-name-taken = Półka o tej nazwie już istnieje. Wybierz inną nazwę.
# The match line: "Books that match [all] of these rules". The menu of all and any is
# between the two texts.
smart-matching-before = Książki, które spełniają
smart-matching-after = z tych reguł
# The match line for a screen reader, in the name of its choice: "Books that match all of
# these rules". The choice is "all" or "any".
smart-matching-spoken = Książki, które spełniają { $matching } z tych reguł
# The parts of a rule for a screen reader: "Rule 1, field: Status", "Rule 1, condition:
# is", "Rule 1, value: Choose a status". The value is the chosen value or the placeholder.
smart-rule-field-spoken = Reguła { $number }, pole: { $value }
smart-rule-condition-spoken = Reguła { $number }, warunek: { $value }
smart-rule-value-spoken = Reguła { $number }, wartość: { $value }
# What a choice of a rule does, for a screen reader: it read as a plain push button with no
# hint of its other values.
smart-choice-description = Otwiera menu z opcjami
# The field of a value that the reader types, for a screen reader: "Rule 2, value".
smart-rule-value-field-spoken = Reguła { $number }, wartość
# The button that removes a rule, for a screen reader: "Remove rule 2".
smart-remove-rule-spoken = Usuń regułę { $number }
smart-add-rule = Dodaj regułę
# A rule that this version cannot read.
smart-rule-unknown = Tę regułę utworzyła nowsza wersja aplikacji { -brand-name }. Nie pasuje do niej tutaj żadna książka.
# The menu of the values of a rule without a value.
smart-value-none = Na razie brak
# The status "none" in the values of a Status rule.
smart-no-status = Bez statusu
# The placeholders of the value of a rule.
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
# A value of the menu of the Rating rule, for whole stars: "1 star", "3 stars". "stars" and
# "count" are the number of stars.
smart-rating-stars = { $count ->
    [one] { $stars } gwiazdka
    [few] { $stars } gwiazdki
    [many] { $stars } gwiazdek
   *[other] { $stars } gwiazdki
}
# A value of the menu of the Rating rule with a half star: "½ star", "1½ stars", "3½ stars".
# "stars" is the number with "½". "whole" is the number of whole stars (0 for "½"), for the
# plural: French writes "1½ étoile", Polish "4½ gwiazdki".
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

### The panel of the books that match.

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
# The line under "23 books match": a Status rule of this shelf leaves out the books with
# the status Read, so a book that the reader finishes reading leaves this shelf. "Finish
# one" means "finish reading one of these books".
smart-panel-finishing-leaves = Gdy ukończysz jedną z nich, opuści tę półkę.
# Why no book matches.
smart-no-match = Książka dołącza do tej półki, gdy tylko zacznie pasować.
smart-no-match-unknown = { $system ->
    [mac] Ta półka wymaga spełnienia każdej reguły, a ten Mac nie może odczytać jednej z nich. Zaktualizuj aplikację { -brand-name } albo zmień regułę.
   *[other] Ta półka wymaga spełnienia każdej reguły, a ten komputer nie może odczytać jednej z nich. Zaktualizuj aplikację { -brand-name } albo zmień regułę.
}

### The alert of "Delete shelf…".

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
# The alert of "Delete shelf…" of a shelf by hand (LibraryShelfDelete.dc.html): every book
# goes off the shelf, and the shelf goes with the last one. $count is the number of books
# on the shelf, and $shown is that number as the app shows it ("1,200").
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
