## Reading stats and year in review: crates/ryn-ui/src/stats/, crates/ryn-view/src/stats/,
## crates/ryn-api/src/stats.rs, and the boards Stats*.dc.html, LibraryYearCard.dc.html, and
## YearReview*.dc.html of design/quire/.

# The ranges of the stats.
stats-range-week = Settimana
stats-range-month = Mese
stats-range-year = Anno
stats-range-all-time = Da sempre

### The rules of the screens: crates/ryn-view/src/stats/mod.rs.

stats-rules-all-time = Da sempre
stats-rules-this-week = Questa settimana
stats-rules-last-week = Settimana scorsa
stats-rules-monday-to-sunday = Da lunedì a domenica
stats-rules-january-to-december = Da gennaio a dicembre
stats-rules-under-1-min = meno di 1 min
stats-rules-the-week-before = nella settimana precedente
stats-rules-none-yet = Ancora nessuno
stats-rules-no-books-finished = Nessun libro finito
# The line under Streak if there is no streak. "one" is a streak: read 5 minutes in a day to
# start a streak.
stats-rules-read-5-minutes-start-one = Leggi 5 minuti per iniziarne una
stats-rules-books-finished = Libri finiti
# The figure of the page counts of the books finished in the range. Its rule stays: the
# pages of a book count when the book is finished.
stats-rules-pages-read = Pagine dei libri finiti
stats-rules-streak = Serie di giorni
stats-rules-reading-speed = Velocità di lettura
stats-rules-words-per-minute = parole al minuto
stats-rules-average-rating = Valutazione media
stats-rules-no-books-rated = Nessun libro valutato
stats-rules-no-reading-app-yet = Ancora nessuna lettura in { -brand-name }
stats-rules-12-am = 12 a.m.
stats-rules-12-pm = 12 p.m.
stats-rules-your-top-author = il tuo autore più letto
stats-rules-short-story-year = Una breve storia del tuo anno.
stats-rules-hour-of-reading = ora di lettura
stats-rules-hours-of-reading = ore di lettura
stats-rules-minutes-of-reading = minuti di lettura
stats-rules-book-finished = libro finito
stats-rules-books-finished-2 = libri finiti
stats-rules-from-january-to-december = Da gennaio a dicembre
stats-rules-first-book-last = Il tuo primo libro e l’ultimo
stats-rules-your-top-author-2 = Il tuo autore più letto
stats-rules-your-top-genre = Il tuo genere più letto
stats-rules-your-longest-book = Il tuo libro più lungo
stats-rules-your-fastest-finish = La tua lettura più veloce
stats-rules-your-highest-rated = Il libro con la valutazione più alta
stats-rules-your-longest-streak = La tua serie di giorni più lunga
stats-rules-days-in-a-row = giorni di fila
stats-rules-when-you-read = Quando leggi
stats-rules-my-words = Le mie parole
stats-rules-word-you-saved = parola salvata
stats-rules-words-you-saved = parole salvate
stats-rules-year-one-card = Il tuo anno in una scheda
stats-rules-longest-streak = serie di giorni più lunga
stats-rules-top-author = autore più letto
stats-rules-top-genre = genere più letto

### The card of the year in the library (LibraryYearCard.dc.html): crates/ryn-view/src/stats/card.rs.

# The labels of the first and the last book that the user finished in the year, on the card
# "Your first book and your last": "First · finished 3 January".
stats-card-first = Primo
stats-card-last = Ultimo

### The screen Stats (Stats*.dc.html): crates/ryn-ui/src/stats/screen.rs.

