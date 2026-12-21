## Reading stats and year in review: crates/ryn-ui/src/stats/, crates/ryn-view/src/stats/,
## crates/ryn-api/src/stats.rs, and the boards Stats*.dc.html, LibraryYearCard.dc.html, and
## YearReview*.dc.html of design/quire/.

# The ranges of the stats.
stats-range-week = Semana
stats-range-month = Mes
stats-range-year = Año
stats-range-all-time = Todo

### The rules of the screens: crates/ryn-view/src/stats/mod.rs.

stats-rules-all-time = Todo el historial
stats-rules-this-week = Esta semana
stats-rules-last-week = La semana pasada
stats-rules-monday-to-sunday = De lunes a domingo
stats-rules-january-to-december = De enero a diciembre
stats-rules-under-1-min = menos de 1 min
stats-rules-the-week-before = la semana anterior
stats-rules-none-yet = Ninguno aún
stats-rules-no-books-finished = Ningún libro terminado
# The line under Streak if there is no streak. "one" is a streak: read 5 minutes in a day to
# start a streak.
stats-rules-read-5-minutes-start-one = Lee 5 minutos para empezar una
stats-rules-books-finished = Libros terminados
# The figure of the page counts of the books finished in the range. Its rule stays: the
# pages of a book count when the book is finished.
stats-rules-pages-read = Páginas de libros terminados
stats-rules-streak = Racha
stats-rules-reading-speed = Velocidad de lectura
stats-rules-words-per-minute = palabras por minuto
stats-rules-average-rating = Valoración promedio
stats-rules-no-books-rated = Ningún libro valorado
stats-rules-no-reading-app-yet = Aún no hay lectura en { -brand-name }
stats-rules-12-am = 12 a. m.
stats-rules-12-pm = 12 p. m.
stats-rules-your-top-author = tu autor más leído
stats-rules-short-story-year = Una breve historia de tu año.
stats-rules-hour-of-reading = hora de lectura
stats-rules-hours-of-reading = horas de lectura
stats-rules-minutes-of-reading = minutos de lectura
stats-rules-book-finished = libro terminado
stats-rules-books-finished-2 = libros terminados
stats-rules-from-january-to-december = De enero a diciembre
stats-rules-first-book-last = Tu primer libro y el último
stats-rules-your-top-author-2 = Tu autor más leído
stats-rules-your-top-genre = Tu género más leído
stats-rules-your-longest-book = Tu libro más largo
stats-rules-your-fastest-finish = Tu lectura más rápida
stats-rules-your-highest-rated = Tu libro mejor valorado
stats-rules-your-longest-streak = Tu racha más larga
stats-rules-days-in-a-row = días seguidos
stats-rules-when-you-read = Cuándo lees
stats-rules-my-words = Mis palabras
stats-rules-word-you-saved = palabra guardada
stats-rules-words-you-saved = palabras guardadas
stats-rules-year-one-card = Tu año en una tarjeta
stats-rules-longest-streak = racha más larga
stats-rules-top-author = autor más leído
stats-rules-top-genre = género más leído

### The card of the year in the library (LibraryYearCard.dc.html): crates/ryn-view/src/stats/card.rs.

# The labels of the first and the last book that the user finished in the year, on the card
# "Your first book and your last": "First · finished 3 January".
stats-card-first = Primero
stats-card-last = Último

### The screen Stats (Stats*.dc.html): crates/ryn-ui/src/stats/screen.rs.

stats-screen-stats = Estadísticas
stats-screen-this-library = Esta biblioteca
stats-screen-all-libraries = Todas las bibliotecas
# The arrow that goes to the range before: the week, the month, or the year before.
stats-screen-previous = Anterior
# The arrow that goes to the range after: the week, the month, or the year after.
stats-screen-next = Siguiente
# The button beside the arrows that goes back to the range that holds today. It shows only
# while the range does not hold today (StatsWeekPast.dc.html).
stats-screen-today = Hoy
stats-screen-time-from-app-reader = Tiempo del lector de { -brand-name }
stats-screen-books-finished = Libros terminados
stats-screen-top-authors-genres-series = Autores, géneros y series más leídos
stats-screen-by-time-read = Por tiempo de lectura
stats-screen-by-books-finished = Por libros terminados
stats-screen-top-authors = Autores más leídos
stats-screen-top-genres = Géneros más leídos
stats-screen-top-series = Series más leídas
stats-screen-year-in-review = Resumen del año
stats-screen-year-books-card-by-card = Tu año en libros, tarjeta a tarjeta
stats-screen-by-hour-day = Por hora del día
stats-screen-by-day-week = Por día de la semana
# After the time read of the period: "21 h 46 min read".
stats-screen-read = de lectura
# The names of the rows of tabs for a screen reader.
stats-screen-period-tabs = Periodo
stats-screen-scope-tabs = Bibliotecas
stats-screen-order-tabs = Orden de las listas de los más leídos
# The description of the tabs By time read and By books finished for a screen reader: Orca
# 46 says no name of a row of tabs, and the heading of the top lists is not on the way of
# Tab.
stats-screen-order-tabs-spoken = El orden de los autores, géneros y series más leídos
# The names of the arrows for a screen reader: the period that each arrow goes to.
stats-screen-previous-week = Semana anterior
stats-screen-previous-month = Mes anterior
stats-screen-previous-year = Año anterior
stats-screen-next-week = Semana siguiente
stats-screen-next-month = Mes siguiente
stats-screen-next-year = Año siguiente

### Year in review (YearReview*.dc.html): crates/ryn-ui/src/stats/story.rs.

stats-story-see-your-year = Ver tu año
stats-story-not-now = Ahora no
stats-story-saved-the-image = Imagen guardada.
stats-story-copied-the-image = Imagen copiada.
stats-story-close-esc = Cerrar · Esc
stats-story-copy-image = Copiar imagen
stats-story-save-as-image = Guardar como imagen…
# The hint at the bottom of year in review. "move" is to go to the next or the previous card.
# "pause" is to pause and play the story.
stats-story-arrows-move-space-pause-esc-close = ← → para moverte · Espacio para pausar · Esc para cerrar
# The names of the buttons of the story for a screen reader, and the key of Close.
stats-story-close = Cerrar
stats-story-key-esc = Esc
stats-story-previous = Tarjeta anterior
stats-story-next = Tarjeta siguiente
stats-story-pause = Pausar
stats-story-play = Reproducir
stats-story-mute = Silenciar la música
stats-story-unmute = Activar la música
stats-story-key-play = P
stats-story-key-mute = M
stats-story-pause-tip = Pausar · P
stats-story-play-tip = Reproducir · P
stats-story-mute-tip = Silenciar la música · M
stats-story-unmute-tip = Activar la música · M
stats-story-app = { -brand-name }

### The image of a card of year in review: crates/ryn-ui/src/stats/review_image.rs.

stats-image-app = { -brand-name }

### The months, the days, and the texts with an argument of crates/ryn-view/src/stats/mod.rs.

