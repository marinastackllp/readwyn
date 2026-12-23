## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = Do przeczytania
book-status-next-up = Następne
book-status-reading = W trakcie
book-status-read = Przeczytane
book-status-did-not-finish = Porzucone
# The first button of the book page.
book-action-read = Czytaj
book-action-continue = Czytaj dalej
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = Czytaj ponownie
book-action-read-privately = Czytaj prywatnie
book-action-open = Otwórz
# The kinds of book in the filter of the library.
book-kind-ebooks = E-⁠booki
book-kind-comics = Komiksy

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = Dostępność
# The line at the top of the tab.
book-accessibility-lead = Co wydawca tego pliku książki podaje o jego dostępności.
# The tab while the metadata loads.
book-accessibility-loading = Wczytywanie…
# A group or a statement without metadata.
book-accessibility-no-information = Brak dostępnych informacji

## The titles of the groups.

book-accessibility-ways-of-reading = Sposoby czytania
book-accessibility-conformance = Zgodność
book-accessibility-navigation = Nawigacja
book-accessibility-rich-content = Treści złożone
book-accessibility-hazards = Zagrożenia
book-accessibility-summary = Podsumowanie dostępności
book-accessibility-legal = Kwestie prawne
book-accessibility-additional = Dodatkowe informacje o dostępności
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = Szczegółowe informacje o zgodności

## Ways of reading.

book-accessibility-visual-modifiable = Wygląd można zmieniać
book-accessibility-visual-unmodifiable = Wyglądu nie można zmieniać
book-accessibility-visual-unknown = Brak informacji o możliwości zmiany wyglądu
book-accessibility-nonvisual-readable = Czytelne przy odczycie na głos lub w brajlu dynamicznym
book-accessibility-nonvisual-not-fully = Nie w pełni czytelne przy odczycie na głos lub w brajlu dynamicznym
book-accessibility-nonvisual-none = Nieczytelne przy odczycie na głos lub w brajlu dynamicznym
book-accessibility-nonvisual-unknown = Brak informacji o czytaniu bez użycia wzroku
book-accessibility-alt-text = Zawiera tekst alternatywny
book-accessibility-audio-synchronized = Nagrane audio zsynchronizowane z tekstem
book-accessibility-audio-only = Tylko nagrane audio
book-accessibility-audio-clips = Nagrane fragmenty audio

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = Ta publikacja spełnia minimalne standardy dostępności
book-accessibility-conformance-aa = Ta publikacja spełnia uznane standardy dostępności
book-accessibility-conformance-aaa = Ta publikacja przekracza uznane standardy dostępności
book-accessibility-conformance-unknown = Nie można ustalić zgodności tej publikacji z uznanymi standardami dostępności
book-accessibility-certifier = Publikację certyfikował podmiot { $certifier }
book-accessibility-credential = Akredytacja podmiotu certyfikującego: { $credential }
book-accessibility-claim = Ta publikacja deklaruje zgodność z EPUB Accessibility { $epub } WCAG { $wcag } poziom { $level }
book-accessibility-certified-on = Data certyfikacji publikacji: { $date }
# A link that opens the report of the certifier in the browser.
book-accessibility-report = Więcej informacji znajdziesz w raporcie podmiotu certyfikującego

## Navigation.

book-accessibility-toc = Spis treści
book-accessibility-index = Indeks
book-accessibility-headings = Nagłówki
book-accessibility-page-navigation = Przechodzenie do stron

## Rich content.

book-accessibility-math-mathml = Matematyka w formacie MathML
book-accessibility-math-latex = Matematyka w formacie LaTeX
book-accessibility-math-described = Dostępne są tekstowe opisy matematyki
book-accessibility-chemistry-mathml = Wzory chemiczne w formacie MathML
book-accessibility-chemistry-latex = Wzory chemiczne w formacie LaTeX
book-accessibility-extended-descriptions = Obrazy bogate w informacje mają rozszerzone opisy
book-accessibility-closed-captions = Filmy mają napisy do włączenia
book-accessibility-open-captions = Filmy mają napisy wbudowane w obraz
book-accessibility-transcript = Dostępne transkrypcje

## Hazards.

