## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = Tekst
settings-accessibility-seeing = Wzrok
settings-accessibility-motion = Ruch
settings-accessibility-sound = Dźwięk
settings-larger-text = Większy tekst
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] Większy tekst w aplikacji i w książkach. Także w menu „Widok”.
   *[other] Większy tekst w aplikacji i w książkach. Zmieniają go też { $larger } i { $smaller }.
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = Wył.
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent }%
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = { $index } z { $count }
settings-easy-books = Książki łatwe do czytania
settings-easy-books-explanation = Książki otwierają się w stylu czytania „Czytelny”: wyraźna czcionka i więcej miejsca. Inna czcionka, inne odstępy lub inne marginesy go wyłączają.
settings-stronger-contrast = Mocniejszy kontrast
settings-stronger-contrast-explanation = Wyraźniejsze krawędzie i linie oraz strona „Wysoki kontrast” w widoku czytania.
settings-shapes = Kształty, nie tylko kolory
settings-shapes-explanation = Status czytania i błędy są oznaczone kształtem lub słowem.
settings-less-motion = Mniej ruchu
settings-less-motion-explanation = Bez zawijania i przesuwania stron. Biblioteka 3D używa przenikania zamiast płynnych przejść.
settings-sound-cues = Sygnały dźwiękowe w bibliotece 3D
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = Krawędź półki regału, koniec rzędu regałów i drzwi słychać z miejsca, w którym się znajdują.
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] Wartość początkowa jak w ustawieniu „Zwiększ kontrast” na tym Macu.
    [windows] Wartość początkowa jak w ustawieniu „Motywy kontrastu” na tym komputerze.
   *[other] Wartość początkowa jak w ustawieniu „Duży kontrast” na tym komputerze.
}
settings-motion-system = { $system ->
    [mac] Wartość początkowa jak w ustawieniu „Ogranicz ruch” na tym Macu.
    [windows] Wartość początkowa jak w ustawieniu „Efekty animacji” na tym komputerze.
   *[other] Wartość początkowa jak w ustawieniach animacji pulpitu.
}
# macOS only: the other systems have no such setting.
settings-shapes-system = Wartość początkowa jak w ustawieniu „Różnicuj bez użycia koloru” na tym Macu.
# The line at the foot of the tab.
settings-accessibility-foot = Zmiany działają od razu.

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = Naturalny
settings-voice-standard = Standardowy

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = Nazwa
settings-mod-save = Zapisz
settings-mod-cancel = Anuluj
settings-mod-settings = Ustawienia
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = Otwiera menu z opcjami.
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = Zapisano. Zmiana w Ustawieniach działa od razu.

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = Motyw
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = Kolory okien. Książka też je przyjmuje, chyba że ją otworzysz i wybierzesz inny kolor strony w panelu „Tekst”.
settings-appearance-accent-colour = Kolor akcentu
settings-appearance-show-progress-under-covers = Pokazuj postęp pod okładkami
settings-appearance-bar-under-each-book-you = Pasek pod każdą książką, którą czytasz.
settings-appearance-show-counts-sidebar = Pokazuj liczby na pasku bocznym
settings-appearance-show-covers-larger = Pokazuj większe okładki
settings-appearance-fewer-books-row-more-each = Mniej książek w rzędzie, a każda okładka jest większa.
settings-appearance-library = Biblioteka
settings-appearance-changes-apply-right-away = Zmiany działają od razu.
settings-appearance-about-app = { -brand-name } – informacje
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = Skróty klawiszowe
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = Pomoc aplikacji { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = Wprowadzenie do aplikacji { -brand-name }

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = teraz otwarta
# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = Otwórz
settings-libraries-rename = Zmień nazwę…
settings-libraries-stop = Zatrzymaj
settings-libraries-compact = Zwolnij miejsce
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = Usuń…
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] Pokaż w Finderze
    [windows] Pokaż w Eksploratorze plików
   *[other] Pokaż w folderze
}
settings-libraries-create = Utwórz
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = Nazwa nowej biblioteki
settings-libraries-new-name-hint-spoken = Wpisz nazwę, a potem naciśnij klawisz Return, aby utworzyć bibliotekę.
settings-libraries-cancel = Anuluj
settings-libraries-create-library = Utwórz bibliotekę…
settings-libraries-import-from-calibre = Importuj z calibre…
settings-libraries-libraries = Biblioteki
settings-libraries-storage = Pamięć
settings-libraries-app-keeps-every-change-log = { -brand-name } zapisuje każdą zmianę w dzienniku, aby inne urządzenia mogły nadrobić zaległości. Usunięta książka zostaje w dzienniku, wraz z plikami, dopóki nie zwolnisz miejsca w jej bibliotece.
settings-libraries-compact-deletes-removed-books = Kliknij „Zwolnij miejsce” w wierszu biblioteki powyżej. Usunięte książki znikną na dobre. Pozostałe książki, zakreślenia i notatki zostają.

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = Usługi czytania
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = Synchronizację z usługą czytania uruchamia się na ekranie „Synchronizacja”, w sekcji „Usługi czytania”.
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = Wiersz poleceń
settings-command-line-intro = Dzięki readwyn-cli możesz korzystać ze swoich bibliotek w Terminalu albo pozwolić korzystać z nich agentowi AI.
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = Zainstaluj…
# The spoken name of the button "Install…".
settings-command-line-install-spoken = Zainstaluj readwyn-cli…
# The button while the password dialog of macOS is open.
settings-command-line-installing = Instalowanie…
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = Instalacja umieszcza readwyn-cli w folderze { $folder }, aby Terminal znajdował je po nazwie. macOS poprosi o hasło.
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link } to inny program. Instalacja go zastąpi.
# The line of the group when the link leads to this app.
settings-command-line-installed = Zainstalowano. Wpisz readwyn-cli help w Terminalu, aby zobaczyć polecenia.
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = Kopiuj polecenie
settings-command-line-copied = Skopiowano
settings-command-line-copy-note = Uruchom to polecenie w Terminalu, aby Terminal znajdował readwyn-cli po nazwie.
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = readwyn-cli odczytuje książki z folderu Pobrane rzeczy. Dodaj folder, aby pozwolić mu odczytywać i zapisywać pliki w tym folderze.
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = Dodaj folder…
settings-command-line-allow-folder = Zezwól
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = Usuń
settings-command-line-remove-folder-spoken = Usuń folder { $folder }
settings-libraries-disconnect = Rozłącz…
settings-libraries-allow-access-browser-then-click = Zezwól na dostęp w przeglądarce, a potem kliknij „Dokończ łączenie”.
settings-libraries-finish-connecting = Dokończ łączenie
settings-libraries-not-connected = Nie połączono
settings-libraries-connect = Połącz…
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = Wymaga klucza deweloperskiego
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = Dodaj klucz…
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = Klucz deweloperski…

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = Klucz deweloperski usługi { $service }
settings-service-key-intro = Usługa { $service } nie wydaje nowych kluczy deweloperskich. Jeśli masz klucz i jego sekret, { -brand-name } synchronizuje z ich pomocą Twoje konto { $service }.
# The label of the field of the key.
settings-service-key-key = Klucz
# The label of the field of the secret of the key.
settings-service-key-secret = Sekret
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] { -brand-name } sprawdza klucz w usłudze { $service } i przechowuje go w pęku kluczy tego Maca.
   *[other] { -brand-name } sprawdza klucz w usłudze { $service } i przechowuje go w magazynie haseł tego komputera.
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = { -brand-name } sprawdza klucz w usłudze { $service } i przechowuje go na urządzeniu { $name }.
# The note of a connected account.
settings-service-key-disconnects = Twoje konto { $service } jest połączone za pomocą używanego klucza. Inny klucz je rozłączy: po zapisaniu połącz się ponownie.
settings-service-key-remove = Usuń klucz
settings-service-key-cancel = Anuluj
settings-service-key-save = Zapisz
# The button Save while the app checks the key with the service.
settings-service-key-checking = Sprawdzanie…

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = Rozmiar
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = Rozmiar każdej biblioteki
settings-library3d-look-speed = Szybkość rozglądania się
settings-library3d-slower = Wolniej
settings-library3d-faster = Szybciej
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = Poruszanie się
settings-library3d-materials = Materiały
settings-library3d-changes-apply-right-away = Zmiany działają od razu.
settings-library3d-remove = Usuń…
settings-library3d-stop = Zatrzymaj
settings-library3d-automatic-chooses-space-from-number = Opcja „Automatycznie” wybiera rozmiar na podstawie liczby książek. Możesz wybrać większy rozmiar, ale nie mniejszy: każda książka zawsze ma swoje miejsce.

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = …bo rosnące dobro świata zależy po części od czynów, które nie przeszły do historii; a to, że sprawy nie mają się z nami tak źle, jak mogłyby się mieć, zawdzięczamy w połowie tym wielu, którzy wiernie wiedli ukryte życie i spoczywają w nieodwiedzanych grobach.
settings-reading-text = Tekst
settings-reading-two-pages-when-window-wide = Dwie strony, gdy okno jest szerokie
settings-reading-side-by-side-from-1000 = Obok siebie od 1000 px, jak w otwartej książce.
settings-reading-always-one-page = Zawsze jedna strona
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = Strony
settings-reading-turning-pages = Przewracanie stron
settings-reading-animation = Animacja
settings-reading-slide-cover-fade-curl-flip = Przesunięcie, Nasunięcie, Przenikanie, Zawinięcie, Obrót lub Brak
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = Opcja „Mniej ruchu” jest włączona: strony zmieniają się przez przenikanie.
settings-reading-turn-page-click-its-left = Przewracaj stronę kliknięciem w jej lewą lub prawą część
settings-reading-look-up = Sprawdzanie w słowniku
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = Pierwszy, który zawiera to słowo
settings-reading-speak = Słuchanie
settings-reading-one-voice-each-language = Jeden głos dla każdego języka
settings-reading-font = Czcionka
settings-reading-size = Rozmiar
settings-reading-line-spacing = Interlinia
settings-reading-margins = Marginesy
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = Rozmiar tekstu w punktach
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }, { $stop } z { $count }
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = Kolor strony
settings-reading-look-speed = Szybkość rozglądania się
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = Krok { $stop } z { $count }, od „Wolniej” do „Szybciej”
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }. Gotowy
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = Klawisze strzałek w górę i w dół przesuwają go na liście
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = Gotowy
settings-reading-remove = Usuń…
settings-reading-stop = Zatrzymaj

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = Zmień…
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = Głosy…
settings-speak-another-language = Inny język…
settings-speak-open-spoken-content-settings = Otwórz ustawienia „Zawartość mówiona”
settings-speak-stop = Zatrzymaj
settings-speak-remove = Usuń…
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = głosy naturalne

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = Żaden czytnik nie został jeszcze zsynchronizowany. Podłącz czytnik Kobo lub Kindle kablem USB, aby go zsynchronizować.
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = Urządzenie { $name } jest podłączone. Pojawi się tutaj po pierwszej synchronizacji lub wysłaniu książki.
settings-ereaders-connected = ● Połączono
settings-ereaders-rename = Zmień nazwę…
settings-ereaders-forget = Zapomnij…
settings-ereaders-your-e-readers = Twoje czytniki
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = Pokaż ekran „Synchronizacja” z policzonymi zmianami
settings-ereaders-stay-where-i-am = Pozostań na bieżącym ekranie
settings-ereaders-sidebar-still-shows-device-its = Pasek boczny nadal pokazuje urządzenie i jego zmiany.
settings-ereaders-when-e-reader-connects = Po podłączeniu czytnika
settings-ereaders-sending-books = Wysyłanie książek
settings-ereaders-convert-epub-kepub-kobo-e = Konwertuj EPUB na KEPUB przy wysyłaniu
settings-ereaders-same-text-kobos-page-numbers = Ten sam tekst, ale z numerami stron i statystykami czytania czytnika Kobo.
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = Wysyłaj książki na Kindle jako
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = Książki
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = Czytnik Kindle pokazuje je w sekcji Książki.
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = Czytnik Kindle pokazuje okładkę z pliku książki.
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = Dokumenty osobiste
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = Czytnik Kindle pokazuje je w sekcji Dokumenty.
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = Czytnik Kindle pokazuje okładkę z pliku książki.
settings-ereaders-syncing = Synchronizacja
settings-ereaders-defaults-each-review-can-change = Wartości domyślne; każdy przegląd zmian może je zmienić
settings-ereaders-merge-highlights-notes-words-instead = Scalaj zakreślenia, notatki i słowa
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = Gdy ta opcja jest wyłączona, synchronizacja je zastępuje, więc każda książka w miejscu docelowym staje się dokładnie taka jak w źródle.
settings-ereaders-keep-finished-books = Nie zmieniaj ukończonych książek
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = Kierunek Urządzenie → { -brand-name } nie zmienia statusu, postępu ani czasu czytania książki, która jest przeczytana w 100% w aplikacji { -brand-name }.
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = Gdy ta opcja jest wyłączona, synchronizacja je zastępuje, więc każda książka w miejscu docelowym staje się dokładnie taka jak w źródle.
settings-ereaders-backups = Kopie zapasowe
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] Zanim synchronizacja zapisze dane na czytniku lub wysłanie książki zmieni bazę danych czytnika Kobo, { -brand-name } tworzy na tym Macu kopię każdego pliku, który ten zapis zmienia.
   *[other] Zanim synchronizacja zapisze dane na czytniku lub wysłanie książki zmieni bazę danych czytnika Kobo, { -brand-name } tworzy na tym komputerze kopię każdego pliku, który ten zapis zmienia.
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] Pokaż kopie zapasowe w Finderze
    [windows] Pokaż kopie zapasowe w Eksploratorze plików
   *[other] Pokaż folder kopii zapasowych
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = Nie połączono. Podłącz go, aby przywrócić kopię zapasową.
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = Inne kopie zapasowe czytników { $maker }
# What a backup of a Kobo holds.
settings-ereaders-backup-kobo-database = Baza danych Kobo
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
    [one] 1 plik: { $names }
    [few] { $count } pliki: { $names }
    [many] { $count } plików: { $names }
   *[other] { $count } pliku: { $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names } i jeszcze { $more }
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = Pokaż wszystkie kopie zapasowe ({ $count })
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = Przywróć…
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = Przywróć kopię zapasową z { $time } na urządzeniu { $device }…
# The button while its restore runs.
settings-ereaders-restoring = Przywracanie…
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = Podłącz urządzenie { $device }, aby przywrócić tę kopię zapasową.
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = Podłącz czytnik { $maker }, z którego pochodzi ta kopia zapasowa, aby ją przywrócić.
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = Podłącz tylko jeden czytnik { $maker }, aby przywrócić tę kopię zapasową.
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = Urządzenie { $device } jest podłączone, ale aplikacja { -brand-name } nie może go teraz odczytać. Otwórz Synchronizację, aby zobaczyć powód.
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = Przywrócić kopię zapasową z { $time } na urządzeniu { $device }?
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
settings-ereaders-restore-kobo-text = Baza danych z kopii zapasowej zastąpi bazę danych na urządzeniu { $device }: Kobo straci postęp, zakreślenia i notatki, które dostał po utworzeniu kopii. Aplikacja { -brand-name } najpierw zapisze bazę danych Kobo w nowej kopii zapasowej, na górze tej listy. Aby cofnąć przywracanie, przywróć tę kopię.
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = Kopia zapasowa przywróci swoje pliki na urządzeniu { $device }: { $files }. Czytnik { $maker } straci postęp, zakreślenia i notatki w tych plikach, które dostał po utworzeniu kopii. Aplikacja { -brand-name } najpierw zapisze pliki, które przywracanie zastąpi, w nowej kopii zapasowej, na górze tej listy. Aby cofnąć przywracanie, przywróć tę kopię.
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = Aby zachować dane czytania w aplikacji { -brand-name }, najpierw zsynchronizuj kierunek Urządzenie → { -brand-name }.
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = Najpierw zsynchronizuj, potem przywróć
settings-ereaders-restore-now = Przywróć bez synchronizacji
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = Przywróć
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = Przywrócono kopię zapasową z { $time } na urządzeniu { $device }. Kopia zapasowa z { $new } zawiera to, co przywracanie zastąpiło: przywróć ją, aby cofnąć przywracanie.
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = Urządzenie { $device } miało już pliki kopii zapasowej z { $time }. Nic się nie zmieniło.

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = Serwer { -brand-name }
settings-devices-show-libraries-from = Źródło bibliotek
settings-devices-your-access = Twój dostęp
settings-devices-offline-books = Książki offline
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] Wyłączony, gdy ten Mac pokazuje biblioteki innego urządzenia.
   *[other] Wyłączony, gdy ten komputer pokazuje biblioteki innego urządzenia.
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] Serwer udostępnia biblioteki tego Maca. Wybierz powyżej „Ten Mac”, aby włączyć serwer i sparować urządzenia.
   *[other] Serwer udostępnia biblioteki tego komputera. Wybierz powyżej „Ten komputer”, aby włączyć serwer i sparować urządzenia.
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] Włączony. Inne urządzenia nadal mogą otwierać biblioteki tego Maca.
   *[other] Włączony. Inne urządzenia nadal mogą otwierać biblioteki tego komputera.
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] Serwer udostępnia biblioteki tego Maca. Wybierz powyżej „Ten Mac”, aby wyłączyć serwer lub sparować urządzenia.
   *[other] Serwer udostępnia biblioteki tego komputera. Wybierz powyżej „Ten komputer”, aby wyłączyć serwer lub sparować urządzenia.
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = Sieć
settings-devices-paired-devices = Sparowane urządzenia
settings-devices-reader-apps = Aplikacje do czytania
settings-devices-while-server-shows-who-connected = Gdy serwer jest włączony. Ikona pokazuje, kto jest połączony, i pozwala sparować urządzenie.
settings-devices-loading = Wczytywanie…
settings-devices-on = Wł.
settings-devices-off = Wył.
settings-devices-no-other-device-can-open = { $system ->
    [mac] Żadne inne urządzenie nie może otwierać bibliotek tego Maca. Włącz serwer, aby udostępnić je urządzeniom, które sparujesz.
   *[other] Żadne inne urządzenie nie może otwierać bibliotek tego komputera. Włącz serwer, aby udostępnić je urządzeniom, które sparujesz.
}
settings-devices-this-mac = { $system ->
    [mac] Ten Mac
   *[other] Ten komputer
}
settings-devices-another-device = Inne urządzenie
settings-devices-address = Adres
settings-devices-connect = Połącz
settings-devices-pair = Sparuj
settings-devices-choose-allow-there-notification-settings = Wybierz tam „Zezwól” – w powiadomieniu lub w sekcji Ustawienia › Inne urządzenia.
settings-devices-pairing-number = Numer parowania
settings-devices-cancel = Anuluj
settings-devices-try-again = Spróbuj ponownie
settings-devices-disconnect = Rozłącz…
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = Usuń wszystkie…
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = Port dla urządzeń
settings-devices-turn-app-server-let-other = Włącz serwer { -brand-name }, aby inne urządzenia mogły się połączyć.
settings-devices-devices-below-connect-again-when = Urządzenia poniżej połączą się ponownie, gdy serwer będzie włączony.
settings-devices-turn-on = Włącz
settings-devices-deny = Odmów
settings-devices-allow = Zezwól
settings-devices-no-device-paired-yet = Żadne urządzenie nie jest jeszcze sparowane.
settings-devices-pair-a-device = Sparuj urządzenie…
settings-devices-remove = Usuń…
settings-devices-copy = Kopiuj
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] Ten Mac nasłuchuje tylko połączeń z samego siebie. Najpierw wybierz sieć w polu „Sieć”.
   *[other] Ten komputer nasłuchuje tylko połączeń z samego siebie. Najpierw wybierz sieć w polu „Sieć”.
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = Działa jeden raz, przez najbliższe 10 minut, także po kliknięciu „Gotowe”.
settings-devices-new-code = Nowy kod
settings-devices-pair-a-device-2 = Sparuj urządzenie
settings-devices-other-device-connect-then-code = Na drugim urządzeniu otwórz { -brand-name } › Ustawienia › Inne urządzenia, wybierz „Inne urządzenie”, wpisz adres i kliknij „Połącz”. Następnie wpisz kod.
settings-devices-code = Kod
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = Dostęp
settings-devices-done = Gotowe

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = Wczytywanie…
settings-reader-apps-share-reader-apps-opds = Udostępniaj aplikacjom do czytania (OPDS)
settings-reader-apps-address = Adres
settings-reader-apps-copy = Kopiuj
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = Port katalogu
settings-reader-apps-other-names = Inne nazwy
settings-reader-apps-other-names-example = Na przykład: nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] Dla aplikacji do czytania, która łączy się z tym Makiem pod inną nazwą, na przykład nadaną przez router. Oddziel nazwy przecinkami. Adres i nazwa .local tego Maca działają zawsze.
   *[other] Dla aplikacji do czytania, która łączy się z tym komputerem pod inną nazwą, na przykład nadaną przez router. Oddziel nazwy przecinkami. Adres i nazwa .local tego komputera działają zawsze.
}
settings-reader-apps-no-reader-apps-yet-add = Nie ma jeszcze aplikacji do czytania. Dodaj aplikację, aby otrzymać jej nazwę użytkownika i hasło.
settings-reader-apps-add-a-reader-app = Dodaj aplikację do czytania…
settings-reader-apps-currently-reading = Obecnie czytane
settings-reader-apps-remove = Usuń…
settings-reader-apps-name = Nazwa
settings-reader-apps-name-helps-you-tell-reader = Nazwa pomaga odróżnić aplikacje do czytania.
settings-reader-apps-show-currently-reading = Pokazuj „Obecnie czytane”
settings-reader-apps-reader-app-also-lists-books = Aplikacja do czytania pokazuje też książki, które teraz czytasz. Nigdy nie otrzymuje Twojego postępu, ocen ani recenzji.
settings-reader-apps-add = Dodaj
settings-reader-apps-cancel = Anuluj
settings-reader-apps-add-a-reader-app-2 = Dodaj aplikację do czytania
settings-reader-apps-app-makes-user-name-password = { -brand-name } tworzy nazwę użytkownika i hasło dla jednej aplikacji do czytania. Usuń tu aplikację, aby od razu odciąć jej dostęp.
settings-reader-apps-catalogue-off-turn-share-reader = Katalog jest wyłączony. Najpierw włącz „Udostępniaj aplikacjom do czytania”.
settings-reader-apps-user-name = Nazwa użytkownika
settings-reader-apps-password = Hasło
settings-reader-apps-shows-only-now-if-you = Widoczne tylko teraz. Jeśli je zgubisz, usuń aplikację do czytania i dodaj ją ponownie.
settings-reader-apps-done = Gotowe
settings-reader-apps-reader-app-add-opds-catalogue = W aplikacji do czytania dodaj katalog OPDS i wpisz:

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = Wygląd
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = Język aplikacji i czcionki dla języków Twoich książek.
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = Motyw, kolor akcentu i biblioteka: postęp pod okładkami, liczby na pasku bocznym i większe okładki.
settings-state-reading = Czytanie
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = Tekst, strony, przewracanie stron, sprawdzanie w słowniku i słuchanie, z głosami, które czytają książki na głos. Aby wybrać inny kolor strony, otwórz książkę i wybierz go w panelu „Tekst”.
settings-state-accessibility = Dostępność
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = Większy tekst, książki łatwe do czytania, mocniejszy kontrast, kształty, mniej ruchu i sygnały dźwiękowe biblioteki 3D.
settings-state-libraries = Biblioteki
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = Zmiana nazwy i otwieranie bibliotek, zwalnianie zajmowanego przez nie miejsca na dysku, tworzenie i usuwanie bibliotek, pokazywanie ich folderów oraz import z calibre.
settings-state-3d-library = Biblioteka 3D
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = Rozmiar każdej biblioteki, szybkość rozglądania się, poruszanie się i materiały. Sygnały dźwiękowe są w sekcji „Dostępność”.
settings-state-e-readers = Czytniki
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = Zmiana nazwy lub zapomnienie czytnika, co się dzieje po podłączeniu czytnika, wysyłanie książek, domyślne ustawienia synchronizacji i kopie zapasowe.
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = Usługi czytania
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = Łączenie i rozłączanie usługi Goodreads oraz jej klucz deweloperski. Synchronizację uruchamia się na ekranie „Synchronizacja”.
settings-state-other-devices = Inne urządzenia
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = Biblioteki innego komputera, parowanie, serwer { -brand-name } tego komputera i aplikacje do czytania.
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] Pasek menu
    [windows] Obszar powiadomień
   *[other] Zasobnik systemowy
}
settings-state-tray-option = { $system ->
    [mac] Pokazuj ikonę aplikacji { -brand-name } na pasku menu
    [windows] Pokazuj ikonę aplikacji { -brand-name } w obszarze powiadomień
   *[other] Pokazuj ikonę aplikacji { -brand-name } w zasobniku systemowym
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] Ikona na pasku menu jest ukryta. Aby znów ją pokazać, włącz „Pokazuj ikonę aplikacji { -brand-name } na pasku menu”.
    [windows] Ikona w obszarze powiadomień jest ukryta. Aby znów ją pokazać, włącz „Pokazuj ikonę aplikacji { -brand-name } w obszarze powiadomień”.
   *[other] Ikona w zasobniku systemowym jest ukryta. Aby znów ją pokazać, włącz „Pokazuj ikonę aplikacji { -brand-name } w zasobniku systemowym”.
}
settings-state-colours-main-button-current-place = Zmienia kolor głównego przycisku, bieżącego miejsca i postępu.
settings-state-colours-main-button-current-place-progress-app-icon-dock = Zmienia kolor głównego przycisku, bieżącego miejsca, postępu i ikony aplikacji w Docku.
settings-state-how-far-view-turns-when = Jak bardzo obraca się widok przy ruchu myszy lub jednego palca na gładziku, gdy wskaźnik jest zablokowany.
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = Jak bardzo obraca się widok przy ruchu myszy lub jednego palca na gładziku, gdy wskaźnik jest zablokowany.
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] Gdy opcja „Ogranicz ruch” jest włączona (Ustawienia systemowe › Dostępność › Monitor), płynne przejście do książki zmienia się w krótkie przenikanie.
    [windows] Gdy opcja „Efekty animacji” jest wyłączona w Ustawieniach, płynne przejście do książki zmienia się w krótkie przenikanie.
   *[other] Gdy animacje są wyłączone w ustawieniach pulpitu, płynne przejście do książki zmienia się w krótkie przenikanie.
}
settings-state-nothing-to-free = Nie ma nic do zwolnienia
settings-state-never-compacted = nigdy nie zwalniano miejsca
settings-state-on-this-mac-2 = { $system ->
    [mac] Na tym Macu
   *[other] Na tym komputerze
}
settings-state-not-on-this-mac = { $system ->
    [mac] Brak na tym Macu
   *[other] Brak na tym komputerze
}
settings-state-off = Wył.
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] Inne urządzenia mogą otwierać biblioteki tego Maca. Serwer działa dalej po zakończeniu aplikacji { -brand-name } i uruchamia się przy logowaniu.
   *[other] Inne urządzenia mogą otwierać biblioteki tego komputera. Serwer działa dalej po zakończeniu aplikacji { -brand-name } i uruchamia się przy logowaniu.
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] Inne urządzenia mogą otwierać biblioteki tego Maca, gdy aplikacja { -brand-name } jest otwarta. Wyłącz i ponownie włącz serwer { -brand-name }, aby działał dalej po zakończeniu aplikacji.
   *[other] Inne urządzenia mogą otwierać biblioteki tego komputera, gdy aplikacja { -brand-name } jest otwarta. Wyłącz i ponownie włącz serwer { -brand-name }, aby działał dalej po zakończeniu aplikacji.
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] Teraz tylko ten Mac może połączyć się z serwerem. Aby udostępnić biblioteki innemu urządzeniu, wybierz sieć tego Maca w polu „Sieć”.
   *[other] Teraz tylko ten komputer może połączyć się z serwerem. Aby udostępnić biblioteki innemu urządzeniu, wybierz sieć tego komputera w polu „Sieć”.
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] Udostępnianie jest wstrzymane: ten Mac jest w sieci, w której nie udostępniasz bibliotek. Inne urządzenia w tej sieci nie mogą się z nim połączyć.
   *[other] Udostępnianie jest wstrzymane: ten komputer jest w sieci, w której nie udostępniasz bibliotek. Inne urządzenia w tej sieci nie mogą się z nim połączyć.
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = Udostępniaj w tej sieci
settings-state-connected = Połączono
settings-state-never-connected = Nigdy nie połączono
settings-state-1-week-ago = tydzień temu
settings-state-just-now = Przed chwilą
settings-state-no-code-is-open = Brak aktywnego kodu.
settings-state-waiting-other-device = Oczekiwanie na drugie urządzenie…
settings-state-no-libraries-yet = Nie ma jeszcze bibliotek
settings-state-shelves-ratings-reviews-progress-dates = półki, oceny, recenzje i daty lektury
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = Urządzenie nie będzie mogło otwierać tych bibliotek, dopóki nie zostanie ponownie sparowane. To, co zapisało, zostaje tutaj.
settings-state-remove-device = Usuń urządzenie
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = Aplikacja nie będzie już mogła otwierać katalogu. Pobrane przez nią książki zostają na urządzeniu.
settings-state-remove-reader-app = Usuń aplikację do czytania
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = Historia synchronizacji i opcje czytnika zostaną usunięte. Jego książki, zakreślenia i dane czytania zostają w Twoich bibliotekach. Przy następnej synchronizacji czytnik zostanie dodany ponownie.
settings-state-forget-e-reader = Zapomnij czytnik
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] Słownik zostanie usunięty z tego Maca. Możesz pobrać go ponownie.
   *[other] Słownik zostanie usunięty z tego komputera. Możesz pobrać go ponownie.
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = Usuń
settings-state-disconnect = Rozłącz
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] Ten Mac znów pokazuje własne biblioteki. Aby połączyć się ponownie, wpisz adres urządzenia.
   *[other] Ten komputer znów pokazuje własne biblioteki. Aby połączyć się ponownie, wpisz adres urządzenia.
}
settings-state-forget = Zapomnij
settings-state-remove-all-offline-books = Usunąć wszystkie książki offline?
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = Usuń wszystkie
settings-state-remove-materials-3d-library = Usunąć materiały biblioteki 3D?
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = Usuń bibliotekę
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = Nie ma w niej książek. Tego nie można cofnąć.
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = Nie można usunąć jedynej biblioteki. Najpierw utwórz inną bibliotekę.
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = Poczekaj, aż zakończy się zadanie tej biblioteki.
settings-state-this-mac = { $system ->
    [mac] Ten Mac
   *[other] Ten komputer
}
settings-state-wood-plaster-furniture-3d-libraries = Drewno, tynk i meble Twoich bibliotek 3D. Większa biblioteka pobiera tylko to, co dodaje.
settings-state-not-downloaded-3d-library-asks = Nie pobrano. Biblioteka 3D zapyta, gdy ją otworzysz.

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] Tylko ten Mac
   *[other] Tylko ten komputer
}
settings-devices-all-networks = Wszystkie sieci
settings-devices-port-number-from-1-65535 = Port to liczba od 1 do 65535.
settings-devices-read-from-device-that-keeps = Czytaj z urządzenia, które przechowuje Twoje biblioteki. Tutejsze biblioteki pozostają bez zmian.
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = Czytaj z urządzenia, które przechowuje Twoje biblioteki. Serwer { -brand-name } nie musi być włączony.
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = Uruchamianie…
settings-devices-stopping = Zatrzymywanie…

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] Aplikacje do czytania, takie jak KOReader, Thorium czy Moon+ Reader, mogą przeglądać biblioteki tego Maca i pobierać książki. Niczego nie zmieniają.
   *[other] Aplikacje do czytania, takie jak KOReader, Thorium czy Moon+ Reader, mogą przeglądać biblioteki tego komputera i pobierać książki. Niczego nie zmieniają.
}
settings-reader-apps-turn-app-server-share-reader = Włącz serwer { -brand-name }, aby udostępniać biblioteki aplikacjom do czytania.

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = Pobierz
settings-reading-try-again = Spróbuj ponownie

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = Przenieś słownik { $name }

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = Czcionka: { $font }
settings-reading-page-turn-spoken = Animacja przewracania stron: { $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = Animacja przewracania stron i przewracanie stron kliknięciem w bok strony.
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = Wartość domyślna dla każdego czytnika. Sekcja „Opcje tego urządzenia” na ekranie „Synchronizacja” czytnika zmienia ją dla tego czytnika.
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first } { $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = { $index } z { $count }
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = { $index } z { $count }. { $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = Aby czytać w jednej przewijanej kolumnie, otwórz książkę, w panelu „Tekst” wybierz „Dostosuj”, a potem w sekcji „Układ” wybierz „Przewijanie”.
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = Obok siebie, jak w otwartej książce.
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = Jeden głos dla każdego języka.
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = { -brand-name } szuka słowa w pierwszym słowniku na liście, który je zawiera.
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }. { $compact }.
settings-state-library-lines-open-spoken = Teraz otwarta. { $size }. { $compact }.
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }.
settings-state-library-lines-open-short-spoken = Teraz otwarta. { $size }.
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }. { $line }.
settings-state-ereader-row-connected-spoken = { $name }, połączono. { $line }.
settings-reading-remove-spoken = Usuń słownik { $name }…
settings-reading-stop-spoken = Zatrzymaj pobieranie słownika { $name }
settings-reading-download-spoken = Pobierz słownik { $name }
settings-reading-try-again-spoken = Spróbuj ponownie pobrać słownik { $name }
settings-speak-change-spoken = Zmień głos (język { $language })…
settings-speak-play-sample = Odtwórz próbkę głosu (język { $language })
settings-speak-stop-sample = Zatrzymaj próbkę głosu (język { $language })
# What a screen reader hears of a language of Speak, as a sentence: the language and its
# line, for example "English: Natural, 330 MB.".
settings-speak-row-spoken = { $language }: { $line }.
# The same for a line that names its language already: "No voices for Tamil yet."
settings-speak-line-spoken = { $line }.
# What a screen reader hears of a language of Speak with its chosen voice: the language,
# the voice, its accent as the voice picker names it, and its quality. "English: George,
# British, Natural."
settings-speak-voice-spoken = { $language }: { $voice }, { $accent }, { $quality }.
# The name of "Open" for a screen reader: "Open Fiction archive".
settings-libraries-open-spoken = Otwórz bibliotekę „{ $name }”
settings-libraries-rename-spoken = Zmień nazwę biblioteki „{ $name }”…
settings-libraries-compact-spoken = Zwolnij miejsce w bibliotece „{ $name }”
settings-libraries-delete-spoken = Usuń bibliotekę „{ $name }”…
settings-libraries-stop-spoken = Zatrzymaj zwalnianie miejsca w bibliotece „{ $name }”
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] Pokaż bibliotekę „{ $name }” w Finderze
   *[other] Pokaż folder biblioteki „{ $name }”
}
settings-libraries-disconnect-spoken = Rozłącz usługę { $name }…
settings-libraries-connect-spoken = Połącz z usługą { $name }…
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = Rozmiar 3D biblioteki „{ $name }”: { $tier }
settings-ereaders-rename-spoken = Zmień nazwę czytnika { $name }…
settings-ereaders-forget-spoken = Zapomnij czytnik { $name }…
settings-devices-listen-on-spoken = Sieć: { $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = Dostęp urządzenia { $name }: { $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = Dostęp urządzenia { $name }
settings-devices-deny-spoken = Odmów urządzeniu { $name }
settings-devices-allow-spoken = Zezwól urządzeniu { $name }
settings-devices-remove-spoken = Usuń urządzenie { $name }…
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = Rozłącz się z urządzeniem { $name }…
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = Kod parowania
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = Sześć cyfr. Parowanie rozpocznie się po szóstej cyfrze.
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = Puste. Na przykład { $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = Jeśli drugie urządzenie o to poprosi, następnym krokiem będzie kod parowania.
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = Połączono
settings-devices-unreachable-spoken = Nie można się połączyć

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] Ten Mac:{ "\u00A0" }
   *[other] Ten komputer:{ "\u00A0" }
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = { "\u00A0" }prosi o połączenie

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
    [one] 1 biblioteka
    [few] { $shown } biblioteki
    [many] { $shown } bibliotek
   *[other] { $shown } biblioteki
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · na dysku „{ $volume }”
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = Do zwolnienia: { $size }
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = ostatnio zwolniono miejsce { $date }
settings-state-compacting = Zwalnianie miejsca · { $percent }%
# A day in a line, in lower case.
settings-state-today = dzisiaj
settings-state-yesterday = wczoraj
settings-state-days-ago = { $days } dni temu
settings-state-weeks-ago = { $weeks } tyg. temu
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = Ostatnie połączenie: { $when }
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · ostatnia synchronizacja: { $date }
settings-state-ereader-since = { $books } · synchronizacja od { $date }
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] { $size } na tym Macu
   *[other] { $size } na tym komputerze
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = zaktualizowano { $date }
settings-state-kept = Zachowano { $size }. Pobieranie będzie kontynuowane od tego miejsca.
settings-state-offline-size = Około { $size } do użytku offline
settings-state-getting-ready = Przygotowywanie · { $percent }%
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = Ponawianie próby…
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason } Zachowano pobrane dotąd dane ({ $size }).
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $done } z { $total }
# The state of the server: "Running · 2 devices connected".
settings-state-running = Działa · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = Działa. { $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = Na urządzeniu { $name }
settings-state-connected-scope = Połączono · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = Usunąć „{ $name }”?
settings-state-forget-quoted-title = Zapomnieć „{ $name }”?
settings-state-remove-title = Usunąć { $name }?
settings-state-dictionary-leaves = { $system ->
    [mac] Słownik ({ $size }) zostanie usunięty z tego Maca. Możesz pobrać go ponownie.
   *[other] Słownik ({ $size }) zostanie usunięty z tego komputera. Możesz pobrać go ponownie.
}
settings-state-voices-leave = { $system ->
    [mac] Głosy ({ $size }) zostaną usunięte z tego Maca. Możesz pobrać je ponownie.
   *[other] Głosy ({ $size }) zostaną usunięte z tego komputera. Możesz pobrać je ponownie.
}
settings-state-disconnect-service-title = Rozłączyć usługę { $name }?
settings-state-disconnect-service = { -brand-name } przestanie synchronizować dane z usługą { $name }. Twoje książki i ich dane czytania zostają.
settings-state-disconnect-title = Rozłączyć się z urządzeniem { $name }?
settings-state-forget-server = { $system ->
    [mac] Ten Mac zapomni klucz urządzenia { $name }. Sparuj je ponownie, aby korzystać z jego bibliotek. Zrób to tylko wtedy, gdy urządzenie { $name } ma nowy klucz, na przykład po ponownej instalacji.
   *[other] Ten komputer zapomni klucz urządzenia { $name }. Sparuj je ponownie, aby korzystać z jego bibliotek. Zrób to tylko wtedy, gdy urządzenie { $name } ma nowy klucz, na przykład po ponownej instalacji.
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }. Zmiany offline i tak trafią na urządzenie { $name }, gdy znów będzie dostępne.
settings-state-materials-leave = { $system ->
    [mac] Materiały ({ $size }) zostaną usunięte z tego Maca. Biblioteka 3D zapyta ponownie, gdy będą potrzebne.
   *[other] Materiały ({ $size }) zostaną usunięte z tego komputera. Biblioteka 3D zapyta ponownie, gdy będą potrzebne.
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server under the line "Network" (SettingsMacsDamaged.dc.html,
# SettingsMacsKeyDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = Resetuj…
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = Resetuj
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = Zresetować ustawienia serwera { -brand-name }?
settings-state-reset-server-settings = Serwer { -brand-name } otrzyma ustawienia domyślne: będzie wyłączony, a inne urządzenia nie połączą się, dopóki go nie włączysz. Sparowane urządzenia i aplikacje do czytania pozostaną. { -brand-name } zachowa stary plik pod nową nazwą w tym samym folderze.
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = Zresetować klucz tego serwera?
settings-state-reset-server-key = { $system ->
    [mac] { -brand-name } utworzy nowy klucz dla tego Maca. Każde sparowane urządzenie odrzuci wtedy tego Maca: na każdym z nich wybierz „Zapomnij” i sparuj je ponownie. Aplikacje do czytania pozostaną. { -brand-name } zachowa stary klucz pod nową nazwą.
   *[other] { -brand-name } utworzy nowy klucz dla tego komputera. Każde sparowane urządzenie odrzuci wtedy ten komputer: na każdym z nich wybierz „Zapomnij” i sparuj je ponownie. Aplikacje do czytania pozostaną. { -brand-name } zachowa stary klucz pod nową nazwą.
}
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = Zresetować dostęp do folderów?
settings-state-reset-folder-access = { -brand-name } zapomni dozwolone foldery, biblioteki calibre i czytniki. Wybierz każdy z nich ponownie, gdy { -brand-name } o to poprosi. { -brand-name } zachowa stary plik pod nową nazwą w tym samym folderze.
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = Usunąć bibliotekę „{ $name }”?
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
    [one] Na każdym urządzeniu zniknie na dobre { $books } z tej biblioteki, wraz z zakreśleniami, notatkami i postępem. Zwolni to { $size }. Tego nie można cofnąć.
    [few] Na każdym urządzeniu znikną na dobre { $books } z tej biblioteki, wraz z zakreśleniami, notatkami i postępem. Zwolni to { $size }. Tego nie można cofnąć.
    [many] Na każdym urządzeniu zniknie na dobre { $books } z tej biblioteki, wraz z zakreśleniami, notatkami i postępem. Zwolni to { $size }. Tego nie można cofnąć.
   *[other] Na każdym urządzeniu zniknie na dobre { $books } z tej biblioteki, wraz z zakreśleniami, notatkami i postępem. Zwolni to { $size }. Tego nie można cofnąć.
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = Przenieś bibliotekę „{ $name }”

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = Ustawiono na urządzeniu { $name }
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] Znaleziono urządzenie { $name }. Najpierw musi ono poznać tego Maca.
   *[other] Znaleziono urządzenie { $name }. Najpierw musi ono poznać ten komputer.
}
settings-devices-forget-device = Zapomnij urządzenie { $name }…
settings-devices-ask-to-pair = { $system ->
    [mac] Zamiast tego poproś urządzenie { $name } o zezwolenie dla tego Maca
   *[other] Zamiast tego poproś urządzenie { $name } o zezwolenie dla tego komputera
}
settings-devices-waiting-for = Oczekiwanie na urządzenie { $name }
settings-devices-unreachable-at = Nie można połączyć się · { $address }
settings-devices-connected-at = Połączono · { $address }
settings-devices-asked = Wysłano do urządzenia { $name } prośbę o { $access }. Odpowiedź zostanie udzielona na tamtym urządzeniu.
settings-devices-offline-note = Włącz „Dostępne offline” w menu … książki. Postęp, zakreślenia i notatki utworzone offline trafią na urządzenie { $name }, gdy znów będzie dostępne.
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { "\u00A0" }prosi o { $access }
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = Teraz: { $level } · { $when }
settings-devices-paired = Urządzenie { $name } jest sparowane.
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = Urządzenie { $name } prosi o połączenie. { $when }.
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = Numer parowania { $number }. { $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = Urządzenie { $name } prosi o { $access }. { $when }. Obecny dostęp: { $level }.
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync a Kobo." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = Twój dostęp: { $level }. { $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = Urządzenie { $name } jest sparowane i ma { $access }.
settings-devices-answer-not-paired-spoken = Urządzenie { $name } nie jest sparowane.
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = Urządzenie { $name } ma teraz { $access }.
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = Urządzenie { $name } zachowuje { $access }.