stats-screen-stats = Statistiche
stats-screen-this-library = Questa biblioteca
stats-screen-all-libraries = Tutte le biblioteche
# The arrow that goes to the range before: the week, the month, or the year before.
stats-screen-previous = Precedente
# The arrow that goes to the range after: the week, the month, or the year after.
stats-screen-next = Avanti
# The button beside the arrows that goes back to the range that holds today. It shows only
# while the range does not hold today (StatsWeekPast.dc.html).
stats-screen-today = Oggi
stats-screen-time-from-app-reader = Tempo nel lettore di { -brand-name }
stats-screen-books-finished = Libri finiti
stats-screen-top-authors-genres-series = Autori, generi e serie più letti
stats-screen-by-time-read = Per tempo di lettura
stats-screen-by-books-finished = Per libri finiti
stats-screen-top-authors = Autori più letti
stats-screen-top-genres = Generi più letti
stats-screen-top-series = Serie più lette
stats-screen-year-in-review = Riepilogo dell’anno
stats-screen-year-books-card-by-card = Il tuo anno in libri, scheda per scheda
stats-screen-by-hour-day = Per ora del giorno
stats-screen-by-day-week = Per giorno della settimana
# After the time read of the period: "21 h 46 min read".
stats-screen-read = di lettura
# The names of the rows of tabs for a screen reader.
stats-screen-period-tabs = Periodo
stats-screen-scope-tabs = Biblioteche
stats-screen-order-tabs = Ordine delle classifiche
# The description of the tabs By time read and By books finished for a screen reader: Orca
# 46 says no name of a row of tabs, and the heading of the top lists is not on the way of
# Tab.
stats-screen-order-tabs-spoken = L’ordine degli autori, dei generi e delle serie più letti
# The names of the arrows for a screen reader: the period that each arrow goes to.
stats-screen-previous-week = Settimana precedente
stats-screen-previous-month = Mese precedente
stats-screen-previous-year = Anno precedente
stats-screen-next-week = Settimana successiva
stats-screen-next-month = Mese successivo
stats-screen-next-year = Anno successivo

### Year in review (YearReview*.dc.html): crates/ryn-ui/src/stats/story.rs.

stats-story-see-your-year = Guarda il tuo anno
stats-story-not-now = Non ora
stats-story-saved-the-image = Immagine salvata.
stats-story-copied-the-image = Immagine copiata.
stats-story-close-esc = Chiudi · Esc
stats-story-copy-image = Copia immagine
stats-story-save-as-image = Salva come immagine…
# The hint at the bottom of year in review. "move" is to go to the next or the previous card.
# "pause" is to pause and play the story.
stats-story-arrows-move-space-pause-esc-close = ← → per spostarti · Spazio per mettere in pausa · Esc per chiudere
# The names of the buttons of the story for a screen reader, and the key of Close.
stats-story-close = Chiudi
stats-story-key-esc = Esc
stats-story-previous = Scheda precedente
stats-story-next = Scheda successiva
stats-story-pause = Metti in pausa
stats-story-play = Riproduci
stats-story-mute = Disattiva la musica
stats-story-unmute = Attiva la musica
stats-story-key-play = P
stats-story-key-mute = M
stats-story-pause-tip = Metti in pausa · P
stats-story-play-tip = Riproduci · P
stats-story-mute-tip = Disattiva la musica · M
stats-story-unmute-tip = Attiva la musica · M
stats-story-app = { -brand-name }

### The image of a card of year in review: crates/ryn-ui/src/stats/review_image.rs.

stats-image-app = { -brand-name }

### The months, the days, and the texts with an argument of crates/ryn-view/src/stats/mod.rs.

