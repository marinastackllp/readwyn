## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
    [one] 1 książka
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}

### The selection bar.

many-selected = Zaznaczone: { $books }
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = Czynności dla zaznaczonych książek ({ $books })
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] Kliknij z klawiszem ⌘ kolejne książki, a potem … › Scal w jedną książkę…
   *[other] Kliknij z klawiszem Ctrl kolejne książki, a potem … › Scal w jedną książkę…
}
many-bar-edit = Edytuj szczegóły…
many-bar-shelf = Dodaj do półki
many-bar-status = Status
many-bar-remove = Usuń…
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = Odznacz wszystko
# The key cap after "Clear".
many-key-esc = Esc
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = Odznaczono wszystko
many-status-heading = Status: { $books }
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = Ustawiono status „{ $status }” dla: { $books }
many-no-status = Bez statusu
many-no-status-line = Książki znikają ze wszystkich kart statusów. Postęp zostaje.
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = Książki przeczytane w 100% zaczynają nową lekturę od 0%
many-shelves-heading = Dodaj do półki: { $books }
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = { $on } z { $count } książek
many-shelf-add = Dodaj
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = Po półkach: „Nowa półka”, pole na nazwę nowej półki, a potem „Dodaj”. Klawisz strzałki w dół po ostatniej półce przechodzi do pola.
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = { $on } z { $count } książek. Po półkach: „Nowa półka”, pole na nazwę nowej półki, a potem „Dodaj”. Klawisz strzałki w dół po ostatniej półce przechodzi do pola.
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = Dodano do półki „{ $shelf }”: { $books }
many-cancel = Anuluj

### The alert of "Remove…".

many-remove-title = Usunąć { $books } z biblioteki „{ $library }”?
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = bez nazwy
# A title of a book in the text of the alert.
many-quoted-title = „{ $title }”
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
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
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = Kopie na Twoim urządzeniu ({ $kind }) zostają.
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = Po usunięciu powiadomienie przez kilka sekund pozwala cofnąć tę operację. Potem nie można już przywrócić książek. Ich dane znikną z dysku, gdy zwolnisz miejsce w bibliotece.
many-remove-button = Usuń { $books }
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = Usunięto { $count ->
    [one] 1 książkę
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}.

### The sheet "Edit details of many books".

many-title = Edytuj szczegóły: { $books }
# The books after the first covers: "and 7 more".
many-more = i jeszcze { $count }
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }, { $second } i { $others ->
    [one] 1 inny autor
    [few] { $others } innych autorów
    [many] { $others } innych autorów
   *[other] { $others } innego autora
}
# The status while the app reads the details.
many-reading = Odczytywanie szczegółów
many-authors = Autorzy
many-genres = Gatunki
many-tags = Tagi
many-series = Seria
many-number = Numer w serii
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = Numeruj po kolei
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = od
many-publisher = Wydawca
many-published = Data wydania
many-language = Język
many-section = Sekcja w bibliotece 3D
# The modes of a list field.
many-mode-replace = Zastąp przez
many-mode-add = Dodaj
many-mode-remove = Usuń
# The placeholders of the fields.
many-mixed = Różne wartości
many-add-author = Dodaj autora
many-add-genre = Dodaj gatunek
many-add-tag = Dodaj tag
many-not-set = Nie ustawiono
many-automatic = Automatycznie
# The second line of Automatic in the section menu.
many-automatic-line = Na podstawie gatunków i tagów
# The line under a changed field: "Was Mixed values · Undo".
many-was = Wcześniej
many-undo = Cofnij
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] Każda książka zachowuje swoich pozostałych autorów.
    [genres] Każda książka zachowuje swoje pozostałe gatunki.
   *[tags] Każda książka zachowuje swoje pozostałe tagi.
}
many-was-remove = Ta wartość zniknie z każdej książki, która ją ma.
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = Od { $from } do { $last }, w kolejności biblioteki: { $order }
many-changes = { $count ->
    [0] Brak zmian.
    [one] 1 zmiana.
    [few] { $count } zmiany.
    [many] { $count } zmian.
   *[other] { $count } zmiany.
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
    [one] 1 z tych książek jest na Twoim urządzeniu ({ $kind }). Zachowuje stare szczegóły, dopóki nie wyślesz jej ponownie.
    [few] { $count } z tych książek są na Twoim urządzeniu ({ $kind }). Zachowują stare szczegóły, dopóki nie wyślesz ich ponownie.
    [many] { $count } z tych książek jest na Twoim urządzeniu ({ $kind }). Zachowują stare szczegóły, dopóki nie wyślesz ich ponownie.
   *[other] { $count } z tych książek jest na Twoim urządzeniu ({ $kind }). Zachowują stare szczegóły, dopóki nie wyślesz ich ponownie.
}
many-save = Zapisz { $books }
# The status while the app saves.
many-saving = Zapisywanie szczegółów
many-nothing-changed = Nic się nie zmieniło.
many-saved = Zapisano { $count ->
    [one] 1 książkę
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}.

### The alert of Cancel with changes.

many-discard-title = { $count ->
    [one] Odrzucić 1 zmianę?
    [few] Odrzucić { $count } zmiany?
    [many] Odrzucić { $count } zmian?
   *[other] Odrzucić { $count } zmiany?
}
# The fields in the text of the alert.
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
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields } { $number ->
    [one] wraca do poprzedniego stanu.
    [few] wracają do poprzedniego stanu.
    [many] wracają do poprzedniego stanu.
   *[other] wracają do poprzedniego stanu.
}
many-keep-editing = Edytuj dalej
many-discard = Odrzuć zmiany

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }, różne wartości
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = Pierwszy numer (1, jeśli zostawisz to pole puste)
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = Cofnij zmianę: { $field }
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
