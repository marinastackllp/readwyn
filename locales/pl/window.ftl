window-place-library = Biblioteka
window-place-notebook = Notatnik
window-place-stats = Statystyki
window-place-health = Porządki
window-place-sync = Synchronizacja
window-place-settings = Ustawienia
window-place-library-spoken = { $count ->
    [one] Biblioteka, 1 książka
    [few] Biblioteka, { $shown } książki
    [many] Biblioteka, { $shown } książek
   *[other] Biblioteka, { $shown } książki
}
window-place-notebook-spoken = { $count ->
    [one] Notatnik, 1 zakreślenie
    [few] Notatnik, { $shown } zakreślenia
    [many] Notatnik, { $shown } zakreśleń
   *[other] Notatnik, { $shown } zakreślenia
}
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 słowo
    [few] { $shown } słowa
    [many] { $shown } słów
   *[other] { $shown } słowa
}
window-place-notebook-description = Lista „Moje słowa” i Twoje notatki do książek
window-place-year-review-description = Krótka historia Twojego roku, karta po karcie. Wszystkie lata są w Statystykach.
window-place-year-review-description-books = { $count ->
    [one] 1 ukończona książka. Krótka historia Twojego roku, karta po karcie. Wszystkie lata są w Statystykach.
    [few] { $count } ukończone książki. Krótka historia Twojego roku, karta po karcie. Wszystkie lata są w Statystykach.
    [many] { $count } ukończonych książek. Krótka historia Twojego roku, karta po karcie. Wszystkie lata są w Statystykach.
   *[other] { $count } ukończonej książki. Krótka historia Twojego roku, karta po karcie. Wszystkie lata są w Statystykach.
}
window-year-review-line = { $count ->
    [one] 1 książka · Zobacz swój rok
    [few] { $count } książki · Zobacz swój rok
    [many] { $count } książek · Zobacz swój rok
   *[other] { $count } książki · Zobacz swój rok
}
window-year-review-line-see = Zobacz swój rok
window-sync-description = { $device }: przycisk „Wysuń urządzenie”, opcje tego urządzenia i przegląd jego zmian.
window-place-health-spoken = { $count ->
    [one] Porządki, 1 problem
    [few] Porządki, { $shown } problemy
    [many] Porządki, { $shown } problemów
   *[other] Porządki, { $shown } problemu
}
window-show-sidebar = Pokaż pasek boczny
window-sidebar = Pasek boczny
window-title = { -brand-name }
window-search-placeholder = Szukaj tytułów, autorów, serii
window-search-spoken = Szukaj tytułów, autorów, serii
window-shelf-name-placeholder = Nowa półka
window-find-author-placeholder = Znajdź autora
window-find-tag-placeholder = Znajdź tag
window-review-placeholder = Jak oceniasz tę książkę?
window-search-description = Klawisz F1 odczytuje klawisze tego okna.

window-no-library = Brak biblioteki
window-switcher-spoken = { $name }, { $line }
window-switcher-spoken-remote = { $name }, biblioteka urządzenia { $device }, dostęp: { $level }
window-switcher-switch-or-create = Przełącz na inną lub utwórz nową
window-switcher-description-remote = Wybierz bibliotekę. Twój dostęp: { $access }
window-libraries-here = { $system ->
    [mac] Biblioteki na tym Macu
   *[other] Biblioteki na tym komputerze
}
window-create-library = Utwórz bibliotekę…
window-import-calibre = Importuj z calibre…
window-use-libraries-here = { $system ->
    [mac] Użyj bibliotek na tym Macu
   *[other] Użyj bibliotek na tym komputerze
}
window-use-libraries-other = Użyj bibliotek na innym komputerze…
window-manage-libraries = Zarządzaj bibliotekami…
window-no-device = Brak urządzenia
window-pair-deny = Odmów
window-pair-allow = Zezwól
window-device-access = Przyznaj dostęp…
window-device-open-sync = Otwórz synchronizację
window-device-review = Przejrzyj zmiany
window-device-more = Więcej czynności dla tego urządzenia
window-device-more-spoken = Więcej czynności dla urządzenia { $device }
window-device-menu-sync = Synchronizuj
window-eject-device = Wysuń urządzenie { $name }
window-importing-calibre = Importowanie z calibre
window-quit-importing-title = Zatrzymać import z calibre i zakończyć?
window-quit-importing-device-title = Zatrzymać import z { $device } i zakończyć?
window-quit-importing-text = { $count ->
    [one] Import zatrzyma się po bieżącej książce. Książka, która już dotarła, zostaje w bibliotece „{ $library }”.
    [few] Import zatrzyma się po bieżącej książce. { $count } książki, które już dotarły, zostają w bibliotece „{ $library }”.
    [many] Import zatrzyma się po bieżącej książce. { $count } książek, które już dotarły, zostaje w bibliotece „{ $library }”.
   *[other] Import zatrzyma się po bieżącej książce. { $count } książki, które już dotarły, zostaje w bibliotece „{ $library }”.
}
window-quit-imports-title = Zatrzymać importy i zakończyć?
window-quit-imports-text = Każdy import zatrzyma się po swojej bieżącej książce. Książki, które już dotarły, zostają w swoich bibliotekach.
window-quit-importing-keep = Kontynuuj import
window-quit-importing-quit = Zatrzymaj i zakończ
window-quit-stopping-import = Zatrzymywanie importu…
window-quit-merge-title = Zatrzymać scalanie i zakończyć?
window-quit-split-title = Zatrzymać dzielenie i zakończyć?
window-quit-add-title = Zatrzymać dodawanie książek i zakończyć?
window-quit-fetch-title = Zatrzymać pobieranie szczegółów książek i zakończyć?
window-quit-covers-title = Zatrzymać wyszukiwanie okładek i zakończyć?
window-quit-count-title = Zatrzymać liczenie słów i zakończyć?
window-quit-convert-title = Zatrzymać konwertowanie książek i zakończyć?
window-quit-check-title = Zatrzymać sprawdzanie plików książek i zakończyć?
window-quit-sync-title = Zatrzymać synchronizację i zakończyć?
window-quit-send-title = Zatrzymać wysyłanie na urządzenie i zakończyć?
window-quit-remove-title = Zatrzymać usuwanie książki z urządzenia i zakończyć?
window-quit-eject-title = Zatrzymać wysuwanie urządzenia i zakończyć?
window-quit-restore-title = Zatrzymać przywracanie kopii zapasowej i zakończyć?
window-quit-goodreads-title = Zatrzymać import z Goodreads i zakończyć?
window-quit-offline-title = Zatrzymać pobieranie książki i zakończyć?
window-quit-tasks-title = Zatrzymać te zadania i zakończyć?
window-quit-whole-text = Jeśli operacja nie zostanie ukończona, Twoje książki pozostaną bez zmian.
window-quit-parts-text = To, co już zrobiono, zostaje.
window-quit-search-text = To, co wyszukiwanie dotąd znalazło, nie trafi do Twoich książek. Możesz wyszukać ponownie później.
window-quit-device-text = { -brand-name } najpierw dokończy zapis na urządzeniu, co potrwa najwyżej minutę. Nie odłączaj urządzenia, dopóki { -brand-name } się nie zamknie.
window-quit-tasks-device-text = To, co już zrobiono, zostaje. Jeśli urządzenie jest podłączone, nie odłączaj go, dopóki { -brand-name } się nie zamknie.
window-quit-tasks-keep = Kontynuuj pracę
window-quit-tasks-quit = Zatrzymaj i zakończ
window-quit-stopping-tasks = Zatrzymywanie zadań…
window-quit-lost-notes-title = { $count ->
    [one] Twoja notatka nie jest zapisana.
    [few] Twoje notatki nie są zapisane.
    [many] Twoje notatki nie są zapisane.
   *[other] Twoje notatki nie są zapisane.
}
window-quit-lost-notes-text = { $count ->
    [one] { -brand-name } nie może zapisać jej ani w bibliotece, ani na tym komputerze. Jeśli teraz zakończysz, notatka zostanie utracona.
    [few] { -brand-name } nie może zapisać ich ani w bibliotece, ani na tym komputerze. Jeśli teraz zakończysz, notatki zostaną utracone.
    [many] { -brand-name } nie może zapisać ich ani w bibliotece, ani na tym komputerze. Jeśli teraz zakończysz, notatki zostaną utracone.
   *[other] { -brand-name } nie może zapisać ich ani w bibliotece, ani na tym komputerze. Jeśli teraz zakończysz, notatki zostaną utracone.
}
window-quit-lost-reviews-title = { $count ->
    [one] Twoja recenzja nie jest zapisana.
    [few] Twoje recenzje nie są zapisane.
    [many] Twoje recenzje nie są zapisane.
   *[other] Twoje recenzje nie są zapisane.
}
window-quit-lost-reviews-text = { $count ->
    [one] { -brand-name } nie może zapisać jej ani w bibliotece, ani na tym komputerze. Jeśli teraz zakończysz, recenzja zostanie utracona.
    [few] { -brand-name } nie może zapisać ich ani w bibliotece, ani na tym komputerze. Jeśli teraz zakończysz, recenzje zostaną utracone.
    [many] { -brand-name } nie może zapisać ich ani w bibliotece, ani na tym komputerze. Jeśli teraz zakończysz, recenzje zostaną utracone.
   *[other] { -brand-name } nie może zapisać ich ani w bibliotece, ani na tym komputerze. Jeśli teraz zakończysz, recenzje zostaną utracone.
}
window-quit-lost-both-title = Twoje notatki i recenzje nie są zapisane.
window-quit-lost-both-text = { -brand-name } nie może zapisać ich ani w bibliotece, ani na tym komputerze. Jeśli teraz zakończysz, notatki i recenzje zostaną utracone.
window-quit-lost-quit = Zakończ mimo to
window-quit-lost-cancel = Anuluj
window-quit-saving-title = Twoje zmiany są nadal zapisywane
window-quit-saving-text = Jeśli teraz zakończysz, niezapisane zmiany zostaną utracone.
window-quit-saving-keep = Czekaj dalej
window-quit-saving-quit = Zakończ mimo to
window-waiting-to-send = Oczekiwanie na wysłanie

