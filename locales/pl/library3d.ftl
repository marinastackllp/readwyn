## The 3D library: crates/ryn-ui/src/library3d/, crates/ryn-view/src/library3d/, the crate
## ryn-library3d, the genres of crates/ryn-api/src/library3d.rs, and the boards
## Library3d*.dc.html and LinuxLibrary3d.dc.html of design/quire/.

### The families and the genres of the shelves (crates/ryn-api/src/library3d.rs).

library3d-family-fiction = Beletrystyka
library3d-family-speculative = Fantastyka
library3d-family-young-readers = Młodzi czytelnicy
library3d-family-poetry-drama-comics = Poezja, dramat i komiksy
library3d-family-nonfiction = Literatura faktu
library3d-family-other = Inne
library3d-genre-literary-fiction = Literatura piękna
library3d-genre-historical-fiction = Powieść historyczna
library3d-genre-mystery-thriller = Kryminał i thriller
library3d-genre-romance = Romans
library3d-genre-myth-legend = Mity i legendy
library3d-genre-science-fiction = Fantastyka naukowa
library3d-genre-fantasy = Fantasy
library3d-genre-horror = Horror
library3d-genre-young-adult = Literatura młodzieżowa
library3d-genre-childrens = Dla dzieci
library3d-genre-poetry = Poezja
library3d-genre-drama = Dramat
library3d-genre-comics = Komiksy i powieści graficzne
library3d-genre-manga = Manga
library3d-genre-biography-memoir = Biografie i wspomnienia
library3d-genre-history = Historia
library3d-genre-science-technology = Nauka i technika
library3d-genre-mind-health = Umysł i zdrowie
library3d-genre-philosophy-religion = Filozofia i religia
library3d-genre-society-politics = Społeczeństwo i polityka
library3d-genre-business-money = Biznes i finanse
library3d-genre-arts-culture = Sztuka i kultura
library3d-genre-travel-places = Podróże i miejsca
library3d-genre-home-food-hobbies = Dom, kuchnia i hobby
library3d-genre-reference-learning = Leksykony i edukacja
library3d-genre-other = Inne
# The family and the genre, as the Details tab shows them: "Speculative › Science fiction".
library3d-genre-path = { $family } › { $genre }

### The signs and the directories of the rooms (crates/ryn-library3d/src/signs.rs and
### layout/hall.rs, the boards Library3dDirectory.dc.html and Library3dWalk.dc.html).

# The short names of the genres on a sign that is too small for the full names.
library3d-short-mystery-thriller = Kryminał
library3d-short-myth-legend = Mity
library3d-short-comics = Komiksy
library3d-short-biography-memoir = Biografie
library3d-short-science-technology = Nauka
library3d-short-philosophy-religion = Filozofia
library3d-short-society-politics = Społeczeństwo
library3d-short-business-money = Biznes
library3d-short-arts-culture = Sztuka
library3d-short-travel-places = Podróże
library3d-short-home-food-hobbies = Dom i hobby
library3d-short-reference-learning = Leksykony
# The sign of a reading room.
library3d-sign-reading-room = Czytelnia
# The title of the directory at the entrance of the grand hall.
library3d-directory = Tablica informacyjna
# The names of the floors.
library3d-floor = { $floor ->
    [0] Parter
    [1] Pierwsze piętro
    [2] Drugie piętro
    [3] Trzecie piętro
    [4] Czwarte piętro
    [5] Piąte piętro
    [6] Szóste piętro
    [7] Siódme piętro
    [8] Ósme piętro
    [9] Dziewiąte piętro
    [10] Dziesiąte piętro
   *[other] Piętro { $floor }
}
# The subtitle of the directory: "60,214 books · two floors". $shown is the count with a
# thousands separator.
library3d-directory-books = { $count ->
    [one] 1 książka
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}
library3d-directory-books-floors = { $books } · { $floors ->
    [2] dwa piętra
    [3] trzy piętra
    [4] cztery piętra
    [5] pięć pięter
    [6] sześć pięter
    [7] siedem pięter
    [8] osiem pięter
    [9] dziewięć pięter
    [10] dziesięć pięter
    [few] { $floors } piętra
    [many] { $floors } pięter
   *[other] { $floors } piętra
}
# The rooms of a floor: "Room 3", "Rooms 1–4".
library3d-room = Pokój { $number }
library3d-rooms = Pokoje { $span }
# The subtitle of the directory of a floor with its reading rooms.
library3d-floor-reading-room = Czytelnia { $span }
library3d-floor-reading-rooms = Czytelnie { $span }
library3d-floor-rooms-reading-room = { $rooms } · czytelnia { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · czytelnie { $span }
# The line of the reading rooms in the directory at the entrance.
library3d-directory-reading-room = Czytelnia
library3d-directory-reading-rooms = Czytelnie

### The sizes of the 3D library (crates/ryn-library3d/src/tier.rs, the board
### Library3dTier.dc.html).

library3d-tier-nook = Kącik do czytania
library3d-tier-home = Domowa biblioteka
library3d-tier-gallery = Biblioteka z galerią
library3d-tier-hall = Wielka sala
# The message after the library changes its size. $from and $to are the ids of the sizes:
# nook, home, gallery, or hall.
library3d-tier-grew = Twoja biblioteka nie mieści się już { $from ->
    [nook] w kąciku do czytania
    [home] w domowej bibliotece
    [gallery] w bibliotece z galerią
   *[hall] w wielkiej sali
}. Witaj { $to ->
    [nook] w Twoim kąciku do czytania
    [home] w Twojej domowej bibliotece
    [gallery] w bibliotece z galerią
   *[hall] w wielkiej sali
}.
library3d-tier-shrank = Twojej bibliotece wystarczy teraz mniejszy rozmiar. Witaj { $to ->
    [nook] w Twoim kąciku do czytania
    [home] w Twojej domowej bibliotece
    [gallery] w bibliotece z galerią
   *[hall] w wielkiej sali
}.

### The window of the 3D library: crates/ryn-view/src/library3d/ and
### crates/ryn-ui/src/library3d/.

# The entry button of the library: its name for a screen reader, and its tooltips.
library3d-enter = Wejdź do biblioteki 3D
# "shortcut" is the keys of this system: "⇧⌘L" on macOS, "Ctrl+Shift+L" on Linux.
library3d-enter-tip = Wejdź do biblioteki 3D: spaceruj między swoimi półkami · { $shortcut }
library3d-empty-tip = Dodaj książki, aby wypełnić bibliotekę
# The description of the entry button for a screen reader.
library3d-enter-description = Otwiera bibliotekę 3D: spaceruj wśród swoich książek na półkach regałów.
# The count of the books of the library. "shown" is the count with a group separator.
library3d-books = { $count ->
    [one] 1 książka
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}
# The text over the first frame.
library3d-opening = Otwieranie Twojej biblioteki…
# The state "failed": the 3D library could not open (Library3dFailed.dc.html). The
# button is library3d-back.
library3d-failed-title = Nie udało się otworzyć biblioteki 3D
# The renderer could not draw the scene.
library3d-failed-renderer = Grafika tego komputera nie mogła jej narysować. Wszystkie Twoje książki są w bibliotece.
# The books of the visit did not load.
library3d-failed-load = Nie udało się wczytać książek tej biblioteki. Wszystkie Twoje książki są w bibliotece.
# The names of the view and of "‹ Library" for a screen reader.
library3d-screen = Biblioteka 3D
library3d-back = Wróć do biblioteki
# The label of "‹ Library".
library3d-back-label = Biblioteka
# What a screen reader says when the 3D library opens. "tier" is a name of
# library3d-tier-*, and "books" is a text of library3d-books.
library3d-entered = Biblioteka 3D, { $tier }, { $books }. Klawisze strzałek prowadzą od książki do książki i między półkami regału. Klawisz L mówi, gdzie jesteś. Klawisz Esc prowadzi z powrotem do biblioteki.
# The same when a card shows over the 3D library as it opens.
library3d-entered-card = Biblioteka 3D, { $tier }, { $books }. Nad biblioteką jest karta: klawisz Return lub Esc ją zamyka. Potem klawisze strzałek prowadzą od książki do książki i między półkami regału, a klawisz Esc prowadzi z powrotem do biblioteki.
# What a screen reader says when a card of the 3D library closes.
library3d-card-closed = Karta jest zamknięta. Klawisz Esc prowadzi z powrotem do biblioteki.
# The names of the keys on the key caps and for a screen reader. The key that takes out a
# book is "Return" on a Mac and has the name of ui-key-enter on Windows and Linux.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

### The top bar and the cards.

# The button of the top bar that opens the search.
library3d-search = Szukaj
library3d-show-controls = Pokaż sterowanie
library3d-got-it = Rozumiem
library3d-controls-title = Chodź po swojej bibliotece
# After the keys W A S D.
library3d-controls-walk = aby chodzić
library3d-controls-look = Poruszaj myszą, aby się rozglądać
library3d-controls-take = Kliknij książkę, aby ją wyjąć
# After the key of the search.
library3d-controls-search = aby szukać
library3d-controls-note = Klawisze strzałek prowadzą od książki do książki i między półkami regału, klawisze Page Up i Page Down – z pokoju do pokoju, a klawisz L mówi, gdzie jesteś. Z klawiszem Shift chodzisz szybciej, spacją skaczesz, klawiszem C kucasz, klawiszem V stajesz na palcach, a klawisz Esc uwalnia wskaźnik.
# The words before and after the key that shows the card again: "Press ? to see this again".
library3d-controls-again-before = Klawisz
library3d-controls-again-after = ponownie pokazuje tę kartę
# The row "Moving" of Settings › 3D library.
library3d-settings-moving = Klawisze W A S D służą do chodzenia, z klawiszem Shift chodzisz szybciej, a spacją skaczesz. Klawisze strzałek prowadzą od książki do książki i między półkami regału, a klawisze Page Up i Page Down – z pokoju do pokoju. Klawiszem C kucasz przy niskich półkach regału, a klawiszem V stajesz na palcach przy wysokich, dopóki nie ruszysz dalej.

### The search and the panel of a book.

library3d-search-placeholder = Znajdź tytuł, autora lub serię
# The foot of the search. The key that goes to the chosen book is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library3d-search-hint = { $system ->
    [mac] Tytuły, autorzy i serie · ↑ ↓, aby się poruszać · Return, aby przejść do książki · Esc, aby zamknąć
   *[other] Tytuły, autorzy i serie · ↑ ↓, aby się poruszać · Enter, aby przejść do książki · Esc, aby zamknąć
}
library3d-put-back-hint = Esc lub klawisz poruszania się
# The button of the panel of a book that opens the book page of that book.
library3d-details = Szczegóły
library3d-put-back = Odłóż
# The name of the panel for a screen reader: "Middlemarch, by George Eliot".
library3d-panel-name = { $title }, { $authors }
# The rows of the panel.
library3d-row-series = Seria
library3d-row-year = Rok
library3d-row-pages = Strony
library3d-row-status = Status

### The caption of the shelf navigation (the board Library3dKeyboard.dc.html).

# What the keys of the caption do.
library3d-walk-book = książka
library3d-walk-shelf = półka regału
library3d-walk-take-out = wyjmij
library3d-walk-where = gdzie jestem
library3d-walk-library = biblioteka
# The parts of a place: "Room 3 · Fiction · bay C · shelf 3 · book 12 of 40".
library3d-place-run = Rząd regałów { $number }
library3d-place-room = Pokój { $number }
library3d-place-upper-bay = górny segment { $letter }
library3d-place-bay = segment { $letter }
library3d-place-shelf = półka regału { $number }
library3d-place-book = książka { $number } z { $of }
# After the title in the caption: ", by Ulrich Kestrel".
library3d-by = , { $authors }
# What a screen reader says for a book: the place with commas, then the title and the
# authors.
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, { $authors }
# The note of an edge that a move met.
library3d-edge-top = Najwyższa półka regału.
library3d-edge-bottom = Najniższa półka regału.
library3d-edge-shelf-end = Koniec półki regału.
library3d-edge-run-end = Koniec rzędu regałów.
library3d-edge-room-end = Koniec pokoju.
library3d-edge-first-run = Pierwszy rząd regałów.
library3d-edge-first-room = Pierwszy pokój.
library3d-edge-last-run = Ostatni rząd regałów.
library3d-edge-last-room = Ostatni pokój.
library3d-edge-one-room = Ta biblioteka ma jeden pokój.
# What a screen reader says at the end of a glide to a place: "Room 3: Science fiction,
# Fantasy". "place" is a text of library3d-place-run or library3d-place-room.
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: Czytelnia

### The size and the materials (Settings › 3D library and the boards
### Library3dDownload*.dc.html).

# The size that Automatic chooses: "Automatic · Home library".
library3d-tier-automatic = Automatycznie · { $tier }
# A chosen size that is larger: "1,204 books · Automatic gives the home library". "tier"
# is the id of the size that Automatic chooses: nook, home, gallery, or hall.
library3d-tier-line = { $books } · „Automatycznie” wybiera { $tier ->
    [nook] kącik do czytania
    [home] domową bibliotekę
    [gallery] bibliotekę z galerią
   *[hall] wielką salę
}
library3d-materials-ask = Pobrać drewno, tynk i meble Twojej biblioteki? Do tego czasu biblioteka pokazuje gładkie powierzchnie.
# The progress: "Downloading the materials · 12 of 40 MB · about 2 min left".
library3d-materials-downloading = Pobieranie materiałów · { $bytes }
library3d-materials-downloading-left = Pobieranie materiałów · { $bytes } · { $left }
library3d-materials-not-now = Nie teraz
library3d-materials-download = Pobierz
library3d-materials-retry = Spróbuj ponownie
library3d-materials-stop = Zatrzymaj
