format-pages = { $count ->
    [one] 1 strona
    [few] { $count } strony
    [many] { $count } stron
   *[other] { $count } strony
}
format-pages-estimated = { $count ->
    [one] ~1 strona
    [few] ~{ $count } strony
    [many] ~{ $count } stron
   *[other] ~{ $count } strony
}
format-page-count-estimated = ~{ $pages }

format-language-own-eng = English
format-language-own-tam = தமிழ்
format-language-own-fra = Français
format-language-own-deu = Deutsch
format-language-own-spa = Español
format-language-own-ita = Italiano
format-language-own-por = Português
format-language-own-nld = Nederlands
format-language-own-rus = Русский
format-language-own-jpn = 日本語
format-language-own-zho = 中文
format-language-own-hin = हिन्दी
format-language-own-mal = മലയാളം
format-language-own-tel = తెలుగు
format-language-own-kan = ಕನ್ನಡ
format-language-own-ben = বাংলা
format-language-own-ara = العربية
format-language-own-kor = 한국어
format-language-own-swe = Svenska
format-language-own-pol = Polski
format-language-own-ces = Čeština
format-language-own-fin = Suomi
format-language-own-lat = Latina
format-language-own-ell = Ελληνικά
format-language-own-grc = Αρχαία Ελληνικά

format-time-read = Czas czytania: { $duration }
format-time-left-hours = pozostało ok. { $hours } godz.
format-time-left-minutes = pozostało ok. { $minutes } min
format-duration-hours = { $hours } godz. { $minutes } min
format-duration-minutes = { $minutes } min

format-read = Czytaj
format-continue-reading = Czytaj dalej

format-device = Czytnik

format-today = Dzisiaj
format-yesterday = Wczoraj
format-month-short-1 = sty
format-month-short-2 = lut
format-month-short-3 = mar
format-month-short-4 = kwi
format-month-short-5 = maj
format-month-short-6 = cze
format-month-short-7 = lip
format-month-short-8 = sie
format-month-short-9 = wrz
format-month-short-10 = paź
format-month-short-11 = lis
format-month-short-12 = gru

format-no-status = Bez statusu

format-books = { $count ->
    [one] 1 książka
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}
format-no-books = Brak książek
format-no-books-yet = Nie ma jeszcze książek

format-just-now = przed chwilą
format-minutes-ago = { $minutes } min temu
format-hours-ago = { $hours } godz. temu
format-days-ago = { $days ->
    [one] 1 dzień temu
    [few] { $days } dni temu
    [many] { $days } dni temu
   *[other] { $days } dnia temu
}

format-macs-connected = { $count ->
    [0] { $system ->
        [mac] Brak połączonych komputerów Mac
       *[other] Brak połączonych komputerów
    }
    [one] { $system ->
        [mac] 1 połączony komputer Mac
       *[other] 1 połączony komputer
    }
    [few] { $system ->
        [mac] { $count } połączone komputery Mac
       *[other] { $count } połączone komputery
    }
    [many] { $system ->
        [mac] { $count } połączonych komputerów Mac
       *[other] { $count } połączonych komputerów
    }
   *[other] { $system ->
        [mac] { $count } połączonego komputera Mac
       *[other] { $count } połączonego komputera
    }
}

format-no-rating = Brak oceny
format-rating-stars = { $stars } z 5 gwiazdek

format-book-spoken-by = { $title }, { $authors }
format-book-spoken-authors-and = { $authors } i { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent }%