book-accessibility-hazards-none = Brak zagrożeń
book-accessibility-hazards-unknown = Nie wiadomo, czy występują zagrożenia
book-accessibility-flashing = Migające treści
book-accessibility-motion = Symulacja ruchu
book-accessibility-sound = Dźwięki
book-accessibility-flashing-unknown = Brak informacji o zagrożeniu migotaniem
book-accessibility-motion-unknown = Brak informacji o zagrożeniu symulacją ruchu
book-accessibility-sound-unknown = Brak informacji o zagrożeniu dźwiękiem
book-accessibility-flashing-none = Brak zagrożenia migotaniem
book-accessibility-motion-none = Brak zagrożenia symulacją ruchu
book-accessibility-sound-none = Brak zagrożenia dźwiękiem

## Legal considerations.

book-accessibility-exemption = Deklaruje zwolnienie z wymogów dostępności w niektórych jurysdykcjach

## Additional accessibility information.

book-accessibility-page-breaks = Zawiera podziały stron
book-accessibility-aria = Zawiera role ARIA
book-accessibility-audio-descriptions = Audiodeskrypcja
book-accessibility-braille = Brajl
book-accessibility-full-ruby = Pełne adnotacje ruby
book-accessibility-high-contrast-audio = Wysoki kontrast między dźwiękiem pierwszego planu a tłem dźwiękowym
book-accessibility-high-contrast-display = Wysoki kontrast między tekstem a tłem
book-accessibility-large-print = Duży druk
book-accessibility-some-ruby = Częściowe adnotacje ruby
book-accessibility-sign-language = Język migowy
book-accessibility-tactile-graphics = Zawiera grafiki dotykowe
book-accessibility-tactile-objects = Dotykowe obiekty 3D
book-accessibility-tts-hinting = Zawiera wskazówki dla syntezy mowy

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest } i { $last }
# The status while the app loads.
book-loading = Wczytywanie…
# The back button.
book-back-library = Biblioteka
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = Wróć do biblioteki
book-back-stats-spoken = Wróć do statystyk
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = Karta książki: { $book }
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }, status { $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = Czytaj książkę „{ $title }”
book-action-continue-spoken = Czytaj dalej książkę „{ $title }”
book-action-read-privately-spoken = Czytaj prywatnie książkę „{ $title }”
book-action-open-spoken = Otwórz książkę „{ $title }”
book-action-read-again-spoken = Czytaj ponownie książkę „{ $title }”
# What an author of the page does, for a screen reader.
book-author-description = Pokazuje książki tego autora w bibliotece
book-more-actions = Więcej czynności
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = Więcej czynności dla książki „{ $title }”
book-edit-details = Edytuj szczegóły
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = Edytuje tytuł, autorów, serię, okładkę i inne szczegóły, a także głos, który odczytuje książkę.
book-cancel = Anuluj
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = bez nazwy

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = Nieznany autor
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = przeczytano
book-stat-of = z { $pages }
book-stat-time-read = czas czytania
book-stat-left = pozostało
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $value } { $label }
book-about-hours = ok. { $hours } godz.
book-about-minutes = ok. { $minutes } min
# The place of a comic: "p. 12".
book-comic-page = str. { $page }
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = { $page } z { $pages }
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = Strony książki drukowanej, szacunkowo
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = czytane jako EPUB 3
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format }, { $size }
book-status-button = Status: { $status }
book-set-status = Ustaw status
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = Ustaw status, Bez statusu
# What a screen reader hears once the book has no status any more.
book-said-no-status = Bez statusu
book-status-heading = Status
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = Ukończono dzisiaj, { $date } · postęp do 100%
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = Oznacza książkę jako przeczytaną, ukończoną dzisiaj, { $date }
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = Rozpoczyna nową lekturę · postęp do 0%
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = Dla książki, którą zamierzasz kiedyś przeczytać.
book-status-next-up-spoken = Dla książki, którą przeczytasz jako następną.
book-status-reading-spoken = Dla książki, którą teraz czytasz.
book-status-read-spoken = Dla ukończonej książki.
book-status-did-not-finish-spoken = Dla przerwanej książki, której nie zamierzasz kończyć.
book-no-status = Bez statusu
book-no-status-line = Książka znika z każdej karty statusu. Postęp zostaje.
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = Ukończono: { $date }
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = Rozpoczyna nową lekturę. Lektura ukończona { $date } zostaje.
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = Rozpoczęto nową lekturę książki „{ $title }”. Lektura ukończona { $date } zostaje w sekcji „Historia czytania”.
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = Nie zapisano oceny książki „{ $title }”. { $reason }
book-status-not-saved = Nie zapisano statusu książki „{ $title }”. { $reason }
book-shelf-on-not-saved = Nie dodano książki „{ $title }” do półki „{ $shelf }”. { $reason }
book-shelf-off-not-saved = Nie usunięto książki „{ $title }” z półki „{ $shelf }”. { $reason }
book-progress-not-saved = Nie zapisano postępu książki „{ $title }”. { $reason }
# The words under the stars.
book-your-rating-small = Twoja ocena
book-your-rating = Twoja ocena
# The name of the stars for a screen reader.
book-your-rating-spoken = Twoja ocena
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = Twoja ocena: { $rating }
book-well-rating-description = Otwiera kartę „Recenzja”, na której klawisze strzałek ustawiają ocenę
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = Otwiera kartę „Szczegóły”, na której ustawisz postęp
book-clear-rating = Wyczyść ocenę
book-not-rated = Bez oceny
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = { $stars }½ z 5
book-rating-quarter = { $stars }¼ z 5
book-rating-three-quarters = { $stars }¾ z 5
book-rating-whole = { $stars } z 5
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = To także ocena Twojej lektury ukończonej { $date }.
# The same line for a finished read without a date.
book-rating-of-last-read = To także ocena Twojej ostatniej lektury.
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = Lektura, którą ukończysz jako następną, też otrzyma tę ocenę.

