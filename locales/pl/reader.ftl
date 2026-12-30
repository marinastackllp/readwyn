reader-image-no-description = Obraz bez opisu

reader-page-document = Strona
reader-scroll-document = Widok przewijania

reader-math-part = { $words } { $role }

reader-track = Miejsce w książce

reader-page-line = str. { $page } z { $total }
reader-page-line-counting = str. { $page } z …
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Strona { $page } z { $total }
reader-spoken-page-counting = Strona { $page }
reader-spoken-pages-of = Strony od { $first } do { $last } z { $total }
reader-spoken-pages-counting = Strony od { $first } do { $last }
reader-spoken-place-in-view = { $view }: { $place }
reader-spoken-place-in-view-counting = { $view }: { $place }. Strony tego widoku są liczone od nowa.
reader-pages-view = Widok stron
reader-spoken-place-caret = { $place }. Ten wiersz jest na stronie { $page }.
reader-page-no-text = Brak tekstu na tej stronie
reader-page-images-no-text = { $count ->
    [one] Obraz, brak tekstu na tej stronie
    [few] { $count } obrazy, brak tekstu na tej stronie
    [many] { $count } obrazów, brak tekstu na tej stronie
   *[other] { $count } obrazu, brak tekstu na tej stronie
}

reader-add-target-books = { $count ->
    [one] 1 książka
    [few] { $count } książki
    [many] { $count } książek
   *[other] { $count } książki
}
reader-add-to-library = Dodaj do biblioteki „{ $library }”
reader-file-place-not-saved = Miejsce w książce nie jest zapisywane
reader-file-place-not-saved-until-add = Miejsce w książce nie jest zapisywane, dopóki nie dodasz tej książki
reader-file-no-highlights = Dodaj książkę, aby zachować zakreślenia
reader-file-no-bookmark-tip = Dodaj książkę do biblioteki, aby zachować zakładkę
reader-file-no-bookmarks = Dodaj książkę do biblioteki, aby zachować zakładkę.
reader-opened-from-own = Otwarto z biblioteki „{ $library }”.
reader-opened-from-named = Otwarto z Twojej biblioteki „{ $library }”.
reader-opened-from = Otwarto z Twojej biblioteki „{ $library }”.
reader-opened-at-device-place = Otwarto w miejscu w książce z Twojego urządzenia ({ $device }).
reader-other-files = { $count ->
    [one] { -brand-name } otwiera jedną książkę naraz. Nie otwarto drugiego pliku. Otwórz go osobno.
    [few] { -brand-name } otwiera jedną książkę naraz. Nie otwarto pozostałych { $count } plików. Otwórz każdy z nich osobno.
    [many] { -brand-name } otwiera jedną książkę naraz. Nie otwarto pozostałych { $count } plików. Otwórz każdy z nich osobno.
   *[other] { -brand-name } otwiera jedną książkę naraz. Nie otwarto pozostałych { $count } pliku. Otwórz każdy z nich osobno.
}

reader-pages-left-chapter = { $count ->
    [one] Do końca rozdziału: 1 strona
    [few] Do końca rozdziału: { $shown } strony
    [many] Do końca rozdziału: { $shown } stron
   *[other] Do końca rozdziału: { $shown } strony
}
reader-pages-left-chapter-last = Ostatnia strona rozdziału
reader-pages-left-book = { $count ->
    [one] Do końca książki: 1 strona
    [few] Do końca książki: { $shown } strony
    [many] Do końca książki: { $shown } stron
   *[other] Do końca książki: { $shown } strony
}
reader-private-nothing-saved = Nic nie jest zapisywane
reader-private-saved-page = Zapisane miejsce pozostaje na str. { $page }
reader-private-saved-place = Zapisane miejsce pozostaje bez zmian
reader-back-to-place = Wróć do { $place }

