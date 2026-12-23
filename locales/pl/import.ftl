## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = Dodaj
# The status while the app adds the books.
import-adding-books = Dodawanie książek
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = Dodawanie książki { $current } z { $total }
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = Konwertowanie książki { $current } z { $total } do formatu EPUB 3
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = Przesyłanie książki { $current } z { $total }
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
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
# A comic archive without a page image.
import-no-pages = Pominięto plik „{ $name }”: nie zawiera obrazów stron.
# The reason is a sentence of the importer.
import-failed = Nie udało się dodać pliku { $name }: { $reason }
import-more-failed = Inne nieudane pliki: { $count }.
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = bez nazwy

### The overlay of a drop.

import-drop-accepted = { -brand-name } dodaje pliki EPUB, MOBI, AZW3, PDF i OEB oraz komiksy CBZ, CB7 i CBT, a pliki MOBI, AZW3, PDF i OEB konwertuje na EPUB 3.
import-drop-unsaved = Najpierw zapisz lub anuluj zmiany
import-drop-no-library = Otwórz bibliotekę, aby dodać książki
import-drop-no-library-note = Najpierw utwórz bibliotekę lub zaimportuj ją z calibre.
import-drop-cant-add = { -brand-name } nie może dodać tych plików
import-drop-cant-add-books = { $system ->
    [mac] Ten Mac nie może dodawać książek
   *[other] Ten komputer nie może dodawać książek
}
# The name is the name of the other device.
import-drop-needs-admin = Dodawanie książek wymaga poziomu „Administrator” na urządzeniu { $name }.
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = Upuść, aby dodać { $count ->
    [one] 1 książkę
    [few] { $count } książki
    [many] { $count } książek
   *[other] { $count } książki
} do biblioteki „{ $library }”
# Before import-drop-accepted.
import-drop-skipped = { $count ->
    [one] 1 plik zostanie pominięty.
    [few] { $count } pliki zostaną pominięte.
    [many] { $count } plików zostanie pominiętych.
   *[other] { $count } pliku zostanie pominięte.
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
    [one] { -brand-name } odczytuje szczegóły książki.
    [few] { -brand-name } odczytuje szczegóły książek.
    [many] { -brand-name } odczytuje szczegóły książek.
   *[other] { -brand-name } odczytuje szczegóły książek.
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
    [one] { -brand-name } odczytuje szczegóły książki i konwertuje { $formats } na EPUB 3.
    [few] { -brand-name } odczytuje szczegóły książek i konwertuje { $formats } na EPUB 3.
    [many] { -brand-name } odczytuje szczegóły książek i konwertuje { $formats } na EPUB 3.
   *[other] { -brand-name } odczytuje szczegóły książek i konwertuje { $formats } na EPUB 3.
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest } i { $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = Pominięty
import-drop-folder = Folder
import-drop-file = Plik
# The files after the first rows of the list: "and 7 more".
import-drop-more = i jeszcze { $count }

### Import from calibre.

import-title = Importuj z calibre
import-subtitle = { -brand-name } jednorazowo kopiuje Twoją bibliotekę calibre. W aplikacji calibre nic się nie zmienia.
# The labels of the fields.
import-field-source = Biblioteka calibre
import-field-into = Importuj do
import-field-keeps = Co zostanie przeniesione
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = Co zostanie przeniesione: { $items }
import-keeps-and = { $all }, { $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }. { $time } { $using }
# What comes over from calibre.
import-keep-details = Tytuły, autorzy, serie i tagi
import-keep-files = Pliki książek i okładki
import-keep-ids = ID książek i identyfikatory
import-keep-ratings = Oceny i recenzje
import-keep-kobo = Dane czytania z czytnika Kobo
import-keep-goodreads = Półki i daty z serwisu Goodreads
import-keep-converted = Pliki MOBI, AZW3 i PDF skonwertowane na EPUB 3
import-choose = Wybierz…
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = Wybierz inną bibliotekę calibre…
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = Obecna biblioteka calibre: { $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $line } w folderze { $folder }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }. Nowa biblioteka nazywa się teraz { $name }.
# The button of the folder dialog.
import-choose-prompt = Wybierz
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = Odczytywanie biblioteki…
import-new-library = Nowa biblioteka
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = Importuj do nowej biblioteki
import-name-placeholder = Nazwa biblioteki
# A library without books, in the list of the libraries.
import-empty = Pusta
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }, pusta
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }, { $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = { $index } z { $count }
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = Identyfikatory
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = Książki
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = Wyszukiwanie książek, które ma biblioteka „{ $library }”…
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] Biblioteka „{ $library }” ma każdą książkę z tej biblioteki calibre.
    [one] 1 książka nie należy jeszcze do biblioteki „{ $library }”.
    [few] { $new } książki nie należą jeszcze do biblioteki „{ $library }”.
    [many] { $new } książek nie należy jeszcze do biblioteki „{ $library }”.
   *[other] { $new } książki nie należy jeszcze do biblioteki „{ $library }”.
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = Zaznacz książkę na końcu listy, aby zaimportować kolejną kopię.
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = Już w bibliotece „{ $library }” · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = Czas importu będzie widoczny po wybraniu biblioteki.
import-keep-using = W trakcie importu możesz dalej korzystać z aplikacji { -brand-name }. Książki pojawiają się na bieżąco.
import-cancel = Anuluj
# The status while the app starts the import.
import-starting = Rozpoczynanie importu
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = Okno pokazuje teraz bibliotekę, do której trafiają książki.
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = Wybierz folder biblioteki calibre.
import-sandbox-note = { $system ->
    [mac] { -brand-name } może otworzyć tylko wybrany przez Ciebie folder. Finder otworzy się w lokalizacji: { $default }.
   *[other] { -brand-name } może otworzyć tylko wybrany przez Ciebie folder. Okno wyboru folderu otworzy się w lokalizacji: { $default }.
}
import-sandbox-button = Wybierz bibliotekę calibre…

