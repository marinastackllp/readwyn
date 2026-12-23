## The messages of the core of the app: crates/ryn-core. A toast, a sheet, a report, or the
## state of a download shows each message.

### The downloads of the dictionaries, the voices, the 3D materials, and the accent icons.

# The state of a download that failed: "The download stopped: the connection was lost." The
# row of the download shows "Try again" beside it. $reason is one of the clauses
# core-download-* below, or core-icon-stopped.
core-download-stopped = Pobieranie zostało przerwane: { $reason }.
core-download-unreachable = { $system ->
    [mac] nie można połączyć się z serwerem z tego Maca
   *[other] nie można połączyć się z serwerem z tego komputera
}
core-download-busy = serwer jest zajęty. Spróbuj ponownie za minutę
core-download-server-answered = serwer nie przekazał pliku. Spróbuj ponownie później
core-download-not-written = nie można zapisać pliku na tym komputerze
core-download-not-read = nie można odczytać pobranego pliku
core-download-not-kept = nie można przechować pobranego pliku
core-download-lost = utracono połączenie
core-download-too-large = { $what ->
    [icon] serwer wysłał więcej danych, niż wynosi rozmiar ikony
    [materials] serwer wysłał więcej danych, niż wynosi rozmiar materiałów
    [font] serwer wysłał więcej danych, niż wynosi rozmiar czcionki
    [voice] serwer wysłał więcej danych, niż wynosi rozmiar głosu
   *[dictionary] serwer wysłał więcej danych, niż wynosi rozmiar słownika
}
core-download-not-expected = Pobrany plik jest inny niż oczekiwany. Spróbuj pobrać go ponownie.
core-download-cannot-start = Nie udało się rozpocząć pobierania. Zakończ inne aplikacje, a potem spróbuj ponownie.
core-icon-gone = Serwer nie ma już tej ikony. Zaktualizuj aplikację { -brand-name }, a potem spróbuj ponownie.
core-materials-gone = Serwer nie ma już tych materiałów. Zaktualizuj aplikację { -brand-name }, a potem spróbuj ponownie.
core-script-font-gone = Serwer nie ma już tej czcionki. Zaktualizuj aplikację { -brand-name }, a potem spróbuj ponownie.
core-voice-gone = Serwer nie ma już tego głosu. Zaktualizuj aplikację { -brand-name }, a potem spróbuj ponownie.
core-dictionary-gone = Serwer nie ma już tego słownika. Zaktualizuj aplikację { -brand-name }, a potem spróbuj ponownie.

### The accent icons of the Dock.

# The icon helper is the small app that gives the Dock the icon of an accent.
core-icon-helper-not-made = Nie udało się przygotować ikony tego koloru akcentu. Spróbuj ponownie.
core-icon-no-program = Brakuje części aplikacji { -brand-name }, więc nie można przygotować ikony tego koloru akcentu. Zainstaluj aplikację { -brand-name } ponownie.
# The detail of core-download-stopped when the user stopped the download.
core-icon-stopped = zatrzymano je
core-icon-of-the-app = Kolor akcentu { $accent } nie ma ikony do pobrania: to ikona aplikacji.

### The dictionaries.

core-dictionary-not-found = { $system ->
    [mac] Na tym Macu nie ma słownika „{ $name }”. Wybierz inny słownik.
   *[other] Na tym komputerze nie ma słownika „{ $name }”. Wybierz inny słownik.
}
core-dictionary-no-download = { $system ->
    [mac] Słownik { $name } jest na tym Macu i nie trzeba go pobierać.
   *[other] Słownik { $name } jest na tym komputerze i nie trzeba go pobierać.
}
core-dictionary-not-removed = Słownik { $name } nie został usunięty. Spróbuj ponownie.

### The 3D materials.

# A "tier" is a size of the 3D library (library3d-tier-*). $id is the id of the size, for
# example "nook".
core-materials-no-tier = Nie ma rozmiaru „{ $id }”.
core-materials-not-removed = Materiały nie zostały usunięte. Spróbuj ponownie.
core-script-font-not-removed = Czcionka nie została usunięta. Spróbuj ponownie.

### The voices and Listen.

core-voice-not-found = Nie ma głosu „{ $voice }”. Wybierz inny głos.
core-voice-language-needed = Wymagany jest język.
core-voice-other-language = Głos { $voice } nie mówi w tym języku.
core-voices-not-removed = Głosy nie zostały usunięte. Spróbuj ponownie.
core-voice-did-not-load = Nie udało się wczytać głosu. Wybierz inny głos.
core-voice-no-sample = Głos { $voice } nie ma jeszcze próbki.
core-voice-none-for-book = Na tym komputerze nie ma głosu w języku książki.
core-audiobook-cannot-start = Nie udało się rozpocząć tworzenia audiobooka. Zakończ inne aplikacje, a potem spróbuj ponownie.
core-audiobook-not-removed = Audiobook nie został usunięty. Spróbuj ponownie.

### The books and their files.

# The reason of a file that "Add books" skipped.
core-not-a-book-file = to nie jest plik EPUB, MOBI, PDF, OEB ani plik komiksu
core-file-does-not-read = plik jest uszkodzony albo nie zawiera całej książki
# The reason of a book file that "Add books" refused, after its name.
core-file-protected = plik ma zabezpieczenie przed kopiowaniem, a aplikacja { -brand-name } go nie otwiera
core-file-changed-while-added = plik zmienił się podczas dodawania; dodaj go ponownie
# "The reader" is the part of the app that reads the file, not the reader view of a book.
core-reader-failed = nie można odczytać pliku: moduł odczytu nie obsłużył tego pliku
# The book has a file of this format: "The book has a PDF file already."
core-format-already = Książka ma już plik { $format }.
core-no-book-file = Książka „{ $title }” nie ma pliku książki
# The toast after "Count words" on a scanned PDF or a book of pictures only.
core-no-text-to-count = Książka nie ma tekstu do policzenia. Liczba słów i liczba stron pozostają bez zmian.
# A book that another window or another copy of the app removed while this one showed it.
core-book-gone = Tej książki nie ma już w bibliotece. Wybierz inną książkę.
core-page-too-large = Strona jest za duża, aby ją pokazać: { $width } x { $height } px. Przewróć stronę, aby czytać dalej.
# The placeholder of a comic page whose bytes are no picture that the reader shows.
core-page-damaged = Strona jest uszkodzona albo nie jest obrazem. Przewróć stronę, aby czytać dalej.
# The placeholder of a comic page in SVG whose drawing takes too much work or memory.
core-page-too-complex = Strona jest zbyt złożona, aby ją pokazać. Przewróć stronę, aby czytać dalej.
# The placeholder of a comic page in SVG that names a picture or another file outside the
# page: the reader does not read files that a page names.
core-page-names-files = Strona używa plików spoza komiksu, więc nie jest pokazywana. Przewróć stronę, aby czytać dalej.
core-book-needs-title = Książka musi mieć tytuł.
core-cover-not-image = Okładka nie jest obrazem JPEG, PNG ani GIF. Wybierz inny obraz.
core-file-has-no-cover = Plik książki nie ma okładki.
core-bookmark-too-long = Tekst zakładki jest za długi. Użyj krótszego tekstu.

### Find better covers and Fetch missing details.

core-covers-select-books = Zaznacz książki, dla których chcesz znaleźć okładki.
core-covers-wait = Poczekaj, aż okładki zostaną znalezione.
core-no-metadata-source = Brak źródła metadanych.
core-details-wait = Poczekaj, aż szczegóły zostaną znalezione.

### The access of the app to a folder.

core-no-access = macOS nie przyznał aplikacji { -brand-name } dostępu do folderu { $folder }. Wybierz ten folder ponownie.
# The command-line program in the App Sandbox: the folder of a file of a command is not a folder
# that the user allowed (SettingsLibrariesCommandLineFolders.dc.html). $folder is the path of the folder.
core-command-line-no-access = { -brand-name } nie ma dostępu do folderu { $folder }. Zezwól na dostęp do tego folderu w sekcji Ustawienia › Biblioteki › Wiersz poleceń, a potem spróbuj ponownie.

### The devices and the sync with a Kobo or a Kindle.

# The file .readwyn/device-id on the e-reader holds no ID that this version reads: a newer
# version wrote it, or it is damaged. The app does not write over it, so no sync or send writes
# to the e-reader.
core-device-id-unreadable = { -brand-name } nie może odczytać identyfikatora tego czytnika w pliku .readwyn/device-id. Mogła go zapisać nowsza wersja aplikacji { -brand-name } albo plik jest uszkodzony. { -brand-name } zachowuje plik i nie zapisuje niczego na czytniku. Zaktualizuj aplikację { -brand-name } albo usuń plik, aby czytnik stał się nowym urządzeniem.
# The state of a book on the device in the preview of a sync, for example "Unread → Reading".
core-sync-state-unread = Nieprzeczytane
core-sync-state-reading = W trakcie
core-sync-state-finished = Ukończone
# A time of reading in the preview of a sync: "45 min", "2 h", "2 h 5 min".
core-sync-minutes = { $minutes } min
core-sync-hours = { $hours } godz.
core-sync-hours-minutes = { $hours } godz. { $minutes } min
# A time read with its seconds, when two times of a change are in the same minute:
# "35 h 26 min 40 s".
core-sync-time-and-seconds = { $time } { $seconds } s
# Progress with its last-read date, when two values of a change have the same percent:
# "100% · read 9 Oct 2026".
core-sync-progress-read-on = { $progress } · czytano: { $date }
# The name of a Kobo that the app does not know: "Kobo (product 387)".
core-sync-kobo-product = Kobo (produkt { $product })
# Why the sync leaves out a highlight: the highlight has no position in the copy of the book
# on the device. "place" is the position of the highlight, not the reading position.
core-sync-no-place = Nie ma położenia w kopii na urządzeniu ({ $reason }).
core-sync-progress-stays = Postęp zostaje w aplikacji { -brand-name }. { $reason }
core-sync-no-epub = książka nie ma pliku EPUB w bibliotece
core-sync-no-highlights-kindle = zakreślenia nie trafiają na czytnik Kindle
# A note of the sync: "Middlemarch: highlights cannot go to the device: …".
core-sync-highlights-cannot-go = { $title }: zakreślenia nie mogą trafić na urządzenie: { $reason }
core-sync-out-of-date = Ten podgląd jest nieaktualny. Otwórz synchronizację ponownie.
core-sync-other-device = Teraz jest podłączone inne urządzenie. Otwórz synchronizację ponownie.
# $files names the first book files that the Kobo has not added yet, and $count counts them
# all (kobo-still-adding-files).
core-sync-kobo-adding-files = { $count ->
    [one] Czytnik Kobo nadal dodaje książkę { $files }. Wysuń go, poczekaj, aż skończy, i podłącz go ponownie.
    [few] Czytnik Kobo nadal dodaje { $count } książki ({ $files }). Wysuń go, poczekaj, aż skończy, i podłącz go ponownie.
    [many] Czytnik Kobo nadal dodaje { $count } książek ({ $files }). Wysuń go, poczekaj, aż skończy, i podłącz go ponownie.
   *[other] Czytnik Kobo nadal dodaje { $count } książki ({ $files }). Wysuń go, poczekaj, aż skończy, i podłącz go ponownie.
}
# Why the sync leaves out a book of the library: the book is not on the device. "It" is the
# book, and the row of the preview shows its title.
core-sync-send-first = Nie ma jej na urządzeniu. Najpierw wyślij ją z karty książki.
core-sync-not-in-library = Brak w tej bibliotece.
# A note of the review of a sync: the file of My Words on the device does not read.
core-sync-words-left-out = Nie można odczytać słów z listy „Moje słowa” na urządzeniu, więc ta synchronizacja je pomija. Pozostałe dane są synchronizowane normalnie.
# A note of the review of a sync: a table of the device database does not read (a view, a
# table that computes its values or lacks columns).
core-sync-highlights-left-out = Nie można odczytać zakreśleń na urządzeniu, więc ta synchronizacja je pomija. Pozostałe dane są synchronizowane normalnie.
core-sync-ratings-left-out = Nie można odczytać ocen na urządzeniu, więc ta synchronizacja je pomija. Pozostałe dane są synchronizowane normalnie.
core-sync-collections-left-out = Nie można odczytać kolekcji na urządzeniu, więc ta synchronizacja je pomija. Pozostałe dane są synchronizowane normalnie.
# A note of the review of a sync to the device: a table of the device database reads, but
# a write into it is not safe (it runs code of the database, or it lacks columns).
core-sync-highlights-not-written = Nie można bezpiecznie zmienić zakreśleń na urządzeniu, więc ta synchronizacja pomija ich zmiany. Pozostałe dane są synchronizowane normalnie.
core-sync-ratings-not-written = Nie można bezpiecznie zmienić ocen na urządzeniu, więc ta synchronizacja pomija ich zmiany. Pozostałe dane są synchronizowane normalnie.
core-sync-reading-not-written = Nie można bezpiecznie zmienić postępu czytania na urządzeniu, więc ta synchronizacja pomija jego zmiany. Pozostałe dane są synchronizowane normalnie.
core-sync-collections-not-written = Nie można bezpiecznie zmienić kolekcji na urządzeniu, więc ta synchronizacja pomija ich zmiany. Pozostałe dane są synchronizowane normalnie.
core-sync-words-not-written = Nie można bezpiecznie zmienić słów z listy „Moje słowa” na urządzeniu, więc ta synchronizacja pomija ich zmiany. Pozostałe dane są synchronizowane normalnie.
# A note of the review of a sync: a highlight of the device is over the length that a sync takes.
core-sync-highlight-too-long = Zakreślenie lub notatka na urządzeniu przekracza długość, którą obsługuje synchronizacja, więc ta synchronizacja je pomija. Pozostałe dane są synchronizowane normalnie.
core-device-not-ejected = Nie udało się wysunąć urządzenia. Poczekaj chwilę, a potem spróbuj ponownie.
core-device-in-use = Nie udało się wysunąć urządzenia: używa go inny program. Zamknij ten program, a potem spróbuj ponownie.
# An eject of the system did not end in time, and the app stopped it.
core-device-eject-timed-out = Nie udało się wysunąć urządzenia na czas. Spróbuj ponownie.
core-device-unknown = Żadna biblioteka nie zna tego urządzenia.
# The name of a device that has no name.
core-device-name = Czytnik
core-device-book-not-there = Tej książki nie ma na urządzeniu. Zsynchronizuj ponownie, aby zobaczyć książki na urządzeniu.
core-device-not-connected = Urządzenie nie jest podłączone. Podłącz je, a potem spróbuj ponownie.
core-device-still-writing = { -brand-name } nadal zapisuje dane na urządzeniu. Spróbuj ponownie po zakończeniu synchronizacji.
# The restore of a backup of an e-reader (`readwyn-cli device restore`).
core-backup-not-found = Nie ma kopii zapasowej o tej nazwie. Wybierz inną kopię zapasową.
core-backup-other-kind = Ta kopia zapasowa pochodzi z innego rodzaju czytnika. Wybierz kopię zapasową tego czytnika.
core-backup-other-device = Ta kopia zapasowa pochodzi z innego czytnika. Wybierz kopię zapasową tego czytnika.
core-kindle-converter-failed = konwersja tej książki nie powiodła się
core-kindle-no-comics = czytnik Kindle nie odczytuje komiksów
core-book-no-epub = książka nie ma pliku EPUB
core-kindle-link-out = folder książki na urządzeniu jest dowiązaniem prowadzącym poza urządzenie
# The reasons of a send to an Android Tolino that skips a book.
core-tolino-no-comics = czytnik Tolino nie odczytuje komiksów
core-tolino-no-file = czytnik Tolino odczytuje pliki EPUB, PDF i TXT, a książka nie ma pliku EPUB ani PDF
# Notes of the review of a sync from an Android Tolino.
core-sync-tolino-no-place = { $count ->
    [one] Zaznaczony tekst 1 zakreślenia nie występuje w książce dokładnie raz, więc zakreślenie trafia do biblioteki bez miejsca w książce.
    [few] Zaznaczony tekst { $count } zakreśleń nie występuje w książce dokładnie raz, więc te zakreślenia trafiają do biblioteki bez miejsca w książce.
    [many] Zaznaczony tekst { $count } zakreśleń nie występuje w książce dokładnie raz, więc te zakreślenia trafiają do biblioteki bez miejsca w książce.
   *[other] Zaznaczony tekst { $count } zakreślenia nie występuje w książce dokładnie raz, więc te zakreślenia trafiają do biblioteki bez miejsca w książce.
}
core-sync-tolino-unknown-entries = { $count ->
    [one] 1 wpis w pliku notes.txt ma format, którego { -brand-name } nie zna, więc ta synchronizacja go pomija.
    [few] { $count } wpisy w pliku notes.txt mają format, którego { -brand-name } nie zna, więc ta synchronizacja je pomija.
    [many] { $count } wpisów w pliku notes.txt ma format, którego { -brand-name } nie zna, więc ta synchronizacja je pomija.
   *[other] { $count } wpisu w pliku notes.txt ma format, którego { -brand-name } nie zna, więc ta synchronizacja je pomija.
}