# The name of a month in a date ("20 May 2026", "1–31 May") and in a sentence of the
# stats ("Since May 2026", "in May", "That was May."). A language with cases writes the
# form of a date here: Polish "maja". The month alone is stats-month-alone-1 to -12.
stats-month-1 = enero
stats-month-2 = febrero
stats-month-3 = marzo
stats-month-4 = abril
stats-month-5 = mayo
stats-month-6 = junio
stats-month-7 = julio
stats-month-8 = agosto
stats-month-9 = septiembre
stats-month-10 = octubre
stats-month-11 = noviembre
stats-month-12 = diciembre
# The name of a month alone, not in a date or a sentence: the title of a month of the
# stats ("May 2026"), the label of a month on the shelf of year in review ("May"), and the
# months that a screen reader speaks for the shelf. A language with cases writes the
# nominative here: Polish "maj", not "maja". In most languages it is the word of
# stats-month-1 to -12.
stats-month-alone-1 = enero
stats-month-alone-2 = febrero
stats-month-alone-3 = marzo
stats-month-alone-4 = abril
stats-month-alone-5 = mayo
stats-month-alone-6 = junio
stats-month-alone-7 = julio
stats-month-alone-8 = agosto
stats-month-alone-9 = septiembre
stats-month-alone-10 = octubre
stats-month-alone-11 = noviembre
stats-month-alone-12 = diciembre
# The title of a month of the stats: "May 2026". $month is stats-month-alone-1 to -12.
stats-month-title = { $month } de { $year }
stats-month-short-1 = ene
stats-month-short-2 = feb
stats-month-short-3 = mar
stats-month-short-4 = abr
stats-month-short-5 = may
stats-month-short-6 = jun
stats-month-short-7 = jul
stats-month-short-8 = ago
stats-month-short-9 = sept
stats-month-short-10 = oct
stats-month-short-11 = nov
stats-month-short-12 = dic
# The label of each month under the bars of the story card of the busiest month:
# the first letter of the month, "J F M A M J J A S O N D". 1 is January.
stats-month-letter-1 = E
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
stats-weekday-short-0 = Lun
stats-weekday-short-1 = Mar
stats-weekday-short-2 = Mié
stats-weekday-short-3 = Jue
stats-weekday-short-4 = Vie
stats-weekday-short-5 = Sáb
stats-weekday-short-6 = Dom
# The caption of the chart of the days. $weekday is 0 for Monday.
stats-most-on = Sobre todo los { $weekday ->
    [0] lunes
    [1] martes
    [2] miércoles
    [3] jueves
    [4] viernes
    [5] sábados
   *[6] domingos
}
# A time: "45 min", "2 h", "1 h 30 min".
stats-time-minutes = { $minutes } min
stats-time-hours = { $hours } h
stats-time-hours-minutes = { $hours } h { $minutes } min
stats-books = { $count ->
    [one] 1 libro
    [many] { $count } de libros
   *[other] { $count } libros
}
stats-days = { $count ->
    [one] 1 día
    [many] { $count } de días
   *[other] { $count } días
}
# A time in words: $shown is the count with a thousands separator.
stats-hours = { $count ->
    [one] 1 hora
    [many] { $shown } de horas
   *[other] { $shown } horas
}
stats-minutes = { $count ->
    [one] 1 minuto
    [many] { $count } de minutos
   *[other] { $count } minutos
}
stats-since-month = Desde { $month } de { $year }
stats-since-year = Desde { $year }
stats-daily-average = Promedio diario: { $time }
stats-monthly-average = Promedio mensual: { $time }
# The range before the range of the stats, after "Up from 3": "in October", "in 2025".
stats-in-month = en { $month }
stats-in-year = en { $year }
# The lines of the figures. $when is "the week before", stats-in-month, or stats-in-year.
stats-up-from = Más que { $when } ({ $before })
stats-down-from = Menos que { $when } ({ $before })
stats-as-many-as = Igual que { $when }
# $range is week, month, year, or all.
stats-none-this = Nada { $range ->
    [week] esta semana
    [month] este mes
    [year] este año
   *[all] aún
}
stats-not-enough = No hay lectura suficiente { $range ->
    [week] esta semana
    [month] este mes
    [year] este año
   *[all] aún
}
stats-no-finished = Ningún libro terminado { $range ->
    [week] esta semana
    [month] este mes
    [year] este año
   *[all] aún
}.
stats-no-reading = No hay lectura en { -brand-name } { $range ->
    [week] esta semana
    [month] este mes
    [year] este año
   *[all] aún
}
# The line under Pages of finished books: "391,000 words", "391,000 words in 3 of 4 books",
# "In 4 books" (the pages come from these books), "In 3 of 4 books". $counted and $paged are
# numbers; $books is a text of stats-books.
stats-words = { $words } palabras
stats-words-in = { $words } palabras en { $counted } de { $books }
stats-in-books = En { $books }
stats-in-some-books = En { $paged } de { $books }
stats-longest-span = La más larga: { $days } · { $span }
stats-longest = La más larga: { $days }
# The line of Streak when the range has no streak, while a streak goes on today: the figure
# is the streak of today (StatsWeekPast.dc.html). $range is week, month, year, or all.
stats-longest-none = La más larga { $range ->
    [week] esta semana
    [month] este mes
    [year] este año
   *[all] de todo el historial
}: ninguna
stats-rated = Con valoración: { $books }
# A large number of words: "1.2 million". It is $words of stats-words and stats-words-in,
# directly before the word "words": "1.2 million words".
stats-million = { $value } millones de
stats-finished-on = Terminado el { $date }
# The button at the head of Books finished: it opens the library on the tab Read, with all
# the finished books of every range (the status Read), not only the books of the range.
stats-all-finished-books = Todos los libros terminados
# An hour of the day on a 12-hour clock: $hour is 1 to 11. stats-rules-12-am and
# stats-rules-12-pm are the hours 0 and 12. stats-most-at and stats-busiest-line show it.
stats-hour-am = { $hour } a. m.
stats-hour-pm = { $hour } p. m.
stats-most-at = Hora de más lectura: { $hour }
stats-undated = { $dated } del lector de { -brand-name } por mes y { $undated } del Kobo sin fecha. Las barras muestran el tiempo con fecha.
# In the place of the empty chart of All time when all the time read comes from the Kobo
# without a date (StatsAllKobo.dc.html).
stats-undated-only = { $undated } del Kobo sin fecha. Las barras muestran solo el tiempo del lector de { -brand-name }.
# Under the chart of Week, Month, and Year when the range has no time from the reader and the
# library has time from the Kobo without a date (StatsWeekPast.dc.html).
stats-undated-elsewhere = El tiempo del Kobo no tiene fechas, así que solo cuenta en Todo.
# The card of year in review over the library: "12 books, 40 hours for an average reader,
# and your top author. A short story of your year." The time is the time that an average
# reader takes for the books finished in the year, not the time read.
stats-list-and = { $rest } y { $last }
stats-card-line = { $list }. Una breve historia de tu año.
# A part of stats-card-line: $time is a text of stats-hours or stats-minutes.
stats-card-time-average = { $time } para un lector promedio
stats-year-label = { $year } en libros
stats-year-title = Tu { $year } en libros
# The place of a card in the story: "3 of 11".
stats-card-place = { $index } de { $count }

### The words of Stats for a screen reader: crates/ryn-view/src/stats/mod.rs.

# The period that Stats shows: "October 2026, 1–31 October". $title is the title of the
# period, and $sub the line under it.
stats-period-spoken = { $title }, { $sub }
# A time read in words, with hours and minutes: "69 hours 23 minutes".
stats-hours-minutes-spoken = { $hours ->
    [one] 1 hora
    [many] { $hours } de horas
   *[other] { $hours } horas
} y { $minutes ->
    [one] 1 minuto
    [many] { $minutes } de minutos
   *[other] { $minutes } minutos
}
# A rating in words. $full is the number of whole stars, and $half is yes or no.
stats-rating-spoken = { $half ->
    [yes] { $full ->
        [0] media estrella
        [one] 1 estrella y media
        [many] { $full } de estrellas y media
       *[other] { $full } estrellas y media
    }
   *[no] { $full ->
        [one] 1 estrella
        [many] { $full } de estrellas
       *[other] { $full } estrellas
    }
}
# A book of Books finished: "Dune, finished 1 March 2024, 5 stars". $rating is a text of
# stats-rating-spoken.
stats-finished-spoken = { $title }, terminado el { $date }
stats-finished-rated-spoken = { $title }, terminado el { $date }, { $rating }
# A book of Books finished with its page count: "Walden, finished 30 November 2025, 352
# pages, 5 stars". $pages is a number, and $shown is $pages with a thousands separator.
stats-finished-paged-spoken = { $title }, terminado el { $date }, { $pages ->
    [one] 1 página
    [many] { $shown } de páginas
   *[other] { $shown } páginas
}
stats-finished-paged-rated-spoken = { $title }, terminado el { $date }, { $pages ->
    [one] 1 página
    [many] { $shown } de páginas
   *[other] { $shown } páginas
}, { $rating }
# The books finished for a screen reader: the name of the group of their tiles, and the
# description of the first tile, with the keys of the group.
stats-finished-group-spoken = Libros terminados, los más recientes primero
stats-finished-keys-spoken = Las teclas de flecha van de libro en libro.
# The keys of a tile of the books finished, after stats-finished-keys-spoken.
stats-finished-open-spoken = Retorno abre la ficha del libro y la tecla Menú abre sus acciones.
# The description of the first tile of several: $arrows is stats-finished-keys-spoken, and
# $open is stats-finished-open-spoken.
stats-finished-tile-keys-spoken = { $arrows } { $open }
# A row of a top list: "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished".
# $time is a time in words, and $books counts the books finished in the period.
stats-top-spoken = { $place }. { $name }: { $time } de lectura, { $books ->
    [one] 1 libro terminado
    [many] { $books } de libros terminados
   *[other] { $books } libros terminados
}
# What Stats counted in the period: "21 hours read, 1 book finished, 880 pages of finished
# books". The pages are those of the figure Pages of finished books. $time is a time in
# words, $books and $pages are numbers, and $shown is $pages with a thousands separator.
stats-summary-spoken = { $time } de lectura, { $books ->
    [one] 1 libro terminado
    [many] { $books } de libros terminados
   *[other] { $books } libros terminados
}, { $pages ->
    [one] 1 página de libros terminados
    [many] { $shown } de páginas de libros terminados
   *[other] { $shown } páginas de libros terminados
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
stats-story-keys-space-pauses-spoken = La historia avanza sola: cada tarjeta se muestra unos segundos. Las teclas de flecha izquierda y derecha pasan de una tarjeta a otra. Espacio o P pausa y reanuda la historia, y M silencia la música. Escape la cierra.
# The description of the first row of a top list for a screen reader: the keys of the list.
stats-top-keys-spoken = Las teclas de flecha arriba y abajo recorren la lista.

### The cards of year in review.

stats-review-kicker = { $year } en libros
# The line of the card of the time, under "214 hours of reading". The time is the time that
# an average reader takes for the books finished in the year, not the time read. $books is
# the number of books finished, and $shown the number with a thousands separator. $count is
# the number of pages, and $pages the number with a thousands separator.
stats-totals-average-pages = Es lo que tarda un lector promedio en leer { $books ->
    [one] tu libro, de { $count ->
        [one] 1 página
        [many] { $pages } de páginas
       *[other] { $pages } páginas
    }
    [many] tus { $shown } de libros, { $count ->
        [one] 1 página
        [many] { $pages } de páginas
       *[other] { $pages } páginas
    } en total
   *[other] tus { $shown } libros, { $count ->
        [one] 1 página
        [many] { $pages } de páginas
       *[other] { $pages } páginas
    } en total
}.
stats-totals-average = Es lo que tarda un lector promedio en leer { $books ->
    [one] tu libro
    [many] tus { $shown } de libros
   *[other] tus { $shown } libros
}.
# The pages of the year: $count is the number, and $pages the number with a thousands
# separator.
stats-totals-pages = En total, { $count ->
    [one] 1 página
    [many] { $pages } de páginas
   *[other] { $pages } páginas
}.
# The line under the name of the top author. "their books" are the books of that author
# finished in the year: "22 hours for an average reader, with 4 of their books". $time is
# the time that an average reader takes for them: a text of stats-hours, or of stats-minutes
# under an hour.
stats-author-average = { $time } para un lector promedio, con { $books } de sus libros
stats-author-finished = Terminaste { $books } de sus libros
# The line under the top genre: its share of the time that an average reader takes for the
# books finished in the year. $books is a text of stats-books.
stats-genre-average = { $share } % de tu tiempo para un lector promedio, en { $books }
# The line under a top genre without a finished book: stats-genre-average without its count.
stats-genre-average-time = { $share } % de tu tiempo para un lector promedio
stats-genre-finished = { $share } % de los libros que terminaste
stats-longest-book-pages = páginas de { $title }
stats-fastest-on = el { $date }
stats-fastest-from-to = del { $from } al { $to }
stats-fastest-headline = { $days ->
    [one] día
    [many] días
   *[other] días
} para { $title }
stats-fastest-pages = { $pages } páginas, { $when }
stats-fastest-read = Leído { $when }
# The other books with the highest rating: "★★★★★ · and 2 more books with 5 stars".
stats-rated-others = { $stars } · y { $count } { $count ->
    [one] libro más
    [many] de libros más
   *[other] libros más
} con { $rating }
# The rating after "with" in stats-rated-others: "4¼ stars", "4½ stars", "4¾ stars",
# "5 stars".
stats-stars-half = { $full }½ estrellas
stats-stars-quarter = { $full }¼ estrellas
stats-stars-three-quarters = { $full }¾ estrellas
stats-stars = { $count ->
    [one] 1 estrella
    [many] { $count } de estrellas
   *[other] { $count } estrellas
}
stats-streak-line = Del { $from } al { $to }, al menos 5 minutos cada día
stats-busiest-month = Tu mes de más lectura: { $month }
# The line under the busiest month: $time is the time read in the reader in that month
# ("31 hours"), not an estimate.
stats-busiest-line-reader = { $time } en el lector de { -brand-name }. Y tu hora de más lectura: { $hour }
stats-read-most-at = Tu hora de más lectura: { $hour }
stats-first-word-in = La primera fue “{ $word }”, en { $title }
stats-first-word = La primera fue “{ $word }”
# The labels of the figures of the summary card, under their values. "214 h for an average
# reader" is the time that an average reader takes for the books finished in the year.
stats-summary-average = para un lector promedio
stats-summary-pages = páginas
# The name of the file of the image of the summary card.
stats-image-name = { -brand-name } { $year } en libros.png
# The captions of the books on the cards: "First · finished 3 January".
stats-card-finished-label = { $label } · terminado el { $date }
stats-card-finished = Terminado el { $date }
# The error if the image of the summary card does not save.
# $reason is the message of the fault, or shared-choose-another-folder.
stats-story-not-saved = No se guardó la imagen. { $reason }
# The error if the image of the summary card does not go on the clipboard.
stats-story-not-copied = No se copió la imagen. Vuelve a intentarlo.
# What a screen reader hears after "See your year" of the card of the library: what the story
# holds, where the other years are, and the key that goes there. $year is the year of the
# story: "2026". $back is Shift+Tab on Linux. The sidebar comes last in the Tab order, and
# readers took the status tabs of the library for the sidebar.
stats-story-see-your-year-spoken = La historia de tu lectura en { $year }. Estadísticas, en la barra lateral, muestra cada año y los libros terminados: { $back } desde la búsqueda vuelve por la barra lateral hasta Estadísticas.
# The framing cards of year in review: words without figures, the same for each reader
# (docs/reading/stats.md, "The cards"). Each card shows its lines one after another.
stats-framing-opening = Repasemos tu año en libros.
stats-framing-opening-line = Cada página que pasaste está aquí, en algún lugar.
stats-framing-places = Estuviste en lugares que no existen
stats-framing-places-people = y conociste a personas que nunca vivieron.
stats-framing-rain = Lluvia en la ventana.
stats-framing-rain-cup = Una taza que se enfría.
stats-framing-rain-page = Una página más.
stats-framing-moments = En algún lugar de estas páginas, te reíste a carcajadas.
stats-framing-moments-cried = En algún momento, lloraste un poco. Está permitido.
stats-framing-conversation = Un libro es una conversación con alguien a quien quizá nunca conozcas.
stats-framing-conversation-line = Este año escuchaste a mucha gente.
# The line of the card "Conversation" in a year with books of one author.
stats-framing-conversation-one = Este año, una sola voz tuvo toda tu atención.
stats-framing-closing = En algún lugar, tu próximo libro favorito ya te está esperando.
stats-framing-closing-line = Por el próximo capítulo.
# The card of the shelf: the breather, then the covers of the year from December back to
# January, then its last words. $month is the month of the first book: "January".
stats-shelf-breath = Respira hondo.
stats-shelf-breath-line = Recuerda dónde estabas.
stats-shelf-end = Eso fue { $month }.
stats-shelf-end-line = Mira todo lo que avanzaste.
# The name of a month on the shelf, with the books of the month that the shelf does not
# show: "May · and 3 more".
stats-shelf-month-more = { $month } · y { $count } más
# The card "Words that stayed with you": one highlight, and its book. $title is the title of
# the book, $author its author.
stats-words-stayed-kicker = Palabras que se quedaron contigo
stats-words-stayed-book = — { $title }, { $author }
stats-words-stayed-title = — { $title }
# The card "Authors": the number of the authors of the books read in the year.
stats-authors-kicker = Voces de este año
stats-authors-headline = autores leídos
stats-authors-one-headline = autor leído
# The line of a year with books of only one author.
stats-authors-only = { $name }, y nadie más. Fiel.
stats-authors-two = { $a } y { $b }
stats-authors-three = { $a }, { $b } y { $c }
# The three authors with the most time read, and the others: "Kazuo Ishiguro, Susanna
# Clarke, Ted Chiang, and 20 more".
stats-authors-more = { $names } y { $count } más
# The pill of the music of the story: the song that plays, and its words for a screen
# reader. The title and the artist are names: keep them.
stats-story-song-title = Bluebonnet
stats-story-song-artist = Kistol
stats-story-song-spoken = Música: Bluebonnet de Kistol
# The words of the card of the shelf for a screen reader: the months of the shelf.
stats-shelf-spoken = Los libros de tu año, mes a mes: { $months }.
