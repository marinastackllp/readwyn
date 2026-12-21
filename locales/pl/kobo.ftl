## The messages of a Kobo: crates/ryn-kobo. The sheet of a sync shows them, or the note of
## a highlight that stays in Readwyn: "Middlemarch: highlights cannot go to the device: …".

# The Kobo has book files that it has not added to its database yet. $files names the first
# files (device paths, "Books/Dune.epub, Books/Emma.kepub.epub"), and ends with "…" if there
# are more. $count is the number of all such files.
kobo-still-adding-files = { $count ->
    [one] czytnik Kobo nadal dodaje książkę { $files }; wysuń go, poczekaj, aż skończy, i podłącz go ponownie
    [few] czytnik Kobo nadal dodaje { $count } książki ({ $files }); wysuń go, poczekaj, aż skończy, i podłącz go ponownie
    [many] czytnik Kobo nadal dodaje { $count } książek ({ $files }); wysuń go, poczekaj, aż skończy, i podłącz go ponownie
   *[other] czytnik Kobo nadal dodaje { $count } książki ({ $files }); wysuń go, poczekaj, aż skończy, i podłącz go ponownie
}
kobo-still-adding-highlights-files = { $count ->
    [one] czytnik Kobo nadal dodaje książkę { $files }; zakreślenia zostaną zapisane przy następnej synchronizacji
    [few] czytnik Kobo nadal dodaje { $count } książki ({ $files }); zakreślenia zostaną zapisane przy następnej synchronizacji
    [many] czytnik Kobo nadal dodaje { $count } książek ({ $files }); zakreślenia zostaną zapisane przy następnej synchronizacji
   *[other] czytnik Kobo nadal dodaje { $count } książki ({ $files }); zakreślenia zostaną zapisane przy następnej synchronizacji
}
kobo-card-not-mounted = karta pamięci nie jest zamontowana
kobo-book-not-on-device = pliku książki nie ma na urządzeniu
kobo-not-opened = czytnik Kobo jeszcze nie otworzył tej książki, więc jej rozdziałów nie ma w jego bazie danych
# A file of the device that Readwyn refuses: "/Volumes/KOBOeReader/.kobo is not a folder; …".
kobo-not-a-folder-open = { $path } nie jest folderem; { -brand-name } nie otwiera tej bazy danych urządzenia
kobo-not-a-file-open = { $path } nie jest plikiem; { -brand-name } nie otwiera tej bazy danych urządzenia
kobo-not-a-file-write = { $path } nie jest plikiem; { -brand-name } nie zapisuje na tym urządzeniu
kobo-too-large-write = { $path } ma ponad { $size } MB; { -brand-name } nie zapisuje na tym urządzeniu
# The device database does not read: it is damaged, it is not SQLite, or a read ran past
# its time limit.
kobo-database-unreadable = { -brand-name } nie może odczytać bazy danych urządzenia
# The table of the books of the device database is a view, computes its values, or lacks
# columns.
kobo-database-unusable = baza danych urządzenia nie ma tabeli książek, którą { -brand-name } może odczytać; { -brand-name } jej nie otwiera
kobo-linked-file-open = { $path } ma inną nazwę na urządzeniu; { -brand-name } nie otwiera tej bazy danych urządzenia
# The check of the pages of the device database fails before a write.
kobo-damaged-write = baza danych urządzenia jest uszkodzona; { -brand-name } nie zapisuje na tym urządzeniu
# The restore of a Kobo backup (`readwyn-cli device restore`) whose database is damaged or
# is not the database of a Kobo.
kobo-damaged-backup = baza danych tej kopii zapasowej jest uszkodzona; { -brand-name } nie wgrywa jej na czytnik Kobo
# The check of the layout of the device database before a write (docs/devices/kobo.md, "Supported
# database versions"). The error of the write and the list "Not available on this Kobo" of
# the Sync screen show them. $version is the number of DbVersion; $table a table name.
kobo-layout-no-version = Baza danych tego czytnika Kobo nie ma numeru wersji, więc { -brand-name } niczego w niej nie zapisuje.
kobo-layout-too-old = Firmware tego czytnika Kobo jest starsze niż 3.19 (wersja bazy danych { $version }), więc { -brand-name } niczego nie zapisuje w jego bazie danych. Zaktualizuj czytnik Kobo.
kobo-layout-too-new = { -brand-name } nie zna bazy danych tego czytnika Kobo (wersja bazy danych { $version }), więc niczego w niej nie zapisuje. Zaktualizuj aplikację { -brand-name }.
kobo-layout-table = { -brand-name } nie zna tabeli { $table } w bazie danych tego czytnika Kobo (wersja bazy danych { $version }), więc niczego w niej nie zapisuje. Zaktualizuj aplikację { -brand-name }.
# The parts that an older Kobo firmware lacks, in the list "Not available on this Kobo".
kobo-lacks-time = Ten czytnik Kobo nie przechowuje czasu czytania: jego baza danych pochodzi z firmware w wersji 3.19, które nie miało tej kolumny.
kobo-lacks-colours = To firmware czytnika Kobo nie przechowuje koloru zakreśleń. Zakreślenia trafiają do aplikacji jako żółte, a kolor ustawiony w aplikacji { -brand-name } zostaje.
kobo-lacks-words = Czytnik Kobo z firmware w wersji starszej niż 4.3 nie ma listy „Moje słowa”.
kobo-lacks-collections = Baza danych tego czytnika Kobo nie ma kolekcji.
# A library shelf whose name the Kobo keeps for a collection of its own.
kobo-system-collection = Czytnik Kobo zastrzega kolekcję „{ $name }” dla siebie, więc { -brand-name } jej nie zapisuje.