### What an Android Tolino lacks: the reasons of "Not available on this Tolino"
### (SyncAndroidTolino.dc.html).

core-tolino-lacks-model = Pamięć czytnika Tolino nie podaje jego modelu.
core-tolino-lacks-firmware = Ten czytnik Tolino nie zapisuje wersji firmware w swojej pamięci.
core-tolino-lacks-progress = Czytnik Tolino przechowuje postęp w bazie danych wewnątrz urządzenia, do której komputer nie ma dostępu.
core-tolino-lacks-status = Czytnik Tolino przechowuje status czytania wewnątrz urządzenia, gdzie komputer nie ma do niego dostępu.
core-tolino-lacks-rating = Czytnik Tolino nie przechowuje ocen dostępnych dla komputera.
core-tolino-lacks-time = Czytnik Tolino nie przechowuje czasu czytania dostępnego dla komputera.
core-tolino-lacks-colours = Plik notes.txt czytnika Tolino nie zawiera kolorów. Zakreślenia trafiają do biblioteki jako żółte, a kolor ustawiony w aplikacji { -brand-name } zostaje.
core-tolino-lacks-deletions = Plik notes.txt tylko rośnie: zakreślenie usunięte na czytniku Tolino zostaje w pliku, więc zostaje też w aplikacji { -brand-name }.
core-tolino-lacks-highlights-to-device = Czytnik Tolino przechowuje zakreślenia wewnątrz urządzenia. Komputer może odczytać tylko ich kopię w pliku notes.txt.
core-tolino-lacks-words = Czytnik Tolino nie przechowuje listy zapisanych słów dostępnej dla komputera.
core-tolino-lacks-collections = Czytnik Tolino przechowuje kolekcje wewnątrz urządzenia. Gdy wysyłasz książkę z półki, trafia ona do folderu tej półki, a czytnik Tolino tworzy z tego folderu kolekcję.
core-tolino-lacks-collections-old = Czytnik Tolino przechowuje kolekcje wewnątrz urządzenia, a to firmware nie tworzy kolekcji z folderu. Wysłana książka trafia do folderu Books.
core-tolino-lacks-collections-unknown = Czytnik Tolino przechowuje kolekcje wewnątrz urządzenia. Ten czytnik Tolino nie podaje wersji firmware, więc wysłana książka trafia do folderu Books, gdzie znajdzie ją każde firmware.