### Import from an e-reader: crates/ryn-view/src/import/device.rs, and the boards
### ImportDevice*.dc.html and WelcomeDevice.dc.html. "device" is the name of the e-reader:
### "Kobo Clara 2E".

# The title of the sheet, and the way on the welcome page.
import-device-title = Importuj z { $device }
# The item of the menu of "Add books".
import-device-menu = Importuj z { $device }…
# The line under import-device-title on the welcome page.
import-device-welcome-line = Kopiuje książki do tej biblioteki. Na czytniku nic się nie zmienia.
import-device-subtitle = { -brand-name } kopiuje książki. Na czytniku nic się nie zmienia.
# The label of the list.
import-device-books = Książki
# While the app reads the list of the books from the e-reader.
import-device-reading = Odczytywanie czytnika…
# Under the label "Books": the count of the books that the library does not have.
import-device-new = { $count ->
    [one] 1 książka z czytnika nie należy do biblioteki „{ $library }”.
    [few] { $count } książki z czytnika nie należą do biblioteki „{ $library }”.
    [many] { $count } książek z czytnika nie należy do biblioteki „{ $library }”.
   *[other] { $count } książki z czytnika nie należy do biblioteki „{ $library }”.
}
# After import-device-new, if the library has some of the books.
import-device-have = { $count ->
    [one] Jeszcze 1 już w niej jest.
    [few] Jeszcze { $count } już w niej są.
    [many] Jeszcze { $count } już w niej jest.
   *[other] Jeszcze { $count } już w niej jest.
}
# The check box that ticks every book, or none.
import-device-all = Wszystkie książki
# At the right of import-device-all: "3 of 4 chosen".
import-device-chosen = Wybrano { $chosen } z { $total }
# The heading over the books that cannot come in, with their count.
import-device-cannot = Tych książek nie można zaimportować · { $count }
# Why a book cannot come in, at the right of its row.
import-device-protected = Ma zabezpieczenie przed kopiowaniem
import-device-cloud = Tylko w chmurze, nie na czytniku
# "format" is the extension of the file: "TXT".
import-device-format = { -brand-name } nie odczytuje plików { $format }
import-device-gone = Jej pliku nie ma już na czytniku
import-device-damaged = Jej plik jest uszkodzony
# How far the user read a book on the e-reader, after its size: "1.1 MB · 62% read".
import-device-read = przeczytano { $percent }
import-device-finished = przeczytana
import-device-not-opened = nieotwarta
# A row for a screen reader, after its title: "by Jane Austen. 1.1 MB, 62% read". "facts"
# also holds a reason: "by Andy Weir. Has copy protection".
import-device-row-spoken = { $author }. { $facts }
# The notice under the list, and under it, when the sheet offers books.
import-device-sync = Postęp, zakreślenia i notatki przenosi synchronizacja.
import-device-sync-offer = Gdy książki już tu będą, { -brand-name } ją zaproponuje.
# The sheet when the library has every book of the e-reader.
import-device-none = Każda książka z { $device } już należy do biblioteki „{ $library }”.
# The sheet when the e-reader has no book.
import-device-no-books = Na urządzeniu { $device } nie ma książek.
import-device-cancel = Anuluj
import-device-done = Gotowe
# The title of the import in the sidebar while it runs.
import-device-running = Importowanie z { $device }
# The notice in the library while the import runs, under its bar.
import-device-note = Nie odłączaj urządzenia { $device }. Podczas importu możesz czytać.
# The notice after the import. "books" is a count: "10 books".
import-device-imported = Zaimportowano z { $device } do biblioteki „{ $library }”: { $books }.
import-device-imported-none = Z { $device } nie przybyły żadne nowe książki.
import-device-left-out = { $count ->
    [one] Nie zaimportowano 1 książki.
    [few] Nie zaimportowano { $count } książek.
    [many] Nie zaimportowano { $count } książek.
   *[other] Nie zaimportowano { $count } książki.
}
# A book that did not come in, and why, under import-device-left-out.
import-device-why-protected = { $title }: ma zabezpieczenie przed kopiowaniem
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
# The buttons of the notice.
import-device-show = Pokaż nowe książki
import-device-bring = Przenieś postęp i zakreślenia…
# The notice after a fault. The message of the fault follows import-device-stopped, for
# example "The disk is full. Make space on the disk, then try again."
import-device-unplugged = Import się zatrzymał: czytnik został odłączony.
import-device-stopped = Import się zatrzymał.
import-device-connect-again = Do biblioteki „{ $library }” zaimportowano { $done } (wszystkich: { $books }). Podłącz czytnik i zaimportuj ponownie, aby przenieść resztę.
import-device-again = Do biblioteki „{ $library }” zaimportowano { $done } (wszystkich: { $books }). Zaimportuj ponownie, aby przenieść resztę.

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = Importuj z Goodreads
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = Twoje półki, oceny, recenzje i daty lektury z eksportu Goodreads.
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = W serwisie goodreads.com otwórz { $books }, a potem { $export }.
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = Kliknij { $button }. Gdy eksport będzie gotowy, pobierz go.
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = Wybierz ten plik tutaj. Nazywa się { $file }.
# The notice under the steps: the import adds no book.
import-goodreads-notice = Zmieniają się tylko książki, które biblioteka „{ $library }” już ma.
import-goodreads-notice-note = Najpierw zobaczysz każdą zmianę. Recenzje są importowane w całości, także długie.
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = Wybierz plik…
import-goodreads-prompt = Wybierz
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = Aplikacji { -brand-name } nie udało się odczytać tego pliku. Wybierz plik, który daje przycisk Export Library.
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = Ten plik jest za duży do importu: { -brand-name } odczytuje najwyżej { $size } MB. Niczego nie zaimportowano. Podziel plik, a potem zaimportuj każdą część.
# The chosen file is not text.
import-goodreads-not-text = Ten plik nie jest eksportem biblioteki Goodreads: nie jest plikiem tekstowym. Wybierz plik utworzony przyciskiem Export Library.
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = Odczytywanie eksportu…
import-goodreads-reading-note = { -brand-name } szuka każdej książki z eksportu w bibliotece „{ $library }”.
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · zaznacz zmiany do importu. Nic się nie zmieni, dopóki nie zaimportujesz.
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = znaleziono po identyfikatorze Goodreads
import-goodreads-found-by-isbn = znaleziono po ISBN
import-goodreads-found-by-title = znaleziono po tytule i autorze
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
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
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = Te zmiany są importowane razem.
# The button of the review.
import-goodreads-import-changes = { $count ->
    [one] Importuj 1 zmianę
    [few] Importuj { $count } zmiany
    [many] Importuj { $count } zmian
   *[other] Importuj { $count } zmiany
}
# The button of the review while the app reads the export.
import-goodreads-import = Importuj
# The button of the review while the import runs.
import-goodreads-importing = Importowanie…
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = Niezaimportowane
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] 1 książka z eksportu
    [few] { $count } książki z eksportu
    [many] { $count } książek z eksportu
   *[other] { $count } książki z eksportu
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = Brak w bibliotece „{ $library }”
import-goodreads-several-books = Pasuje do { $count } książek w bibliotece „{ $library }”
import-goodreads-another-edition = Inne wydanie z eksportu pasuje już do tej książki
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
    [one] 1 inna książka z eksportu jest taka sama w bibliotece „{ $library }”.
    [few] { $count } inne książki z eksportu są takie same w bibliotece „{ $library }”.
    [many] { $count } innych książek z eksportu jest takich samych w bibliotece „{ $library }”.
   *[other] { $count } innej książki z eksportu jest takiej samej w bibliotece „{ $library }”.
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = Nic do zaimportowania
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
    [one] Pozostała książka z eksportu jest taka sama w bibliotece „{ $library }”.
    [few] Każda z pozostałych { $count } książek z eksportu jest taka sama w bibliotece „{ $library }”.
    [many] Każda z pozostałych { $count } książek z eksportu jest taka sama w bibliotece „{ $library }”.
   *[other] Każda z pozostałych { $count } książek z eksportu jest taka sama w bibliotece „{ $library }”.
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
    [one] Książka z eksportu jest taka sama w bibliotece „{ $library }”.
    [few] Każda z { $count } książek z eksportu jest taka sama w bibliotece „{ $library }”.
    [many] Każda z { $count } książek z eksportu jest taka sama w bibliotece „{ $library }”.
   *[other] Każda z { $count } książek z eksportu jest taka sama w bibliotece „{ $library }”.
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = Żadnej książki z eksportu nie ma w bibliotece „{ $library }”.
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = Zaimportowano z Goodreads
import-goodreads-done-changed = { $count ->
    [one] Zmieniono 1 książkę w bibliotece „{ $library }”
    [few] Zmieniono { $count } książki w bibliotece „{ $library }”
    [many] Zmieniono { $count } książek w bibliotece „{ $library }”
   *[other] Zmieniono { $count } książki w bibliotece „{ $library }”
}
import-goodreads-done-nothing = W bibliotece „{ $library }” nic się nie zmieniło.
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· tych nie zaimportowano
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = Nie zaznaczono.
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
    [one] Zaimportowano z Goodreads zmiany 1 książki.
    [few] Zaimportowano z Goodreads zmiany { $count } książek.
    [many] Zaimportowano z Goodreads zmiany { $count } książek.
   *[other] Zaimportowano z Goodreads zmiany { $count } książki.
}
