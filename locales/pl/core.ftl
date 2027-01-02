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

core-icon-helper-not-made = Nie udało się przygotować ikony tego koloru akcentu. Spróbuj ponownie.
core-icon-no-program = Brakuje części aplikacji { -brand-name }, więc nie można przygotować ikony tego koloru akcentu. Zainstaluj aplikację { -brand-name } ponownie.
core-icon-stopped = zatrzymano je
core-icon-of-the-app = Kolor akcentu { $accent } nie ma ikony do pobrania: to ikona aplikacji.

core-dictionary-not-found = { $system ->
    [mac] Na tym Macu nie ma słownika „{ $name }”. Wybierz inny słownik.
   *[other] Na tym komputerze nie ma słownika „{ $name }”. Wybierz inny słownik.
}
core-dictionary-no-download = { $system ->
    [mac] Słownik { $name } jest na tym Macu i nie trzeba go pobierać.
   *[other] Słownik { $name } jest na tym komputerze i nie trzeba go pobierać.
}
core-dictionary-not-removed = Słownik { $name } nie został usunięty. Spróbuj ponownie.

core-materials-no-tier = Nie ma rozmiaru „{ $id }”.
core-materials-not-removed = Materiały nie zostały usunięte. Spróbuj ponownie.
core-script-font-not-removed = Czcionka nie została usunięta. Spróbuj ponownie.

core-voice-not-found = Nie ma głosu „{ $voice }”. Wybierz inny głos.
core-voice-language-needed = Wymagany jest język.
core-voice-other-language = Głos { $voice } nie mówi w tym języku.
core-voices-not-removed = Głosy nie zostały usunięte. Spróbuj ponownie.
core-voice-did-not-load = Nie udało się wczytać głosu. Wybierz inny głos.
core-voice-no-sample = Głos { $voice } nie ma jeszcze próbki.
core-voice-none-for-book = Na tym komputerze nie ma głosu w języku książki.
core-audiobook-cannot-start = Nie udało się rozpocząć tworzenia audiobooka. Zakończ inne aplikacje, a potem spróbuj ponownie.
core-audiobook-not-removed = Audiobook nie został usunięty. Spróbuj ponownie.

core-not-a-book-file = to nie jest plik EPUB, MOBI, PDF, OEB ani plik komiksu
core-file-does-not-read = plik jest uszkodzony albo nie zawiera całej książki
core-file-protected = plik ma zabezpieczenie przed kopiowaniem, a aplikacja { -brand-name } go nie otwiera
core-file-needs-password = plik wymaga hasła, a aplikacja { -brand-name } go nie otwiera
core-file-changed-while-added = plik zmienił się podczas dodawania; dodaj go ponownie
core-reader-failed = nie można odczytać pliku: moduł odczytu nie obsłużył tego pliku
core-format-already = Książka ma już plik { $format }.
core-no-book-file = Książka „{ $title }” nie ma pliku książki
core-no-text-to-count = Książka nie ma tekstu do policzenia. Liczba słów i liczba stron pozostają bez zmian.
core-book-gone = Tej książki nie ma już w bibliotece. Wybierz inną książkę.
core-highlight-gone = Tego zakreślenia nie ma już w książce. Wybierz inne zakreślenie.
core-page-too-large = Strona jest za duża, aby ją pokazać: { $width } x { $height } px. Przewróć stronę, aby czytać dalej.
core-page-damaged = Strona jest uszkodzona albo nie jest obrazem. Przewróć stronę, aby czytać dalej.
core-page-too-complex = Strona jest zbyt złożona, aby ją pokazać. Przewróć stronę, aby czytać dalej.
core-page-names-files = Strona używa plików spoza komiksu, więc nie jest pokazywana. Przewróć stronę, aby czytać dalej.
core-book-needs-title = Książka musi mieć tytuł.
core-cover-not-image = Okładka nie jest obrazem JPEG, PNG ani GIF. Wybierz inny obraz.
core-cover-no-font = Aplikacja { -brand-name } nie znalazła czcionki dla tekstu okładki. Wybierz inny obraz.
core-file-has-no-cover = Plik książki nie ma okładki.
core-bookmark-too-long = Tekst zakładki jest za długi. Użyj krótszego tekstu.

core-covers-select-books = Zaznacz książki, dla których chcesz znaleźć okładki.
core-covers-wait = Poczekaj, aż okładki zostaną znalezione.
core-no-metadata-source = Brak źródła metadanych.
core-details-wait = Poczekaj, aż szczegóły zostaną znalezione.

core-no-access = macOS nie przyznał aplikacji { -brand-name } dostępu do folderu { $folder }. Wybierz ten folder ponownie.
core-command-line-no-access = { -brand-name } nie ma dostępu do folderu { $folder }. Zezwól na dostęp do tego folderu w sekcji Ustawienia › Biblioteki › Wiersz poleceń, a potem spróbuj ponownie.

core-device-id-unreadable = { -brand-name } nie może odczytać identyfikatora tego czytnika w pliku .readwyn/device-id. Mogła go zapisać nowsza wersja aplikacji { -brand-name } albo plik jest uszkodzony. { -brand-name } zachowuje plik i nie zapisuje niczego na czytniku. Zaktualizuj aplikację { -brand-name } albo usuń plik, aby czytnik stał się nowym urządzeniem.
core-sync-state-unread = Nieprzeczytane
core-sync-state-reading = W trakcie
core-sync-state-finished = Ukończone
core-sync-minutes = { $minutes } min
core-sync-hours = { $hours } godz.
core-sync-hours-minutes = { $hours } godz. { $minutes } min
core-sync-time-and-seconds = { $time } { $seconds } s
core-sync-progress-read-on = { $progress } · czytano: { $date }
core-sync-kobo-product = Kobo (produkt { $product })
core-sync-no-place = Nie ma położenia w kopii na urządzeniu ({ $reason }).
core-sync-progress-stays = Postęp zostaje w aplikacji { -brand-name }. { $reason }
core-sync-no-epub = książka nie ma pliku EPUB w bibliotece
core-sync-highlight-in-another-copy = zakreślenie jest w innej kopii na urządzeniu
core-sync-no-highlights-kindle = zakreślenia nie trafiają na czytnik Kindle
core-sync-out-of-date = Ten podgląd jest nieaktualny. Otwórz synchronizację ponownie.
core-sync-other-device = Teraz jest podłączone inne urządzenie. Otwórz synchronizację ponownie.
core-sync-kobo-adding-files = { $count ->
    [one] Czytnik { $maker } nadal dodaje książkę { $files }. Wysuń go, poczekaj, aż skończy, i podłącz go ponownie.
    [few] Czytnik { $maker } nadal dodaje { $count } książki ({ $files }). Wysuń go, poczekaj, aż skończy, i podłącz go ponownie.
    [many] Czytnik { $maker } nadal dodaje { $count } książek ({ $files }). Wysuń go, poczekaj, aż skończy, i podłącz go ponownie.
   *[other] Czytnik { $maker } nadal dodaje { $count } książki ({ $files }). Wysuń go, poczekaj, aż skończy, i podłącz go ponownie.
}
core-sync-send-first = Nie ma jej na urządzeniu. Najpierw wyślij ją z karty książki.
core-sync-not-in-library = Brak w tej bibliotece.
core-sync-words-left-out = Nie można odczytać słów z listy „Moje słowa” na urządzeniu, więc ta synchronizacja je pomija. Pozostałe dane są synchronizowane normalnie.
core-sync-highlights-left-out = Nie można odczytać zakreśleń na urządzeniu, więc ta synchronizacja je pomija. Pozostałe dane są synchronizowane normalnie.
core-sync-ratings-left-out = Nie można odczytać ocen na urządzeniu, więc ta synchronizacja je pomija. Pozostałe dane są synchronizowane normalnie.
core-sync-collections-left-out = Nie można odczytać kolekcji na urządzeniu, więc ta synchronizacja je pomija. Pozostałe dane są synchronizowane normalnie.
core-sync-highlights-of-another-book = Niektóre zakreślenia na urządzeniu mogą pochodzić z tej książki lub z innej, więc ta synchronizacja je pomija. Pozostałe dane są synchronizowane normalnie.
core-sync-highlights-not-written = Nie można bezpiecznie zmienić zakreśleń na urządzeniu, więc ta synchronizacja pomija ich zmiany. Pozostałe dane są synchronizowane normalnie.
core-sync-ratings-not-written = Nie można bezpiecznie zmienić ocen na urządzeniu, więc ta synchronizacja pomija ich zmiany. Pozostałe dane są synchronizowane normalnie.
core-sync-reading-not-written = Nie można bezpiecznie zmienić postępu czytania na urządzeniu, więc ta synchronizacja pomija jego zmiany. Pozostałe dane są synchronizowane normalnie.
core-sync-collections-not-written = Nie można bezpiecznie zmienić kolekcji na urządzeniu, więc ta synchronizacja pomija ich zmiany. Pozostałe dane są synchronizowane normalnie.
core-sync-words-not-written = Nie można bezpiecznie zmienić słów z listy „Moje słowa” na urządzeniu, więc ta synchronizacja pomija ich zmiany. Pozostałe dane są synchronizowane normalnie.
core-sync-highlight-too-long = Zakreślenie lub notatka na urządzeniu przekracza długość, którą obsługuje synchronizacja, więc ta synchronizacja je pomija. Pozostałe dane są synchronizowane normalnie.
core-device-not-ejected = Nie udało się wysunąć urządzenia. Poczekaj chwilę, a potem spróbuj ponownie.
core-device-in-use = Nie udało się wysunąć urządzenia: używa go inny program. Zamknij ten program, a potem spróbuj ponownie.
core-device-eject-timed-out = Nie udało się wysunąć urządzenia na czas. Spróbuj ponownie.
core-device-unknown = Żadna biblioteka nie zna tego urządzenia.
core-device-not-renamed = Nie zmieniono nazwy czytnika, ponieważ biblioteka „{ $library }” nie może zapisać zmiany. { $reason }
core-device-not-forgotten = Czytnik nie został zapomniany, ponieważ biblioteka „{ $library }” nie może zapisać zmiany. { $reason }
core-device-name = Czytnik
core-device-book-not-there = Tej książki nie ma na urządzeniu. Zsynchronizuj ponownie, aby zobaczyć książki na urządzeniu.
core-device-not-connected = Urządzenie nie jest podłączone. Podłącz je, a potem spróbuj ponownie.
core-backup-not-found = Nie ma kopii zapasowej o tej nazwie. Wybierz inną kopię zapasową.
core-backup-other-kind = Ta kopia zapasowa pochodzi z innego rodzaju czytnika. Wybierz kopię zapasową tego czytnika.
core-backup-other-device = Ta kopia zapasowa pochodzi z innego czytnika. Wybierz kopię zapasową tego czytnika.
core-kindle-converter-failed = konwersja tej książki nie powiodła się
core-kindle-no-comics = czytnik Kindle nie odczytuje komiksów
core-book-no-epub = książka nie ma pliku EPUB
core-kindle-link-out = folder książki na urządzeniu jest dowiązaniem prowadzącym poza urządzenie
core-tolino-no-comics = czytnik Tolino nie odczytuje komiksów
core-tolino-no-file = czytnik Tolino odczytuje pliki EPUB, PDF i TXT, a książka nie ma pliku EPUB ani PDF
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
core-sync-tolino-no-book = { $count ->
    [one] 1 zakreślenie w pliku notes.txt pochodzi z książki, której { -brand-name } nie znajduje na czytniku Tolino, więc ta synchronizacja je pomija.
    [few] { $count } zakreślenia w pliku notes.txt pochodzą z książek, których { -brand-name } nie znajduje na czytniku Tolino, więc ta synchronizacja je pomija.
    [many] { $count } zakreśleń w pliku notes.txt pochodzi z książek, których { -brand-name } nie znajduje na czytniku Tolino, więc ta synchronizacja je pomija.
   *[other] { $count } zakreślenia w pliku notes.txt pochodzi z książek, których { -brand-name } nie znajduje na czytniku Tolino, więc ta synchronizacja je pomija.
}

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

