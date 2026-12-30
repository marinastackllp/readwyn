import-add-prompt = Dodaj
import-adding-books = Dodawanie książek
import-adding-progress = Dodawanie książki { $current } z { $total }
import-converting-progress = Konwertowanie książki { $current } z { $total } do formatu EPUB 3
import-uploading-progress = Przesyłanie książki { $current } z { $total }
import-added = { $count ->
    [0] Nie dodano żadnej książki.
    [one] Dodano 1 książkę.
    [few] Dodano { $count } książki.
    [many] Dodano { $count } książek.
   *[other] Dodano { $count } książki.
}
import-added-to = { $count ->
    [0] Nie dodano żadnej książki.
    [one] Dodano 1 książkę do biblioteki „{ $library }”.
    [few] Dodano { $count } książki do biblioteki „{ $library }”.
    [many] Dodano { $count } książek do biblioteki „{ $library }”.
   *[other] Dodano { $count } książki do biblioteki „{ $library }”.
}
import-files-skipped = { $count ->
    [one] Pominięto 1 plik.
    [few] Pominięto { $count } pliki.
    [many] Pominięto { $count } plików.
   *[other] Pominięto { $count } pliku.
}
import-already = Już w bibliotece: { $count }.
import-no-pages = Pominięto plik „{ $name }”: nie zawiera obrazów stron.
import-failed = Nie udało się dodać pliku { $name }: { $reason }
import-more-failed = Inne nieudane pliki: { $count }.
import-not-reviewed = { $count ->
    [one] 1 plik wygląda jak książka z Twojej biblioteki, więc nie został dodany.
    [few] { $count } pliki wyglądają jak książki z Twojej biblioteki, więc nie zostały dodane.
    [many] { $count } plików wygląda jak książki z Twojej biblioteki, więc nie zostało dodanych.
   *[other] { $count } pliku wygląda jak książki z Twojej biblioteki, więc nie zostało dodane.
}
import-the-library = bez nazwy

import-drop-accepted = { -brand-name } dodaje pliki EPUB, MOBI, AZW3, PDF i OEB oraz komiksy CBZ, CB7 i CBT, a pliki MOBI, AZW3, PDF i OEB konwertuje na EPUB 3.
import-drop-unsaved = Najpierw zapisz lub anuluj zmiany
import-drop-no-library = Otwórz bibliotekę, aby dodać książki
import-drop-no-library-note = Najpierw utwórz bibliotekę lub zaimportuj ją z calibre.
import-drop-cant-add = { -brand-name } nie może dodać tych plików
import-drop-cant-add-books = { $system ->
    [mac] Ten Mac nie może dodawać książek
   *[other] Ten komputer nie może dodawać książek
}
import-drop-needs-admin = Dodawanie książek wymaga poziomu „Administrator” na urządzeniu { $name }.
import-drop-add = Upuść, aby dodać { $count ->
    [one] 1 książkę
    [few] { $count } książki
    [many] { $count } książek
   *[other] { $count } książki
} do biblioteki „{ $library }”
import-drop-skipped = { $count ->
    [one] 1 plik zostanie pominięty.
    [few] { $count } pliki zostaną pominięte.
    [many] { $count } plików zostanie pominiętych.
   *[other] { $count } pliku zostanie pominięte.
}
import-drop-details = { $files ->
    [one] { -brand-name } odczytuje szczegóły książki.
    [few] { -brand-name } odczytuje szczegóły książek.
    [many] { -brand-name } odczytuje szczegóły książek.
   *[other] { -brand-name } odczytuje szczegóły książek.
}
import-drop-details-converts = { $files ->
    [one] { -brand-name } odczytuje szczegóły książki i konwertuje { $formats } na EPUB 3.
    [few] { -brand-name } odczytuje szczegóły książek i konwertuje { $formats } na EPUB 3.
    [many] { -brand-name } odczytuje szczegóły książek i konwertuje { $formats } na EPUB 3.
   *[other] { -brand-name } odczytuje szczegóły książek i konwertuje { $formats } na EPUB 3.
}
import-drop-list-and = { $rest } i { $last }
import-drop-row-skipped = Pominięty
import-drop-folder = Folder
import-drop-file = Plik
import-drop-more = i jeszcze { $count }

import-title = Importuj z calibre
import-subtitle = { -brand-name } jednorazowo kopiuje Twoją bibliotekę calibre. W aplikacji calibre nic się nie zmienia.
import-field-source = Biblioteka calibre
import-field-into = Importuj do
import-field-keeps = Co zostanie przeniesione
import-keeps-spoken = Co zostanie przeniesione: { $items }
import-keeps-and = { $all }, { $item }
import-sheet-spoken = { $keeps }. { $time } { $using }
import-keep-details = Tytuły, autorzy, serie i tagi
import-keep-files = Pliki książek i okładki
import-keep-ids = ID książek i identyfikatory
import-keep-ratings = Oceny i recenzje
import-keep-kobo = Dane czytania z czytnika Kobo
import-keep-goodreads = Półki i daty z serwisu Goodreads
import-keep-converted = Pliki MOBI, AZW3 i PDF skonwertowane na EPUB 3
import-choose = Wybierz…
import-choose-name = Wybierz inną bibliotekę calibre…
import-choose-spoken = Obecna biblioteka calibre: { $folder }
import-scan-spoken = { $line } w folderze { $folder }
import-scan-renamed-spoken = { $found }. Nowa biblioteka nazywa się teraz { $name }.
import-choose-prompt = Wybierz
import-reading = Odczytywanie biblioteki…
import-new-library = Nowa biblioteka
import-into-new-spoken = Importuj do nowej biblioteki
import-name-placeholder = Nazwa biblioteki
import-empty = Pusta
import-into-empty-spoken = { $name }, pusta
import-into-library-spoken = { $name }, { $books }
import-into-place-spoken = { $index } z { $count }
import-keep-identifiers = Identyfikatory
import-field-books = Książki
import-books-comparing = Wyszukiwanie książek, które ma biblioteka „{ $library }”…
import-books-new = { $new ->
    [0] Biblioteka „{ $library }” ma każdą książkę z tej biblioteki calibre.
    [one] 1 książka nie należy jeszcze do biblioteki „{ $library }”.
    [few] { $new } książki nie należą jeszcze do biblioteki „{ $library }”.
    [many] { $new } książek nie należy jeszcze do biblioteki „{ $library }”.
   *[other] { $new } książki nie należy jeszcze do biblioteki „{ $library }”.
}
import-books-have-note = Zaznacz książkę na końcu listy, aby zaimportować kolejną kopię.
import-books-have = Już w bibliotece „{ $library }” · { $count }
import-time-after-choose = Czas importu będzie widoczny po wybraniu biblioteki.
import-keep-using = W trakcie importu możesz dalej korzystać z aplikacji { -brand-name }. Książki pojawiają się na bieżąco.
import-cancel = Anuluj
import-starting = Rozpoczynanie importu
import-window-shows-library = Okno pokazuje teraz bibliotekę, do której trafiają książki.
import-sandbox-choose = Wybierz folder biblioteki calibre.
import-sandbox-note = { $system ->
    [mac] { -brand-name } może otworzyć tylko wybrany przez Ciebie folder. Finder otworzy się w lokalizacji: { $default }.
   *[other] { -brand-name } może otworzyć tylko wybrany przez Ciebie folder. Okno wyboru folderu otworzy się w lokalizacji: { $default }.
}
import-sandbox-button = Wybierz bibliotekę calibre…

import-device-title = Importuj z { $device }
import-device-menu = Importuj z { $device }…
import-device-welcome-line = Kopiuje książki do tej biblioteki. Na czytniku nic się nie zmienia.
import-device-subtitle = { -brand-name } kopiuje książki. Na czytniku nic się nie zmienia.
import-device-books = Książki
import-device-reading = Odczytywanie czytnika…
import-device-new = { $count ->
    [one] 1 książka z czytnika nie należy do biblioteki „{ $library }”.
    [few] { $count } książki z czytnika nie należą do biblioteki „{ $library }”.
    [many] { $count } książek z czytnika nie należy do biblioteki „{ $library }”.
   *[other] { $count } książki z czytnika nie należy do biblioteki „{ $library }”.
}
import-device-have = { $count ->
    [one] Jeszcze 1 już w niej jest.
    [few] Jeszcze { $count } już w niej są.
    [many] Jeszcze { $count } już w niej jest.
   *[other] Jeszcze { $count } już w niej jest.
}
import-device-all = Wszystkie książki
import-device-chosen = Wybrano { $chosen } z { $total }
import-device-cannot = Tych książek nie można zaimportować · { $count }
import-device-protected = Ma zabezpieczenie przed kopiowaniem
import-device-needs-password = Wymaga hasła
import-device-cloud = Tylko w chmurze, nie na czytniku
import-device-format = { -brand-name } nie odczytuje plików { $format }
import-device-gone = Jej pliku nie ma już na czytniku
import-device-damaged = Jej plik jest uszkodzony
import-device-read = przeczytano { $percent }
import-device-finished = przeczytana
import-device-not-opened = nieotwarta
import-device-row-spoken = { $author }. { $facts }
import-device-sync = Postęp, zakreślenia i notatki przenosi synchronizacja.
import-device-sync-offer = Gdy książki już tu będą, { -brand-name } ją zaproponuje.
import-device-none = Każda książka z { $device } już należy do biblioteki „{ $library }”.
import-device-no-books = Na urządzeniu { $device } nie ma książek.
import-device-cancel = Anuluj
import-device-done = Gotowe
import-device-running = Importowanie z { $device }
import-device-note = Nie odłączaj urządzenia { $device }. Podczas importu możesz czytać.
import-device-imported = Zaimportowano z { $device } do biblioteki „{ $library }”: { $books }.
import-device-imported-none = Z { $device } nie przybyły żadne nowe książki.
import-device-left-out = { $count ->
    [one] Nie zaimportowano 1 książki.
    [few] Nie zaimportowano { $count } książek.
    [many] Nie zaimportowano { $count } książek.
   *[other] Nie zaimportowano { $count } książki.
}
import-device-why-protected = { $title }: ma zabezpieczenie przed kopiowaniem
import-device-why-needs-password = { $title }: wymaga hasła
import-device-why-cloud = { $title }: tylko w chmurze, nie na czytniku
import-device-why-format = { $title }: { -brand-name } nie odczytuje plików { $format }
import-device-why-gone = { $title }: jej pliku nie ma już na czytniku
import-device-why-damaged = { $title }: plik jest uszkodzony
import-device-more = { $count ->
    [one] Nie zaimportowano jeszcze 1 książki.
    [few] Nie zaimportowano jeszcze { $count } książek.
    [many] Nie zaimportowano jeszcze { $count } książek.
   *[other] Nie zaimportowano jeszcze { $count } książki.
}
import-device-show = Pokaż nowe książki
import-device-bring = Przenieś postęp i zakreślenia…
import-device-unplugged = Import się zatrzymał: czytnik został odłączony.
import-device-stopped = Import się zatrzymał.
import-device-connect-again = Do biblioteki „{ $library }” zaimportowano { $done } (wszystkich: { $books }). Podłącz czytnik i zaimportuj ponownie, aby przenieść resztę.
import-device-again = Do biblioteki „{ $library }” zaimportowano { $done } (wszystkich: { $books }). Zaimportuj ponownie, aby przenieść resztę.

import-goodreads-title = Importuj z Goodreads
import-goodreads-subtitle = Twoje półki, oceny, recenzje i daty lektury z eksportu Goodreads.
import-goodreads-step-open = W serwisie goodreads.com otwórz { $books }, a potem { $export }.
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = Kliknij { $button }. Gdy eksport będzie gotowy, pobierz go.
import-goodreads-export-library = Export Library
import-goodreads-step-choose = Wybierz ten plik tutaj. Nazywa się { $file }.
import-goodreads-notice = Zmieniają się tylko książki, które biblioteka „{ $library }” już ma.
import-goodreads-notice-note = Najpierw zobaczysz każdą zmianę. Recenzje są importowane w całości, także długie.
import-goodreads-choose = Wybierz plik…
import-goodreads-prompt = Wybierz
import-goodreads-not-read = Aplikacji { -brand-name } nie udało się odczytać tego pliku. Wybierz plik, który daje przycisk Export Library.
import-goodreads-too-large = Ten plik jest za duży do importu: { -brand-name } odczytuje najwyżej { $size } MB. Niczego nie zaimportowano. Podziel plik, a potem zaimportuj każdą część.
import-goodreads-not-text = Ten plik nie jest eksportem biblioteki Goodreads: nie jest plikiem tekstowym. Wybierz plik utworzony przyciskiem Export Library.
import-goodreads-reading = Odczytywanie eksportu…
import-goodreads-reading-note = { -brand-name } szuka każdej książki z eksportu w bibliotece „{ $library }”.
import-goodreads-review-subtitle = { $file } · zaznacz zmiany do importu. Nic się nie zmieni, dopóki nie zaimportujesz.
import-goodreads-found-by-id = znaleziono po identyfikatorze Goodreads
import-goodreads-found-by-isbn = znaleziono po ISBN
import-goodreads-found-by-title = znaleziono po tytule i autorze
import-goodreads-whole-review = Cała recenzja: { $length ->
    [one] 1 znak
    [few] { $length } znaki
    [many] { $length } znaków
   *[other] { $length } znaku
}. Biblioteka „{ $library }” ma { $start ->
    [one] tylko pierwszy znak
    [few] tylko pierwsze { $start } znaki
    [many] tylko pierwsze { $start } znaków
   *[other] tylko pierwsze { $start } znaku
}: synchronizacja z Goodreads nie daje więcej.
import-goodreads-linked = Te zmiany są importowane razem.
import-goodreads-import-changes = { $count ->
    [one] Importuj 1 zmianę
    [few] Importuj { $count } zmiany
    [many] Importuj { $count } zmian
   *[other] Importuj { $count } zmiany
}
import-goodreads-import = Importuj
import-goodreads-importing = Importowanie…
import-goodreads-not-imported = Niezaimportowane
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] 1 książka z eksportu
    [few] { $count } książki z eksportu
    [many] { $count } książek z eksportu
   *[other] { $count } książki z eksportu
}
import-goodreads-not-in-library = Brak w bibliotece „{ $library }”
import-goodreads-several-books = Pasuje do { $count } książek w bibliotece „{ $library }”
import-goodreads-another-edition = Inne wydanie z eksportu pasuje już do tej książki
import-goodreads-same = { $count ->
    [one] 1 inna książka z eksportu jest taka sama w bibliotece „{ $library }”.
    [few] { $count } inne książki z eksportu są takie same w bibliotece „{ $library }”.
    [many] { $count } innych książek z eksportu jest takich samych w bibliotece „{ $library }”.
   *[other] { $count } innej książki z eksportu jest takiej samej w bibliotece „{ $library }”.
}
import-goodreads-nothing = Nic do zaimportowania
import-goodreads-nothing-other-same = { $count ->
    [one] Pozostała książka z eksportu jest taka sama w bibliotece „{ $library }”.
    [few] Każda z pozostałych { $count } książek z eksportu jest taka sama w bibliotece „{ $library }”.
    [many] Każda z pozostałych { $count } książek z eksportu jest taka sama w bibliotece „{ $library }”.
   *[other] Każda z pozostałych { $count } książek z eksportu jest taka sama w bibliotece „{ $library }”.
}
import-goodreads-nothing-all-same = { $count ->
    [one] Książka z eksportu jest taka sama w bibliotece „{ $library }”.
    [few] Każda z { $count } książek z eksportu jest taka sama w bibliotece „{ $library }”.
    [many] Każda z { $count } książek z eksportu jest taka sama w bibliotece „{ $library }”.
   *[other] Każda z { $count } książek z eksportu jest taka sama w bibliotece „{ $library }”.
}
import-goodreads-nothing-none = Żadnej książki z eksportu nie ma w bibliotece „{ $library }”.
import-goodreads-nothing-reasons = Żadnej książki z eksportu nie można zaimportować do biblioteki „{ $library }”. Lista podaje powody.
import-goodreads-done-title = Zaimportowano z Goodreads
import-goodreads-done-changed = { $count ->
    [one] Zmieniono 1 książkę w bibliotece „{ $library }”
    [few] Zmieniono { $count } książki w bibliotece „{ $library }”
    [many] Zmieniono { $count } książek w bibliotece „{ $library }”
   *[other] Zmieniono { $count } książki w bibliotece „{ $library }”
}
import-goodreads-done-nothing = W bibliotece „{ $library }” nic się nie zmieniło.
import-goodreads-done-didnt-come = { " " }· tych nie zaimportowano
import-goodreads-left-unticked = Nie zaznaczono.
import-goodreads-state-imported = { $count ->
    [one] Zaimportowano z Goodreads zmiany 1 książki.
    [few] Zaimportowano z Goodreads zmiany { $count } książek.
    [many] Zaimportowano z Goodreads zmiany { $count } książek.
   *[other] Zaimportowano z Goodreads zmiany { $count } książki.
}
import-device-not-loaded = Nie udało się wczytać książek z urządzenia. { $reason }
import-goodreads-not-complete = Import z Goodreads nie został ukończony. { $reason }
import-library-not-read = Biblioteka calibre nie została odczytana. { $reason }
import-not-compared = Książki nie zostały porównane z biblioteką. { $reason }
import-not-started = Import nie został rozpoczęty. { $reason }
import-not-stopped = Import nie został zatrzymany. { $reason }
