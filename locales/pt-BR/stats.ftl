## Reading stats and year in review: crates/ryn-ui/src/stats/, crates/ryn-view/src/stats/,
## crates/ryn-api/src/stats.rs, and the boards Stats*.dc.html, LibraryYearCard.dc.html, and
## YearReview*.dc.html of design/quire/.

# The ranges of the stats.
stats-range-week = Semana
stats-range-month = Mês
stats-range-year = Ano
stats-range-all-time = Todo o período

### The rules of the screens: crates/ryn-view/src/stats/mod.rs.

stats-rules-all-time = Todo o período
stats-rules-this-week = Esta semana
stats-rules-last-week = Semana passada
stats-rules-monday-to-sunday = De segunda a domingo
stats-rules-january-to-december = De janeiro a dezembro
stats-rules-under-1-min = menos de 1 min
stats-rules-the-week-before = na semana anterior
stats-rules-none-yet = Nenhum ainda
stats-rules-no-books-finished = Nenhum livro concluído
# The line under Streak if there is no streak. "one" is a streak: read 5 minutes in a day to
# start a streak.
stats-rules-read-5-minutes-start-one = Leia 5 minutos para começar uma
stats-rules-books-finished = Livros concluídos
# The figure of the page counts of the books finished in the range. Its rule stays: the
# pages of a book count when the book is finished.
stats-rules-pages-read = Páginas de livros concluídos
stats-rules-streak = Sequência
stats-rules-reading-speed = Velocidade de leitura
stats-rules-words-per-minute = palavras por minuto
stats-rules-average-rating = Avaliação média
stats-rules-no-books-rated = Nenhum livro avaliado
stats-rules-no-reading-app-yet = Nenhuma leitura no { -brand-name } ainda
stats-rules-12-am = meia-noite
stats-rules-12-pm = meio-dia
stats-rules-your-top-author = seu autor mais lido
stats-rules-short-story-year = Uma pequena história do seu ano.
stats-rules-hour-of-reading = hora de leitura
stats-rules-hours-of-reading = horas de leitura
stats-rules-minutes-of-reading = minutos de leitura
stats-rules-book-finished = livro concluído
stats-rules-books-finished-2 = livros concluídos
stats-rules-from-january-to-december = De janeiro a dezembro
stats-rules-first-book-last = Seu primeiro livro e o último
stats-rules-your-top-author-2 = Seu autor mais lido
stats-rules-your-top-genre = Seu gênero mais lido
stats-rules-your-longest-book = Seu livro mais longo
stats-rules-your-fastest-finish = Sua leitura mais rápida
stats-rules-your-highest-rated = Seu livro mais bem avaliado
stats-rules-your-longest-streak = Sua maior sequência
stats-rules-days-in-a-row = dias seguidos
stats-rules-when-you-read = Quando você lê
stats-rules-my-words = Minhas palavras
stats-rules-word-you-saved = palavra que você salvou
stats-rules-words-you-saved = palavras que você salvou
stats-rules-year-one-card = Seu ano em um cartão
stats-rules-longest-streak = maior sequência
stats-rules-top-author = autor mais lido
stats-rules-top-genre = gênero mais lido

### The card of the year in the library (LibraryYearCard.dc.html): crates/ryn-view/src/stats/card.rs.

# The labels of the first and the last book that the user finished in the year, on the card
# "Your first book and your last": "First · finished 3 January".
stats-card-first = Primeiro
stats-card-last = Último

### The screen Stats (Stats*.dc.html): crates/ryn-ui/src/stats/screen.rs.

