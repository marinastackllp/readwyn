## The words and the numbers that many screens show: crates/ryn-view/src/format.rs.

# The count of pages of a book: "312 pages". An estimated count starts with "~".
format-pages = { $count ->
    [one] 1 pagina
    [many] { $count } di pagine
   *[other] { $count } pagine
}
format-pages-estimated = { $count ->
    [one] ~1 pagina
    [many] ~{ $count } di pagine
   *[other] ~{ $count } pagine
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
format-time-read = { $duration } di lettura
# The time left in a book.
format-time-left-hours = tempo rimanente: circa { $hours } h
format-time-left-minutes = tempo rimanente: circa { $minutes } min
format-duration-hours = { $hours } h { $minutes } min
format-duration-minutes = { $minutes } min

# The action that opens a book.
format-read = Leggi
format-continue-reading = Continua a leggere

# A device without a model name.
format-device = Dispositivo

# A date in a list.
format-today = Oggi
format-yesterday = Ieri
# The short names of the months in a date: "9 Oct", "2 Dec 2025".
format-month-short-1 = gen
format-month-short-2 = feb
format-month-short-3 = mar
format-month-short-4 = apr
format-month-short-5 = mag
format-month-short-6 = giu
format-month-short-7 = lug
format-month-short-8 = ago
format-month-short-9 = set
format-month-short-10 = ott
format-month-short-11 = nov
format-month-short-12 = dic

# A book without a reading status.
format-no-status = Nessuno stato

# The count of books of a library, in the switcher of the libraries. "shown" is the count
# with a group separator: "1,204 books".
format-books = { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}
# A library whose books were all removed.
format-no-books = Nessun libro
# A new library.
format-no-books-yet = Ancora nessun libro

# How long ago a thing happened.
format-just-now = proprio ora
format-minutes-ago = { $minutes } min fa
format-hours-ago = { $hours } h fa
format-days-ago = { $days ->
    [one] 1 giorno fa
    [many] { $days } di giorni fa
   *[other] { $days } giorni fa
}

# The count of the computers that connect to this library.
format-macs-connected = { $count ->
    [0] { $system ->
        [mac] Nessun Mac collegato
       *[other] Nessun computer collegato
    }
    [one] { $system ->
        [mac] 1 Mac collegato
       *[other] 1 computer collegato
    }
    [many] { $system ->
        [mac] { $count } di Mac collegati
       *[other] { $count } di computer collegati
    }
   *[other] { $system ->
        [mac] { $count } Mac collegati
       *[other] { $count } computer collegati
    }
}

# A rating, for a screen reader. "stars" is a number with at most one decimal: "3.5".
format-no-rating = Nessuna valutazione
format-rating-stars = Stelle: { $stars } su 5

# The name of a book for a screen reader: "Middlemarch, by George Eliot, Reading, 34 %".
# The parts come one after the other: format-book-spoken-by gives the authors, then
# format-book-spoken-status the status, then format-book-spoken-percent the share read.
format-book-spoken-by = { $title }, di { $authors }
# Two authors of a book, or more: "A and B", "A and B and C".
format-book-spoken-authors-and = { $authors } e { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent }%
