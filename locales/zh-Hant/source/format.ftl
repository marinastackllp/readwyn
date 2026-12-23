format-pages = { $count ->
    [one] 1 page
   *[other] { $count } pages
}
format-pages-estimated = { $count ->
    [one] ~1 page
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

format-time-read = { $duration } read
format-time-left-hours = about { $hours } h left
format-time-left-minutes = about { $minutes } min left
format-duration-hours = { $hours } h { $minutes } min
format-duration-minutes = { $minutes } min

format-read = Read
format-continue-reading = Continue reading

format-device = Device

format-today = Today
format-yesterday = Yesterday
format-month-short-1 = Jan
format-month-short-2 = Feb
format-month-short-3 = Mar
format-month-short-4 = Apr
format-month-short-5 = May
format-month-short-6 = Jun
format-month-short-7 = Jul
format-month-short-8 = Aug
format-month-short-9 = Sep
format-month-short-10 = Oct
format-month-short-11 = Nov
format-month-short-12 = Dec

format-no-status = No status

format-books = { $count ->
    [one] 1 book
   *[other] { $shown } books
}
format-no-books = No books
format-no-books-yet = No books yet

format-just-now = just now
format-minutes-ago = { $minutes } min ago
format-hours-ago = { $hours } h ago
format-days-ago = { $days ->
    [one] 1 day ago
   *[other] { $days } days ago
}

format-macs-connected = { $count ->
    [0] { $system ->
        [mac] No Macs connected
       *[other] No computers connected
    }
    [one] { $system ->
        [mac] 1 Mac connected
       *[other] 1 computer connected
    }
   *[other] { $system ->
        [mac] { $count } Macs connected
       *[other] { $count } computers connected
    }
}

format-no-rating = No rating
format-rating-stars = { $stars } of 5 stars

format-book-spoken-by = { $title }, by { $authors }
format-book-spoken-authors-and = { $authors } and { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent } %
