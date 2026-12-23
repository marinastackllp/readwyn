format-pages = { $count ->
    [one] 1 página
    [many] { $count } de páginas
   *[other] { $count } páginas
}
format-pages-estimated = { $count ->
    [one] ~1 página
    [many] ~{ $count } de páginas
   *[other] ~{ $count } páginas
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

format-time-read = { $duration } de lectura
format-time-left-hours = tiempo restante: aprox. { $hours } h
format-time-left-minutes = tiempo restante: aprox. { $minutes } min
format-duration-hours = { $hours } h { $minutes } min
format-duration-minutes = { $minutes } min

format-read = Leer
format-continue-reading = Seguir leyendo

format-device = Dispositivo

format-today = Hoy
format-yesterday = Ayer
format-month-short-1 = ene
format-month-short-2 = feb
format-month-short-3 = mar
format-month-short-4 = abr
format-month-short-5 = may
format-month-short-6 = jun
format-month-short-7 = jul
format-month-short-8 = ago
format-month-short-9 = sept
format-month-short-10 = oct
format-month-short-11 = nov
format-month-short-12 = dic

format-no-status = Sin estado

format-books = { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}
format-no-books = Sin libros
format-no-books-yet = Aún no hay libros

format-just-now = ahora mismo
format-minutes-ago = hace { $minutes } min
format-hours-ago = hace { $hours } h
format-days-ago = { $days ->
    [one] hace 1 día
    [many] hace { $days } de días
   *[other] hace { $days } días
}

format-macs-connected = { $count ->
    [0] { $system ->
        [mac] Ninguna Mac conectada
       *[other] Ningún equipo conectado
    }
    [one] { $system ->
        [mac] 1 Mac conectada
       *[other] 1 equipo conectado
    }
    [many] { $system ->
        [mac] { $count } de Mac conectadas
       *[other] { $count } de equipos conectados
    }
   *[other] { $system ->
        [mac] { $count } Mac conectadas
       *[other] { $count } equipos conectados
    }
}

format-no-rating = Sin valoración
format-rating-stars = { $stars } de 5 estrellas

format-book-spoken-by = { $title }, de { $authors }
format-book-spoken-authors-and = { $authors } y { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent } %
