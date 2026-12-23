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

format-time-read = { $duration } de lecture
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

format-read = Lire
format-continue-reading = Continuer la lecture

format-device = Appareil

format-today = Aujourd’hui
format-yesterday = Hier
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

format-no-status = Aucun statut

format-books = { $count ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}
format-no-books = Aucun livre
format-no-books-yet = Aucun livre pour l’instant

format-just-now = à l’instant
format-minutes-ago = il y a { $minutes } min
format-hours-ago = il y a { $hours } h
format-days-ago = { $days ->
    [one] il y a { $days } jour
    [many] il y a { $days } jours
   *[other] il y a { $days } jours
}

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

format-no-rating = Aucune évaluation
format-rating-stars = { $stars } sur 5 étoiles

format-book-spoken-by = { $title }, par { $authors }
format-book-spoken-authors-and = { $authors } et { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent } %
