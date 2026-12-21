## The messages of a Kindle: crates/ryn-kindle. The sheet of a sync, the facts of the
## device in Settings › Devices, and a toast show them (the boards Device*.dc.html and
## Sync*.dc.html of design/quire/).

### Collections of a classic Kindle.

# The title of the notice of a review with collection changes.
kindle-restart-title = Uruchom ponownie czytnik Kindle, aby zobaczyć kolekcje
kindle-restart-steps = Po zastosowaniu zmian wysuń czytnik Kindle i odłącz go. Na czytniku Kindle naciśnij „Home”, a potem „Menu”, wybierz „Settings”, ponownie naciśnij „Menu” i wybierz „Restart”. Przycisk zasilania nie wczytuje kolekcji. { -brand-name } najpierw tworzy kopię zapasową starego pliku kolekcji.
# The toast after a sync that wrote collections.
kindle-restart-toast = Uruchom ponownie czytnik Kindle, aby zobaczyć kolekcje.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collection-form = Kolekcja w pliku czytnika Kindle ma strukturę, której { -brand-name } nie zmienia.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collections-form = Plik kolekcji czytnika Kindle ma strukturę, której { -brand-name } nie zmienia.
kindle-collections-classic-only = Tylko czytnik Kindle z firmware w wersji od 1 do 4 przechowuje kolekcje w pliku.
kindle-collections-unreadable = Nie można odczytać pliku kolekcji czytnika Kindle: nie jest to zwykły plik albo jest za duży. { -brand-name } pozostawia kolekcje bez zmian.
kindle-collections-book-missing = { $path }: pliku książki nie ma na czytniku Kindle
# After the write, the app reads the collections file again, and the file does not show
# the new collections. The app puts the old file back.
kindle-collections-not-back = Ponowny odczyt nie pokazał nowych kolekcji, więc przywrócono stary plik. Zsynchronizuj ponownie.

### What a Kindle lacks: the reason of each part of e-reader support.

kindle-lacks-model = Czytnik Kindle podaje swój model tylko w numerze seryjnym, którego { -brand-name } nie odczytuje.
kindle-lacks-firmware = Ten czytnik Kindle nie zapisuje wersji firmware w swojej pamięci.
kindle-lacks-status = Czytnik Kindle nie przechowuje statusu czytania w plikach, do których { -brand-name } ma dostęp przez USB.
kindle-lacks-rating = Czytnik Kindle nie przechowuje ocen w swojej pamięci.
kindle-lacks-time = Czytnik Kindle nie przechowuje czasu czytania w swojej pamięci.
kindle-lacks-colours = Zakreślenia z czytnika Kindle nie mają koloru, który { -brand-name } może odczytać. Trafiają do aplikacji jako żółte, a kolor ustawiony w aplikacji { -brand-name } zostaje.
kindle-lacks-modern-colours = Czytnik Kindle przechowuje kolor zakreślenia od oprogramowania w wersji 5.18.1. Zakreślenia żółte, różowe, niebieskie i zielone trafiają do aplikacji ze swoim kolorem. Pozostałe zakreślenia trafiają do aplikacji jako żółte, kolor ustawiony w aplikacji { -brand-name } zostaje, a żaden kolor nie trafia na czytnik Kindle.
kindle-lacks-classic-highlights = Nie ma publicznego opisu tego, jak dodać wpis do pliku adnotacji czytnika Kindle z firmware w wersji od 1 do 4, a uszkodzony plik traci własne notatki czytnika Kindle.
kindle-lacks-classic-words = Czytnik Kindle z firmware w wersji od 1 do 4 nie ma funkcji „Vocabulary Builder”.
kindle-lacks-unknown = Ten czytnik Kindle nie otworzył jeszcze żadnej książki, więc { -brand-name } nie może ustalić, które pliki przechowuje.
kindle-lacks-modern-highlights = Nie ma publicznego opisu tego, jak firmware czytnika Kindle w wersji 5 zapisuje miejsca w książkach MOBI, a czytnik Kindle wysyła własne adnotacje do firmy Amazon.
kindle-lacks-modern-words = Nie ma publicznego opisu tego, jak dodać słowo do funkcji „Vocabulary Builder” czytnika Kindle.
kindle-lacks-modern-collections = Czytnik Kindle z firmware w wersji 5 lub nowszej przechowuje kolekcje we własnej bazie danych, której tryb USB nie pokazuje.
kindle-lacks-modern-progress = Nie ma publicznego opisu tego, jak firmware czytnika Kindle w wersji 5 zapisuje ostatnie miejsce w książce MOBI.
# A Kindle that connects over MTP (USB on Kindles of 2024 and later) and hides the folder
# system/ from the computer: firmware 5.16.3 and 5.17.1 and later.
kindle-mtp-lacks-firmware = Ten czytnik Kindle ukrywa folder systemowy przez USB (MTP), a wersja firmware jest w tym folderze.
kindle-mtp-lacks-words = Ten czytnik Kindle ukrywa folder systemowy przez USB (MTP), a dane funkcji „Vocabulary Builder” są w tym folderze.

### The reading position of a book on a classic Kindle.

kindle-book-not-there = Pliku książki nie ma na czytniku Kindle. Wyślij książkę ponownie.
kindle-no-position = Czytnik Kindle nie przechowuje miejsca w książce dla tego formatu.
kindle-not-opened = Czytnik Kindle nie otworzył jeszcze tej książki. Otwórz ją raz na czytniku Kindle.
kindle-file-unreadable = Nie można odczytać pliku tej książki na czytniku Kindle. { -brand-name } pozostawia go bez zmian.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-file-form = Plik czytnika Kindle dla tej książki ma strukturę, której { -brand-name } nie zmienia.
kindle-position-unreadable = { $path }: nie można odczytać pliku czytnika Kindle dla tej książki
# After the write, the app reads the file again, and the file does not show the new
# position. The app puts the old file back.
kindle-position-not-back = { $path }: ponowny odczyt pliku nie pokazuje nowego miejsca w książce; przywrócono stary plik
