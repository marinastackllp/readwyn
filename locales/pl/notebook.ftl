notebook-format-markdown = Markdown
notebook-format-plain-text = Zwykły tekst
notebook-export-file = { $title } - Zakreślenia.{ $extension }
notebook-untitled = Bez tytułu
notebook-word-in-book = , w książce „{ $title }”

notebook-title = Notatnik
notebook-tab-highlights = Zakreślenia
notebook-tab-words = Moje słowa
notebook-search-highlights = Szukaj w zakreśleniach i notatkach
notebook-search-words = Szukaj w moich słowach
notebook-export = Eksportuj
notebook-exported = Wyeksportowano.
notebook-exported-file = Wyeksportowano „{ $file }”.
notebook-show-in-folder = { $system ->
    [mac] Pokaż w Finderze
    [windows] Pokaż w Eksploratorze plików
   *[other] Pokaż w folderze
}
notebook-exported-spoken = Zapisano „{ $file }” w folderze { $folder }.
notebook-export-chooser-opens = Otwieranie okna wyboru pliku w folderze { $folder }…
notebook-could-not-save = Plik nie został zapisany. Wybierz inny folder, a potem spróbuj ponownie.
notebook-copy-all-highlights = Kopiuj wszystko
notebook-open-book = Otwórz książkę
notebook-opening-book = Otwieranie książki
notebook-not-offline = Ta książka nie jest dostępna offline. Otworzy się, gdy jej biblioteka znów będzie dostępna.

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
notebook-chip-all = Wszystkie { $count }
notebook-source-this-mac = { $system ->
    [mac] ten Mac
   *[other] ten komputer
}
notebook-from-a-kobo = czytnik { $maker }
notebook-unplaced = { $system ->
    [mac] Źródło tych zakreśleń: { $from }. Kopia na tym Macu to inne wydanie i nie zawiera ich tekstu, więc nie mają strony ani kontekstu. Zostają w Notatniku i na urządzeniu.
   *[other] Źródło tych zakreśleń: { $from }. Kopia na tym komputerze to inne wydanie i nie zawiera ich tekstu, więc nie mają strony ani kontekstu. Zostają w Notatniku i na urządzeniu.
}
notebook-unplaced-tolino = Te zakreślenia pochodzą z czytnika Tolino. Plik notes.txt nie podaje miejsca w książce, a ich zaznaczony tekst nie występuje w książce dokładnie raz, więc nie mają strony ani kontekstu. Zostają w Notatniku.
notebook-matches = { $count ->
    [one] 1 wynik
    [few] { $count } wyniki
    [many] { $count } wyników
   *[other] { $count } wyniku
}
notebook-no-hits = Żadne zakreślenie ani żadna notatka nie zawiera „{ $query }”.
notebook-no-highlights-yet = Nie ma jeszcze zakreśleń. Zakreślaj w widoku czytania lub zsynchronizuj urządzenie.
notebook-loading = Wczytywanie…
notebook-highlights-not-loaded = Nie udało się wczytać zakreśleń
notebook-try-again = Spróbuj ponownie
notebook-highlight-spoken = Zakreślenie, kolor { $colour }
notebook-highlight-spoken-page = Zakreślenie, kolor { $colour }, { $page }
notebook-highlight-spoken-note = { $highlight }. Notatka: { $note }
notebook-page-spoken = strona { $page }
notebook-page-estimated-spoken = około strony { $page }
notebook-percent-spoken = przy około { $percent }%
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Klawisze strzałek w górę i w dół przechodzą od zakreślenia do zakreślenia, a klawisz Return – do jego czynności.
notebook-highlight-start = { $start }…
notebook-highlight-action = { $action }: „{ $highlight }”
notebook-export-format = { $format }…
notebook-export-count = { $count ->
    [one] Eksportuj 1 zakreślenie
    [few] Eksportuj { $count } zakreślenia
    [many] Eksportuj { $count } zakreśleń
   *[other] Eksportuj { $count } zakreślenia
}
notebook-highlight-colour = Kolor: { $colour }
notebook-colour-menu = Kolor
notebook-book-first-row = { $highlight } Skrót Shift+Tab przechodzi do przycisków „Otwórz w Notatniku”, „Eksportuj” i „Kopiuj wszystko”.

notebook-words = { $count ->
    [one] 1 słowo
    [few] { $count } słowa
    [many] { $count } słów
   *[other] { $count } słowa
}
notebook-all-words = { $count ->
    [one] 1 słowo
    [few] { $count } słowa
    [many] { $count } słów
   *[other] { $count } słowa
} · wszystkie biblioteki
notebook-all-books = Wszystkie książki
notebook-words-loading = Wczytywanie…
notebook-words-not-loaded = Nie udało się wczytać słów
notebook-no-words-yet = Nie ma jeszcze słów
notebook-no-words-help = Przytrzymaj słowo w widoku czytania, aby sprawdzić je w słowniku, a potem zapisz je na liście „Moje słowa”.
notebook-no-words-help-sync = Przytrzymaj słowo w widoku czytania, aby sprawdzić je w słowniku, a potem zapisz je na liście „Moje słowa”. Słowa zapisane na czytniku Kobo lub Kindle trafiają tu podczas synchronizacji: przejrzyj kierunek Urządzenie → { -brand-name } na ekranie „Synchronizacja”.
notebook-go-to-sync = Przejdź do synchronizacji
notebook-no-words-hold = Żadne słowo nie zawiera „{ $query }”.
notebook-words-order = Najpierw najnowsze · kliknij słowo, aby zobaczyć całe hasło
notebook-copy-all-words = Kopiuj wszystko
notebook-term-in-book = w książce „{ $title }”
notebook-no-entry = { $system ->
    [mac] Brak hasła w słownikach na tym Macu.
   *[other] Brak hasła w słownikach na tym komputerze.
}
notebook-no-dictionary = Żaden słownik nie jest gotowy. Pobierz słownik w sekcji Ustawienia › Czytanie › Sprawdzanie w słowniku.
notebook-remove-words = { $count ->
    [0] Usuń
    [one] Usuń
    [few] Usuń { $count } słowa
    [many] Usuń { $count } słów
   *[other] Usuń { $count } słowa
}
notebook-remove-words-name = { $count ->
    [0] Usuń słowo „{ $word }”
    [one] Usuń słowo „{ $word }”
    [few] Usuń { $count } słowa z grupy „{ $word }”
    [many] Usuń { $count } słów z grupy „{ $word }”
   *[other] Usuń { $count } słowa z grupy „{ $word }”
}
notebook-word-remove-keys = Klawisz Tab przechodzi do przycisku „{ $remove }”.
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
    [one] Usunięto słowo „{ $word }” z listy „Moje słowa”.
    [few] Usunięto { $count } słowa z grupy „{ $word }” z listy „Moje słowa”.
    [many] Usunięto { $count } słów z grupy „{ $word }” z listy „Moje słowa”.
   *[other] Usunięto { $count } słowa z grupy „{ $word }” z listy „Moje słowa”.
}
notebook-not-exported = Zakreślenia nie zostały wyeksportowane. { $reason }
notebook-word-not-spoken = Słowo nie zostało wymówione. { $reason }
notebook-words-not-loaded-reason = Nie udało się wczytać słów. { $reason }