### My Words on a device.

core-word-not-in-library = Jego książki, „{ $title }”, nie ma w tej bibliotece.
core-word-book-not-on-device = Jego książki nie ma na urządzeniu.
core-word-other-library = Jego książka jest w innej bibliotece.
core-word-title-not-on-device = Jego książki, „{ $title }”, nie ma na urządzeniu.
core-word-no-book = Jego książki nie ma w aplikacji { -brand-name }.

### Clean up: the findings of the checks. The panel of a check shows them (the boards
### Health*.dc.html of design/quire/).

# The missing details of a book: "No cover, ISBN".
core-health-missing = Brak: { $fields }
core-health-small-cover = Okładka ma wysokość { $height } px
core-health-isbn = { $why ->
    [digit] ISBN { $isbn } ma błędną cyfrę kontrolną
   *[length] ISBN { $isbn } ma nieprawidłową długość
}
core-health-series-in-title = „{ $part }” w tytule
core-health-title-case = { $case ->
    [upper] Tytuł wielkimi literami
   *[lower] Tytuł małymi literami
}
core-health-author-case = { $case ->
    [upper] Autor wielkimi literami: { $author }
   *[lower] Autor małymi literami: { $author }
}
# The first problem of a broken EPUB and the count of the others.
core-health-more-problems = { $more ->
    [one] { $first } I jeszcze 1 problem.
    [few] { $first } I jeszcze { $more } problemy.
    [many] { $first } I jeszcze { $more } problemów.
   *[other] { $first } I jeszcze { $more } problemu.
}
core-health-drm = Plik EPUB zawiera zaszyfrowany plik, który nie jest czcionką
# The toast after "Fetch missing details…" of the selection bar if no selected book misses a
# field that "Fields that count" of Missing details names: nothing starts.
core-selection-nothing-missing = Zaznaczone książki mają wszystkie szczegóły, które sprawdzają „Porządki”.
core-health-series-gap-one = { $series }: brak tomu { $number }
core-health-series-gap = { $series }: brak tomów { $first }–{ $last }
# Another book has the same number in the series: "Book 3 of The Expanse, as “Caliban’s War”"
# means that “Caliban’s War” is book 3 too.
core-health-series-same = Tom { $number } serii { $series }, tak jak „{ $title }”
core-health-series-order = Tom { $number } ukazał się w roku { $year }, przed tomem { $before } ({ $before_year })
core-health-spelling = „{ $name }”, także w pisowni „{ $main }”
core-health-epub-not-open = Nie można otworzyć pliku EPUB: plik jest uszkodzony.
# A file of the library folder that is a link, a pipe, or a device under the name of a
# book file, for example from a folder that another device synced.
core-blob-not-a-file = Plik książki jest dowiązaniem, potokiem lub urządzeniem, a nie plikiem. { -brand-name } go nie odczytuje. Dodaj książkę ponownie z jej pliku.
# The reason of a pair of duplicates.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Wydanie { $id } w Open Library
core-health-same-text = Tekst książek jest taki sam
# The reason of a pair of duplicate comics: the same series, the same issue number, and the
# same volume (the fields Series, Number, and Volume of ComicInfo).
core-health-same-volume = Ta sama seria, ten sam numer i tom
core-health-same-work = Dzieło { $id } w Open Library
core-health-same-title = Ten sam tytuł i autor
core-health-same-file = Ten sam plik
# The series of a book in the preview of a fix: "The Expanse, book 3".
core-health-series-book = { $series }, tom { $number }
core-health-changed-since-preview = Książka „{ $title }” zmieniła się od czasu podglądu. Otwórz sprawdzenie ponownie.
core-health-title-needed = książka musi mieć tytuł

### The libraries and the jobs.

