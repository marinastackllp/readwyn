many-books = { $count ->
    [one] 1 książka
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}

many-selected = Zaznaczone: { $books }
many-bar-spoken = Czynności dla zaznaczonych książek ({ $books })
many-merge-hint = { $system ->
    [mac] Kliknij z klawiszem ⌘ kolejne książki, a potem … › Scal w jedną książkę…
   *[other] Kliknij z klawiszem Ctrl kolejne książki, a potem … › Scal w jedną książkę…
}
many-bar-edit = Edytuj szczegóły…
many-bar-shelf = Dodaj do półki
many-bar-status = Status
many-bar-remove = Usuń…
many-bar-clear = Odznacz wszystko
many-key-esc = Esc
many-selection-cleared = Odznaczono wszystko
many-status-heading = Status: { $books }
many-status-set = Ustawiono status „{ $status }” dla: { $books }
many-no-status = Bez statusu
many-no-status-line = Książki znikają ze wszystkich kart statusów. Postęp zostaje.
many-reread-line = Książki przeczytane w 100% zaczynają nową lekturę od 0%
many-shelves-heading = Dodaj do półki: { $books }
many-shelf-share = { $on } z { $count } książek
many-shelf-add = Dodaj
many-shelves-after = Po półkach: „Nowa półka”, pole na nazwę nowej półki, a potem „Dodaj”. Klawisz strzałki w dół po ostatniej półce przechodzi do pola.
many-shelf-first-share = { $on } z { $count } książek. Po półkach: „Nowa półka”, pole na nazwę nowej półki, a potem „Dodaj”. Klawisz strzałki w dół po ostatniej półce przechodzi do pola.
many-shelf-added = Dodano do półki „{ $shelf }”: { $books }
many-cancel = Anuluj

many-remove-title = Usunąć { $books } z biblioteki „{ $library }”?
many-the-library = bez nazwy
many-quoted-title = „{ $title }”
many-remove-others = { $named } i { $others ->
    [one] 1 inna książka
    [few] { $others } inne książki
    [many] { $others } innych książek
   *[other] { $others } innej książki
}
many-remove-go = { $subject } zostaną usunięte wraz z plikami.
many-remove-go-highlights = { $subject } zostaną usunięte wraz z plikami i { $highlights ->
    [one] 1 zakreśleniem
    [few] { $highlights } zakreśleniami
    [many] { $highlights } zakreśleniami
   *[other] { $highlights } zakreślenia
}.
many-remove-go-reviews = { $subject } zostaną usunięte wraz z plikami i { $reviews ->
    [one] Twoją recenzją
    [few] Twoimi recenzjami
    [many] Twoimi recenzjami
   *[other] Twoimi recenzjami
}.
many-remove-go-highlights-reviews = { $subject } zostaną usunięte wraz z plikami, { $highlights ->
    [one] 1 zakreśleniem
    [few] { $highlights } zakreśleniami
    [many] { $highlights } zakreśleniami
   *[other] { $highlights } zakreślenia
} i { $reviews ->
    [one] Twoją recenzją
    [few] Twoimi recenzjami
    [many] Twoimi recenzjami
   *[other] Twoimi recenzjami
}.
many-remove-copies-stay = Kopie na Twoim urządzeniu ({ $kind }) zostają.
many-remove-cant-undo = Po usunięciu powiadomienie przez kilka sekund pozwala cofnąć tę operację. Potem nie można już przywrócić książek. Ich dane znikną z dysku, gdy zwolnisz miejsce w bibliotece.
many-remove-button = Usuń { $books }
many-removed = Usunięto { $count ->
    [one] 1 książkę
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}.