# The name of a month in a date ("20 May 2026", "1–31 May") and in a sentence of the
# stats ("Since May 2026", "in May", "That was May."). A language with cases writes the
# form of a date here: Polish "maja". The month alone is stats-month-alone-1 to -12.
stats-month-1 = gennaio
stats-month-2 = febbraio
stats-month-3 = marzo
stats-month-4 = aprile
stats-month-5 = maggio
stats-month-6 = giugno
stats-month-7 = luglio
stats-month-8 = agosto
stats-month-9 = settembre
stats-month-10 = ottobre
stats-month-11 = novembre
stats-month-12 = dicembre
# The name of a month alone, not in a date or a sentence: the title of a month of the
# stats ("May 2026"), the label of a month on the shelf of year in review ("May"), and the
# months that a screen reader speaks for the shelf. A language with cases writes the
# nominative here: Polish "maj", not "maja". In most languages it is the word of
# stats-month-1 to -12.
stats-month-alone-1 = gennaio
stats-month-alone-2 = febbraio
stats-month-alone-3 = marzo
stats-month-alone-4 = aprile
stats-month-alone-5 = maggio
stats-month-alone-6 = giugno
stats-month-alone-7 = luglio
stats-month-alone-8 = agosto
stats-month-alone-9 = settembre
stats-month-alone-10 = ottobre
stats-month-alone-11 = novembre
stats-month-alone-12 = dicembre
# The title of a month of the stats: "May 2026". $month is stats-month-alone-1 to -12.
stats-month-title = { $month } { $year }
stats-month-short-1 = gen
stats-month-short-2 = feb
stats-month-short-3 = mar
stats-month-short-4 = apr
stats-month-short-5 = mag
stats-month-short-6 = giu
stats-month-short-7 = lug
stats-month-short-8 = ago
stats-month-short-9 = set
stats-month-short-10 = ott
stats-month-short-11 = nov
stats-month-short-12 = dic
# The label of each month under the bars of the story card of the busiest month:
# the first letter of the month, "J F M A M J J A S O N D". 1 is January.
stats-month-letter-1 = G
stats-month-letter-2 = F
stats-month-letter-3 = M
stats-month-letter-4 = A
stats-month-letter-5 = M
stats-month-letter-6 = G
stats-month-letter-7 = L
stats-month-letter-8 = A
stats-month-letter-9 = S
stats-month-letter-10 = O
stats-month-letter-11 = N
stats-month-letter-12 = D
# The days of the week under the bars of Week. 0 is Monday.
stats-weekday-short-0 = Lun
stats-weekday-short-1 = Mar
stats-weekday-short-2 = Mer
stats-weekday-short-3 = Gio
stats-weekday-short-4 = Ven
stats-weekday-short-5 = Sab
stats-weekday-short-6 = Dom
# The caption of the chart of the days. $weekday is 0 for Monday.
stats-most-on = Più spesso { $weekday ->
    [0] il lunedì
    [1] il martedì
    [2] il mercoledì
    [3] il giovedì
    [4] il venerdì
    [5] il sabato
   *[6] la domenica
}
# A time: "45 min", "2 h", "1 h 30 min".
stats-time-minutes = { $minutes } min
stats-time-hours = { $hours } h
stats-time-hours-minutes = { $hours } h { $minutes } min
stats-books = { $count ->
    [one] 1 libro
    [many] { $count } di libri
   *[other] { $count } libri
}
stats-days = { $count ->
    [one] 1 giorno
    [many] { $count } di giorni
   *[other] { $count } giorni
}
# A time in words: $shown is the count with a thousands separator.
stats-hours = { $count ->
    [one] 1 ora
    [many] { $shown } di ore
   *[other] { $shown } ore
}
stats-minutes = { $count ->
    [one] 1 minuto
    [many] { $count } di minuti
   *[other] { $count } minuti
}
stats-since-month = Da { $month } { $year }
stats-since-year = Dal { $year }
stats-daily-average = Media giornaliera: { $time }
stats-monthly-average = Media mensile: { $time }
# The range before the range of the stats, after "Up from 3": "in October", "in 2025".
stats-in-month = in { $month }
stats-in-year = nel { $year }
# The lines of the figures. $when is "the week before", stats-in-month, or stats-in-year.
stats-up-from = In aumento rispetto a { $before } { $when }
stats-down-from = In calo rispetto a { $before } { $when }
stats-as-many-as = Come { $when }
# $range is week, month, year, or all.
stats-none-this = Niente { $range ->
    [week] questa settimana
    [month] questo mese
    [year] quest’anno
   *[all] finora
}
stats-not-enough = Lettura insufficiente { $range ->
    [week] questa settimana
    [month] questo mese
    [year] quest’anno
   *[all] finora
}
stats-no-finished = Nessun libro finito { $range ->
    [week] questa settimana
    [month] questo mese
    [year] quest’anno
   *[all] finora
}.
stats-no-reading = Nessuna lettura in { -brand-name } { $range ->
    [week] questa settimana
    [month] questo mese
    [year] quest’anno
   *[all] finora
}
# The line under Pages of finished books: "391,000 words", "391,000 words in 3 of 4 books",
# "In 4 books" (the pages come from these books), "In 3 of 4 books". $counted and $paged are
# numbers; $books is a text of stats-books.
stats-words = { $words } parole
stats-words-in = { $words } parole in { $counted } su { $books }
stats-in-books = In { $books }
stats-in-some-books = In { $paged } su { $books }
stats-longest-span = La più lunga: { $days } · { $span }
stats-longest = La più lunga: { $days }
# The line of Streak when the range has no streak, while a streak goes on today: the figure
# is the streak of today (StatsWeekPast.dc.html). $range is week, month, year, or all.
stats-longest-none = La più lunga { $range ->
    [week] questa settimana
    [month] questo mese
    [year] quest’anno
   *[all] finora
}: nessuna
stats-rated = Hai valutato { $books }
# A large number of words: "1.2 million". It is $words of stats-words and stats-words-in,
# directly before the word "words": "1.2 million words".
stats-million = { $value } milioni di
stats-finished-on = Finito: { $date }
# The button at the head of Books finished: it opens the library on the tab Read, with all
# the finished books of every range (the status Read), not only the books of the range.
stats-all-finished-books = Tutti i libri finiti
# An hour of the day on a 12-hour clock: $hour is 1 to 11. stats-rules-12-am and
# stats-rules-12-pm are the hours 0 and 12. stats-most-at and stats-busiest-line show it.
stats-hour-am = { $hour } a.m.
stats-hour-pm = { $hour } p.m.
stats-most-at = Più spesso: { $hour }
stats-undated = { $dated } dal lettore di { -brand-name } per mese e { $undated } dal Kobo senza data. Le barre mostrano il tempo con una data.
# In the place of the empty chart of All time when all the time read comes from the Kobo
# without a date (StatsAllKobo.dc.html).
stats-undated-only = { $undated } dal Kobo senza data. Le barre mostrano solo il tempo dal lettore di { -brand-name }.
# Under the chart of Week, Month, and Year when the range has no time from the reader and the
# library has time from the Kobo without a date (StatsWeekPast.dc.html).
stats-undated-elsewhere = Il tempo dal Kobo non ha date, quindi lo conta solo “Da sempre”.
# The card of year in review over the library: "12 books, 40 hours for an average reader,
# and your top author. A short story of your year." The time is the time that an average
# reader takes for the books finished in the year, not the time read.
stats-list-and = { $rest } e { $last }
stats-card-line = { $list }. Una breve storia del tuo anno.
# A part of stats-card-line: $time is a text of stats-hours or stats-minutes.
stats-card-time-average = { $time } per un lettore medio
stats-year-label = { $year } in libri
stats-year-title = Il tuo { $year } in libri
# The place of a card in the story: "3 of 11".
stats-card-place = { $index } di { $count }

### The words of Stats for a screen reader: crates/ryn-view/src/stats/mod.rs.

# The period that Stats shows: "October 2026, 1–31 October". $title is the title of the
# period, and $sub the line under it.
stats-period-spoken = { $title }, { $sub }
# A time read in words, with hours and minutes: "69 hours 23 minutes".
stats-hours-minutes-spoken = { $hours ->
    [one] 1 ora
    [many] { $hours } di ore
   *[other] { $hours } ore
} e { $minutes ->
    [one] 1 minuto
    [many] { $minutes } di minuti
   *[other] { $minutes } minuti
}
# A rating in words. $full is the number of whole stars, and $half is yes or no.
stats-rating-spoken = { $half ->
    [yes] { $full ->
        [0] mezza stella
        [one] 1 stella e mezza
        [many] { $full } di stelle e mezza
       *[other] { $full } stelle e mezza
    }
   *[no] { $full ->
        [one] 1 stella
        [many] { $full } di stelle
       *[other] { $full } stelle
    }
}
# A book of Books finished: "Dune, finished 1 March 2024, 5 stars". $rating is a text of
# stats-rating-spoken.
stats-finished-spoken = { $title }, finito il giorno { $date }
stats-finished-rated-spoken = { $title }, finito il giorno { $date }, { $rating }
# A book of Books finished with its page count: "Walden, finished 30 November 2025, 352
# pages, 5 stars". $pages is a number, and $shown is $pages with a thousands separator.
stats-finished-paged-spoken = { $title }, finito il giorno { $date }, { $pages ->
    [one] 1 pagina
    [many] { $shown } di pagine
   *[other] { $shown } pagine
}
stats-finished-paged-rated-spoken = { $title }, finito il giorno { $date }, { $pages ->
    [one] 1 pagina
    [many] { $shown } di pagine
   *[other] { $shown } pagine
}, { $rating }
# The books finished for a screen reader: the name of the group of their tiles, and the
# description of the first tile, with the keys of the group.
stats-finished-group-spoken = Libri finiti, prima i più recenti
stats-finished-keys-spoken = I tasti freccia passano da un libro all’altro.
# The keys of a tile of the books finished, after stats-finished-keys-spoken.
stats-finished-open-spoken = A capo apre la pagina del libro e il tasto Menu ne apre le azioni.
# The description of the first tile of several: $arrows is stats-finished-keys-spoken, and
# $open is stats-finished-open-spoken.
stats-finished-tile-keys-spoken = { $arrows } { $open }
# A row of a top list: "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished".
# $time is a time in words, and $books counts the books finished in the period.
stats-top-spoken = { $place }. { $name }: { $time } di lettura, { $books ->
    [one] 1 libro finito
    [many] { $books } di libri finiti
   *[other] { $books } libri finiti
}
# What Stats counted in the period: "21 hours read, 1 book finished, 880 pages of finished
# books". The pages are those of the figure Pages of finished books. $time is a time in
# words, $books and $pages are numbers, and $shown is $pages with a thousands separator.
stats-summary-spoken = { $time } di lettura, { $books ->
    [one] 1 libro finito
    [many] { $books } di libri finiti
   *[other] { $books } libri finiti
}, { $pages ->
    [one] 1 pagina di libri finiti
    [many] { $shown } di pagine di libri finiti
   *[other] { $shown } pagine di libri finiti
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
stats-story-keys-space-pauses-spoken = La storia scorre da sola: ogni scheda resta visibile per qualche secondo. Freccia sinistra e freccia destra passano da una scheda all’altra. Spazio o P mette in pausa e riprende la storia, e M disattiva la musica. Esc chiude.
# The description of the first row of a top list for a screen reader: the keys of the list.
stats-top-keys-spoken = Freccia su e freccia giù passano da una voce all’altra dell’elenco.

### The cards of year in review.

stats-review-kicker = { $year } in libri
# The line of the card of the time, under "214 hours of reading". The time is the time that
# an average reader takes for the books finished in the year, not the time read. $books is
# the number of books finished, and $shown the number with a thousands separator. $count is
# the number of pages, and $pages the number with a thousands separator.
stats-totals-average-pages = È il tempo che un lettore medio impiega per { $books ->
    [one] il tuo libro e { $count ->
        [one] la sua unica pagina
        [many] le sue { $pages } di pagine
       *[other] le sue { $pages } pagine
    }
    [many] i tuoi { $shown } di libri e { $count ->
        [one] la loro unica pagina
        [many] le loro { $pages } di pagine
       *[other] le loro { $pages } pagine
    }
   *[other] i tuoi { $shown } libri e { $count ->
        [one] la loro unica pagina
        [many] le loro { $pages } di pagine
       *[other] le loro { $pages } pagine
    }
}.
stats-totals-average = È il tempo che un lettore medio impiega per { $books ->
    [one] il tuo libro
    [many] i tuoi { $shown } di libri
   *[other] i tuoi { $shown } libri
}.
# The pages of the year: $count is the number, and $pages the number with a thousands
# separator.
stats-totals-pages = In tutto, { $count ->
    [one] 1 pagina
    [many] { $pages } di pagine
   *[other] { $pages } pagine
}.
# The line under the name of the top author. "their books" are the books of that author
# finished in the year: "22 hours for an average reader, with 4 of their books". $time is
# the time that an average reader takes for them: a text of stats-hours, or of stats-minutes
# under an hour.
stats-author-average = { $time } per un lettore medio, con { $books } dei suoi libri
stats-author-finished = Hai finito { $books } dei suoi libri
# The line under the top genre: its share of the time that an average reader takes for the
# books finished in the year. $books is a text of stats-books.
stats-genre-average = { $share }% del tuo tempo per un lettore medio, in { $books }
# The line under a top genre without a finished book: stats-genre-average without its count.
stats-genre-average-time = { $share }% del tuo tempo per un lettore medio
stats-genre-finished = { $share }% dei libri che hai finito
stats-longest-book-pages = pagine di { $title }
stats-fastest-on = il giorno { $date }
stats-fastest-from-to = dal giorno { $from } al giorno { $to }
stats-fastest-headline = { $days ->
    [one] giorno
    [many] giorni
   *[other] giorni
} per { $title }
stats-fastest-pages = { $pages } pagine, { $when }
stats-fastest-read = Letto { $when }
# The other books with the highest rating: "★★★★★ · and 2 more books with 5 stars".
stats-rated-others = { $stars } · e { $count ->
    [one] 1 altro libro
    [many] altri { $count } di libri
   *[other] altri { $count } libri
} con { $rating }
# The rating after "with" in stats-rated-others: "4¼ stars", "4½ stars", "4¾ stars",
# "5 stars".
stats-stars-half = { $full }½ stelle
stats-stars-quarter = { $full }¼ stelle
stats-stars-three-quarters = { $full }¾ stelle
stats-stars = { $count ->
    [one] 1 stella
    [many] { $count } di stelle
   *[other] { $count } stelle
}
stats-streak-line = Dal giorno { $from } al giorno { $to }, almeno 5 minuti al giorno
stats-busiest-month = Il tuo mese più intenso è stato { $month }
# The line under the busiest month: $time is the time read in the reader in that month
# ("31 hours"), not an estimate.
stats-busiest-line-reader = { $time } nel lettore di { -brand-name }. L’ora in cui hai letto di più: { $hour }
stats-read-most-at = L’ora in cui hai letto di più: { $hour }
stats-first-word-in = La tua prima è stata “{ $word }”, nel libro { $title }
stats-first-word = La tua prima è stata “{ $word }”
# The labels of the figures of the summary card, under their values. "214 h for an average
# reader" is the time that an average reader takes for the books finished in the year.
stats-summary-average = per un lettore medio
stats-summary-pages = pagine
# The name of the file of the image of the summary card.
stats-image-name = { -brand-name } { $year } in libri.png
# The captions of the books on the cards: "First · finished 3 January".
stats-card-finished-label = { $label } · finito: { $date }
stats-card-finished = Finito: { $date }
# The error if the image of the summary card does not save.
# $reason is the message of the fault, or shared-choose-another-folder.
stats-story-not-saved = L’immagine non è stata salvata. { $reason }
# The error if the image of the summary card does not go on the clipboard.
stats-story-not-copied = L’immagine non è stata copiata. Riprova.
# What a screen reader hears after "See your year" of the card of the library: what the story
# holds, where the other years are, and the key that goes there. $year is the year of the
# story: "2026". $back is Shift+Tab on Linux. The sidebar comes last in the Tab order, and
# readers took the status tabs of the library for the sidebar.
stats-story-see-your-year-spoken = La storia delle tue letture nel { $year }. Statistiche, nella barra laterale, mostra ogni anno e i libri finiti: { $back } dalla ricerca torna indietro nella barra laterale fino a Statistiche.
# The framing cards of year in review: words without figures, the same for each reader
# (docs/reading/stats.md, "The cards"). Each card shows its lines one after another.
stats-framing-opening = Ripercorriamo il tuo anno in libri.
stats-framing-opening-line = Ogni pagina che hai girato è qui, da qualche parte.
stats-framing-places = Hai visitato luoghi che non esistono
stats-framing-places-people = e conosciuto persone mai vissute.
stats-framing-rain = La pioggia sui vetri.
stats-framing-rain-cup = Una tazza che si raffredda.
stats-framing-rain-page = Ancora una pagina.
stats-framing-moments = Da qualche parte, in queste pagine, hai riso ad alta voce.
stats-framing-moments-cried = Da qualche parte, hai pianto un po’. Va bene così.
stats-framing-conversation = Un libro è una conversazione con qualcuno che forse non incontrerai mai.
stats-framing-conversation-line = Quest’anno hai ascoltato tante persone.
# The line of the card "Conversation" in a year with books of one author.
stats-framing-conversation-one = Quest’anno una sola voce ha avuto tutta la tua attenzione.
stats-framing-closing = Da qualche parte, il tuo prossimo libro preferito ti sta già aspettando.
stats-framing-closing-line = Al prossimo capitolo.
# The card of the shelf: the breather, then the covers of the year from December back to
# January, then its last words. $month is the month of the first book: "January".
stats-shelf-breath = Prendi fiato.
stats-shelf-breath-line = Ricorda dov’eri.
stats-shelf-end = Era { $month }.
stats-shelf-end-line = Guarda quanta strada hai fatto.
# The name of a month on the shelf, with the books of the month that the shelf does not
# show: "May · and 3 more".
stats-shelf-month-more = { $month } · { $count ->
    [one] e un altro
    [many] e altri { $count }
   *[other] e altri { $count }
}
# The card "Words that stayed with you": one highlight, and its book. $title is the title of
# the book, $author its author.
stats-words-stayed-kicker = Parole che ti sono rimaste dentro
stats-words-stayed-book = — { $title }, { $author }
stats-words-stayed-title = — { $title }
# The card "Authors": the number of the authors of the books read in the year.
stats-authors-kicker = Le voci di quest’anno
stats-authors-headline = autori che hai letto
stats-authors-one-headline = autore che hai letto
# The line of a year with books of only one author.
stats-authors-only = { $name }, e nessun altro. Che fedeltà.
stats-authors-two = { $a } e { $b }
stats-authors-three = { $a }, { $b } e { $c }
# The three authors with the most time read, and the others: "Kazuo Ishiguro, Susanna
# Clarke, Ted Chiang, and 20 more".
stats-authors-more = { $names } { $count ->
    [one] e un altro
    [many] e altri { $count }
   *[other] e altri { $count }
}
# The pill of the music of the story: the song that plays, and its words for a screen
# reader. The title and the artist are names: keep them.
stats-story-song-title = Bluebonnet
stats-story-song-artist = Kistol
stats-story-song-spoken = Musica: Bluebonnet di Kistol
# The words of the card of the shelf for a screen reader: the months of the shelf.
stats-shelf-spoken = I libri del tuo anno, mese per mese: { $months }.