# The name of the first library of the app.
core-first-library = Moja biblioteka
core-library-exists = Biblioteka o nazwie „{ $name }” już istnieje.
# A library whose library.json has a higher format than this version knows: a newer
# version of the app made it. The library does not open.
core-library-newer = Tę bibliotekę utworzyła nowsza wersja aplikacji { -brand-name }. Zaktualizuj aplikację { -brand-name }, aby ją otworzyć.
# A file of the app that does not parse: a newer version wrote it, or it is damaged. The app
# does not write over the file. $what says what the file holds (`app_file` of
# crates/ryn-host/src/config.rs): the message names no path of the app folder.
core-file-unreadable = { -brand-name } nie może odczytać { $what ->
    [server] ustawień serwera { -brand-name }
    [access] listy folderów, z których może korzystać readwyn-cli
    [tasks] listy zadań, które { -brand-name } kontynuuje
    [connection] pliku połączenia z drugim urządzeniem
   *[other] pliku swoich ustawień
}. Te dane mogła zapisać nowsza wersja aplikacji { -brand-name } albo są uszkodzone. { -brand-name } zachowuje je bez zmian.
# The error of "Reset" of a file that the app can read again (another process changed it, or
# it is not there): the reset changes nothing. $what is the key of core-file-unreadable.
core-reset-file-reads = { -brand-name } może już odczytać { $what ->
    [server] ustawienia serwera { -brand-name }
    [access] listę folderów, z których może korzystać readwyn-cli
    [tasks] listę zadań, które { -brand-name } kontynuuje
    [connection] plik połączenia z drugim urządzeniem
   *[other] ten plik
}, więc niczego nie resetuje.
# The error of "Delete library" for the only library of the server. Settings › Libraries
# dims "Delete…" for it, so the user sees the error only after a change on another device.
core-library-last = Nie można usunąć jedynej biblioteki. Najpierw utwórz inną bibliotekę.
# The error of "Delete library" when a folder of the deleted library could not be
# deleted: $folder is its path. The reason of the system goes to the log.
core-library-folder-stays = Biblioteka została usunięta, ale jej folder pozostał: { $folder }. Usuń ten folder samodzielnie.
core-jobs-busy = W bibliotece trwa import, zwalnianie miejsca lub wyszukiwanie okładek albo szczegółów. Poczekaj, aż się zakończy.
# The reason of a step of the background that stopped on a fault of the app (library-job-failed).
core-job-stopped-unexpectedly = { -brand-name } napotkał nieoczekiwany problem. Rozpocznij od nowa.
# A warning of an import: "book 12: the original stays without a converted EPUB 3: …".
# $book is the id number of the book in the library, not its place in the import.
core-job-no-converted-epub = książka { $book }: oryginał zostaje bez przekonwertowanego pliku EPUB 3: { $reason }
# The last warning of a job with more warnings than the report shows.
core-job-more-warnings = { $count ->
    [one] Nie pokazano 1 kolejnego ostrzeżenia
    [few] Nie pokazano { $count } kolejnych ostrzeżeń
    [many] Nie pokazano { $count } kolejnych ostrzeżeń
   *[other] Nie pokazano { $count } kolejnego ostrzeżenia
}
core-calibre-choose-folder = Wybierz folder biblioteki calibre.
core-calibre-not-a-library = Folder { $folder } nie jest biblioteką calibre: nie ma pliku metadata.db. Wybierz folder swojej biblioteki calibre.
# The name of a new library of an import from calibre: the name field of the import sheet
# starts with it, and the import gives it if the folder has no name.
core-calibre-library-name = Biblioteka calibre
core-import-stopped = Import zatrzymał się przed końcem. Uruchom go ponownie.
# A call that a process refused before it ran, because it gives the libraries to another
# process.
core-call-not-run = Biblioteki zostały przeniesione do innego procesu, zanim wywołanie się wykonało. Spróbuj ponownie za chwilę.
# A call that reaches the libraries while the switch "Readwyn server" moves them between
# the app and the background server.
core-libraries-moving = Biblioteki są przenoszone do serwera { -brand-name } lub z niego. Spróbuj ponownie za chwilę.
# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-image-not-image = { $what ->
    [spine] Grzbiet nie jest obrazem JPEG, PNG ani GIF. Wybierz inny obraz.
   *[cover] Okładka nie jest obrazem JPEG, PNG ani GIF. Wybierz inny obraz.
}
core-image-too-large = { $what ->
    [spine] Obraz grzbietu jest większy niż { $size } MB. Wybierz mniejszy obraz.
   *[cover] Obraz okładki jest większy niż { $size } MB. Wybierz mniejszy obraz.
}
core-no-device = Nie podłączono żadnego urządzenia.
core-no-source-cover = Żadne źródło nie ma okładki tej książki.
core-source-no-cover = Źródło { $source } nie ma okładki tej książki.
# A fetch of the metadata sources that failed (Fetch details, Fetch a cover, Fetch missing
# details, Find better covers): one sentence for each source, by its name.
# The source answered that it gets too many requests (HTTP 429).
core-source-busy = Źródło { $source } jest zajęte. Spróbuj ponownie za kilka minut.
# The request did not reach the source.
core-source-unreachable = { -brand-name } nie może połączyć się ze źródłem { $source }. Sprawdź połączenie z internetem.
# The source answered with an error of its own.
core-source-failed = Źródło { $source } nie może teraz odpowiedzieć. Spróbuj ponownie później.
# The source answered with a text that is not what it gives.
core-source-unreadable = Źródło { $source } zwróciło odpowiedź, której { -brand-name } nie może odczytać. Spróbuj ponownie później.
# The source gave a cover that is not an image, or a placeholder.
core-source-cover-unreadable = Okładka ze źródła { $source } nie jest obrazem, którego { -brand-name } może użyć. Wybierz okładkę z innego źródła.
# No source had the book, and this source answered that it does not know it.
core-source-not-found = Źródło { $source } nie zna tej książki. Sprawdź tytuł i autora albo spróbuj innego źródła.
core-connect-account-first = Najpierw połącz konto { $service }.
# The request did not reach the service.
core-service-unreachable = { -brand-name } nie może połączyć się z usługą { $service }. Sprawdź połączenie z internetem.
# The service answered that it gets too many requests (HTTP 429).
core-service-busy = Usługa { $service } jest zajęta. Spróbuj ponownie za kilka minut.
# The service answered with an error of its own.
core-service-failed = Usługa { $service } nie może teraz odpowiedzieć. Spróbuj ponownie później.
# The service answered with a text that is not what it gives.
core-service-unreadable = Usługa { $service } zwróciła odpowiedź, której { -brand-name } nie może odczytać. Spróbuj ponownie później.
core-service-another-book = Inna książka w tej bibliotece synchronizuje się już z tą książką w usłudze { $service }.
# A reading service refused the access (an answer 401 or 403). The message takes no text of
# the answer: `$service` is the name that the app gives the service, for example "Goodreads".
core-service-access-refused = Usługa { $service } odmówiła dostępu. Połącz ponownie swoje konto { $service }.
# The service needs a developer key, and the app has none: Connect asks for one
# (`SettingsLibrariesServiceKey.dc.html`).
core-service-needs-key = Najpierw dodaj klucz deweloperski usługi { $service } w sekcji Ustawienia › Usługi czytania.
# The sheet "Goodreads developer key": the key or the secret is empty.
core-service-key-blank = Wpisz klucz i sekret.
# The sheet "Goodreads developer key": a key or a secret longer than the app takes.
core-service-key-too-long = Ten klucz lub sekret jest zbyt długi dla usługi { $service }. Sprawdź oba, a potem zapisz ponownie.
# The sheet "Goodreads developer key": the service refused the key (an answer 401 or 403)
# (`SettingsServiceKeyRefused.dc.html`).
core-service-key-refused = Usługa { $service } nie zaakceptowała tego klucza i sekretu. Sprawdź oba, a potem zapisz ponownie.
# The sheet "Import from Goodreads": the chosen file has no column that a library export of
# Goodreads has (`ImportGoodreadsNotExport.dc.html`). $column is the name of the column.
core-goodreads-export-no-column = Ten plik nie jest eksportem biblioteki Goodreads: nie ma kolumny „{ $column }”. Wybierz plik utworzony przyciskiem Export Library.
# The sheet "Import from Goodreads": the chosen file is not a CSV file (a quote that does not
# close, text after a quote).
core-goodreads-export-not-csv = Ten plik nie jest eksportem biblioteki Goodreads: nie jest plikiem CSV. Wybierz plik utworzony przyciskiem Export Library.
# The sheet "Import from Goodreads": the file is larger than the app reads, or has more books.
# $size is the limit in MB.
core-goodreads-export-too-large = Ten plik jest za duży do importu: { -brand-name } odczytuje najwyżej { $size } MB i 100 000 książek. Niczego nie zaimportowano. Podziel plik, a potem zaimportuj każdą część.
# "Send progress to Goodreads": the book was not on currently-reading on the service at the
# last sync, or has no id there.
core-service-progress-not-reading = Podczas ostatniej synchronizacji ta książka nie była na półce „currently-reading” w usłudze { $service }. Najpierw zsynchronizuj jej status z usługą { $service }.
# A key or a sign-in of a reading service: the secret store of the system did not read or
# save it (a locked Keychain of macOS, no Secret Service on Linux).
core-secret-store-failed = { $system ->
    [mac] { -brand-name } nie może użyć pęku kluczy tego Maca. Odblokuj pęk kluczy, a potem spróbuj ponownie.
   *[other] { -brand-name } nie może użyć magazynu haseł tego komputera. Odblokuj go, a potem spróbuj ponownie.
}
# The name of this device in the switcher of the libraries.
core-this-mac = { $system ->
    [mac] Ten Mac
   *[other] Ten komputer
}