window-guest-private = Prywatne czytanie
window-guest-badge = GOŚĆ
window-guest-connected-line = Połączono z urządzeniem { $name }
window-guest-unreachable-line = Nie można połączyć się z urządzeniem { $name }
window-guest-open = Otwieranie i czytanie każdej książki
window-guest-nothing-saved = Nic nie jest zapisywane: ani postęp, ani zakreślenia, ani oceny

window-toast-error = Błąd
window-toast-dismiss = Zamknij
window-toast-undo = Cofnij
window-toast-held-spoken = { $text } Opcja „Cofnij” jest w powiadomieniu.
window-toast-more-failures = { $more ->
    [one] { $shown } I jeszcze 1 problem.
    [few] { $shown } I jeszcze { $more } problemy.
    [many] { $shown } I jeszcze { $more } problemów.
   *[other] { $shown } I jeszcze { $more } problemu.
}
window-chooser-opens = Otwieranie okna wyboru pliku…
window-chooser-failed = { $system ->
    [mac] Nie udało się otworzyć okna wyboru pliku. Uruchom ponownie aplikację { -brand-name }, a potem spróbuj ponownie.
    [windows] Aplikacja { -brand-name } nie otrzymała pliku ani folderu z okna wyboru pliku. Wybierz plik lub folder na dysku tego komputera, a potem spróbuj ponownie.
   *[other] Nie udało się otworzyć okna wyboru pliku. Zainstaluj xdg-desktop-portal-gtk, a potem spróbuj ponownie.
}
window-device-spoken = { $device }, { $line }
window-title-remote = { -brand-name }, biblioteki na urządzeniu { $name }
window-switcher-description-remote-read = Wybierz bibliotekę. Poziom „Odczyt” pozwala ustawić status czytania książki, zachować miejsce w książce, zakreślać, przechowywać książki offline i synchronizować czytnik.
window-connection-description = Otwiera sekcję „Inne urządzenia” w Ustawieniach: połączenie, Twój dostęp i przycisk „Rozłącz”.
window-device-status-spoken = { $device }, { $line }. Przycisk „{ $action }” jest na pasku bocznym: skrót { $back } trzy razy z pola wyszukiwania.
window-pair-request-spoken = Urządzenie { $name } prosi o połączenie, numer parowania: { $number }. Przyciski „Zezwól” i „Odmów” są na pasku bocznym: skrót { $back } z pola wyszukiwania przenosi do nich. W sekcji „Inne urządzenia” w Ustawieniach możesz też wybrać jego dostęp.
window-remote-status-spoken = Wyświetlane są biblioteki na urządzeniu { $name }.
window-library-opened-spoken = Okno pokazuje teraz bibliotekę: { $place }.
window-keys-spoken = Klawisz Tab przechodzi z paska bocznego do wyszukiwania i książek, a skrót { $back } wraca. Pasek boczny zawiera Bibliotekę, Notatnik z Twoimi zakreśleniami i listą „Moje słowa”, Statystyki oraz Synchronizację z przeglądem zmian czytnika i przyciskiem „Wysuń urządzenie”. Klawisze strzałek przechodzą od książki do książki, a klawisz Return otwiera kartę książki. Skrót { $menu } otwiera menu książki. Skrót { $search } przechodzi do wyszukiwania. Skrót { $add } dodaje książki. Skrót { $settings } otwiera Ustawienia z głosami, czytnikami i innymi urządzeniami. Klawisz Esc wraca do biblioteki. Klawisz F1 ponownie odczytuje te klawisze.
window-keys-notebook-spoken = Klawisze strzałek w lewo i w prawo na kartach pokazują karty „Zakreślenia” i „Moje słowa”. Klawisz Tab przechodzi do wyszukiwania, książek i listy. Na liście klawisze strzałek w górę i w dół przechodzą między pozycjami. Na zakreśleniu klawisz Return przechodzi do jego czynności. Na słowie klawisz Return pokazuje pełne hasło, a klawisz Tab przechodzi do przycisku „Usuń”. Klawisz Esc wraca do biblioteki. Klawisz F1 ponownie odczytuje te klawisze.
window-keys-book-spoken = Klawisz Tab przechodzi przez czynności książki i do jej kart, a skrót { $back } wraca. Klawisze strzałek w lewo i w prawo na kartach pokazują karty „Przegląd”, „Zakreślenia”, „Recenzja” i „Szczegóły”. Karta „Przegląd” zawiera półki książki. Klawisz Esc wraca do biblioteki. Klawisz F1 ponownie odczytuje te klawisze.
window-keys-filter-spoken = Klawisz Tab przechodzi do następnego pola wyboru lub sekcji, a skrót { $back } wraca. Spacja zaznacza pole wyboru lub wybiera element. W sekcji elementów klawisze strzałek w lewo i w prawo przechodzą między elementami. Klawisz Esc zamyka filtr. Klawisz F1 ponownie odczytuje te klawisze.
window-keys-place-spoken = Klawisz Tab przechodzi przez ten ekran, a potem przez pasek boczny, a skrót { $back } wraca. Klawisz Esc wraca do biblioteki. Skrót { $search } przechodzi do wyszukiwania. Skrót { $settings } otwiera Ustawienia. Klawisz F1 ponownie odczytuje te klawisze.
window-start-failed-title = Nie udało się uruchomić aplikacji { -brand-name }
window-start-failed-text = { $reason } Zakończ aplikację { -brand-name } i otwórz ją ponownie.
window-start-failed-quit = Zakończ
window-start-failed-no-window = System nie otworzył okna aplikacji { -brand-name }.
