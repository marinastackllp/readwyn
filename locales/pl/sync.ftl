## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = Status
sync-field-progress = Postęp
sync-field-rating = Ocena
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = Czas czytania
# What a row of the preview does.
sync-action-add = Dodaj
sync-action-update = Zaktualizuj
sync-action-delete = Usuń
sync-action-keep = Zachowaj
sync-action-set = Ustaw
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = Dodaj
sync-change-update = Zaktualizuj
sync-change-delete = Usuń
sync-change-keep = Zachowaj
# The thing that a change changes: "Add · Note".
sync-item-note = Notatka
sync-item-highlight = Zakreślenie
sync-item-colour = Kolor
sync-item-date = Data
sync-item-word = Słowo
sync-item-shelf = Półka

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = Model
sync-feature-firmware = Wersja firmware
sync-feature-progress = Postęp
sync-feature-status = Status czytania
sync-feature-rating = Ocena
sync-feature-time-read = Czas czytania
sync-feature-progress-to-device = Postęp na urządzenie
sync-feature-reading-to-device = Status czytania, ocena i czas czytania na urządzenie
sync-feature-highlight-colours = Kolory zakreśleń
sync-feature-highlight-deletions = Usunięcia zakreśleń
sync-feature-highlights-to-device = Zakreślenia i notatki na urządzenie
sync-feature-my-words = Moje słowa
sync-feature-my-words-to-device = Moje słowa na urządzenie
sync-feature-collections = Półki jako kolekcje
sync-feature-collections-to-device = Półki na urządzenie
# The title of a sync in the history.
sync-record-from-device = Urządzenie → { -brand-name }
sync-record-to-device = { -brand-name } → Urządzenie
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = Plik
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = postęp
sync-carries-highlights = zakreślenia
sync-carries-notes = notatki
sync-carries-status = status
sync-carries-rating = ocenę
# How long the reader read the book.
sync-carries-time-read = czas czytania
sync-carries-shelves = półki
sync-carries-my-words = Moje słowa

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = Urządzenie → { -brand-name }
sync-rules-app-device = { -brand-name } → Urządzenie
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = Przejrzyj ponownie
sync-rules-review = Przejrzyj
sync-rules-counted-again-after-last-sync = Policzono ponownie po ostatniej synchronizacji.
sync-rules-connected = Połączono
sync-rules-app-can-see-model-books = { -brand-name } zobaczy model i Twoje książki, gdy przyznasz dostęp.
sync-rules-not-yet-added-by-device = urządzenie jeszcze jej nie dodało
sync-rules-not-opened = nieotwarta
sync-rules-on-the-sd-card = na karcie SD
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = Półki, oceny, recenzje i daty lektury
sync-rules-convert-epub-kepub-when-sending = Konwertuj EPUB na KEPUB przy wysyłaniu
sync-rules-kobos-own-format-better-page = Własny format czytnika Kobo: lepsze numery stron i statystyki czytania. Tekst pozostaje taki sam.
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = Wysyłaj książki jako dokumenty osobiste
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = Czytnik Kindle pokazuje je w sekcji Dokumenty, a nie Książki.
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = Nie zmieniaj ukończonych książek
sync-rules-device-app-leaves-out-status = Kierunek Urządzenie → { -brand-name } nie zmienia statusu, postępu ani czasu czytania książki, która jest przeczytana w 100% w aplikacji { -brand-name }.
sync-rules-merge-highlights-notes-words = Scalaj zakreślenia, notatki i słowa
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = Gdy ta opcja jest wyłączona, synchronizacja je zastępuje, więc każda książka w miejscu docelowym staje się dokładnie taka jak w źródle.
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = Zezwól na dostęp w przeglądarce, a potem dokończ łączenie.
sync-rules-not-connected = Nie połączono
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = Wymaga klucza deweloperskiego · Ustawienia › Usługi czytania
sync-rules-connected-needs-access = Połączono · wymaga dostępu
sync-rules-connected-up-to-date = Połączono · aktualne
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html).
sync-rules-connected-busy = Połączono · zajęte
sync-rules-connected-in-use = Połączono · w użyciu
sync-rules-connected-no-permission = Połączono · brak uprawnień
sync-rules-connect-kobo-kindle-usb-cable = Podłącz czytnik Kobo lub Kindle kablem USB
sync-rules-in-app = w aplikacji { -brand-name }
sync-rules-on-the-device = na urządzeniu
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = Brak
sync-rules-no-note = Brak notatki
sync-rules-a-shelf-in-app = półka w aplikacji { -brand-name }
sync-rules-not-device-replacing-deletes-here = Nie ma tego na urządzeniu. Zastępowanie usuwa to tutaj.
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = niezaznaczone

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = Połączono.
sync-state-allow-access-browser-then-click = Zezwól na dostęp w przeglądarce, a potem kliknij „Dokończ łączenie”.
sync-state-disconnected = Rozłączono.
sync-state-apply = Zastosuj

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = Synchronizacja
sync-screen-eject-device = Wysuń urządzenie
sync-screen-no-device-connected = Nie podłączono urządzenia
sync-screen-connect-kobo-kindle-sync-reads = Podłącz czytnik Kobo lub Kindle kablem USB. Na czytniku Kobo stuknij „Connect” na ekranie. Synchronizacja tylko odczytuje urządzenie, dopóki jej nie przejrzysz.
sync-screen-options = Opcje
sync-screen-your-devices = Twoje czytniki
sync-screen-finder-window-opens-at-device = Otworzy się okno Findera z urządzeniem. Kliknij „Zezwól”.
sync-screen-choose-what-to-sync = Wybierz, co synchronizować
sync-screen-run-either-direction-first-only = Uruchom najpierw dowolny kierunek albo tylko jeden. Każdą zmianę zobaczysz, zanim cokolwiek zostanie zapisane.
sync-screen-where-two-differ-target-takes = Gdy oba miejsca się różnią, miejsce docelowe przejmuje wartość ze źródła.
sync-screen-so-order-matters-after-you = Dlatego kolejność ma znaczenie: gdy zastosujesz jeden kierunek, drugi ponownie policzy swoje zmiany.
sync-screen-up-to-date = Aktualne
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = Żadna książka nie jest jeszcze po obu stronach
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = Najpierw wyślij książkę na { $maker }
sync-screen-how-to-send = Synchronizacja nie kopiuje książek. W bibliotece wskaż okładkę i kliknij „{ $button }”.
# The button of the notice: it shows the library.
sync-screen-open-library = Otwórz bibliotekę
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = Brak zmian
sync-screen-counting-changes = Liczenie zmian…
sync-screen-hide = Ukryj
sync-screen-show = Pokaż
# Send to device and Remove from device write to the device: only a sync never adds or
# removes books there.
sync-screen-sync-never-adds-or-removes = { $count ->
    [one] Synchronizacja ją pomija. Synchronizacja nigdy nie dodaje ani nie usuwa książek na urządzeniu: wyślij lub usuń książkę na jej karcie.
    [few] Synchronizacja je pomija. Synchronizacja nigdy nie dodaje ani nie usuwa książek na urządzeniu: wyślij lub usuń książkę na jej karcie.
    [many] Synchronizacja je pomija. Synchronizacja nigdy nie dodaje ani nie usuwa książek na urządzeniu: wyślij lub usuń książkę na jej karcie.
   *[other] Synchronizacja je pomija. Synchronizacja nigdy nie dodaje ani nie usuwa książek na urządzeniu: wyślij lub usuń książkę na jej karcie.
}
sync-screen-keep-one-app-add-its = Aby zachować jedną z nich w aplikacji { -brand-name }, dodaj jej plik za pomocą „Dodaj książki”. Następna synchronizacja wtedy ją obejmie.
sync-screen-app-leaves-these-out-every = { -brand-name } pomija je w każdej synchronizacji z tym urządzeniem.
sync-screen-options-for-this-device = Opcje tego urządzenia
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = Do pierwszej synchronizacji lub pierwszego wysłania książek na to urządzenie te opcje zmieniają wartości domyślne w sekcji Ustawienia › Czytniki dla każdego czytnika bez własnych opcji.
sync-screen-reading-services = Usługi czytania
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = Rozłącz…
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = Anuluj
sync-screen-recent-syncs = Ostatnie synchronizacje
sync-screen-wait = Poczekaj
sync-screen-stop-and-eject = Zatrzymaj i wysuń
sync-screen-wait-sync-finish-before-you = Poczekaj, aż synchronizacja się zakończy, zanim odłączysz urządzenie, bo inaczej może ono utracić zakreślenia.
sync-screen-ejecting-the-device = Wysuwanie urządzenia
sync-screen-allow = Zezwól
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = Zmień nazwę…
sync-screen-rename-spoken = Zmień nazwę urządzenia { $device }…
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = Nazwa urządzenia
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = Zapisz

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = Scalaj zakreślenia, notatki i słowa
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = Nie zmieniaj ukończonych książek
sync-review-review-the-sync = Przejrzyj synchronizację
sync-review-nothing-change-device-app-agree = Nic do zmiany: urządzenie i { -brand-name } są zgodne.
sync-review-left-out = Pominięte

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = Eksperymentalne

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = Odczytywanie urządzenia
sync-ui-actions-syncing = Synchronizowanie
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = Łączenie

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = czytnik
sync-not-available = Niedostępne na tym urządzeniu ({ $maker })
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = Niedostępne na tym urządzeniu
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = Urządzenie ({ $maker }) jest zajęte
sync-blocked-held = Inny program używa urządzenia ({ $maker })
sync-blocked-no-permission = { -brand-name } nie może otworzyć urządzenia ({ $maker })
sync-try-again = Spróbuj ponownie
sync-changes = { $count ->
    [one] 1 zmiana
    [few] { $count } zmiany
    [many] { $count } zmian
   *[other] { $count } zmiany
}
sync-in-books = { $count ->
    [one] w 1 książce
    [few] w { $count } książkach
    [many] w { $count } książkach
   *[other] w { $count } książki
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $changes } { $books }
sync-review-changes = Przejrzyj: { $changes }
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = Policzono ponownie po ostatniej synchronizacji. Już się nie cofa: { $books }.
sync-counted-again-many = Policzono ponownie po ostatniej synchronizacji. Już się nie cofają: { $books }.
sync-nothing-goes = Nic nie trafia z biblioteki na to urządzenie ({ $maker }). Lista poniżej podaje powód.
# The same text for a device without a model name.
sync-nothing-goes-device = Nic nie trafia z biblioteki na to urządzenie. Lista poniżej podaje powód.
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = Wysyłaj i usuwaj książki na ich kartach: pliki EPUB, PDF i TXT trafiają do folderu Books, a książka z półki – do folderu tej półki. Nic innego nie trafia na ten czytnik Tolino. Lista poniżej podaje powód.
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest } i { $last }
# $library is the name of the open library.
sync-bring = Pobierz { $list } z urządzenia ({ $maker }) do { $library }.
sync-send = Wyślij { $list } z { $library } na urządzenie ({ $maker }).
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = Urządzenie ({ $maker }) dodaje wysłane książki, gdy je wysuniesz. Wysuń je, poczekaj, aż skończy, i podłącz je ponownie, aby wysłać te zmiany.
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = Zastosowano: { $changes }, { $when }.
sync-applied-unticked = { $applied } Niezaznaczone: { $count }.
# The facts of the device box.
sync-books-on-device = { $count ->
    [one] 1 książka na urządzeniu
    [few] { $count } książki na urządzeniu
    [many] { $count } książek na urządzeniu
   *[other] { $count } książki na urządzeniu
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
    [one] 1 wysłana, do dodania po wysunięciu
    [few] { $count } wysłane, do dodania po wysunięciu
    [many] { $count } wysłanych, do dodania po wysunięciu
   *[other] { $count } wysłanej, do dodania po wysunięciu
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
    [one] Wysuń, aby dodać 1 książkę
    [few] Wysuń, aby dodać { $count } książki
    [many] Wysuń, aby dodać { $count } książek
   *[other] Wysuń, aby dodać { $count } książki
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
    [one] Podłączono jeszcze 1 czytnik
    [few] Podłączono jeszcze { $count } czytniki
    [many] Podłączono jeszcze { $count } czytników
   *[other] Podłączono jeszcze { $count } czytnika
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }. { $hint }
sync-free = { $size } wolnego miejsca
sync-firmware = wersja firmware { $version }
sync-since = synchronizacja od { $date }
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
    [one] 1 zsynchronizowana książka
    [few] { $count } zsynchronizowane książki
    [many] { $count } zsynchronizowanych książek
   *[other] { $count } zsynchronizowanej książki
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = Wybierz, co synchronizować · { $changes }
sync-menu-sync-up-to-date = Wybierz, co synchronizować · aktualne
sync-connected-over = Połączono przez { $connection }
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB (MTP)
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
    [one] 1 książka
    [few] { $count } książki
    [many] { $count } książek
   *[other] { $count } książki
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = tej biblioteki
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
    [one] { $books } na urządzeniu { $device } nie należy do { $library }
    [few] { $books } na urządzeniu { $device } nie należą do { $library }
    [many] { $books } na urządzeniu { $device } nie należy do { $library }
   *[other] { $books } na urządzeniu { $device } nie należy do { $library }
}
sync-read-on-device = przeczytano { $percent } na urządzeniu
# A time of a sync: "Today, 14:02".
sync-today-at = Dzisiaj, { $time }
sync-yesterday-at = Wczoraj, { $time }
# A time of a sync in the middle of a line: "last synced today, 14:02".
sync-today-at-in-line = dzisiaj, { $time }
sync-yesterday-at-in-line = wczoraj, { $time }
# A time on a day before yesterday: "3 Dec, 20:19". "date" is the short date of the day,
# with the year if it is not this year.
sync-date-at = { $date }, { $time }
sync-today = dzisiaj
sync-yesterday = wczoraj
sync-last-synced = ostatnia synchronizacja: { $when }
sync-service-line = { $what } · ostatnia synchronizacja: { $when }
# The button of a row of a reading service while the user connects its account, and before.
# $name is the service, for example Goodreads.
sync-finish-connecting = Dokończ łączenie z usługą { $name }
sync-connect = Połącz z usługą { $name }
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = Dodaj klucz…
# The result of a sync in the list of recent syncs.
sync-applied = Zastosowano: { $changes }
sync-applied-left-out = Zastosowano: { $changes } · pominięto: { $left_out }
sync-books-changed = { $count ->
    [one] Zmieniono 1 książkę
    [few] Zmieniono { $count } książki
    [many] Zmieniono { $count } książek
   *[other] Zmieniono { $count } książki
}
sync-connected-changes = Połączono · { $changes } do przejrzenia
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = Połączono · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
    [one] 1 zmiana z urządzenia ({ $maker })
    [few] { $count } zmiany z urządzenia ({ $maker })
    [many] { $count } zmian z urządzenia ({ $maker })
   *[other] { $count } zmiany z urządzenia ({ $maker })
}
sync-changes-to-maker = { $count ->
    [one] 1 zmiana na urządzenie ({ $maker })
    [few] { $count } zmiany na urządzenie ({ $maker })
    [many] { $count } zmian na urządzenie ({ $maker })
   *[other] { $count } zmiany na urządzenie ({ $maker })
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }, { $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
    [one] Połączono · 1 książka spoza tej biblioteki
    [few] Połączono · { $count } książki spoza tej biblioteki
    [many] Połączono · { $count } książek spoza tej biblioteki
   *[other] Połączono · { $count } książki spoza tej biblioteki
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = Ostatnio: { $name }, { $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = Słowo „{ $word }” zostaje { $place }; scalanie niczego nie usuwa.
sync-on-maker = na urządzeniu ({ $maker })
sync-shelf-stays = Książka zostaje na półce „{ $shelf }” { $place }; scalanie niczego nie usuwa.
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = { $place } – książka zostanie z niej usunięta
sync-collection-on = kolekcja na urządzeniu ({ $maker })
sync-moves-back = Urządzenie ({ $maker }) jest dalej. Ta zmiana cofa je do wartości { $to }. Aby zachować wartość { $keep }, najpierw uruchom kierunek Urządzenie → { -brand-name }.
sync-here = tutaj
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · zmieniono później { $side }
sync-changed-later-on = · zmieniono później { $side }, { $date }
sync-not-in-app = Nie ma tego w aplikacji { -brand-name }. Zastępowanie usuwa to z urządzenia ({ $maker }).
sync-highlight-stays = Zostaje { $place }; scalanie niczego nie usuwa.
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = zaznaczone: { $on }
sync-kept = zachowane przez scalanie: { $kept }
sync-ticked-of = Zaznaczone: { $on } z { $all ->
    [one] 1 zmiany
    [few] { $all } zmian
    [many] { $all } zmian
   *[other] { $all } zmiany
}
sync-left-out-word = Słowo · „{ $word }”
sync-left-out-highlight = Zakreślenie · { $title }
sync-left-out-shelf = Półka · „{ $shelf }”
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = Zastosowano: { $changes } z urządzenia { $device }.
sync-applied-to = Zastosowano: { $changes } na urządzeniu { $device }.
sync-backed-up-kobo = Utworzono kopię zapasową bazy danych urządzenia.
sync-backed-up-kindle = Utworzono kopię zapasową plików czytnika Kindle.
sync-review-subtitle = { $device } · zaznacz, co zmienić. Nic nie zostanie zapisane, dopóki nie zastosujesz zmian.
sync-quote-note = Notatka: „{ $note }”
sync-still-writing = { -brand-name } nadal zapisuje dane na urządzeniu ({ $maker })
sync-state-sent-received = Wysłane książki: { $sent }, odebrane książki: { $received }.
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [one] Nie zsynchronizowano 1 książki. { $first }
    [few] Nie zsynchronizowano { $count } książek. Pierwsza: { $first }
    [many] Nie zsynchronizowano { $count } książek. Pierwsza: { $first }
   *[other] Nie zsynchronizowano { $count } książki. Pierwsza: { $first }
}
sync-state-ejected = Wysunięto urządzenie { $name }. Możesz je odłączyć.
sync-state-apply-changes = { $count ->
    [one] Zastosuj 1 zmianę
    [few] Zastosuj { $count } zmiany
    [many] Zastosuj { $count } zmian
   *[other] Zastosuj { $count } zmiany
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = Wybierz samo urządzenie { $name }.
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { " " }· nie są synchronizowane
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = Przyznaj aplikacji { -brand-name } dostęp do urządzenia { $name }
sync-screen-pick-once = macOS poprosi Cię jeden raz o wybranie urządzenia. { -brand-name } je zapamięta, więc nie zobaczysz tego ponownie dla tego urządzenia ({ $maker }).
# The same text for a device without a model name.
sync-screen-pick-once-device = macOS poprosi Cię jeden raz o wybranie urządzenia. { -brand-name } je zapamięta, więc nie zobaczysz tego ponownie dla tego urządzenia.
sync-screen-select = Wybierz urządzenie { $name }…
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }, { $connection }.
sync-device-spoken-facts = { $name }, { $connection }. { $facts }.
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = Aktualne. { $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = Żadna książka nie jest jeszcze po obu stronach. { $text }
sync-direction-spoken-count = { $changes } { $books }. { $text }
sync-direction-spoken-counting = Liczenie zmian. { $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = Brak zmian. { $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }, { $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
    [one] 1 książka na urządzeniu { $device } nie należy do tej biblioteki
    [few] { $count } książki na urządzeniu { $device } nie należą do tej biblioteki
    [many] { $count } książek na urządzeniu { $device } nie należy do tej biblioteki
   *[other] { $count } książki na urządzeniu { $device } nie należy do tej biblioteki
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = Zmiany
sync-review-book-spoken = { $title }, { $summary }
sync-review-change-spoken = { $label }: { $content }
sync-review-change-spoken-hint = { $label }: { $content }. { $hint }
sync-review-values-spoken = z { $old } na { $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }, do dodania
sync-review-change-changed-spoken = { $field }, do aktualizacji
sync-review-change-deleted-spoken = { $field }, do usunięcia
sync-review-change-kept-spoken = { $field }, do zachowania
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = około strony { $page }
sync-review-page-spoken = strona { $page }
sync-review-quote-spoken = { $text }. { $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text } { $note }
sync-review-shelf-spoken = { $name }, { $tail }
sync-review-stars-spoken = { $count ->
    [one] 1 gwiazdka
    [few] { $count } gwiazdki
    [many] { $count } gwiazdek
   *[other] { $count } gwiazdki
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = synchronizowane z aplikacją { -brand-name } od { $date }
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = Gdy opcja jest włączona, zachowuje zakreślenia, notatki i słowa, które ma tylko miejsce docelowe. Gdy jest wyłączona, zastępuje je, więc każda książka staje się taka sama w bibliotece i na urządzeniu ({ $maker }).
sync-merge-spoken-from-device = Gdy opcja jest włączona, zachowuje zakreślenia, notatki i słowa, które ma tylko biblioteka. Gdy jest wyłączona, zastępuje je, więc każda książka w bibliotece staje się dokładnie taka jak na urządzeniu ({ $maker }).
sync-merge-spoken-to-device = Gdy opcja jest włączona, zachowuje zakreślenia, notatki i słowa, które ma tylko urządzenie ({ $maker }). Gdy jest wyłączona, zastępuje je, więc każda książka na urządzeniu ({ $maker }) staje się dokładnie taka jak w bibliotece.
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = Gdy opcja jest włączona, książki przeczytane w 100% w bibliotece pozostają ukończone: synchronizacja z urządzenia ({ $maker }) pomija ich status, postęp i czas czytania. Gdy jest wyłączona, synchronizacja przejmuje je z urządzenia ({ $maker }), także dla ukończonej książki.
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = Książki spoza tej biblioteki
sync-device-book-spoken = { $title }, { $author }. { $facts }
sync-device-book-spoken-no-author = { $title }. { $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }, { $summary }: { $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
    [one] status
    [few] { $count } zmiany statusu
    [many] { $count } zmian statusu
   *[other] { $count } zmiany statusu
}
sync-review-kind-progress = { $count ->
    [one] postęp
    [few] { $count } zmiany postępu
    [many] { $count } zmian postępu
   *[other] { $count } zmiany postępu
}
sync-review-kind-rating = { $count ->
    [one] ocena
    [few] { $count } zmiany oceny
    [many] { $count } zmian oceny
   *[other] { $count } zmiany oceny
}
sync-review-kind-time-read = { $count ->
    [one] czas czytania
    [few] { $count } zmiany czasu czytania
    [many] { $count } zmian czasu czytania
   *[other] { $count } zmiany czasu czytania
}
sync-review-kind-highlight = { $count ->
    [one] 1 zakreślenie
    [few] { $count } zakreślenia
    [many] { $count } zakreśleń
   *[other] { $count } zakreślenia
}
sync-review-kind-note = { $count ->
    [one] 1 notatka
    [few] { $count } notatki
    [many] { $count } notatek
   *[other] { $count } notatki
}
sync-review-kind-colour = { $count ->
    [one] 1 kolor
    [few] { $count } kolory
    [many] { $count } kolorów
   *[other] { $count } koloru
}
sync-review-kind-date = { $count ->
    [one] 1 data
    [few] { $count } daty
    [many] { $count } dat
   *[other] { $count } daty
}
sync-review-kind-word = { $count ->
    [one] 1 słowo
    [few] { $count } słowa
    [many] { $count } słów
   *[other] { $count } słowa
}
sync-review-kind-shelf = { $count ->
    [one] 1 półka
    [few] { $count } półki
    [many] { $count } półek
   *[other] { $count } półki
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, and SyncServiceReviewNoneLeftOut.dc.html). $service is the
# name of the service, for example "Goodreads".
sync-service-review-subtitle-changes = { $service } · zaznacz zmiany do synchronizacji. Nic nie zostanie wysłane, dopóki nie zsynchronizujesz.
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = Jeszcze nie ma w usłudze { $service }
sync-service-review-removed-on-service = Usunięto z usługi { $service }
# $date is a short date: "20 Nov".
sync-service-review-changed-on = zmieniono w usłudze { $service }, { $date }
sync-service-review-ticked-changes = Zaznaczone: { $on } z { $all ->
    [one] 1 zmiany
    [few] { $all } zmian
    [many] { $all } zmian
   *[other] { $all } zmiany
}
sync-service-review-sync-changes = { $count ->
    [one] Synchronizuj 1 zmianę
    [few] Synchronizuj { $count } zmiany
    [many] Synchronizuj { $count } zmian
   *[other] Synchronizuj { $count } zmiany
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service } wprowadza te zmiany razem.
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = Postęp
sync-service-review-progress-tail = { "\u00A0" }· poza synchronizacją
sync-service-review-progress-note = Synchronizacja nie wysyła postępu. Aby wysłać postęp książki, użyj polecenia „Wyślij postęp do usługi { $service }” w menu książki.
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent }% · ostatnio wysłano { $last }%, { $date }
sync-service-review-progress-never = { $percent }% · nigdy nie wysłano
sync-service-review-review-date = Usługa { $service } oznacza nową lub zmienioną recenzję datą dnia, w którym ją otrzymuje.
sync-service-review-fetching = Odczytywanie Twoich półek z usługi { $service }…
sync-service-review-fetching-note = Usługa { $service } przyjmuje jedno zapytanie na sekundę, więc duża biblioteka wymaga trochę czasu.
sync-service-review-nothing = Nic do synchronizacji
sync-service-review-nothing-note = Twoje półki, oceny, recenzje i daty lektury są takie same w aplikacji { -brand-name } i w usłudze { $service }.
sync-service-review-nothing-left-out-note = Pozostałe książki są takie same w aplikacji { -brand-name } i w usłudze { $service }.
sync-service-review-done = Gotowe
# The fields of a change in the review: "Update · Rating".
sync-service-field-status = Status
sync-service-field-shelf = Półka
sync-service-field-rating = Ocena
sync-service-field-review = Recenzja
sync-service-field-spoilers = Spoilery
sync-service-field-date-read = Data lektury
sync-service-spoilers-yes = Zawiera spoilery
sync-service-spoilers-no = Bez spoilerów
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
    [one] 1 książka zmieniła się po przejrzeniu i pozostała poza synchronizacją: zsynchronizuj ponownie, aby ją zobaczyć.
    [few] { $count } książki zmieniły się po przejrzeniu i pozostały poza synchronizacją: zsynchronizuj ponownie, aby je zobaczyć.
    [many] { $count } książek zmieniło się po przejrzeniu i pozostało poza synchronizacją: zsynchronizuj ponownie, aby je zobaczyć.
   *[other] { $count } książki zmieniło się po przejrzeniu i pozostało poza synchronizacją: zsynchronizuj ponownie, aby je zobaczyć.
}
sync-service-review-sync-plain = Synchronizuj
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = Synchronizowanie z usługą { $service }…
sync-service-syncing-changes = { $count ->
    [one] 1 zaznaczona zmiana
    [few] { $count } zaznaczone zmiany
    [many] { $count } zaznaczonych zmian
   *[other] { $count } zaznaczonej zmiany
} · nic innego się nie zmienia.
sync-service-syncing-send-take = Wysyłanie { $sent ->
    [one] 1 książki
    [few] { $sent } książek
    [many] { $sent } książek
   *[other] { $sent } książki
} i odbieranie { $taken ->
    [one] 1 książki
    [few] { $taken } książek
    [many] { $taken } książek
   *[other] { $taken } książki
}
sync-service-syncing-send = Wysyłanie { $sent ->
    [one] 1 książki
    [few] { $sent } książek
    [many] { $sent } książek
   *[other] { $sent } książki
}
sync-service-syncing-take = Odbieranie { $taken ->
    [one] 1 książki
    [few] { $taken } książek
    [many] { $taken } książek
   *[other] { $taken } książki
}
sync-service-syncing-note = Usługa { $service } przyjmuje jedno zapytanie na sekundę, więc każda książka zajmuje kilka sekund. Nie zamykaj aplikacji, dopóki synchronizacja się nie zakończy.
sync-service-syncing-button = Synchronizowanie…
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = Zsynchronizowano z usługą { $service }
sync-service-done-counts = Wysłano { $sent ->
    [one] 1 książkę
    [few] { $sent } książki
    [many] { $sent } książek
   *[other] { $sent } książki
}, odebrano { $received ->
    [one] 1 książkę
    [few] { $received } książki
    [many] { $received } książek
   *[other] { $received } książki
}
sync-service-done-sent-books = Wysłano { $sent ->
    [one] 1 książkę
    [few] { $sent } książki
    [many] { $sent } książek
   *[other] { $sent } książki
}
sync-service-done-received-books = Odebrano { $received ->
    [one] 1 książkę
    [few] { $received } książki
    [many] { $received } książek
   *[other] { $received } książki
}
sync-service-done-nothing = Niczego nie wysłano ani nie odebrano.
sync-service-done-sent = Wysłano do usługi { $service }
sync-service-done-received = Odebrano z usługi { $service }
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
    [one] 1 książka
    [few] { $count } książki
    [many] { $count } książek
   *[other] { $count } książki
}
sync-service-done-didnt-sync = { " " }· tych nie zsynchronizowano
sync-service-done-added = Dodano do usługi { $service }
sync-service-left-unticked = Nie zaznaczono. Następny przegląd zmian pokaże tę zmianę ponownie.
sync-service-left-changed = Zmieniono po przejrzeniu. Zsynchronizuj ponownie, aby zobaczyć zmianę.
sync-service-left-while-syncing = Zmieniono w trakcie synchronizacji. Następna synchronizacja wyśle tę zmianę.