reader-bookmark-page = str. { $page }
reader-bookmark-page-here = str. { $page } · ta strona
reader-bookmark-here = ta strona
reader-bookmark-tip-private = Brak zakładek podczas prywatnego czytania
reader-bookmark-tip-remove = Usuń zakładkę · { $shortcut }
reader-bookmark-tip-add = Dodaj zakładkę · { $shortcut }
reader-full-screen = Pełny ekran
reader-full-screen-tip = Pełny ekran · { $shortcut }
reader-full-screen-exit = Wyłącz pełny ekran
reader-full-screen-exit-tip = Wyłącz pełny ekran · { $shortcut }
reader-full-screen-spoken = Pełny ekran. Paski są ukryte. Klawisz { $shortcut } wyłącza pełny ekran.
reader-full-screen-left = Pełny ekran wyłączony.
reader-bookmark-marks-page = Oznacza stronę { $page }
reader-bookmarks-empty-private = Prywatne czytanie nie zapisuje zakładek.
reader-bookmarks-empty-place = Naciśnij { $shortcut }, aby oznaczyć to miejsce.
reader-bookmarks-empty-page = Naciśnij { $shortcut }, aby oznaczyć tę stronę.

reader-contents-page-here = { $page } · jesteś tutaj
reader-contents-here = jesteś tutaj

reader-find-no-matches = Brak wyników
reader-find-position = { $current } z { $count }
reader-find-matches = { $count ->
    [one] 1 wynik
    [few] { $shown } wyniki
    [many] { $shown } wyników
   *[other] { $shown } wyniku
}
reader-find-count = { $count ->
    [one] 1 wynik · bez względu na wielkość liter, także wewnątrz słów
    [few] { $shown } wyniki · bez względu na wielkość liter, także wewnątrz słów
    [many] { $shown } wyników · bez względu na wielkość liter, także wewnątrz słów
   *[other] { $shown } wyniku · bez względu na wielkość liter, także wewnątrz słów
}
reader-find-place-page = str. { $page }

reader-lookup-download = Pobierz { $name }
reader-lookup-stop = Zatrzymaj
reader-lookup-try-again = Spróbuj ponownie
reader-lookup-not-ready = Żaden słownik nie jest gotowy
reader-lookup-downloading = Pobieranie słownika { $name }
reader-lookup-ready = Słownik { $name } jest gotowy
reader-lookup-stop-spoken = Zatrzymaj pobieranie słownika { $name }
reader-lookup-getting-ready-spoken = Przygotowywanie słownika { $name }
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows nie ma własnego słownika.
   *[other] Linux nie ma własnego słownika.
}
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows nie ma własnego słownika. { $offer }
   *[other] Linux nie ma własnego słownika. { $offer }
}
reader-lookup-offer = Słownik { $name } działa offline.
reader-lookup-offer-language = Słownik { $name } działa offline (język { $language }).
reader-lookup-offer-size = Słownik { $name } działa offline: jednorazowe pobranie, około { $size }.
reader-lookup-offer-language-size = Słownik { $name } działa offline (język { $language }): jednorazowe pobranie, około { $size }.
reader-lookup-speaking-voice = Odczytywanie: { $voice }
reader-lookup-speaking = Odczytywanie

reader-footnote-title-label = Przypis { $label }
reader-footnote-title = Przypis
reader-open-away = Książka „{ $title }” nie jest dostępna offline. Otworzy się, gdy jej biblioteka znów będzie dostępna.
reader-open-away-no-title = Ta książka nie jest dostępna offline. Otworzy się, gdy jej biblioteka znów będzie dostępna.
reader-key-selected = { $words }, zaznaczone
reader-end-of-book = Koniec książki
reader-start-of-book = Początek książki
reader-caret-cell = Wiersz { $row }, kolumna { $column }
reader-caret-cell-header = Wiersz { $row }, kolumna { $column }, { $header }
reader-caret-highlight = Zakreślenie, kolor { $colour }
reader-caret-cell-highlight = { $cell }. { $highlight }
reader-look-up-label = Sprawdź „{ $text }”
reader-find-label = Znajdź „{ $text }” w książce

reader-text-size = { $size } pt
reader-spacing-normal = Normalne
reader-spacing-custom = Własne
reader-font-failed = Nie udało się dodać czcionki „{ $name }”. { $reason }

reader-private = Prywatne czytanie · nic nie jest zapisywane
reader-private-spoken = Prywatne czytanie: nic nie jest zapisywane
reader-back-library = Biblioteka
reader-back-library-tip = Wróć do biblioteki
reader-back-book-tip = Wróć do książki
reader-back-book-spoken = Wróć do książki „{ $title }”
reader-back-book-spoken-tip = Zamyka tę książkę i wraca tam, skąd została otwarta
reader-aa = Aa
reader-contents = Spis treści
reader-find = Znajdź
reader-find-tip = Znajdź w tej książce { $shortcut }
reader-text = Tekst
reader-text-tip = Tekst i układ
reader-contents-holds = Rozdziały i zakładki
reader-text-holds = Rozmiar, kolor strony, styl, czcionka, odstępy i układ
reader-keys-spoken = Klawisze strzałek w górę i w dół odczytują wiersz. Klawisz Page Down przewraca stronę. Klawisz Tab przechodzi do następnego linku lub przypisu, a klawisz Return go otwiera. Klawisz Shift z klawiszem strzałki zaznacza tekst, a skrót { $word } zaznacza słowo. Skrót { $start } przechodzi na początek książki, a skrót { $end } – na koniec książki. Skrót { $page } przechodzi do strony o podanym numerze. Skrót { $menu } otwiera menu tekstu. Skrót { $toolbar } przechodzi do paska narzędzi. { $tab ->
    [highlights] Skrót { $highlights } otwiera zakreślenia książki. Klawisz F1 ponownie odczytuje te klawisze.
   *[none] Klawisz F1 ponownie odczytuje te klawisze.
}
reader-previous-page = Poprzednia strona
reader-next-page = Następna strona
reader-loading = Wczytywanie…

reader-contents-close = Zamknij
reader-contents-close-spoken = Zamknij panel spisu treści
reader-contents-tab = Spis treści
reader-bookmarks-tab = Zakładki
reader-contents-no-match = Brak rozdziału o tej nazwie
reader-contents-filter-spoken = { $count ->
    [one] 1 rozdział: { $first }. Klawisz strzałki w dół przechodzi do niego.
    [few] { $count } rozdziały, pierwszy: { $first }. Klawisz strzałki w dół przechodzi do nich.
    [many] { $count } rozdziałów, pierwszy: { $first }. Klawisz strzałki w dół przechodzi do nich.
   *[other] { $count } rozdziału, pierwszy: { $first }. Klawisz strzałki w dół przechodzi do nich.
}
reader-contents-panel = Spis treści
reader-contents-tabs = Spis treści i zakładki
reader-contents-panel-spoken = Karty „Spis treści” i „Zakładki” są u góry panelu.
reader-contents-row-page = { $title }, strona { $page }
reader-contents-row-page-here = { $title }, strona { $page }, jesteś tutaj
reader-contents-row-here = { $title }, jesteś tutaj
reader-contents-parts = Części: { $title }
reader-bookmarks-none = Nie ma jeszcze zakładek
reader-bookmark-remove-tip = Usuń zakładkę
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
reader-bookmark-row-remove-hint = Klawisz Tab lub skrót { $menu } przechodzi do przycisku „Usuń”.
reader-bookmark-row-described = { $passage }. { $hint }
reader-bookmark-row-described-ended = { $passage } { $hint }
reader-bookmark-removed = Usunięto zakładkę
reader-bookmark-remove-spoken = Usuń zakładkę: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Usuń zakładkę: { $title }
reader-bookmark-added = Dodano zakładkę
reader-bookmark-added-page = Dodano zakładkę na stronie { $page }
reader-bookmark-added-spread = Dodano zakładkę na początku strony { $page }, na rozkładówce stron od { $page } do { $last }
reader-bookmarks-none-spoken = Nie ma jeszcze zakładek. { $line }
reader-highlights-tab = Zakreślenia
reader-highlights-tab-tip = Zakreślenia { $shortcut }
reader-contents-panel-highlights = Spis treści, zakładki i zakreślenia
reader-contents-tabs-highlights = Spis treści, zakładki i zakreślenia
reader-contents-panel-highlights-spoken = Karty „Spis treści”, „Zakładki” i „Zakreślenia” są u góry panelu.
reader-highlights-list = Zakreślenia w tej książce
reader-highlight-row-spoken = Zakreślenie, kolor { $colour }, { $chapter }, strona { $page }: { $text }
reader-highlight-row-spoken-about = Zakreślenie, kolor { $colour }, { $chapter }, około strony { $page }: { $text }
reader-highlight-row-spoken-no-page = Zakreślenie, kolor { $colour }, { $chapter }: { $text }
reader-highlight-row-spoken-note = { $row }. Notatka: { $note }
reader-highlight-row-spoken-note-ended = { $row } Notatka: { $note }
reader-highlight-row-keys = Klawisze strzałek w górę i w dół przechodzą od zakreślenia do zakreślenia. Klawisz Return pokazuje zakreślenie na jego stronie, z kolorami, notatką oraz przyciskami „Kopiuj” i „Usuń zakreślenie”.
reader-highlight-row-keys-private = Klawisze strzałek w górę i w dół przechodzą od zakreślenia do zakreślenia. Klawisz Return pokazuje zakreślenie na jego stronie.
reader-highlights-none = Nie ma jeszcze zakreśleń
reader-highlights-empty-line = Zaznacz słowa na stronie, a potem wybierz kolor.
reader-highlights-empty-private = Prywatne czytanie nie tworzy zakreśleń.
reader-highlights-none-spoken = Nie ma jeszcze zakreśleń. { $line }
reader-highlights-not-in-copy = { $count ->
    [one] Ta kopia nie zawiera Twojego zakreślenia
    [few] Ta kopia nie zawiera Twoich { $count } zakreśleń
    [many] Ta kopia nie zawiera Twoich { $count } zakreśleń
   *[other] Ta kopia nie zawiera Twoich { $count } zakreślenia
}
reader-highlights-not-loaded = Nie udało się wczytać zakreśleń
reader-highlights-not-loaded-spoken = Nie udało się wczytać zakreśleń. { $reason }
reader-highlights-try-again = Spróbuj ponownie
reader-highlights-export = Eksportuj
reader-highlights-open-in-notebook = Otwórz w Notatniku