### A file that the app opens from the desktop, the reader, and the narration.

core-open-unreadable = { -brand-name } nie może otworzyć pliku „{ $name }”. Plik jest uszkodzony lub nie jest książką. Otwórz inną kopię tej książki.
core-open-gone = Pliku „{ $name }” już tam nie ma. Znajdź ten plik, a potem otwórz go ponownie.
core-open-no-access = { -brand-name } nie ma dostępu do pliku „{ $name }”. Wybierz ten plik ponownie, aby przyznać aplikacji { -brand-name } dostęp.
core-open-cannot-read = { -brand-name } nie może odczytać pliku „{ $name }”. Skopiuj ten plik ponownie, a potem otwórz kopię.
core-open-folder = „{ $name }” to folder, a nie plik książki. Wybierz plik książki.
core-open-not-a-book = „{ $name }” nie jest plikiem książki. Wybierz plik książki.
core-open-too-large = Plik „{ $name }” jest za duży, aby go otworzyć: limit wynosi { $size } GB.
core-reader-no-epub = Książka „{ $title }” nie ma pliku EPUB
core-narration-no-part = Tej części narracji nie ma w książce. Zacznij słuchać od innego miejsca.
# The narration of the book (EPUB media overlays) does not read.
core-narration-audio = Dźwięk tej książki jest uszkodzony, więc nie można go odtworzyć.

### Merge and split of books.

core-omnibus-comic = „{ $title }” to komiks. Komiksów nie można scalać ani dzielić.
core-omnibus-no-epub = Książka „{ $title }” nie ma pliku EPUB.
core-omnibus-two-books = Do scalenia potrzebne są co najmniej dwie książki.
core-omnibus-check-entry = Zaznacz pozycję, aby rozpocząć nową książkę.

### The fonts of the reader.

core-font-unreadable = Aplikacji { -brand-name } nie udało się odczytać tego pliku. Wybierz plik czcionki ponownie.
core-font-damaged = Ten plik czcionki jest uszkodzony. Wybierz inny plik czcionki.
core-font-exists = { -brand-name } ma już czcionkę o nazwie „{ $family }”.
core-font-too-many = { -brand-name } nie może przechowywać więcej czcionek. Najpierw usuń jakąś czcionkę.
core-font-not-kept = Aplikacji { -brand-name } nie udało się przechować czcionki. Spróbuj ponownie.
core-font-not-removed = Aplikacji { -brand-name } nie udało się usunąć czcionki. Spróbuj ponownie.

### Smart shelves.

core-smart-shelf-exists = Półka o tej nazwie już istnieje.
core-smart-needs-name = Inteligentna półka musi mieć nazwę.
core-smart-name-too-long = Nazwa półki jest za długa. Użyj krótszej nazwy.
core-smart-rules-too-long = Te reguły są za długie. Usuń niektóre reguły.
core-smart-needs-rule = Inteligentna półka musi mieć co najmniej jedną regułę, a każda reguła musi być kompletna.
core-smart-gone = Ta inteligentna półka już nie istnieje. Utwórz nową inteligentną półkę.
core-smart-too-many = Ta biblioteka ma za dużo inteligentnych półek. Najpierw usuń jakąś inteligentną półkę.
core-smart-name-taken = Inteligentna półka o tej nazwie już istnieje.

### Spines, My Words, the notebook, and the sync with reading services.

# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-spine-none = Plik książki nie ma obrazu grzbietu.
core-spine-not-image = Grzbiet nie jest obrazem JPEG, PNG, GIF, TIFF, WebP ani BMP. Wybierz inny obraz.
core-word-none = Nie ma słowa do zapisania.
core-notebook-search-too-long = Tekst wyszukiwania jest za długi: maksymalna liczba znaków to { $max }.
# An error of the sync of a book with a reading service: "book 12: …". $book is the id
# number of the book in the library.
# A book that a sync with a reading service left out, in the summary of the sync. $reason is
# the message of the error of the service, for example core-service-failed.
core-service-book-error = { $title }: { $reason }

### The accents of the voices of Listen.

core-accent-american = amerykański
core-accent-brazilian = brazylijski
core-accent-british = brytyjski
core-accent-british-scottish = brytyjski · szkocki
core-accent-chinese = chiński
core-accent-czech = czeski
core-accent-dutch = niderlandzki
core-accent-finnish = fiński
core-accent-flemish = flamandzki
core-accent-french = francuski
core-accent-german = niemiecki
core-accent-italian = włoski
core-accent-polish = polski
core-accent-russian = rosyjski
core-accent-spanish = hiszpański

# Settings › Libraries › Command line. "Install…" did not
# make the link /usr/local/bin/readwyn-cli: macOS refused it, or the program ran into an error.
core-command-line-install-failed = Aplikacji { -brand-name } nie udało się zainstalować readwyn-cli. Spróbuj ponownie albo skopiuj polecenie i uruchom je w Terminalu.
# "Install…" of a copy of the app that is not an app bundle, for example a build for developers.
core-command-line-not-in-app = readwyn-cli jest częścią pakietu { -brand-name }.app. Zainstaluj to narzędzie z aplikacji.
# "Install…" in the Mac App Store build: the App Sandbox does not let the app ask for the password.
core-command-line-sandboxed = { -brand-name } nie może samodzielnie zainstalować readwyn-cli. Skopiuj polecenie i uruchom je w Terminalu.