### The "More actions" menu.

book-read-privately = Czytaj prywatnie
book-available-offline = Dostępne offline
book-offline-kept = { $system ->
    [mac] Przechowywane na tym Macu
   *[other] Przechowywane na tym komputerze
}
book-offline-kept-size = { $system ->
    [mac] Przechowywane na tym Macu · { $size }
   *[other] Przechowywane na tym komputerze · { $size }
}
book-offline-keeps = { $system ->
    [mac] Przechowuje kopię na tym Macu
   *[other] Przechowuje kopię na tym komputerze
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] Kopiowanie książki na tego Maca
   *[other] Kopiowanie książki na ten komputer
}
book-edit-details-menu = Edytuj szczegóły…
book-fetch-metadata = Pobierz szczegóły
book-fetch-again = Pobierz ponownie
book-fetch-metadata-line = Z Open Library i Google Books
# The status while the app fetches.
book-fetching-metadata = Pobieranie szczegółów
book-metadata-up-to-date = Szczegóły są aktualne ({ $sources }).
book-metadata-updated = Zaktualizowano: { $fields }.
# The name of a changed field in book-metadata-updated.
book-field-title = tytuł
book-field-authors = autorzy
book-field-series = seria
book-field-publisher = wydawca
book-field-published = data wydania
book-field-language = język
book-field-voice = głos
book-field-section = sekcja
book-field-pages = strony
book-field-page-count = liczba stron
book-field-genres = gatunki
book-field-tags = tagi
book-field-description = opis
book-field-cover = okładka
# An identifier of the book: "isbn identifier".
book-field-identifier = identyfikator { $scheme }
book-count-words = Policz słowa
# The status while the app counts.
book-counting-words = Liczenie słów
book-words-counted-toast = Słowa: { $words }, strony: ok. { $pages }.
book-split = Podziel na książki…
book-split-line = Nowa książka dla każdej części
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = Scal z innymi książkami…
book-send = Wyślij na urządzenie
book-send-again = Wyślij ponownie na urządzenie
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }. Książka trafi na urządzenie w formacie KEPUB, formacie czytników Kobo. Zmienisz to w sekcji „Opcje tego urządzenia” na ekranie „Synchronizacja”.
book-send-as-epub = { $device }. Książka trafi na urządzenie w formacie EPUB. Zmienisz to w sekcji „Opcje tego urządzenia” na ekranie „Synchronizacja”.
book-send-as-either = { $device }. Książka trafi na urządzenie w formacie KEPUB lub EPUB, zgodnie z ustawieniem w sekcji „Opcje tego urządzenia” na ekranie „Synchronizacja”.
# The status while the app copies.
book-copying-to-device = Kopiowanie na urządzenie
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = Nie skopiowano: { $reason }. Urządzenie się nie zmieniło.
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = Nie skopiowano: { $reason } Urządzenie się nie zmieniło.
book-send-already = Książka jest już na urządzeniu.
book-send-copied = Skopiowano na urządzenie. Wysuń urządzenie, aby dodało książkę.
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = Wyślij postęp do usługi { $service }
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent }% · ostatnio wysłano { $last }%, { $date }
book-send-progress-never = { $percent }% · nigdy nie wysłano
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = Najpierw zsynchronizuj status z usługą { $service }
# The status while the app sends the progress.
book-sending-progress = Wysyłanie postępu
book-progress-sent = Wysłano { $percent }% do usługi { $service }.
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] Pokaż w Finderze
    [windows] Pokaż w Eksploratorze plików
   *[other] Pokaż w folderze
}
book-open-in = Otwórz w aplikacji { $app }
book-open-in-default = Otwórz w domyślnej aplikacji
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = Domyślna aplikacja dla plików { $format }
book-default-app = Domyślna aplikacja dla plików książek
book-remove-menu = Usuń z biblioteki…
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = Słuchaj
book-menu-set-progress = Ustaw postęp…
book-menu-highlights = Zakreślenia
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = Udostępnij recenzję…
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = Twoja ocena: { $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = Przeczytano: { $percent } · na karcie „Szczegóły”
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] Na razie brak · na karcie „Zakreślenia”
    [one] 1 zakreślenie · na karcie „Zakreślenia”
    [few] { $count } zakreślenia · na karcie „Zakreślenia”
    [many] { $count } zakreśleń · na karcie „Zakreślenia”
   *[other] { $count } zakreślenia · na karcie „Zakreślenia”
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · zostaje w bibliotece
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = Klawisz strzałki w prawo otwiera opcje. Klawisz strzałki w lewo lub klawisz Esc wraca.
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = Status książki „{ $title }”
book-menu-shelves-spoken = Półki książki „{ $title }”
book-menu-rating-spoken = Twoja ocena książki „{ $title }”
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = Twoja ocena
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
    [one] 1 gwiazdka
    [few] { $count } gwiazdki
    [many] { $count } gwiazdek
   *[other] { $count } gwiazdki
}
book-menu-clear-rating = Wyczyść ocenę

### The alert of "Remove from library…".

book-remove-title = Usunąć „{ $title }” z biblioteki „{ $library }”?
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = Jej pliki
book-remove-highlights = { $count ->
    [one] 1 zakreślenie
    [few] { $count } zakreślenia
    [many] { $count } zakreśleń
   *[other] { $count } zakreślenia
}
book-remove-review = Twoja recenzja
book-remove-go-too = { $items } też zostaną usunięte.
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = Kopia na Twoim urządzeniu ({ $kind }) zostaje.
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = Po usunięciu powiadomienie przez kilka sekund pozwala cofnąć tę operację. Potem nie można już przywrócić książki. Jej dane znikną z dysku, gdy zwolnisz miejsce w bibliotece.
book-remove-button = Usuń książkę
# The held toast after "Remove book", with Undo and Dismiss. The alert already said what
# goes and that Undo is in the toast: this text says only which book went.
book-removed-title = Usunięto książkę „{ $title }”.

### The alerts of "Remove from device" (BookRemoveFromDevice.dc.html) and "Send to device
### again" (BookSendAgain.dc.html). Each alert tells what the device loses. Its default button
### runs the sync Device → Readwyn of the book first, then the action. The tag
### sync-notice-experimental shows over that button: the sync with an e-reader is
### experimental. The last button of each alert is book-cancel.