many-title = Edytuj szczegóły: { $books }
many-more = i jeszcze { $count }
many-authors-others = { $first }, { $second } i { $others ->
    [one] 1 inny autor
    [few] { $others } innych autorów
    [many] { $others } innych autorów
   *[other] { $others } innego autora
}
many-reading = Odczytywanie szczegółów
many-authors = Autorzy
many-genres = Gatunki
many-tags = Tagi
many-series = Seria
many-number = Numer w serii
many-number-in-order = Numeruj po kolei
many-number-from = od
many-publisher = Wydawca
many-published = Data wydania
many-language = Język
many-section = Sekcja w bibliotece 3D
many-mode-replace = Zastąp przez
many-mode-add = Dodaj
many-mode-remove = Usuń
many-mixed = Różne wartości
many-add-author = Dodaj autora
many-add-genre = Dodaj gatunek
many-add-tag = Dodaj tag
many-not-set = Nie ustawiono
many-automatic = Automatycznie
many-automatic-line = Na podstawie gatunków i tagów
many-was = Wcześniej
many-undo = Cofnij
many-was-add = { $field ->
    [authors] Każda książka zachowuje swoich pozostałych autorów.
    [genres] Każda książka zachowuje swoje pozostałe gatunki.
   *[tags] Każda książka zachowuje swoje pozostałe tagi.
}
many-was-remove = Ta wartość zniknie z każdej książki, która ją ma.
many-was-number = Od { $from } do { $last }, w kolejności biblioteki: { $order }
many-changes = { $count ->
    [0] Brak zmian.
    [one] 1 zmiana.
    [few] { $count } zmiany.
    [many] { $count } zmian.
   *[other] { $count } zmiany.
}
many-on-device = { $count ->
    [one] 1 z tych książek jest na Twoim urządzeniu ({ $kind }). Zachowuje stare szczegóły, dopóki nie wyślesz jej ponownie.
    [few] { $count } z tych książek są na Twoim urządzeniu ({ $kind }). Zachowują stare szczegóły, dopóki nie wyślesz ich ponownie.
    [many] { $count } z tych książek jest na Twoim urządzeniu ({ $kind }). Zachowują stare szczegóły, dopóki nie wyślesz ich ponownie.
   *[other] { $count } z tych książek jest na Twoim urządzeniu ({ $kind }). Zachowują stare szczegóły, dopóki nie wyślesz ich ponownie.
}
many-save = Zapisz { $books }
many-saving = Zapisywanie szczegółów
many-nothing-changed = Nic się nie zmieniło.
many-saved = Zapisano { $count ->
    [one] 1 książkę
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}.

many-discard-title = { $count ->
    [one] Odrzucić 1 zmianę?
    [few] Odrzucić { $count } zmiany?
    [many] Odrzucić { $count } zmian?
   *[other] Odrzucić { $count } zmiany?
}
many-field-authors = autorzy
many-field-series = seria
many-field-number = numery w serii
many-field-publisher = wydawca
many-field-published = data wydania
many-field-language = język
many-field-genres = gatunki
many-field-tags = tagi
many-field-section = sekcja w bibliotece 3D
many-fields-others = { $first }, { $second } i { $others ->
    [one] 1 inne pole
    [few] { $others } inne pola
    [many] { $others } innych pól
   *[other] { $others } innego pola
}
many-discard-text = { $fields } { $number ->
    [one] wraca do poprzedniego stanu.
    [few] wracają do poprzedniego stanu.
    [many] wracają do poprzedniego stanu.
   *[other] wracają do poprzedniego stanu.
}
many-keep-editing = Edytuj dalej
many-discard = Odrzuć zmiany

many-field-mixed-spoken = { $label }, różne wartości
many-from-spoken = Pierwszy numer (1, jeśli zostawisz to pole puste)
many-undo-spoken = Cofnij zmianę: { $field }
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
many-status-not-saved = Nie zapisano statusu książek. { $reason }
many-shelf-on-not-saved = Nie dodano książek do półki „{ $shelf }”. { $reason }
many-shelf-off-not-saved = Nie usunięto książek z półki „{ $shelf }”. { $reason }
many-details-not-loaded = Nie udało się wczytać szczegółów książek. { $reason }
many-not-removed = Książki nie zostały usunięte. { $reason }