reader-find-previous-tip = Poprzedni wynik { $shortcut }
reader-find-next-tip = Następny wynik { $shortcut }
reader-find-done = Gotowe
reader-back-tip = Wróć do miejsca czytania { $shortcut }
reader-back-spoken-tip = Wraca do miejsca czytania
reader-stay-here = Zostań tutaj
reader-stay-spoken-tip = Ustawia tę stronę jako miejsce w książce: tu książka otworzy się następnym razem
reader-back-kept = Twoje miejsce w książce pozostaje na { $place }. Naciśnij klawisz Esc, a potem klawisz Tab, aby przejść do przycisków „Wróć do { $place }” i „Zostań tutaj” w stopce.
reader-back-offered = Czytanie było na { $place }. Naciśnij { $shortcut }, aby tam wrócić.
reader-stayed = Twoje miejsce w książce jest teraz tutaj
reader-find-spoken-match = Wynik { $current } z { $count }: { $context }
reader-find-spoken-position = Wynik { $current } z { $count }
reader-find-spoken-match-keys = { $total ->
    [one] Wynik { $current } z { $count }: { $context }. Klawisz Return pokazuje go na stronie.
    [few] Wynik { $current } z { $count }: { $context }. Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
    [many] Wynik { $current } z { $count }: { $context }. Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
   *[other] Wynik { $current } z { $count }: { $context }. Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
}
reader-find-spoken-position-keys = { $total ->
    [one] Wynik { $current } z { $count }. Klawisz Return pokazuje go na stronie.
    [few] Wynik { $current } z { $count }. Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
    [many] Wynik { $current } z { $count }. Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
   *[other] Wynik { $current } z { $count }. Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
}
reader-find-spoken-match-keys-ended = { $total ->
    [one] Wynik { $current } z { $count }: { $context } Klawisz Return pokazuje go na stronie.
    [few] Wynik { $current } z { $count }: { $context } Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
    [many] Wynik { $current } z { $count }: { $context } Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
   *[other] Wynik { $current } z { $count }: { $context } Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
}