# "title" is the title of the book, "device" the name of the device: "Remove “Middlemarch”
# from Kobo Clara 2E?"
book-remove-device-title = Usunąć „{ $title }” z urządzenia { $device }?
book-remove-device-text = Urządzenie { $device } straci zakreślenia, notatki i postęp czytania tej książki, których aplikacja { -brand-name } jeszcze nie ma. Aby je zachować, najpierw zsynchronizuj kierunek Urządzenie → { -brand-name }. Książka zostaje w Twojej bibliotece.
book-remove-device-sync-first = Najpierw zsynchronizuj, potem usuń
book-remove-device-now = Usuń bez synchronizacji
book-send-again-title = Wysłać ponownie „{ $title }” na urządzenie { $device }?
book-send-again-text = Nowa kopia zastąpi książkę na urządzeniu { $device }. Urządzenie może stracić zakreślenia, notatki i postęp czytania tej książki, których aplikacja { -brand-name } jeszcze nie ma. Aby je zachować, najpierw zsynchronizuj kierunek Urządzenie → { -brand-name }.
book-send-again-sync-first = Najpierw zsynchronizuj, potem wyślij
book-send-again-now = Wyślij bez synchronizacji
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = Synchronizacja z urządzenia
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = Synchronizacja w kierunku Urządzenie → { -brand-name } nie zakończyła się, więc urządzenie { $device } się nie zmieniło. { $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-unread = Nie można odczytać niektórych zakreśleń lub notatek na urządzeniu albo są one za długie do synchronizacji. Aby kontynuować bez nich, spróbuj ponownie bez synchronizacji.

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = Wysłać postęp do usługi { $service }?
book-send-progress-text = { -brand-name } wyśle { $percent }% dla książki „{ $title }”. Ostatnio wysłany postęp: { $last }%, { $date }. { $service } opublikuje to w Twoim kanale aktualności.
book-send-progress-text-first = { -brand-name } wyśle { $percent }% dla książki „{ $title }”. { $service } opublikuje to w Twoim kanale aktualności.
book-send-progress-button = Wyślij { $percent }%

### The Overview tab.

book-shelves = Półki
book-shelves-menu = Półki
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = Półki tej książki
book-add-to-shelf = Dodaj do półki
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = Pokazuje książki z tej półki w bibliotece
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = Więcej
book-description-less = Mniej
book-shelf-add = Dodaj
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = Po półkach: „Nowa półka”, pole na nazwę nowej półki, a potem „Dodaj”. Klawisz strzałki w dół po ostatniej półce przechodzi do pola.
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = Dodano do półki „{ $shelf }”
book-said-shelf-off = Usunięto z półki „{ $shelf }”
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = Postęp: { $percent }%
book-reading-history = Historia czytania
book-read-since = Od { $date }
book-read-in-progress = Czytane teraz
book-read-finished = Ukończone
book-read-abandoned = Porzucone
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = Nowa lektura
book-words = { $count ->
    [one] 1 słowo
    [few] { $shown } słowa
    [many] { $shown } słów
   *[other] { $shown } słowa
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = Sekcje książki
book-tab-overview = Przegląd
book-tab-highlights = Zakreślenia
book-tab-review = Recenzja
book-tab-details = Szczegóły

### The Highlights tab.

book-highlights-loading = Wczytywanie…
book-no-highlights = Nie ma jeszcze zakreśleń. Zakreślaj w widoku czytania lub zsynchronizuj urządzenie.
book-copy-all = Kopiuj wszystko
book-open-in-notebook = Otwórz w Notatniku
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }. Klawisz Return przechodzi do jego czynności.
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = Nie znaleziono w tej kopii
# The label of such a highlight: "From Kobo".
book-unplaced-from = Źródło: { $source }
book-editing-note = Edytowanie notatki
# The label above a highlight while the text around it shows.
book-in-context = W kontekście
book-copy = Kopiuj
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = Skopiowano.
book-hide-context = Ukryj kontekst
book-show-context = Pokaż kontekst
book-show-in-book = Pokaż w książce
book-edit-note = Edytuj notatkę
book-add-note = Dodaj notatkę
book-note-placeholder = Napisz notatkę.
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save } zapisuje · { $new_line } – nowy wiersz · pusta notatka zostaje usunięta
book-save-note = Zapisz notatkę
# The status while the app saves the note.
book-saving-note = Zapisywanie notatki
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = Zapisano notatkę.
book-note-removed = Usunięto notatkę.
book-delete-highlight = Usuń zakreślenie
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = Usuń zakreślenie i jego notatkę
# The status while the app deletes the highlight.
book-deleting-highlight = Usuwanie zakreślenia
book-highlight-deleted = Usunięto zakreślenie.
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = Usunięto zakreślenie i jego notatkę.
book-undo = Cofnij
# The status while the app restores the highlight.
book-restoring-highlight = Przywracanie zakreślenia

### The Review tab.

book-your-review = Twoja recenzja
book-spoilers = Zawiera spoilery
book-review-saving = Zapisywanie…
book-review-saved = Zapisywane podczas pisania

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = Udostępnij recenzję…
# The head of the sheet.
book-share-title = Udostępnij swoją recenzję
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = Kształt obrazu
book-share-portrait = Pionowy
book-share-wide = Poziomy
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = Obraz Twojej recenzji książki „{ $title }”
book-share-copy = Kopiuj obraz
book-share-save = Zapisz jako obraz…
book-share-close = Zamknij
# The toasts after "Copy image" and "Save as image…".
book-share-copied = Skopiowano obraz.
book-share-saved = Zapisano obraz.
book-share-not-copied = Obraz nie został skopiowany. Spróbuj ponownie.
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = Obraz nie został zapisany. { $reason }
# The kicker of the card, above the title.
book-share-kicker = Recenzja
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = Zawiera spoilery
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = Ukończono: { $date }
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – recenzja.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = Recenzja książki.png
book-sync-now = Synchronizuj teraz
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = Trafi do usługi { $name } przy następnej synchronizacji { -brand-name } ⇄ { $name }.
book-review-sync-shows = Synchronizacja pokaże obie wersje, zanim cokolwiek zmieni.
book-review-updated = Ostatnia aktualizacja recenzji w usłudze { $name }: { $date }. Synchronizacja pokaże obie wersje, zanim cokolwiek zmieni.

