## The words and the numbers that many screens show: crates/ryn-view/src/format.rs.

# The count of pages of a book: "312 pages". An estimated count starts with "~".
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
# An estimated count of pages alone, as the value of the row Pages of the details of a
# book: "~880". $pages is the count with its group separator. The estimate of the line
# under the title is format-pages-estimated ("~880 pages").
format-page-count-estimated = ~{ $pages }

# The name of a language in that language, in the Filter panel. A translation keeps
# these names.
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

# The time that a person read a book: "2 h 5 min read". The duration is a text of
# format-duration-*.
format-time-read = Czas czytania: { $duration }
# The time left in a book.
format-time-left-hours = pozostało ok. { $hours } godz.
format-time-left-minutes = pozostało ok. { $minutes } min
format-duration-hours = { $hours } godz. { $minutes } min
format-duration-minutes = { $minutes } min

# The action that opens a book.
format-read = Czytaj
format-continue-reading = Czytaj dalej

# A device without a model name.
format-device = Czytnik

# A date in a list.
format-today = Dzisiaj
format-yesterday = Wczoraj
# The short names of the months in a date: "9 Oct", "2 Dec 2025".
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

# A book without a reading status.
format-no-status = Bez statusu

# The count of books of a library, in the switcher of the libraries. "shown" is the count
# with a group separator: "1,204 books".
format-books = { $count ->
    [one] 1 książka
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}
# A library whose books were all removed.
format-no-books = Brak książek
# A new library.
format-no-books-yet = Nie ma jeszcze książek

# How long ago a thing happened.
format-just-now = przed chwilą
format-minutes-ago = { $minutes } min temu
format-hours-ago = { $hours } godz. temu
format-days-ago = { $days ->
    [one] 1 dzień temu
    [few] { $days } dni temu
    [many] { $days } dni temu
   *[other] { $days } dnia temu
}

# The count of the computers that connect to this library.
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

# A rating, for a screen reader. "stars" is a number with at most one decimal: "3.5".
format-no-rating = Brak oceny
format-rating-stars = { $stars } z 5 gwiazdek

# The name of a book for a screen reader: "Middlemarch, by George Eliot, Reading, 34 %".
# The parts come one after the other: format-book-spoken-by gives the authors, then
# format-book-spoken-status the status, then format-book-spoken-percent the share read.
format-book-spoken-by = { $title }, { $authors }
# Two authors of a book, or more: "A and B", "A and B and C".
format-book-spoken-authors-and = { $authors } i { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent }%