core-word-not-in-library = Jego książki, „{ $title }”, nie ma w tej bibliotece.
core-word-book-not-on-device = Jego książki nie ma na urządzeniu.
core-word-book-no-readable-file = Na urządzeniu nie ma pliku jego książki, „{ $title }”, który { -brand-name } może odczytać.
core-word-other-library = Jego książka jest w innej bibliotece.
core-word-title-not-on-device = Jego książki, „{ $title }”, nie ma na urządzeniu.
core-word-no-book = Jego książki nie ma w aplikacji { -brand-name }.

core-health-missing = Brak: { $fields }
core-health-small-cover = Okładka ma wysokość { $height } px
core-health-isbn = { $why ->
    [digit] ISBN { $isbn } ma błędną cyfrę kontrolną
    [number] Żadna książka nie ma numeru ISBN { $isbn }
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
core-health-more-problems = { $more ->
    [one] { $first } I jeszcze 1 problem.
    [few] { $first } I jeszcze { $more } problemy.
    [many] { $first } I jeszcze { $more } problemów.
   *[other] { $first } I jeszcze { $more } problemu.
}
core-health-drm = Plik EPUB zawiera zaszyfrowany plik, który nie jest czcionką
core-selection-nothing-missing = Zaznaczone książki mają wszystkie szczegóły, które sprawdzają „Porządki”.
core-health-series-gap-one = { $series }: brak tomu { $number }
core-health-series-gap = { $series }: brak tomów { $first }–{ $last }
core-health-series-same = Tom { $number } serii { $series }, tak jak „{ $title }”
core-health-series-order = Tom { $number } ukazał się w roku { $year }, przed tomem { $before } ({ $before_year })
core-health-spelling = „{ $name }”, także w pisowni „{ $main }”
core-health-epub-not-open = Nie można otworzyć pliku EPUB: plik jest uszkodzony.
core-blob-not-a-file = Plik książki jest dowiązaniem, potokiem lub urządzeniem, a nie plikiem. { -brand-name } go nie odczytuje. Dodaj książkę ponownie z jej pliku.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Wydanie { $id } w Open Library
core-health-same-text = Tekst książek jest taki sam
core-health-same-volume = Ta sama seria, ten sam numer i tom
core-health-same-work = Dzieło { $id } w Open Library
core-health-same-title = Ten sam tytuł i autor
core-health-same-file = Ten sam plik
core-health-merge-progress-changed = Postęp w jednej z kopii zmienił się od czasu podglądu. Otwórz „Scal kopie…” ponownie.
core-health-merge-comic-and-text = Komiksu i książki z tekstem nie można scalić: każde z nich pozostaje osobną książką. Scalaj tylko komiksy albo tylko książki z tekstem.
core-health-series-book = { $series }, tom { $number }
core-health-changed-since-preview = Książka „{ $title }” zmieniła się od czasu podglądu. Otwórz sprawdzenie ponownie.
core-health-title-needed = książka musi mieć tytuł

core-first-library = Moja biblioteka
core-library-exists = Biblioteka o nazwie „{ $name }” już istnieje.
core-library-newer = Tę bibliotekę utworzyła nowsza wersja aplikacji { -brand-name }. Zaktualizuj aplikację { -brand-name }, aby ją otworzyć.
core-library-damaged = Ta biblioteka jest uszkodzona i { -brand-name } nie może jej odczytać. Przywróć jej folder z kopii zapasowej albo otwórz inną bibliotekę.
core-library-unread = { -brand-name } nie może odczytać biblioteki „{ $name }” na swojej liście bibliotek. Ten wpis mogła zapisać nowsza wersja aplikacji { -brand-name } albo lista jest uszkodzona. { -brand-name } zachowuje wpis bez zmian i otwiera pozostałe biblioteki.
core-library-unread-nameless = { -brand-name } nie może odczytać jednej z bibliotek na swojej liście bibliotek. Ten wpis mogła zapisać nowsza wersja aplikacji { -brand-name } albo lista jest uszkodzona. { -brand-name } zachowuje wpis bez zmian i otwiera pozostałe biblioteki.
core-file-unreadable = { -brand-name } nie może odczytać { $what ->
    [server] ustawień serwera { -brand-name }
    [access] listy folderów, z których może korzystać readwyn-cli
    [tasks] listy zadań, które { -brand-name } kontynuuje
    [connection] pliku połączenia z drugim urządzeniem
    [devices] listy sparowanych urządzeń
    [apps] listy aplikacji do czytania
   *[other] pliku swoich ustawień
}. Te dane mogła zapisać nowsza wersja aplikacji { -brand-name } albo są uszkodzone. { -brand-name } zachowuje je bez zmian.
core-reset-file-reads = { -brand-name } może już odczytać { $what ->
    [server] ustawienia serwera { -brand-name }
    [access] listę folderów, z których może korzystać readwyn-cli
    [tasks] listę zadań, które { -brand-name } kontynuuje
    [connection] plik połączenia z drugim urządzeniem
    [devices] listę sparowanych urządzeń
    [apps] listę aplikacji do czytania
   *[other] ten plik
}, więc niczego nie resetuje.
core-library-last = Nie można usunąć jedynej biblioteki. Najpierw utwórz inną bibliotekę.
core-library-folder-stays = Biblioteka została usunięta, ale jej folder pozostał: { $folder }. Usuń ten folder samodzielnie.
core-jobs-busy = W bibliotece trwa import, zwalnianie miejsca lub wyszukiwanie okładek albo szczegółów. Poczekaj, aż się zakończy.
core-job-stopped-unexpectedly = { -brand-name } napotkał nieoczekiwany problem. Rozpocznij od nowa.
core-job-no-converted-epub = książka { $book }: oryginał zostaje bez przekonwertowanego pliku EPUB 3: { $reason }
core-job-more-warnings = { $count ->
    [one] Nie pokazano 1 kolejnego ostrzeżenia
    [few] Nie pokazano { $count } kolejnych ostrzeżeń
    [many] Nie pokazano { $count } kolejnych ostrzeżeń
   *[other] Nie pokazano { $count } kolejnego ostrzeżenia
}
core-calibre-choose-folder = Wybierz folder biblioteki calibre.
core-calibre-not-a-library = Folder { $folder } nie jest biblioteką calibre: nie ma pliku metadata.db. Wybierz folder swojej biblioteki calibre.
core-calibre-not-read = Nie można odczytać folderu { $folder }: plik metadata.db jest uszkodzony lub nie jest bazą danych calibre. Otwórz bibliotekę w calibre, aby ją sprawdzić, albo wybierz inny folder.
core-calibre-too-large = Nie można zaimportować folderu { $folder }: plik metadata.db zawiera więcej danych, niż { -brand-name } może odczytać. Otwórz bibliotekę w calibre, aby ją sprawdzić, albo wybierz inny folder.
core-calibre-library-name = Biblioteka calibre
core-import-stopped = Import zatrzymał się przed końcem. Uruchom go ponownie.
core-call-not-run = Biblioteki były przez chwilę zajęte. Spróbuj ponownie.
core-libraries-moving = Biblioteki są przenoszone do serwera { -brand-name } lub z niego. Spróbuj ponownie za chwilę.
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
core-source-busy = Źródło { $source } jest zajęte. Spróbuj ponownie za kilka minut.
core-source-unreachable = { -brand-name } nie może połączyć się ze źródłem { $source }. Sprawdź połączenie z internetem.
core-source-failed = Źródło { $source } nie może teraz odpowiedzieć. Spróbuj ponownie później.
core-source-unreadable = Źródło { $source } zwróciło odpowiedź, której { -brand-name } nie może odczytać. Spróbuj ponownie później.
core-source-cover-unreadable = Okładka ze źródła { $source } nie jest obrazem, którego { -brand-name } może użyć. Wybierz okładkę z innego źródła.
core-source-not-found = Źródło { $source } nie zna tej książki. Sprawdź tytuł i autora albo spróbuj innego źródła.
core-connect-account-first = Najpierw połącz konto { $service }.
core-service-unreachable = { -brand-name } nie może połączyć się z usługą { $service }. Sprawdź połączenie z internetem.
core-service-busy = Usługa { $service } jest zajęta. Spróbuj ponownie za kilka minut.
core-service-failed = Usługa { $service } nie może teraz odpowiedzieć. Spróbuj ponownie później.
core-service-unreadable = Usługa { $service } zwróciła odpowiedź, której { -brand-name } nie może odczytać. Spróbuj ponownie później.
core-service-another-book = Inna książka w tej bibliotece synchronizuje się już z tą książką w usłudze { $service }.
core-service-access-refused = Usługa { $service } odmówiła dostępu. Połącz ponownie swoje konto { $service }.
core-service-needs-key = Najpierw dodaj klucz deweloperski usługi { $service } w sekcji Ustawienia › Usługi czytania.
core-service-key-blank = Wpisz klucz i sekret.
core-service-key-too-long = Ten klucz lub sekret jest zbyt długi dla usługi { $service }. Sprawdź oba, a potem zapisz ponownie.
core-service-key-refused = Usługa { $service } nie zaakceptowała tego klucza i sekretu. Sprawdź oba, a potem zapisz ponownie.
core-goodreads-export-no-column = Ten plik nie jest eksportem biblioteki Goodreads: nie ma kolumny „{ $column }”. Wybierz plik utworzony przyciskiem Export Library.
core-goodreads-export-not-csv = Ten plik nie jest eksportem biblioteki Goodreads: nie jest plikiem CSV. Wybierz plik utworzony przyciskiem Export Library.
core-goodreads-export-too-large = Ten plik jest za duży do importu: { -brand-name } odczytuje najwyżej { $size } MB i 100 000 książek. Niczego nie zaimportowano. Podziel plik, a potem zaimportuj każdą część.
core-service-progress-not-reading = Podczas ostatniej synchronizacji ta książka nie była na półce „currently-reading” w usłudze { $service }. Najpierw zsynchronizuj jej status z usługą { $service }.
core-secret-store-failed = { $system ->
    [mac] { -brand-name } nie może użyć pęku kluczy tego Maca. Odblokuj pęk kluczy lub zezwól na dostęp, a potem spróbuj ponownie.
   *[other] { -brand-name } nie może użyć magazynu haseł tego komputera. Odblokuj go, a potem spróbuj ponownie.
}
core-secret-refused = macOS nie pozwolił aplikacji { -brand-name } odczytać klucza lub danych logowania w pęku kluczy. Zezwól na dostęp, a potem spróbuj ponownie.
core-secret-not-decrypted = { -brand-name } nie może odszyfrować klucza lub danych logowania zapisanych na tym komputerze. { -brand-name } pozostawia zapisane dane bez zmian.
core-this-mac = { $system ->
    [mac] Ten Mac
   *[other] Ten komputer
}

core-open-unreadable = { -brand-name } nie może otworzyć pliku „{ $name }”. Plik jest uszkodzony lub nie jest książką. Otwórz inną kopię tej książki.
core-open-protected = { -brand-name } nie może otworzyć pliku „{ $name }”. Plik ma zabezpieczenie przed kopiowaniem. Otwórz go w aplikacji, która obsługuje to zabezpieczenie, na przykład w aplikacji sklepu, który go sprzedał.
core-open-needs-password = { -brand-name } nie może otworzyć pliku „{ $name }”. Plik wymaga hasła. Otwórz go w aplikacji, która pyta o hasło, na przykład w przeglądarce plików PDF.
core-open-gone = Pliku „{ $name }” już tam nie ma. Znajdź ten plik, a potem otwórz go ponownie.
core-open-no-access = { -brand-name } nie ma dostępu do pliku „{ $name }”. Wybierz ten plik ponownie, aby przyznać aplikacji { -brand-name } dostęp.
core-open-cannot-read = { -brand-name } nie może odczytać pliku „{ $name }”. Skopiuj ten plik ponownie, a potem otwórz kopię.
core-open-folder = „{ $name }” to folder, a nie plik książki. Wybierz plik książki.
core-open-not-a-book = „{ $name }” nie jest plikiem książki. Wybierz plik książki.
core-open-too-large = Plik „{ $name }” jest za duży, aby go otworzyć: limit wynosi { $size } GB.
core-reader-no-epub = Książka „{ $title }” nie ma pliku EPUB
core-narration-no-part = Tej części narracji nie ma w książce. Zacznij słuchać od innego miejsca.
core-narration-audio = Dźwięk tej książki jest uszkodzony, więc nie można go odtworzyć.

core-omnibus-comic = „{ $title }” to komiks. Komiksów nie można scalać ani dzielić.
core-omnibus-no-epub = Książka „{ $title }” nie ma pliku EPUB.
core-omnibus-two-books = Do scalenia potrzebne są co najmniej dwie książki.
core-omnibus-check-entry = Zaznacz pozycję, aby rozpocząć nową książkę.

core-font-unreadable = Aplikacji { -brand-name } nie udało się odczytać tego pliku. Wybierz plik czcionki ponownie.
core-font-damaged = Ten plik czcionki jest uszkodzony. Wybierz inny plik czcionki.
core-font-exists = { -brand-name } ma już czcionkę o nazwie „{ $family }”.
core-font-too-many = { -brand-name } nie może przechowywać więcej czcionek. Najpierw usuń jakąś czcionkę.
core-font-not-kept = Aplikacji { -brand-name } nie udało się przechować czcionki. Spróbuj ponownie.
core-font-not-removed = Aplikacji { -brand-name } nie udało się usunąć czcionki. Spróbuj ponownie.

core-smart-shelf-exists = Półka o tej nazwie już istnieje.
core-smart-needs-name = Inteligentna półka musi mieć nazwę.
core-smart-name-too-long = Nazwa półki jest za długa. Użyj krótszej nazwy.
core-smart-rules-too-long = Te reguły są za długie. Usuń niektóre reguły.
core-smart-needs-rule = Inteligentna półka musi mieć co najmniej jedną regułę, a każda reguła musi być kompletna.
core-smart-gone = Ta inteligentna półka już nie istnieje. Utwórz nową inteligentną półkę.
core-smart-too-many = Ta biblioteka ma za dużo inteligentnych półek. Najpierw usuń jakąś inteligentną półkę.
core-smart-name-taken = Inteligentna półka o tej nazwie już istnieje.

core-spine-none = Plik książki nie ma obrazu grzbietu.
core-spine-not-image = Grzbiet nie jest obrazem JPEG, PNG, GIF, TIFF, WebP ani BMP. Wybierz inny obraz.
core-word-none = Nie ma słowa do zapisania.
core-notebook-search-too-long = Tekst wyszukiwania jest za długi: maksymalna liczba znaków to { $max }.
core-service-book-error = { $title }: { $reason }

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

core-command-line-install-failed = Aplikacji { -brand-name } nie udało się zainstalować readwyn-cli. Spróbuj ponownie albo skopiuj polecenie i uruchom je w Terminalu.
core-command-line-not-in-app = readwyn-cli jest częścią pakietu { -brand-name }.app. Zainstaluj to narzędzie z aplikacji.
core-command-line-sandboxed = { -brand-name } nie może samodzielnie zainstalować readwyn-cli. Skopiuj polecenie i uruchom je w Terminalu.