### The Details tab.

book-your-reading = Twoje czytanie
book-row-progress = Postęp
# The name of the progress field for a screen reader.
book-progress-spoken = Postęp w procentach
# The button that sets the progress.
book-set-progress = Ustaw
book-progress-note = Przesuwa miejsce w książce bez jej otwierania. Widok czytania otworzy się na początku tej strony.
book-progress-note-comic = Przesuwa miejsce w komiksie bez jego otwierania. Widok czytania otworzy się na tej stronie.
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = Twoje urządzenie ({ $device }) otrzyma tę zmianę przy następnej synchronizacji w kierunku { -brand-name } → Urządzenie.
book-files = Pliki
book-file-for-reading = Do czytania
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = Oryginał
book-file = Plik
book-file-converted = Skonwertowany
book-file-converted-from = Skonwertowano z formatu { $format }
book-file-on-device = Na urządzeniu
book-file-sent = · wysłano { $date }
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = Jest na: { $devices }
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] Pokaż w Finderze
    [windows] Pokaż w Eksploratorze plików
   *[other] Pokaż w folderze
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = { -brand-name } przechowuje własną kopię każdego pliku. Twój plik zostaje tam, gdzie był.
book-remove-from-device = Usuń z urządzenia
# The name of the button of a file for a screen reader. "show" is a text of
# book-file-show-in-finder, "file" a label of the row (book-file-original,
# book-file-for-reading): "Show in folder: Original, EPUB".
book-file-show-spoken = { $show }: { $file }, { $format }
# The name of the button of a file when another file has the same label and format (two
# converted copies). "name" is the name of the line (book-file-converted-from or the name of
# the file): "Show in folder: File, EPUB 3, Converted from the PDF".
book-file-show-spoken-named = { $show }: { $file }, { $format }, { $name }
# The name of "Remove from device" for a screen reader: "Remove Meditations from Kobo
# Libra Colour (KEPUB)". "title" is the title of the book, "format" the format of the copy.
book-remove-copy-from-device-spoken = Usuń książkę „{ $title }” z urządzenia { $device } ({ $format })
# The status while the app removes the book from the device.
book-removing-from-device = Usuwanie książki z urządzenia
book-removed-from-device = Usunięto książkę z urządzenia { $device }.
book-about-edition = O tym wydaniu
book-row-publisher = Wydawca
book-row-published = Data wydania
book-row-series = Seria
book-row-language = Język
book-row-pages = Strony
# The row of the reading direction of a comic.
book-row-reading = Kierunek czytania
book-row-words = Słowa
book-row-genres = Gatunki
book-row-tags = Tagi
book-row-section = W bibliotece 3D
book-row-details-from = Źródło szczegółów
book-row-in-library = W bibliotece
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = Nie ustawiono
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = na podstawie tagów: { $genre }
book-count-again = Policz ponownie
book-section-change = Zmień…
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = Zmień sekcję w bibliotece 3D…
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label }: { $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label }: { $value }, { $note }
book-left-to-right = Od lewej do prawej
book-right-to-left = Od prawej do lewej
book-from-comicinfo = z ComicInfo.xml
# The notes of the values.
book-voice = głos: { $voice }
book-voice-chosen = głos: { $voice }, wybrany przez Ciebie
# "source" is a text of edit-voice-from-*.
book-voice-from = głos: { $voice }, { $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = z archiwum
book-pages-from-word-count = na podstawie liczby słów
book-words-counted = policzono: { $date }
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = automatycznie
book-identifiers = Identyfikatory i źródła
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = Otwórz w serwisie { $site }
book-identifier-copy = Kopiuj
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = Kopiuj { $label }
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = pobrano: { $date }
book-metadata-sources = Źródła metadanych
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = Jeszcze nie pobrano
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = Od { $date }
book-origin-added = dodano
book-origin-calibre = zaimportowano z biblioteki calibre, książka nr { $book }
