format-pages = { $count ->
    [one] 1 pagina
   *[other] { $count } pagina’s
}
format-pages-estimated = { $count ->
    [one] ~1 pagina
   *[other] ~{ $count } pagina’s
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

format-time-read = { $duration } gelezen
format-time-left-hours = nog ongeveer { $hours } u
format-time-left-minutes = nog ongeveer { $minutes } min
format-duration-hours = { $hours } u { $minutes } min
format-duration-minutes = { $minutes } min

format-read = Lees
format-continue-reading = Lees verder

format-device = Apparaat

format-today = Vandaag
format-yesterday = Gisteren
format-month-short-1 = jan
format-month-short-2 = feb
format-month-short-3 = mrt
format-month-short-4 = apr
format-month-short-5 = mei
format-month-short-6 = jun
format-month-short-7 = jul
format-month-short-8 = aug
format-month-short-9 = sep
format-month-short-10 = okt
format-month-short-11 = nov
format-month-short-12 = dec

format-no-status = Geen status

format-books = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
}
format-no-books = Geen boeken
format-no-books-yet = Nog geen boeken

format-just-now = zojuist
format-minutes-ago = { $minutes } min geleden
format-hours-ago = { $hours } u geleden
format-days-ago = { $days ->
    [one] 1 dag geleden
   *[other] { $days } dagen geleden
}

format-macs-connected = { $count ->
    [0] { $system ->
        [mac] Geen Macs verbonden
       *[other] Geen computers verbonden
    }
    [one] { $system ->
        [mac] 1 Mac verbonden
       *[other] 1 computer verbonden
    }
   *[other] { $system ->
        [mac] { $count } Macs verbonden
       *[other] { $count } computers verbonden
    }
}

format-no-rating = Geen beoordeling
format-rating-stars = { $stars } van 5 sterren

format-book-spoken-by = { $title }, door { $authors }
format-book-spoken-authors-and = { $authors } en { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent }%
