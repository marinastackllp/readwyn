## The words and the numbers that many screens show: crates/ryn-view/src/format.rs.

# The count of pages of a book: "312 pages". An estimated count starts with "~".
format-pages = { $count ->
    [one] 1 Seite
   *[other] { $count } Seiten
}
format-pages-estimated = { $count ->
    [one] ~1 Seite
   *[other] ~{ $count } Seiten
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
format-time-read = { $duration } gelesen
# The time left in a book.
format-time-left-hours = etwa { $hours } Std. übrig
format-time-left-minutes = etwa { $minutes } Min. übrig
format-duration-hours = { $hours } Std. { $minutes } Min.
format-duration-minutes = { $minutes } Min.

# The action that opens a book.
format-read = Lesen
format-continue-reading = Weiterlesen

# A device without a model name.
format-device = Gerät

# A date in a list.
format-today = Heute
format-yesterday = Gestern
# The short names of the months in a date: "9 Oct", "2 Dec 2025".
format-month-short-1 = Jan.
format-month-short-2 = Feb.
format-month-short-3 = März
format-month-short-4 = Apr.
format-month-short-5 = Mai
format-month-short-6 = Juni
format-month-short-7 = Juli
format-month-short-8 = Aug.
format-month-short-9 = Sept.
format-month-short-10 = Okt.
format-month-short-11 = Nov.
format-month-short-12 = Dez.

# A book without a reading status.
format-no-status = Kein Status

# The count of books of a library, in the switcher of the libraries. "shown" is the count
# with a group separator: "1,204 books".
format-books = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
}
# A library whose books were all removed.
format-no-books = Keine Bücher
# A new library.
format-no-books-yet = Noch keine Bücher

# How long ago a thing happened.
format-just-now = gerade eben
format-minutes-ago = vor { $minutes } Min.
format-hours-ago = vor { $hours } Std.
format-days-ago = { $days ->
    [one] vor 1 Tag
   *[other] vor { $days } Tagen
}

# The count of the computers that connect to this library.
format-macs-connected = { $count ->
    [0] { $system ->
        [mac] Keine Macs verbunden
       *[other] Keine Computer verbunden
    }
    [one] { $system ->
        [mac] 1 Mac verbunden
       *[other] 1 Computer verbunden
    }
   *[other] { $system ->
        [mac] { $count } Macs verbunden
       *[other] { $count } Computer verbunden
    }
}

# A rating, for a screen reader. "stars" is a number with at most one decimal: "3.5".
format-no-rating = Keine Bewertung
format-rating-stars = { $stars } von 5 Sternen

# The name of a book for a screen reader: "Middlemarch, by George Eliot, Reading, 34 %".
# The parts come one after the other: format-book-spoken-by gives the authors, then
# format-book-spoken-status the status, then format-book-spoken-percent the share read.
format-book-spoken-by = { $title }, von { $authors }
# Two authors of a book, or more: "A and B", "A and B and C".
format-book-spoken-authors-and = { $authors } und { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent } %
