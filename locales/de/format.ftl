format-pages = { $count ->
    [one] 1 Seite
   *[other] { $count } Seiten
}
format-pages-estimated = { $count ->
    [one] ~1 Seite
   *[other] ~{ $count } Seiten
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

format-time-read = { $duration } gelesen
format-time-left-hours = etwa { $hours } Std. übrig
format-time-left-minutes = etwa { $minutes } Min. übrig
format-duration-hours = { $hours } Std. { $minutes } Min.
format-duration-minutes = { $minutes } Min.

format-read = Lesen
format-continue-reading = Weiterlesen

format-device = Gerät

format-today = Heute
format-yesterday = Gestern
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

format-no-status = Kein Status

format-books = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
}
format-no-books = Keine Bücher
format-no-books-yet = Noch keine Bücher

format-just-now = gerade eben
format-minutes-ago = vor { $minutes } Min.
format-hours-ago = vor { $hours } Std.
format-days-ago = { $days ->
    [one] vor 1 Tag
   *[other] vor { $days } Tagen
}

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

format-no-rating = Keine Bewertung
format-rating-stars = { $stars } von 5 Sternen

format-book-spoken-by = { $title }, von { $authors }
format-book-spoken-authors-and = { $authors } und { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent } %
