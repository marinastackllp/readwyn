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
library3d-genre-path = { $family } › { $genre }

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
library3d-sign-reading-room = Czytelnia
library3d-directory = Tablica informacyjna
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
library3d-room = Pokój { $number }
library3d-rooms = Pokoje { $span }
library3d-floor-reading-room = Czytelnia { $span }
library3d-floor-reading-rooms = Czytelnie { $span }
library3d-floor-rooms-reading-room = { $rooms } · czytelnia { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · czytelnie { $span }
library3d-directory-reading-room = Czytelnia
library3d-directory-reading-rooms = Czytelnie

library3d-tier-nook = Kącik do czytania
library3d-tier-home = Domowa biblioteka
library3d-tier-gallery = Biblioteka z galerią
library3d-tier-hall = Wielka sala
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

library3d-enter = Wejdź do biblioteki 3D
library3d-enter-tip = Wejdź do biblioteki 3D: spaceruj między swoimi półkami · { $shortcut }
library3d-empty-tip = Dodaj książki, aby wypełnić bibliotekę
library3d-enter-description = Otwiera bibliotekę 3D: spaceruj wśród swoich książek na półkach regałów.
library3d-books = { $count ->
    [one] 1 książka
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}
library3d-opening = Otwieranie Twojej biblioteki…
library3d-failed-title = Nie udało się otworzyć biblioteki 3D
library3d-failed-renderer = Grafika tego komputera nie mogła jej narysować. Wszystkie Twoje książki są w bibliotece.
library3d-failed-load = Nie udało się wczytać książek tej biblioteki. Wszystkie Twoje książki są w bibliotece.
library3d-screen = Biblioteka 3D
library3d-back = Wróć do biblioteki
library3d-back-label = Biblioteka
library3d-entered = Biblioteka 3D, { $tier }, { $books }. Klawisze strzałek prowadzą od książki do książki i między półkami regału. Klawisz L mówi, gdzie jesteś. Klawisz Esc prowadzi z powrotem do biblioteki.
library3d-entered-card = Biblioteka 3D, { $tier }, { $books }. Nad biblioteką jest karta: klawisz Return lub Esc ją zamyka. Potem klawisze strzałek prowadzą od książki do książki i między półkami regału, a klawisz Esc prowadzi z powrotem do biblioteki.
library3d-entered-question = Biblioteka 3D, { $tier }, { $books }. Nad biblioteką jest pytanie. { $question } Klawisz Tab prowadzi do odpowiedzi. Klawisz Esc oznacza { $answer }.
library3d-card-closed = Karta jest zamknięta. Klawisz Esc prowadzi z powrotem do biblioteki.
library3d-card-closed-next = Karta jest zamknięta. Widać kolejną kartę: klawisz Esc ją zamyka.
library3d-card-closed-book = Karta jest zamknięta. Klawisz Esc odkłada książkę.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

library3d-search = Szukaj
library3d-show-controls = Pokaż sterowanie
library3d-got-it = Rozumiem
library3d-controls-title = Chodź po swojej bibliotece
library3d-controls-walk = aby chodzić
library3d-controls-look = Poruszaj myszą, aby się rozglądać
library3d-controls-take = Kliknij książkę, aby ją wyjąć
library3d-controls-search = aby szukać
library3d-controls-note = Klawisze strzałek prowadzą od książki do książki i między półkami regału, klawisze Page Up i Page Down – z pokoju do pokoju, a klawisz L mówi, gdzie jesteś. Z klawiszem Shift chodzisz szybciej, spacją skaczesz, klawiszem C kucasz, klawiszem V stajesz na palcach, a klawisz Esc uwalnia wskaźnik.
library3d-controls-again-before = Klawisz
library3d-controls-again-after = ponownie pokazuje tę kartę
library3d-settings-moving = Klawisze W A S D służą do chodzenia, z klawiszem Shift chodzisz szybciej, a spacją skaczesz. Klawisze strzałek prowadzą od książki do książki i między półkami regału, a klawisze Page Up i Page Down – z pokoju do pokoju. Klawiszem C kucasz przy niskich półkach regału, a klawiszem V stajesz na palcach przy wysokich, dopóki nie ruszysz dalej.

library3d-search-placeholder = Znajdź tytuł, autora lub serię
library3d-search-hint = { $system ->
    [mac] Tytuły, autorzy i serie · ↑ ↓, aby się poruszać · Return, aby przejść do książki · Esc, aby zamknąć
   *[other] Tytuły, autorzy i serie · ↑ ↓, aby się poruszać · Enter, aby przejść do książki · Esc, aby zamknąć
}
library3d-put-back-hint = Esc lub klawisz poruszania się
library3d-details = Szczegóły
library3d-put-back = Odłóż
library3d-panel-name = { $title }, { $authors }
library3d-row-series = Seria
library3d-row-year = Rok
library3d-row-pages = Strony
library3d-row-status = Status

library3d-walk-book = książka
library3d-walk-shelf = półka regału
library3d-walk-take-out = wyjmij
library3d-walk-where = gdzie jestem
library3d-walk-library = biblioteka
library3d-place-run = Rząd regałów { $number }
library3d-place-room = Pokój { $number }
library3d-place-upper-bay = górny segment { $letter }
library3d-place-bay = segment { $letter }
library3d-place-shelf = półka regału { $number }
library3d-place-book = książka { $number } z { $of }
library3d-by = , { $authors }
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, { $authors }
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
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: Czytelnia

library3d-tier-automatic = Automatycznie · { $tier }
library3d-tier-line = { $books } · „Automatycznie” wybiera { $tier ->
    [nook] kącik do czytania
    [home] domową bibliotekę
    [gallery] bibliotekę z galerią
   *[hall] wielką salę
}
library3d-materials-ask = Pobrać drewno, tynk i meble Twojej biblioteki? Do tego czasu biblioteka pokazuje gładkie powierzchnie.
library3d-materials-downloading = Pobieranie materiałów · { $bytes }
library3d-materials-downloading-left = Pobieranie materiałów · { $bytes } · { $left }
library3d-materials-not-now = Nie teraz
library3d-materials-download = Pobierz
library3d-materials-retry = Spróbuj ponownie
library3d-materials-stop = Zatrzymaj