reader-go-to-page-pages-tip = Idź do strony… { $shortcut } · Strony przy tym rozmiarze tekstu
reader-go-to-page-title = Idź do strony
reader-go-to-page-field = Strona
reader-go-to-page-go = Przejdź

reader-listen = Słuchaj
reader-listen-tip = Słuchaj · zaznacz słowo, aby zacząć od niego
reader-listen-stop-tip = Zatrzymaj słuchanie
reader-listen-back-to-voice = Wróć do zdania
reader-listen-back-to-voice-tip = Pokaż odczytywane zdanie
reader-listen-here = Słuchaj stąd
reader-listen-here-tip = Słuchaj od początku tej strony
reader-listen-no-voices = Nie ma jeszcze głosów (język { $language }).
reader-listen-close = Zamknij
reader-listen-offer-stop = Zatrzymaj
reader-listen-offer-voices = Głosy…
reader-listen-offer-later = Nie teraz
reader-listen-offer-try-again = Spróbuj ponownie
reader-listen-offer-download = Pobierz
reader-listen-pause-tip = Wstrzymaj · Spacja
reader-listen-play-tip = Odtwórz · Spacja
reader-listen-ended = Koniec książki
reader-listen-started = Słuchanie: { $voice }. Pasek odtwarzacza jest pod stroną: klawisz Tab przechodzi do niego po numerze strony.
reader-listen-started-no-voice = Słuchanie. Pasek odtwarzacza jest pod stroną: klawisz Tab przechodzi do niego po numerze strony.
reader-listen-chapter = Rozdział: { $title }
reader-listen-previous = Poprzednie zdanie
reader-listen-next = Następne zdanie
reader-listen-speed = Szybkość
reader-listen-voices = Głosy…
reader-listen-player = Słuchanie
reader-listen-player-chapter-left = Słuchanie, { $chapter }, { $left }
reader-listen-player-chapter = Słuchanie, { $chapter }
reader-listen-player-left = Słuchanie, { $left }
reader-listen-speed-spoken = Szybkość, { $speed }
reader-listen-voice-spoken = Głos, { $voice }
reader-listen-voice-menu = Głos
reader-listen-voice-menu-book = Głos wybrany tutaj staje się głosem tej książki.
reader-listen-voice-automatic-tip = Automatycznie wybrano głos { $voice }: ta książka nie ma własnego głosu. Klawisz Return ustawia { $voice } jako głos tej książki.
reader-listen-spoken-tip = Odczytuje książkę na głos: odtwarza jej nagraną narrację, jeśli ją ma, a jeśli nie – używa głosu.

reader-lookup-phrases = Wyrażenia
reader-lookup-derivatives = Wyrazy pochodne
reader-lookup-origin = Pochodzenie
reader-lookup-spoken-part = { $name }:
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }: { $text }
reader-lookup-spoken-sense-plain-label = { $label }: { $text }
reader-lookup-spoken-example = Na przykład: { $example }
reader-lookup-spoken-parent = Z hasła { $headword }:
reader-lookup-spoken-phrase = { $term }: { $text }
reader-lookup-spoken-section = { $heading }: { $text }
reader-lookup-saved = Na liście „Moje słowa”
reader-lookup-save = Zapisz na liście „Moje słowa”
reader-lookup-unsave-tip = Usuń z listy „Moje słowa”
reader-lookup-looked-up = Sprawdzane słowo:{ " " }
reader-lookup-no-entry = { $system ->
    [mac] Brak hasła w słownikach na tym Macu.
   *[other] Brak hasła w słownikach na tym komputerze.
}
reader-lookup-turn-on-more = Włącz więcej słowników w menu Słownik › Ustawienia.
reader-lookup-settings-path = Ustawienia › Czytanie › Sprawdzanie w słowniku
reader-lookup-listen-tip = Słuchaj od tego miejsca
reader-menu-highlight = Zakreśl
reader-menu-add-note = Dodaj notatkę
reader-menu-edit-note = Edytuj notatkę
reader-menu-copy = Kopiuj
reader-menu-delete-highlight = Usuń zakreślenie
reader-menu-spoken = { $target }: „{ $text }”
reader-menu-spoken-long = { $target } od „{ $start }” do „{ $end }”
reader-menu-spoken-note = { $menu }, z notatką „{ $note }”
reader-menu-spoken-no-note-first = { $target }, bez notatki: „{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, bez notatki, od „{ $start }” do „{ $end }”
reader-menu-target-selection = Zaznaczenie
reader-menu-target-highlight = Zakreślenie
reader-menu-target-highlight-colour = Zakreślenie, kolor { $colour }
reader-menu-add-note-colour-spoken = Dodaj notatkę lub zmień kolor
reader-menu-edit-note-colour-spoken = Edytuj notatkę lub zmień kolor
reader-menu-look-up-spoken = Sprawdź słowo „{ $word }”
reader-menu-no-text = Brak tekstu w tym miejscu. Zaznacz tekst klawiszem Shift i klawiszem strzałki, a potem naciśnij klawisz menu.
reader-note-placeholder = Napisz notatkę.
reader-find-placeholder = Szukaj w książce
reader-contents-placeholder = Znajdź rozdział

reader-highlight-colour = Kolor
reader-highlight-popover = Zakreślenie
reader-highlight-popover-spoken = Klawisz Esc wraca do strony; zakreślenie zostaje.
reader-highlight-delete = Usuń zakreślenie
reader-highlight-copy = Kopiuj
reader-highlight-add-note = Dodaj notatkę
reader-highlight-edit-note = Edytuj notatkę
reader-highlight-edit-note-tip = Edytuj notatkę
reader-note-new-line = { $shortcut } – nowy wiersz
reader-note-editor-spoken = Skrót { $shortcut } – nowy wiersz. Kolor zakreślenia jest przed notatką: naciśnij dwa razy skrót { $back }.
reader-note-cancel = Anuluj
reader-note-save = Zapisz notatkę
reader-note-cancel-spoken-tip = Zostawia notatkę bez zmian. Nowy kolor jest już zapisany.
reader-note-save-spoken-tip = Zapisuje notatkę. Nowy kolor jest już zapisany.
reader-note-saved = Zapisano notatkę
reader-highlight-saved-no-note = Zapisano zakreślenie bez notatki
reader-highlight-colour-saved = Nowy kolor zakreślenia: { $colour }
reader-highlight-made = Utworzono zakreślenie, kolor { $colour }: „{ $text }”
reader-highlight-made-no-text = Utworzono zakreślenie, kolor { $colour }
reader-highlight-not-saved = Nie zapisano zakreślenia. { $reason }
reader-highlight-colour-not-saved = Nie zapisano koloru zakreślenia. { $reason }
reader-highlight-not-deleted = Nie usunięto zakreślenia. { $reason }
reader-highlight-not-restored = Nie przywrócono zakreślenia. { $reason }
reader-note-not-saved = Nie zapisano notatki. { $reason }
reader-setting-not-saved = Nie zapisano ustawienia. { $reason }
reader-font-not-removed = Czcionka nie została usunięta. { $reason }
reader-bookmark-not-saved = Nie zapisano zakładki. { $reason }
reader-bookmark-not-removed = Nie usunięto zakładki. { $reason }
reader-word-not-saved = Nie zapisano słowa. { $reason }
reader-word-not-removed = Nie usunięto słowa. { $reason }
reader-place-not-saved = Nie zapisano miejsca w książce. { $reason }
reader-chapter-not-loaded = Nie udało się wczytać rozdziału. { $reason }
reader-word-not-looked-up = Nie sprawdzono słowa w słowniku. { $reason }
reader-search-stopped = Wyszukiwanie zatrzymało się. { $reason }
reader-listen-not-started = Słuchanie nie zostało rozpoczęte. { $reason }
reader-listen-not-stopped = Słuchanie nie zostało zatrzymane. { $reason }
reader-listen-not-moved = Słuchanie nie przeszło do innego miejsca. { $reason }
reader-listen-voice-not-changed = Głos nie został zmieniony. { $reason }
reader-listen-not-followed = Strona nie podążyła za głosem. { $reason }
reader-selection-add-note = Dodaj notatkę
reader-selection-private = Brak zakreśleń podczas prywatnego czytania
reader-selection-copy-tip = Kopiuj { $shortcut }
reader-selection-find = Znajdź w książce
reader-selection-look-up = Sprawdź · lub przytrzymaj słowo
reader-selection-listen = Słuchaj od tego miejsca
reader-footnote-go-to-note = Przejdź do przypisu
reader-picture-title = Obraz
reader-picture-opens = Otwiera obraz w całym oknie
reader-picture-back = Wróć do strony
reader-picture-back-tip = Wróć do strony · Esc
reader-picture-fit = Wróć do dopasowania · { $shortcut }
reader-picture-keys = Klawisz Esc wraca do strony. Skrót { $larger } powiększa obraz, a klawisze strzałek go przesuwają.
reader-notes-heading = Przypisy
reader-text-font = Czcionka
reader-text-spacing = Odstępy
reader-text-layout = Układ
reader-text-add-font-prompt = Dodaj
reader-text-remove-font = Usuń czcionkę
reader-text-add-font = Dodaj czcionkę…
reader-text-font-missing = Brak na tym komputerze
reader-text-smaller = Mniejszy tekst
reader-text-larger = Większy tekst
reader-text-page-colour = Kolor strony
reader-text-choice-place-spoken = { $index } z { $count }
reader-text-page-app-tip = Według jasnego lub ciemnego wyglądu aplikacji
reader-text-customize-row = Dostosuj
reader-text-customize-title = Dostosuj
reader-text-customize-spoken = Dostosuj, czcionka { $font }, widok { $view }
reader-text-customize-tip = Otwiera ustawienia czcionki, odstępów i układu.
reader-text-page = Strona
reader-text-style = Styl
reader-text-fonts-note = Czcionka Atkinson jest przeznaczona dla osób słabowidzących. Czcionka Lexend ułatwia czytanie.
reader-text-font-low-vision-spoken = Dla osób słabowidzących, { $index } z { $count }
reader-text-font-easier-reading-spoken = Ułatwia czytanie, { $index } z { $count }
reader-text-page-app-spoken = Według motywu aplikacji, jasnego lub ciemnego, { $index } z { $count }
reader-text-line = Wiersze
reader-text-letters = Litery
reader-text-words = Słowa
reader-text-line-spoken = Odstęp między wierszami
reader-text-letters-spoken = Odstęp między literami
reader-text-words-spoken = Odstęp między słowami
reader-text-view = Widok
reader-text-margins = Marginesy
reader-text-page-turn = Przewracanie stron
reader-text-turn-spoken = Przewracanie stron, { $turn }
reader-text-row-spoken = { $row }, { $summary }
reader-text-less-motion-fades = Opcja „Mniej ruchu” jest włączona: strony zmieniają się przez przenikanie.
reader-text-back = Tekst
reader-text-back-spoken = Wróć do panelu „Tekst i układ”
reader-text-reset-to-style = Przywróć styl { $style }
reader-text-applies = { $system ->
    [mac] Dotyczy wszystkich książek na tym Macu.
   *[other] Dotyczy wszystkich książek na tym komputerze.
}
reader-text-customize-dialog-spoken = { $system ->
    [mac] Dostosuj: czcionka, odstępy i układ. Dotyczy wszystkich książek na tym Macu.
   *[other] Dostosuj: czcionka, odstępy i układ. Dotyczy wszystkich książek na tym komputerze.
}
reader-opening = Otwieranie książki
reader-file-not-in-library = Poza Twoją biblioteką
reader-file-not-in-library-tip = Nic nie jest zapisywane, dopóki książka nie trafi do biblioteki
reader-add-menu-heading = Dodaj do
reader-notice-dismiss = Zamknij

reader-toc-section = Sekcja { $number }
