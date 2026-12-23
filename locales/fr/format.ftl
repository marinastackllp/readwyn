## The words and the numbers that many screens show: crates/ryn-view/src/format.rs.

# The count of pages of a book: "312 pages". An estimated count starts with "~".
format-pages = { $count ->
    [one] { $count } page
    [many] { $count } pages
   *[other] { $count } pages
}
format-pages-estimated = { $count ->
    [one] ~{ $count } page
    [many] ~{ $count } pages
   *[other] ~{ $count } pages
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
format-time-read = { $duration } de lecture
# The time left in a book.
format-time-left-hours = { $hours ->
    [one] environ { $hours } h restante
    [many] environ { $hours } h restantes
   *[other] environ { $hours } h restantes
}
format-time-left-minutes = { $minutes ->
    [one] environ { $minutes } min restante
    [many] environ { $minutes } min restantes
   *[other] environ { $minutes } min restantes
}
format-duration-hours = { $hours } h { $minutes } min
format-duration-minutes = { $minutes } min

# The action that opens a book.
format-read = Lire
format-continue-reading = Continuer la lecture

# A device without a model name.
format-device = Appareil

# A date in a list.
format-today = Aujourd’hui
format-yesterday = Hier
# The short names of the months in a date: "9 Oct", "2 Dec 2025".
format-month-short-1 = janv.
format-month-short-2 = févr.
format-month-short-3 = mars
format-month-short-4 = avr.
format-month-short-5 = mai
format-month-short-6 = juin
format-month-short-7 = juil.
format-month-short-8 = août
format-month-short-9 = sept.
format-month-short-10 = oct.
format-month-short-11 = nov.
format-month-short-12 = déc.

# A book without a reading status.
format-no-status = Aucun statut

# The count of books of a library, in the switcher of the libraries. "shown" is the count
# with a group separator: "1,204 books".
format-books = { $count ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}
# A library whose books were all removed.
format-no-books = Aucun livre
# A new library.
format-no-books-yet = Aucun livre pour l’instant

# How long ago a thing happened.
format-just-now = à l’instant
format-minutes-ago = il y a { $minutes } min
format-hours-ago = il y a { $hours } h
format-days-ago = { $days ->
    [one] il y a { $days } jour
    [many] il y a { $days } jours
   *[other] il y a { $days } jours
}

# The count of the computers that connect to this library.
format-macs-connected = { $count ->
    [0] { $system ->
        [mac] Aucun Mac connecté
       *[other] Aucun ordinateur connecté
    }
    [one] { $system ->
        [mac] { $count } Mac connecté
       *[other] { $count } ordinateur connecté
    }
    [many] { $system ->
        [mac] { $count } Mac connectés
       *[other] { $count } ordinateurs connectés
    }
   *[other] { $system ->
        [mac] { $count } Mac connectés
       *[other] { $count } ordinateurs connectés
    }
}

# A rating, for a screen reader. "stars" is a number with at most one decimal: "3.5".
format-no-rating = Aucune évaluation
format-rating-stars = { $stars } sur 5 étoiles

# The name of a book for a screen reader: "Middlemarch, by George Eliot, Reading, 34 %".
# The parts come one after the other: format-book-spoken-by gives the authors, then
# format-book-spoken-status the status, then format-book-spoken-percent the share read.
format-book-spoken-by = { $title }, par { $authors }
# Two authors of a book, or more: "A and B", "A and B and C".
format-book-spoken-authors-and = { $authors } et { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent } %
