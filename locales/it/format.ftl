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

format-time-read = { $duration } di lettura
format-time-left-hours = tempo rimanente: circa { $hours } h
format-time-left-minutes = tempo rimanente: circa { $minutes } min
format-duration-hours = { $hours } h { $minutes } min
format-duration-minutes = { $minutes } min

format-read = Leggi
format-continue-reading = Continua a leggere

format-device = Dispositivo

format-today = Oggi
format-yesterday = Ieri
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

format-no-status = Nessuno stato

format-books = { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}
format-no-books = Nessun libro
format-no-books-yet = Ancora nessun libro

format-just-now = proprio ora
format-minutes-ago = { $minutes } min fa
format-hours-ago = { $hours } h fa
format-days-ago = { $days ->
    [one] 1 giorno fa
    [many] { $days } di giorni fa
   *[other] { $days } giorni fa
}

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

format-no-rating = Nessuna valutazione
format-rating-stars = Stelle: { $stars } su 5

format-book-spoken-by = { $title }, di { $authors }
format-book-spoken-authors-and = { $authors } e { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent }%
