## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = Edytuj szczegóły
edit-fetch-metadata = Pobierz szczegóły
# The status while the app fetches.
edit-fetching-metadata = Pobieranie szczegółów
edit-cancel = Anuluj
# The status while the app saves.
edit-saving = Zapisywanie szczegółów

### The labels and the placeholders of the fields.

edit-label-title = Tytuł
edit-authors = Autorzy
edit-genres = Gatunki
edit-tags = Tagi
edit-label-series = Seria
edit-label-number = Numer w serii
edit-label-publisher = Wydawca
edit-label-published = Data wydania
edit-label-language = Język
edit-label-pages = Liczba stron
edit-label-voice = Głos
edit-label-section = Sekcja w bibliotece 3D
edit-label-description = Opis
edit-identifiers = Identyfikatory
edit-identifiers-none = Brak identyfikatorów
edit-add-identifier = Dodaj identyfikator
edit-placeholder-title = Tytuł
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = Nie ustawiono
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = Najpierw policz słowa
edit-placeholder-description = Brak opisu
edit-placeholder-author = Dodaj autora
edit-placeholder-genre = Dodaj gatunek
edit-placeholder-tag = Dodaj tag
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = Klawisz Return dodaje nazwę. Klawisz Tab też ją dodaje i przechodzi dalej.
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = Usuń „{ $name }”
edit-not-set = Nie ustawiono
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = Automatycznie
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = Automatycznie ({ $section })
# The second line of Automatic in the section menu.
edit-automatic-line = Na podstawie gatunków i tagów
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = { $pages } na podstawie liczby słów
# The note under the page count.
edit-note-word-count = Na podstawie liczby słów

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = Więcej szczegółów
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = Więcej szczegółów · { $count ->
    [one] 1 zmiana
    [few] { $count } zmiany
    [many] { $count } zmian
   *[other] { $count } zmiany
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = Więcej szczegółów, { $count ->
    [one] 1 zmiana
    [few] { $count } zmiany
    [many] { $count } zmian
   *[other] { $count } zmiany
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = Wcześniej
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = Dodano: { $names }
edit-undo = Cofnij

### The voice.

edit-voice-note = Czyta książkę na głos i odczytuje słowa sprawdzane w słowniku.
edit-system-voice = Głos systemowy
# A voice with its region: "English (Australia)".
edit-voice-name = { $language } ({ $region })
# The regions of the voices.
edit-region-au = Australia
edit-region-gb = Wielka Brytania
edit-region-us = USA
edit-region-ca = Kanada
edit-region-in = Indie
edit-region-ie = Irlandia
edit-region-nz = Nowa Zelandia
edit-region-za = Republika Południowej Afryki
edit-region-fr = Francja
edit-region-be = Belgia
edit-region-ch = Szwajcaria
edit-region-es = Hiszpania
edit-region-mx = Meksyk
edit-region-br = Brazylia
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = Automatycznie · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = na podstawie miejsca akcji
# The spelling of the text, for example "colour" or "color".
edit-voice-from-spelling = na podstawie pisowni
edit-voice-from-isbn = na podstawie numeru ISBN
edit-voice-from-publisher = na podstawie wydawcy
edit-voice-from-language-tag = na podstawie kodu języka
edit-voice-from-settings = Automatycznie · z Ustawień
edit-voice-automatic-none = { $system ->
    [mac] Automatycznie · na tym Macu nie ma jeszcze głosu (język { $language })
   *[other] Automatycznie · na tym komputerze nie ma jeszcze głosu (język { $language })
}
edit-voice-chosen = Wybrany przez Ciebie
edit-voice-chosen-lookup = Wybrany przez Ciebie · tylko dla słów sprawdzanych w słowniku
# The items of the Voice menu.
edit-voice-automatic = Automatycznie · { $voice }
edit-voice-line-settings = Głos z Ustawień (język { $language })
edit-voice-line-accent = Akcent najlepiej pasujący do książki
edit-voice-line-none = { $system ->
    [mac] Na tym Macu nie ma jeszcze głosu (język { $language })
   *[other] Na tym komputerze nie ma jeszcze głosu (język { $language })
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = Tylko dla słów sprawdzanych w słowniku · { $accent }

### The cover and the spine.

edit-change-cover = Zmień okładkę
edit-choose-image = Wybierz obraz…
# The button of the file dialog.
edit-choose-prompt = Wybierz
edit-paste-image = Wklej obraz
edit-clipboard-no-image = W schowku nie ma obrazu.
edit-cover-from-file = Użyj okładki z pliku książki
edit-fetch-cover = Pobierz okładkę
edit-cover-from-open-library = Z Open Library
edit-cover-from-google = Z Google Books
# The status while the app fetches a cover.
edit-fetching-cover = Pobieranie okładki
edit-remove-cover = Usuń okładkę
edit-no-cover = Brak okładki
edit-new-cover = Nowa okładka
# The source has no-break spaces: "New cover · Open Library".
edit-new-cover-from = Nowa okładka · { $source }
edit-spine = Grzbiet
edit-change-spine = Zmień grzbiet
edit-spine-from-file = Użyj grzbietu z pliku książki
edit-remove-spine = Usuń grzbiet
edit-no-spine = Brak obrazu grzbietu
edit-new-spine = Nowy grzbiet
edit-spine-chosen = Wybrany obraz
edit-spine-book-file = Z pliku książki
edit-spine-from-cover = Utworzony z okładki

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = Brak nowych danych z { $sources }.
edit-fetch-nothing-new-line = Pola zachowują swoje wartości.
edit-fetched = Pobrano z { $sources }. { $count ->
    [one] Zmieniono 1 pole
    [few] Zmieniono { $count } pola
    [many] Zmieniono { $count } pól
   *[other] Zmieniono { $count } pola
}.
edit-fetched-line = Sprawdź je, cofnij niechciane zmiany, a potem zapisz. Pobieranie szczegółów nigdy nie zmienia tagów.

### The foot of the sheet.

edit-summary = { $count ->
    [0] Brak zmian
    [one] 1 zmiana
    [few] { $count } zmiany
    [many] { $count } zmian
   *[other] { $count } zmiany
}
# The kind is the kind of the device: "Kobo".
edit-summary-device = { $count ->
    [one] 1 zmiana
    [few] { $count } zmiany
    [many] { $count } zmian
   *[other] { $count } zmiany
} · Twoje urządzenie ({ $kind }) zachowuje stare szczegóły, dopóki nie wyślesz ponownie książki
edit-save = { $count ->
    [0] Zapisz
    [one] Zapisz 1 zmianę
    [few] Zapisz { $count } zmiany
    [many] Zapisz { $count } zmian
   *[other] Zapisz { $count } zmiany
}
edit-changes = { $count ->
    [0] Brak zmian.
    [one] 1 zmiana.
    [few] { $count } zmiany.
    [many] { $count } zmian.
   *[other] { $count } zmiany.
}
edit-device-keeps = Twoje urządzenie ({ $kind }) zachowuje stare szczegóły, dopóki nie wyślesz ponownie książki.
edit-saved = { $count ->
    [0] Nic nie zmieniono.
    [one] Zapisano 1 zmianę.
    [few] Zapisano { $count } zmiany.
    [many] Zapisano { $count } zmian.
   *[other] Zapisano { $count } zmiany.
}

### The alert of Cancel with changes.

edit-discard-title = { $count ->
    [one] Odrzucić 1 zmianę?
    [few] Odrzucić { $count } zmiany?
    [many] Odrzucić { $count } zmian?
   *[other] Odrzucić { $count } zmiany?
}
# The fields in the text of the alert.
edit-field-title = tytuł
edit-field-authors = autorzy
edit-field-series = seria
edit-field-number = numer w serii
edit-field-publisher = wydawca
edit-field-published = data wydania
edit-field-language = język
edit-field-pages = liczba stron
edit-field-voice = głos
edit-field-genres = gatunki
edit-field-tags = tagi
edit-field-section = sekcja w bibliotece 3D
edit-field-description = opis
edit-field-cover = okładka
edit-field-spine = grzbiet
edit-field-isbn = numer ISBN
# Another identifier: "the Goodreads ID".
edit-field-identifier = identyfikator { $scheme }
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = Identyfikator, { $scheme }
edit-fields-others = { $first }, { $second } i { $others ->
    [one] 1 inne pole
    [few] { $others } inne pola
    [many] { $others } innych pól
   *[other] { $others } innego pola
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields } { $number ->
    [one] wraca do poprzedniego stanu.
    [few] wracają do poprzedniego stanu.
    [many] wracają do poprzedniego stanu.
   *[other] wracają do poprzedniego stanu.
}
edit-keep-editing = Edytuj dalej
edit-discard = Odrzuć zmiany

### What a screen reader hears in the sheet. The sheet shows these texts in other words,
### or not at all.

# The name of a field with the note under it: "Pages (From the word count)".
edit-label-with-note = { $label } ({ $note })
# A field that opens a menu says its label and its value: "Language: English".
edit-choice-spoken = { $label }: { $value }
# The value of the Voice field with where the voice comes from: "Heart, Automatic · from
# the spelling".
edit-voice-spoken = { $voice }, { $note }
# The name of an Undo. "field" is a text of edit-field-*: "Undo the change of the title".
edit-undo-spoken = Cofnij zmianę: { $field }
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = Wcześniej: { $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = Dodano: { $names }
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = Do pola „{ $field }” dodano: { $name }
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = Z pola „{ $field }” usunięto: { $name }
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title } { $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] Autor
    [genres] Gatunek
   *[tags] Tag
} { $index } z { $count }
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = 1, jeśli zostawisz to pole puste
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved } Numer w serii to { $number }.
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = Edytuj szczegóły: { $title }, { $authors }
edit-dialog-spoken-no-author = Edytuj szczegóły: { $title }
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = Zamknięto widok czytania. Okno „Edytuj szczegóły” otwiera się nad kartą książki.
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = Klawisz Return w polu zapisuje zmiany. Przycisk „Więcej szczegółów” za opisem pokazuje pozostałe pola. Po przycisku „Zapisz” klawisz Tab przechodzi do przycisku „Pobierz szczegóły” i okładki.
