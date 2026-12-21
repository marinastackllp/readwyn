## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = Zwykły tekst
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - Zakreślenia.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = Bez tytułu
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = , w książce „{ $title }”

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = Notatnik
# The tabs of the head.
notebook-tab-highlights = Zakreślenia
notebook-tab-words = Moje słowa
# The placeholders of the search fields.
notebook-search-highlights = Szukaj w zakreśleniach i notatkach
notebook-search-words = Szukaj w moich słowach
notebook-export = Eksportuj
notebook-exported = Wyeksportowano.
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = Wyeksportowano „{ $file }”.
notebook-show-in-folder = { $system ->
    [mac] Pokaż w Finderze
    [windows] Pokaż w Eksploratorze plików
   *[other] Pokaż w folderze
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = Zapisano „{ $file }” w folderze { $folder }.
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = Otwieranie okna wyboru pliku w folderze { $folder }…
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = Plik nie został zapisany. Wybierz inny folder, a potem spróbuj ponownie.
notebook-copy-all-highlights = Kopiuj wszystko
notebook-open-book = Otwórz książkę
# The status while the app opens the book.
notebook-opening-book = Otwieranie książki
notebook-not-offline = Ta książka nie jest dostępna offline. Otworzy się, gdy jej biblioteka znów będzie dostępna.

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
notebook-book-line = { $highlights ->
    [one] 1 zakreślenie
    [few] { $highlights } zakreślenia
    [many] { $highlights } zakreśleń
   *[other] { $highlights } zakreślenia
}
notebook-book-line-with-notes = { $highlights ->
    [one] 1 zakreślenie
    [few] { $highlights } zakreślenia
    [many] { $highlights } zakreśleń
   *[other] { $highlights } zakreślenia
} · { $notes ->
    [one] 1 notatka
    [few] { $notes } notatki
    [many] { $notes } notatek
   *[other] { $notes } notatki
}
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = Wszystkie { $count }
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] ten Mac
   *[other] ten komputer
}
notebook-from-a-kobo = czytnik Kobo
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] Źródło tych zakreśleń: { $from }. Kopia na tym Macu to inne wydanie i nie zawiera ich tekstu, więc nie mają strony ani kontekstu. Zostają w Notatniku i na urządzeniu.
   *[other] Źródło tych zakreśleń: { $from }. Kopia na tym komputerze to inne wydanie i nie zawiera ich tekstu, więc nie mają strony ani kontekstu. Zostają w Notatniku i na urządzeniu.
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = Te zakreślenia pochodzą z czytnika Tolino. Plik notes.txt nie podaje miejsca w książce, a ich zaznaczony tekst nie występuje w książce dokładnie raz, więc nie mają strony ani kontekstu. Zostają w Notatniku.
# The count of the results of a search.
notebook-matches = { $count ->
    [one] 1 wynik
    [few] { $count } wyniki
    [many] { $count } wyników
   *[other] { $count } wyniku
}
notebook-no-hits = Żadne zakreślenie ani żadna notatka nie zawiera „{ $query }”.
notebook-no-highlights-yet = Nie ma jeszcze zakreśleń. Zakreślaj w widoku czytania lub zsynchronizuj urządzenie.
notebook-loading = Wczytywanie…
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = Zakreślenie, kolor { $colour }
notebook-highlight-spoken-page = Zakreślenie, kolor { $colour }, { $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }. Notatka: { $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = strona { $page }
notebook-page-estimated-spoken = około strony { $page }
notebook-percent-spoken = przy około { $percent }%
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Klawisze strzałek w górę i w dół przechodzą od zakreślenia do zakreślenia, a klawisz Return – do jego czynności.
# The first words of a long highlight, in the names of its actions.
notebook-highlight-start = { $start }…
# The name of an action of a highlight for a screen reader: the label of its button, then
# the start of the highlight. "Add note: “The log book lay open on…”".
notebook-highlight-action = { $action }: „{ $highlight }”
# An item of an Export menu: the name of a format, and the dots of an item that opens a file
# chooser: "Markdown…".
notebook-export-format = { $format }…
# The heading and the name of the Export menu of the Highlights tab of a book and of the
# reader (design/quire/BookHighlightsExport.dc.html): "Export 14 highlights".
notebook-export-count = { $count ->
    [one] Eksportuj 1 zakreślenie
    [few] Eksportuj { $count } zakreślenia
    [many] Eksportuj { $count } zakreśleń
   *[other] Eksportuj { $count } zakreślenia
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = Kolor: { $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = Kolor
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight } Skrót Shift+Tab przechodzi do przycisków „Otwórz w Notatniku”, „Eksportuj” i „Kopiuj wszystko”.

### My Words.

# The count of words of a book.
notebook-words = { $count ->
    [one] 1 słowo
    [few] { $count } słowa
    [many] { $count } słów
   *[other] { $count } słowa
}
# The line of "All books".
notebook-all-words = { $count ->
    [one] 1 słowo
    [few] { $count } słowa
    [many] { $count } słów
   *[other] { $count } słowa
} · wszystkie biblioteki
notebook-all-books = Wszystkie książki
notebook-words-loading = Wczytywanie…
notebook-no-words-yet = Nie ma jeszcze słów
notebook-no-words-help = Przytrzymaj słowo w widoku czytania, aby sprawdzić je w słowniku, a potem zapisz je na liście „Moje słowa”.
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = Przytrzymaj słowo w widoku czytania, aby sprawdzić je w słowniku, a potem zapisz je na liście „Moje słowa”. Słowa zapisane na czytniku Kobo lub Kindle trafiają tu podczas synchronizacji: przejrzyj kierunek Urządzenie → { -brand-name } na ekranie „Synchronizacja”.
notebook-go-to-sync = Przejdź do synchronizacji
notebook-no-words-hold = Żadne słowo nie zawiera „{ $query }”.
notebook-words-order = Najpierw najnowsze · kliknij słowo, aby zobaczyć całe hasło
notebook-copy-all-words = Kopiuj wszystko
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = w książce „{ $title }”
notebook-no-entry = { $system ->
    [mac] Brak hasła w słownikach na tym Macu.
   *[other] Brak hasła w słownikach na tym komputerze.
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = Żaden słownik nie jest gotowy. Pobierz słownik w sekcji Ustawienia › Czytanie › Sprawdzanie w słowniku.
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] Usuń
    [one] Usuń
    [few] Usuń { $count } słowa
    [many] Usuń { $count } słów
   *[other] Usuń { $count } słowa
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] Usuń słowo „{ $word }”
    [one] Usuń słowo „{ $word }”
    [few] Usuń { $count } słowa z grupy „{ $word }”
    [many] Usuń { $count } słów z grupy „{ $word }”
   *[other] Usuń { $count } słowa z grupy „{ $word }”
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = Klawisz Tab przechodzi do przycisku „{ $remove }”.
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
    [one] Usunięto słowo „{ $word }” z listy „Moje słowa”.
    [few] Usunięto { $count } słowa z grupy „{ $word }” z listy „Moje słowa”.
    [many] Usunięto { $count } słów z grupy „{ $word }” z listy „Moje słowa”.
   *[other] Usunięto { $count } słowa z grupy „{ $word }” z listy „Moje słowa”.
}