stats-screen-stats = Estatísticas
stats-screen-this-library = Esta biblioteca
stats-screen-all-libraries = Todas as bibliotecas
# The arrow that goes to the range before: the week, the month, or the year before.
stats-screen-previous = Anterior
# The arrow that goes to the range after: the week, the month, or the year after.
stats-screen-next = Seguinte
# The button beside the arrows that goes back to the range that holds today. It shows only
# while the range does not hold today (StatsWeekPast.dc.html).
stats-screen-today = Hoje
stats-screen-time-from-app-reader = Tempo no leitor do { -brand-name }
stats-screen-books-finished = Livros concluídos
stats-screen-top-authors-genres-series = Principais autores, gêneros e séries
stats-screen-by-time-read = Por tempo de leitura
stats-screen-by-books-finished = Por livros concluídos
stats-screen-top-authors = Principais autores
stats-screen-top-genres = Principais gêneros
stats-screen-top-series = Principais séries
stats-screen-year-in-review = Retrospectiva do ano
stats-screen-year-books-card-by-card = Seu ano em livros, cartão por cartão
stats-screen-by-hour-day = Por hora do dia
stats-screen-by-day-week = Por dia da semana
# After the time read of the period: "21 h 46 min read".
stats-screen-read = de leitura
# The names of the rows of tabs for a screen reader.
stats-screen-period-tabs = Período
stats-screen-scope-tabs = Bibliotecas
stats-screen-order-tabs = Ordem das listas principais
# The description of the tabs By time read and By books finished for a screen reader: Orca
# 46 says no name of a row of tabs, and the heading of the top lists is not on the way of
# Tab.
stats-screen-order-tabs-spoken = A ordem dos principais autores, gêneros e séries
# The names of the arrows for a screen reader: the period that each arrow goes to.
stats-screen-previous-week = Semana anterior
stats-screen-previous-month = Mês anterior
stats-screen-previous-year = Ano anterior
stats-screen-next-week = Semana seguinte
stats-screen-next-month = Mês seguinte
stats-screen-next-year = Ano seguinte

### Year in review (YearReview*.dc.html): crates/ryn-ui/src/stats/story.rs.

stats-story-see-your-year = Ver seu ano
stats-story-not-now = Agora não
stats-story-saved-the-image = Imagem salva.
stats-story-copied-the-image = Imagem copiada.
stats-story-close-esc = Fechar · Esc
stats-story-copy-image = Copiar imagem
stats-story-save-as-image = Salvar como imagem…
# The hint at the bottom of year in review. "move" is to go to the next or the previous card.
# "pause" is to pause and play the story.
stats-story-arrows-move-space-pause-esc-close = ← → para navegar · Espaço para pausar · Esc para fechar
# The names of the buttons of the story for a screen reader, and the key of Close.
stats-story-close = Fechar
stats-story-key-esc = Esc
stats-story-previous = Cartão anterior
stats-story-next = Próximo cartão
stats-story-pause = Pausar
stats-story-play = Reproduzir
stats-story-mute = Silenciar a música
stats-story-unmute = Ativar a música
stats-story-key-play = P
stats-story-key-mute = M
stats-story-pause-tip = Pausar · P
stats-story-play-tip = Reproduzir · P
stats-story-mute-tip = Silenciar a música · M
stats-story-unmute-tip = Ativar a música · M
stats-story-app = { -brand-name }

### The image of a card of year in review: crates/ryn-ui/src/stats/review_image.rs.

stats-image-app = { -brand-name }

### The months, the days, and the texts with an argument of crates/ryn-view/src/stats/mod.rs.

# The name of a month in a date ("20 May 2026", "1–31 May") and in a sentence of the
# stats ("Since May 2026", "in May", "That was May."). A language with cases writes the
# form of a date here: Polish "maja". The month alone is stats-month-alone-1 to -12.
stats-month-1 = janeiro
stats-month-2 = fevereiro
stats-month-3 = março
stats-month-4 = abril
stats-month-5 = maio
stats-month-6 = junho
stats-month-7 = julho
stats-month-8 = agosto
stats-month-9 = setembro
stats-month-10 = outubro
stats-month-11 = novembro
stats-month-12 = dezembro
# The name of a month alone, not in a date or a sentence: the title of a month of the
# stats ("May 2026"), the label of a month on the shelf of year in review ("May"), and the
# months that a screen reader speaks for the shelf. A language with cases writes the
# nominative here: Polish "maj", not "maja". In most languages it is the word of
# stats-month-1 to -12.
stats-month-alone-1 = janeiro
stats-month-alone-2 = fevereiro
stats-month-alone-3 = março
stats-month-alone-4 = abril
stats-month-alone-5 = maio
stats-month-alone-6 = junho
stats-month-alone-7 = julho
stats-month-alone-8 = agosto
stats-month-alone-9 = setembro
stats-month-alone-10 = outubro
stats-month-alone-11 = novembro
stats-month-alone-12 = dezembro
# The title of a month of the stats: "May 2026". $month is stats-month-alone-1 to -12.
stats-month-title = { $month } de { $year }
stats-month-short-1 = jan
stats-month-short-2 = fev
stats-month-short-3 = mar
stats-month-short-4 = abr
stats-month-short-5 = mai
stats-month-short-6 = jun
stats-month-short-7 = jul
stats-month-short-8 = ago
stats-month-short-9 = set
stats-month-short-10 = out
stats-month-short-11 = nov
stats-month-short-12 = dez
# The label of each month under the bars of the story card of the busiest month:
# the first letter of the month, "J F M A M J J A S O N D". 1 is January.
stats-month-letter-1 = J
stats-month-letter-2 = F
stats-month-letter-3 = M
stats-month-letter-4 = A
stats-month-letter-5 = M
stats-month-letter-6 = J
stats-month-letter-7 = J
stats-month-letter-8 = A
stats-month-letter-9 = S
stats-month-letter-10 = O
stats-month-letter-11 = N
stats-month-letter-12 = D
# The days of the week under the bars of Week. 0 is Monday.
stats-weekday-short-0 = Seg
stats-weekday-short-1 = Ter
stats-weekday-short-2 = Qua
stats-weekday-short-3 = Qui
stats-weekday-short-4 = Sex
stats-weekday-short-5 = Sáb
stats-weekday-short-6 = Dom
# The caption of the chart of the days. $weekday is 0 for Monday.
stats-most-on = Mais { $weekday ->
    [0] às segundas-feiras
    [1] às terças-feiras
    [2] às quartas-feiras
    [3] às quintas-feiras
    [4] às sextas-feiras
    [5] aos sábados
   *[6] aos domingos
}
# A time: "45 min", "2 h", "1 h 30 min".
stats-time-minutes = { $minutes } min
stats-time-hours = { $hours } h
stats-time-hours-minutes = { $hours } h { $minutes } min
stats-books = { $count ->
    [one] { $count } livro
    [many] { $count } de livros
   *[other] { $count } livros
}
stats-days = { $count ->
    [one] { $count } dia
    [many] { $count } de dias
   *[other] { $count } dias
}
# A time in words: $shown is the count with a thousands separator.
stats-hours = { $count ->
    [one] { $shown } hora
    [many] { $shown } de horas
   *[other] { $shown } horas
}
stats-minutes = { $count ->
    [one] { $count } minuto
    [many] { $count } de minutos
   *[other] { $count } minutos
}
stats-since-month = Desde { $month } de { $year }
stats-since-year = Desde { $year }
stats-daily-average = Média diária: { $time }
stats-monthly-average = Média mensal: { $time }
# The range before the range of the stats, after "Up from 3": "in October", "in 2025".
stats-in-month = em { $month }
stats-in-year = em { $year }
# The lines of the figures. $when is "the week before", stats-in-month, or stats-in-year.
stats-up-from = Antes: { $before } { $when }
stats-down-from = Antes: { $before } { $when }
stats-as-many-as = O mesmo que { $when }
# $range is week, month, year, or all.
stats-none-this = Nada { $range ->
    [week] nesta semana
    [month] neste mês
    [year] neste ano
   *[all] até agora
}
stats-not-enough = Leitura insuficiente { $range ->
    [week] nesta semana
    [month] neste mês
    [year] neste ano
   *[all] até agora
}
stats-no-finished = Nenhum livro concluído { $range ->
    [week] nesta semana
    [month] neste mês
    [year] neste ano
   *[all] até agora
}.
stats-no-reading = Nenhuma leitura no { -brand-name } { $range ->
    [week] nesta semana
    [month] neste mês
    [year] neste ano
   *[all] até agora
}
# The line under Pages of finished books: "391,000 words", "391,000 words in 3 of 4 books",
# "In 4 books" (the pages come from these books), "In 3 of 4 books". $counted and $paged are
# numbers; $books is a text of stats-books.
stats-words = { $words } palavras
stats-words-in = { $words } palavras em { $counted } de { $books }
stats-in-books = Em { $books }
stats-in-some-books = Em { $paged } de { $books }
stats-longest-span = Maior: { $days } · { $span }
stats-longest = Maior: { $days }
# The line of Streak when the range has no streak, while a streak goes on today: the figure
# is the streak of today (StatsWeekPast.dc.html). $range is week, month, year, or all.
stats-longest-none = Maior { $range ->
    [week] nesta semana
    [month] neste mês
    [year] neste ano
   *[all] até agora
}: nenhuma
stats-rated = Com avaliação: { $books }
# A large number of words: "1.2 million". It is $words of stats-words and stats-words-in,
# directly before the word "words": "1.2 million words".
stats-million = { $value } mi de
stats-finished-on = Concluído em { $date }
# The button at the head of Books finished: it opens the library on the tab Read, with all
# the finished books of every range (the status Read), not only the books of the range.
stats-all-finished-books = Todos os livros concluídos
# An hour of the day on a 12-hour clock: $hour is 1 to 11. stats-rules-12-am and
# stats-rules-12-pm are the hours 0 and 12. stats-most-at and stats-busiest-line show it.
stats-hour-am = { $hour } a.m.
stats-hour-pm = { $hour } p.m.
stats-most-at = Pico: { $hour }
stats-undated = { $dated } do leitor do { -brand-name } por mês e { $undated } do Kobo sem data. As barras mostram o tempo com data.
# In the place of the empty chart of All time when all the time read comes from the Kobo
# without a date (StatsAllKobo.dc.html).
stats-undated-only = { $undated } do Kobo sem data. As barras mostram apenas o tempo do leitor do { -brand-name }.
# Under the chart of Week, Month, and Year when the range has no time from the reader and the
# library has time from the Kobo without a date (StatsWeekPast.dc.html).
stats-undated-elsewhere = O tempo do Kobo não tem data, por isso só aparece em Todo o período.
# The card of year in review over the library: "12 books, 40 hours for an average reader,
# and your top author. A short story of your year." The time is the time that an average
# reader takes for the books finished in the year, not the time read.
stats-list-and = { $rest } e { $last }
stats-card-line = { $list }. Uma pequena história do seu ano.
# A part of stats-card-line: $time is a text of stats-hours or stats-minutes.
stats-card-time-average = { $time } em ritmo médio de leitura
stats-year-label = { $year } em livros
stats-year-title = Seu { $year } em livros
# The place of a card in the story: "3 of 11".
stats-card-place = { $index } de { $count }

### The words of Stats for a screen reader: crates/ryn-view/src/stats/mod.rs.

# The period that Stats shows: "October 2026, 1–31 October". $title is the title of the
# period, and $sub the line under it.
stats-period-spoken = { $title }, { $sub }
# A time read in words, with hours and minutes: "69 hours 23 minutes".
stats-hours-minutes-spoken = { $hours ->
    [one] { $hours } hora
    [many] { $hours } de horas
   *[other] { $hours } horas
} e { $minutes ->
    [one] { $minutes } minuto
    [many] { $minutes } de minutos
   *[other] { $minutes } minutos
}
# A rating in words. $full is the number of whole stars, and $half is yes or no.
stats-rating-spoken = { $half ->
    [yes] { $full ->
        [0] meia estrela
        [one] { $full } estrela e meia
        [many] { $full } de estrelas e meia
       *[other] { $full } estrelas e meia
    }
   *[no] { $full ->
        [one] { $full } estrela
        [many] { $full } de estrelas
       *[other] { $full } estrelas
    }
}
# A book of Books finished: "Dune, finished 1 March 2024, 5 stars". $rating is a text of
# stats-rating-spoken.
stats-finished-spoken = { $title }, concluído em { $date }
stats-finished-rated-spoken = { $title }, concluído em { $date }, { $rating }
# A book of Books finished with its page count: "Walden, finished 30 November 2025, 352
# pages, 5 stars". $pages is a number, and $shown is $pages with a thousands separator.
stats-finished-paged-spoken = { $title }, concluído em { $date }, { $pages ->
    [one] { $shown } página
    [many] { $shown } de páginas
   *[other] { $shown } páginas
}
stats-finished-paged-rated-spoken = { $title }, concluído em { $date }, { $pages ->
    [one] { $shown } página
    [many] { $shown } de páginas
   *[other] { $shown } páginas
}, { $rating }
# The books finished for a screen reader: the name of the group of their tiles, and the
# description of the first tile, with the keys of the group.
stats-finished-group-spoken = Livros concluídos, os mais recentes primeiro
stats-finished-keys-spoken = As teclas de seta vão de livro em livro.
# The keys of a tile of the books finished, after stats-finished-keys-spoken.
stats-finished-open-spoken = Return abre a ficha do livro e a tecla Menu abre suas ações.
# The description of the first tile of several: $arrows is stats-finished-keys-spoken, and
# $open is stats-finished-open-spoken.
stats-finished-tile-keys-spoken = { $arrows } { $open }
# A row of a top list: "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished".
# $time is a time in words, and $books counts the books finished in the period.
stats-top-spoken = { $place }. { $name }: { $time } de leitura, { $books ->
    [one] { $books } livro concluído
    [many] { $books } de livros concluídos
   *[other] { $books } livros concluídos
}
# What Stats counted in the period: "21 hours read, 1 book finished, 880 pages of finished
# books". The pages are those of the figure Pages of finished books. $time is a time in
# words, $books and $pages are numbers, and $shown is $pages with a thousands separator.
stats-summary-spoken = { $time } de leitura, { $books ->
    [one] { $books } livro concluído
    [many] { $books } de livros concluídos
   *[other] { $books } livros concluídos
}, { $pages ->
    [one] { $shown } página de livros concluídos
    [many] { $shown } de páginas de livros concluídos
   *[other] { $shown } páginas de livros concluídos
}
# The live status of Stats: "October 2026, 1–31 October. 21 hours read, 1 book finished,
# 880 pages of finished books". $period is a text of stats-period-spoken, and $summary of
# stats-summary-spoken.
stats-period-status-spoken = { $period }. { $summary }
# A part of the words of a card of year in review that has no end mark: it ends as a
# sentence.
stats-spoken-sentence = { $text }.
# A book under a card of year in review: its bold line and its small line ("Dune, First ·
# finished 3 January").
stats-card-caption-spoken = { $title }, { $line }
# The description of year in review for a screen reader: the keys of the story.
stats-story-keys-space-pauses-spoken = A história avança sozinha: cada cartão aparece por alguns segundos. As teclas de seta para a esquerda e para a direita vão de um cartão a outro. Espaço ou P pausa e retoma a história, e M silencia a música. Escape fecha.
# The description of the first row of a top list for a screen reader: the keys of the list.
stats-top-keys-spoken = As teclas de seta para cima e para baixo percorrem a lista.

### The cards of year in review.

stats-review-kicker = { $year } em livros
# The line of the card of the time, under "214 hours of reading". The time is the time that
# an average reader takes for the books finished in the year, not the time read. $books is
# the number of books finished, and $shown the number with a thousands separator. $count is
# the number of pages, and $pages the number with a thousands separator.
stats-totals-average-pages = Em ritmo médio, é o tempo de leitura { $books ->
    [one] do seu livro de { $count ->
        [one] { $pages } página
        [many] { $pages } de páginas
       *[other] { $pages } páginas
    }
    [many] dos seus { $shown } de livros, com { $count ->
        [one] { $pages } página
        [many] { $pages } de páginas
       *[other] { $pages } páginas
    }
   *[other] dos seus { $shown } livros, com { $count ->
        [one] { $pages } página
        [many] { $pages } de páginas
       *[other] { $pages } páginas
    }
}.
stats-totals-average = É o tempo de leitura { $books ->
    [one] do seu livro
    [many] dos seus { $shown } de livros
   *[other] dos seus { $shown } livros
} em ritmo médio.
# The pages of the year: $count is the number, and $pages the number with a thousands
# separator.
stats-totals-pages = { $count ->
    [one] É { $pages } página.
    [many] São { $pages } de páginas.
   *[other] São { $pages } páginas.
}
# The line under the name of the top author. "their books" are the books of that author
# finished in the year: "22 hours for an average reader, with 4 of their books". $time is
# the time that an average reader takes for them: a text of stats-hours, or of stats-minutes
# under an hour.
stats-author-average = { $time } em ritmo médio de leitura, com { $books } de suas obras
stats-author-finished = { $books } de suas obras concluídas
# The line under the top genre: its share of the time that an average reader takes for the
# books finished in the year. $books is a text of stats-books.
stats-genre-average = { $share }% do seu tempo em ritmo médio de leitura, em { $books }
# The line under a top genre without a finished book: stats-genre-average without its count.
stats-genre-average-time = { $share }% do seu tempo em ritmo médio de leitura
stats-genre-finished = { $share }% dos livros que você concluiu
stats-longest-book-pages = páginas de { $title }
stats-fastest-on = em { $date }
stats-fastest-from-to = de { $from } a { $to }
stats-fastest-headline = { $days ->
    [one] dia
    [many] dias
   *[other] dias
} para ler { $title }
stats-fastest-pages = { $pages } páginas, { $when }
stats-fastest-read = Lido { $when }
# The other books with the highest rating: "★★★★★ · and 2 more books with 5 stars".
stats-rated-others = { $stars } · e mais { $count } { $count ->
    [one] livro
    [many] de livros
   *[other] livros
} com { $rating }
# The rating after "with" in stats-rated-others: "4¼ stars", "4½ stars", "4¾ stars",
# "5 stars".
stats-stars-half = { $full }½ estrelas
stats-stars-quarter = { $full }¼ estrelas
stats-stars-three-quarters = { $full }¾ estrelas
stats-stars = { $count ->
    [one] { $count } estrela
    [many] { $count } de estrelas
   *[other] { $count } estrelas
}
stats-streak-line = De { $from } a { $to }, pelo menos 5 minutos por dia
stats-busiest-month = Seu mês com mais leitura foi { $month }
# The line under the busiest month: $time is the time read in the reader in that month
# ("31 hours"), not an estimate.
stats-busiest-line-reader = { $time } no leitor do { -brand-name }. E { $hour } é o horário em que você mais lê.
stats-read-most-at = Horário em que você mais lê: { $hour }
stats-first-word-in = Sua primeira foi “{ $word }”, em { $title }
stats-first-word = Sua primeira foi “{ $word }”
# The labels of the figures of the summary card, under their values. "214 h for an average
# reader" is the time that an average reader takes for the books finished in the year.
stats-summary-average = em ritmo médio de leitura
stats-summary-pages = páginas
# The name of the file of the image of the summary card.
stats-image-name = { -brand-name } { $year } em livros.png
# The captions of the books on the cards: "First · finished 3 January".
stats-card-finished-label = { $label } · concluído em { $date }
stats-card-finished = Concluído em { $date }
# The error if the image of the summary card does not save.
# $reason is the message of the fault, or shared-choose-another-folder.
stats-story-not-saved = A imagem não foi salva. { $reason }
# The error if the image of the summary card does not go on the clipboard.
stats-story-not-copied = A imagem não foi copiada. Tente novamente.
# What a screen reader hears after "See your year" of the card of the library: what the story
# holds, where the other years are, and the key that goes there. $year is the year of the
# story: "2026". $back is Shift+Tab on Linux. The sidebar comes last in the Tab order, and
# readers took the status tabs of the library for the sidebar.
stats-story-see-your-year-spoken = A história da sua leitura em { $year }. Na barra lateral, “Estatísticas” mostra cada ano e os livros concluídos: { $back } a partir da pesquisa volta pela barra lateral até “Estatísticas”.
# The framing cards of year in review: words without figures, the same for each reader
# (docs/reading/stats.md, "The cards"). Each card shows its lines one after another.
stats-framing-opening = Vamos relembrar seu ano em livros.
stats-framing-opening-line = Cada página que você virou está aqui, em algum lugar.
stats-framing-places = Você esteve em lugares que não existem
stats-framing-places-people = e conheceu pessoas que nunca viveram.
stats-framing-rain = Chuva na janela.
stats-framing-rain-cup = Uma xícara esfriando.
stats-framing-rain-page = Só mais uma página.
stats-framing-moments = Em algum lugar destas páginas, você riu alto.
stats-framing-moments-cried = Em algum lugar, você chorou um pouco. Tudo bem.
stats-framing-conversation = Um livro é uma conversa com alguém que você talvez nunca conheça.
stats-framing-conversation-line = Este ano, você ouviu muita gente.
# The line of the card "Conversation" in a year with books of one author.
stats-framing-conversation-one = Este ano, uma só voz teve toda a sua atenção.
stats-framing-closing = Em algum lugar, seu próximo livro favorito já está esperando por você.
stats-framing-closing-line = Ao próximo capítulo.
# The card of the shelf: the breather, then the covers of the year from December back to
# January, then its last words. $month is the month of the first book: "January".
stats-shelf-breath = Respire fundo.
stats-shelf-breath-line = Lembre-⁠se de onde você estava.
stats-shelf-end = Assim foi { $month }.
stats-shelf-end-line = Veja o quanto você avançou.
# The name of a month on the shelf, with the books of the month that the shelf does not
# show: "May · and 3 more".
stats-shelf-month-more = { $month } · e mais { $count }
# The card "Words that stayed with you": one highlight, and its book. $title is the title of
# the book, $author its author.
stats-words-stayed-kicker = Palavras que ficaram com você
stats-words-stayed-book = — { $title }, { $author }
stats-words-stayed-title = — { $title }
# The card "Authors": the number of the authors of the books read in the year.
stats-authors-kicker = Vozes deste ano
stats-authors-headline = autores que você leu
stats-authors-one-headline = autor que você leu
# The line of a year with books of only one author.
stats-authors-only = { $name }, e mais ninguém. Que fidelidade.
stats-authors-two = { $a } e { $b }
stats-authors-three = { $a }, { $b } e { $c }
# The three authors with the most time read, and the others: "Kazuo Ishiguro, Susanna
# Clarke, Ted Chiang, and 20 more".
stats-authors-more = { $names } e mais { $count }
# The pill of the music of the story: the song that plays, and its words for a screen
# reader. The title and the artist are names: keep them.
stats-story-song-title = Bluebonnet
stats-story-song-artist = Kistol
stats-story-song-spoken = Música: Bluebonnet, de Kistol
# The words of the card of the shelf for a screen reader: the months of the shelf.
stats-shelf-spoken = Os livros do seu ano, mês a mês: { $months }.
