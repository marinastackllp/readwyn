## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = Biblioteka
window-place-notebook = Notatnik
window-place-stats = Statystyki
window-place-health = Porządki
window-place-sync = Synchronizacja
window-place-settings = Ustawienia
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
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
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 słowo
    [few] { $shown } słowa
    [many] { $shown } słów
   *[other] { $shown } słowa
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = Lista „Moje słowa” i Twoje notatki do książek
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = Krótka historia Twojego roku, karta po karcie. Wszystkie lata są w Statystykach.
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
    [one] 1 ukończona książka. Krótka historia Twojego roku, karta po karcie. Wszystkie lata są w Statystykach.
    [few] { $count } ukończone książki. Krótka historia Twojego roku, karta po karcie. Wszystkie lata są w Statystykach.
    [many] { $count } ukończonych książek. Krótka historia Twojego roku, karta po karcie. Wszystkie lata są w Statystykach.
   *[other] { $count } ukończonej książki. Krótka historia Twojego roku, karta po karcie. Wszystkie lata są w Statystykach.
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
    [one] 1 książka · Zobacz swój rok
    [few] { $count } książki · Zobacz swój rok
    [many] { $count } książek · Zobacz swój rok
   *[other] { $count } książki · Zobacz swój rok
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = Zobacz swój rok
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device }: przycisk „Wysuń urządzenie”, opcje tego urządzenia i przegląd jego zmian.
window-place-health-spoken = { $count ->
    [one] Porządki, 1 problem
    [few] Porządki, { $shown } problemy
    [many] Porządki, { $shown } problemów
   *[other] Porządki, { $shown } problemu
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = Pokaż pasek boczny
window-sidebar = Pasek boczny
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = Szukaj tytułów, autorów, serii
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = Szukaj tytułów, autorów, serii
window-shelf-name-placeholder = Nowa półka
window-find-author-placeholder = Znajdź autora
window-find-tag-placeholder = Znajdź tag
window-review-placeholder = Jak oceniasz tę książkę?
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = Klawisz F1 odczytuje klawisze tego okna.

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = Brak biblioteki
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }, { $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }, biblioteka urządzenia { $device }, dostęp: { $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = Przełącz na inną lub utwórz nową
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync a Kobo." The name said only "access: Read", which sounded
# like read-only.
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
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = Zarządzaj bibliotekami…
# The title of the device card without a device.
window-no-device = Brak urządzenia
# The buttons of a request to pair.
window-pair-deny = Odmów
window-pair-allow = Zezwól
window-device-access = Przyznaj dostęp…
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = Otwórz synchronizację
window-device-review = Przejrzyj zmiany
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = Więcej czynności dla tego urządzenia
window-device-more-spoken = Więcej czynności dla urządzenia { $device }
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = Synchronizuj
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = Wysuń urządzenie { $name }
window-importing-calibre = Importowanie z calibre
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = Zatrzymać import z calibre i zakończyć?
# The same question for an import from an e-reader.
window-quit-importing-device-title = Zatrzymać import z { $device } i zakończyć?
window-quit-importing-text = { $count ->
    [one] Import zatrzyma się po bieżącej książce. Książka, która już dotarła, zostaje w bibliotece „{ $library }”.
    [few] Import zatrzyma się po bieżącej książce. { $count } książki, które już dotarły, zostają w bibliotece „{ $library }”.
    [many] Import zatrzyma się po bieżącej książce. { $count } książek, które już dotarły, zostaje w bibliotece „{ $library }”.
   *[other] Import zatrzyma się po bieżącej książce. { $count } książki, które już dotarły, zostaje w bibliotece „{ $library }”.
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = Zatrzymać importy i zakończyć?
window-quit-imports-text = Każdy import zatrzyma się po swojej bieżącej książce. Książki, które już dotarły, zostają w swoich bibliotekach.
window-quit-importing-keep = Kontynuuj import
window-quit-importing-quit = Zatrzymaj i zakończ
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = Zatrzymywanie importu…
window-waiting-to-send = Oczekiwanie na wysłanie

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = Prywatne czytanie
# The badge of the card. It shows in capitals.
window-guest-badge = GOŚĆ
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = Połączono z urządzeniem { $name }
window-guest-unreachable-line = Nie można połączyć się z urządzeniem { $name }
window-guest-open = Otwieranie i czytanie każdej książki
window-guest-nothing-saved = Nic nie jest zapisywane: ani postęp, ani zakreślenia, ani oceny

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = Błąd
window-toast-dismiss = Zamknij
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = Cofnij
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text } Opcja „Cofnij” jest w powiadomieniu.
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = Otwieranie okna wyboru pliku…
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }, { $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }, biblioteki na urządzeniu { $name }
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = Wybierz bibliotekę. Poziom „Odczyt” pozwala ustawić status czytania książki, zachować miejsce w książce, zakreślać, przechowywać książki offline i synchronizować czytnik Kobo.
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = Otwiera sekcję „Inne urządzenia” w Ustawieniach: połączenie, Twój dostęp i przycisk „Rozłącz”.
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }, { $line }. Przycisk „{ $action }” jest na pasku bocznym: skrót { $back } trzy razy z pola wyszukiwania.
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = Urządzenie { $name } prosi o połączenie, numer parowania: { $number }. Przyciski „Zezwól” i „Odmów” są na pasku bocznym: skrót { $back } z pola wyszukiwania przenosi do nich. W sekcji „Inne urządzenia” w Ustawieniach możesz też wybrać jego dostęp.
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = Wyświetlane są biblioteki na urządzeniu { $name }.
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = Okno pokazuje teraz bibliotekę: { $place }.
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Klawisz Tab przechodzi z paska bocznego do wyszukiwania i książek, a skrót { $back } wraca. Pasek boczny zawiera Bibliotekę, Notatnik z Twoimi zakreśleniami i listą „Moje słowa”, Statystyki oraz Synchronizację z przeglądem zmian czytnika i przyciskiem „Wysuń urządzenie”. Klawisze strzałek przechodzą od książki do książki, a klawisz Return otwiera kartę książki. Skrót { $menu } otwiera menu książki. Skrót { $search } przechodzi do wyszukiwania. Skrót { $add } dodaje książki. Skrót { $settings } otwiera Ustawienia z głosami, czytnikami i innymi urządzeniami. Klawisz Esc wraca do biblioteki. Klawisz F1 ponownie odczytuje te klawisze.
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = Klawisze strzałek w lewo i w prawo na kartach pokazują karty „Zakreślenia” i „Moje słowa”. Klawisz Tab przechodzi do wyszukiwania, książek i listy. Na liście klawisze strzałek w górę i w dół przechodzą między pozycjami. Na zakreśleniu klawisz Return przechodzi do jego czynności. Na słowie klawisz Return pokazuje pełne hasło, a klawisz Tab przechodzi do przycisku „Usuń”. Klawisz Esc wraca do biblioteki. Klawisz F1 ponownie odczytuje te klawisze.
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Klawisz Tab przechodzi przez czynności książki i do jej kart, a skrót { $back } wraca. Klawisze strzałek w lewo i w prawo na kartach pokazują karty „Przegląd”, „Zakreślenia”, „Recenzja” i „Szczegóły”. Karta „Przegląd” zawiera półki książki. Klawisz Esc wraca do biblioteki. Klawisz F1 ponownie odczytuje te klawisze.
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Klawisz Tab przechodzi do następnego pola wyboru lub sekcji, a skrót { $back } wraca. Spacja zaznacza pole wyboru lub wybiera element. W sekcji elementów klawisze strzałek w lewo i w prawo przechodzą między elementami. Klawisz Esc zamyka filtr. Klawisz F1 ponownie odczytuje te klawisze.
# What a screen reader hears after F1 on Stats, Clean up, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Klawisz Tab przechodzi przez ten ekran, a potem przez pasek boczny, a skrót { $back } wraca. Klawisz Esc wraca do biblioteki. Skrót { $search } przechodzi do wyszukiwania. Skrót { $settings } otwiera Ustawienia. Klawisz F1 ponownie odczytuje te klawisze.
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = Nie udało się uruchomić aplikacji { -brand-name }
window-start-failed-text = { $reason } Zakończ aplikację { -brand-name } i otwórz ją ponownie.
window-start-failed-quit = Zakończ
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = System nie otworzył okna aplikacji { -brand-name }.
