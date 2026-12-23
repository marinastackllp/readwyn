format-pages = { $count ->
    [one] { $count } página
    [many] { $count } de páginas
   *[other] { $count } páginas
}
format-pages-estimated = { $count ->
    [one] ~{ $count } página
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

format-time-read = Tempo de leitura: { $duration }
format-time-left-hours = tempo restante: cerca de { $hours } h
format-time-left-minutes = tempo restante: cerca de { $minutes } min
format-duration-hours = { $hours } h { $minutes } min
format-duration-minutes = { $minutes } min

format-read = Ler
format-continue-reading = Continuar lendo

format-device = Dispositivo

format-today = Hoje
format-yesterday = Ontem
format-month-short-1 = jan
format-month-short-2 = fev
format-month-short-3 = mar
format-month-short-4 = abr
format-month-short-5 = mai
format-month-short-6 = jun
format-month-short-7 = jul
format-month-short-8 = ago
format-month-short-9 = set
format-month-short-10 = out
format-month-short-11 = nov
format-month-short-12 = dez

format-no-status = Sem status

format-books = { $count ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}
format-no-books = Nenhum livro
format-no-books-yet = Nenhum livro ainda

format-just-now = agora mesmo
format-minutes-ago = há { $minutes } min
format-hours-ago = há { $hours } h
format-days-ago = { $days ->
    [one] há { $days } dia
    [many] há { $days } de dias
   *[other] há { $days } dias
}

format-macs-connected = { $count ->
    [0] { $system ->
        [mac] Nenhum Mac conectado
       *[other] Nenhum computador conectado
    }
    [one] { $system ->
        [mac] { $count } Mac conectado
       *[other] { $count } computador conectado
    }
    [many] { $system ->
        [mac] { $count } de Macs conectados
       *[other] { $count } de computadores conectados
    }
   *[other] { $system ->
        [mac] { $count } Macs conectados
       *[other] { $count } computadores conectados
    }
}

format-no-rating = Sem avaliação
format-rating-stars = { $stars } de 5 estrelas

format-book-spoken-by = { $title }, de { $authors }
format-book-spoken-authors-and = { $authors } e { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent }%
