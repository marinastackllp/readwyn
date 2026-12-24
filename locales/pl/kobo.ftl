kobo-still-adding-files = { $count ->
    [one] czytnik { $maker } nadal dodaje książkę { $files }; wysuń go, poczekaj, aż skończy, i podłącz go ponownie
    [few] czytnik { $maker } nadal dodaje { $count } książki ({ $files }); wysuń go, poczekaj, aż skończy, i podłącz go ponownie
    [many] czytnik { $maker } nadal dodaje { $count } książek ({ $files }); wysuń go, poczekaj, aż skończy, i podłącz go ponownie
   *[other] czytnik { $maker } nadal dodaje { $count } książki ({ $files }); wysuń go, poczekaj, aż skończy, i podłącz go ponownie
}
kobo-still-adding-highlights-files = { $count ->
    [one] czytnik { $maker } nadal dodaje książkę { $files }; zakreślenia zostaną zapisane przy następnej synchronizacji
    [few] czytnik { $maker } nadal dodaje { $count } książki ({ $files }); zakreślenia zostaną zapisane przy następnej synchronizacji
    [many] czytnik { $maker } nadal dodaje { $count } książek ({ $files }); zakreślenia zostaną zapisane przy następnej synchronizacji
   *[other] czytnik { $maker } nadal dodaje { $count } książki ({ $files }); zakreślenia zostaną zapisane przy następnej synchronizacji
}
kobo-card-not-mounted = karta pamięci nie jest zamontowana
kobo-book-not-on-device = pliku książki nie ma na urządzeniu
kobo-not-opened = czytnik { $maker } jeszcze nie otworzył tej książki, więc jej rozdziałów nie ma w jego bazie danych
kobo-not-a-folder-open = { $path } nie jest folderem; { -brand-name } nie otwiera tej bazy danych urządzenia
kobo-not-a-file-open = { $path } nie jest plikiem; { -brand-name } nie otwiera tej bazy danych urządzenia
kobo-not-a-file-write = { $path } nie jest plikiem; { -brand-name } nie zapisuje na tym urządzeniu
kobo-too-large-write = { $path } ma ponad { $size } MB; { -brand-name } nie zapisuje na tym urządzeniu
kobo-database-unreadable = { -brand-name } nie może odczytać bazy danych urządzenia
kobo-database-unusable = baza danych urządzenia nie ma tabeli książek, którą { -brand-name } może odczytać; { -brand-name } jej nie otwiera
kobo-linked-file-open = { $path } ma inną nazwę na urządzeniu; { -brand-name } nie otwiera tej bazy danych urządzenia
kobo-damaged-write = baza danych urządzenia jest uszkodzona; { -brand-name } nie zapisuje na tym urządzeniu
kobo-damaged-backup = baza danych tej kopii zapasowej jest uszkodzona; { -brand-name } nie wgrywa jej na czytnik { $maker }
kobo-layout-no-version = Baza danych tego czytnika { $maker } nie ma numeru wersji, więc { -brand-name } niczego w niej nie zapisuje.
kobo-layout-too-old = Firmware tego czytnika { $maker } jest starsze niż 3.19 (wersja bazy danych { $version }), więc { -brand-name } niczego nie zapisuje w jego bazie danych. Zaktualizuj czytnik { $maker }.
kobo-layout-too-new = { -brand-name } nie zna bazy danych tego czytnika { $maker } (wersja bazy danych { $version }), więc niczego w niej nie zapisuje. Zaktualizuj aplikację { -brand-name }.
kobo-layout-table = { -brand-name } nie zna tabeli { $table } w bazie danych tego czytnika { $maker } (wersja bazy danych { $version }), więc niczego w niej nie zapisuje. Zaktualizuj aplikację { -brand-name }.
kobo-lacks-time = Ten czytnik { $maker } nie przechowuje czasu czytania: jego baza danych pochodzi z firmware w wersji 3.19, które nie miało tej kolumny.
kobo-lacks-time-old-firmware = Czytnik Kobo z firmware w wersji starszej niż 4.0 nie przechowuje czasu czytania.
kobo-lacks-colours = To firmware czytnika { $maker } nie przechowuje koloru zakreśleń. Zakreślenia trafiają do aplikacji jako żółte, a kolor ustawiony w aplikacji { -brand-name } zostaje.
kobo-lacks-words = Czytnik Kobo z firmware w wersji starszej niż 4.3 nie ma listy „Moje słowa”.
kobo-lacks-collections = Baza danych tego czytnika { $maker } nie ma kolekcji.
kobo-system-collection = Czytnik { $maker } zastrzega kolekcję „{ $name }” dla siebie, więc { -brand-name } jej nie zapisuje.
