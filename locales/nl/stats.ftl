## Reading stats and year in review: crates/ryn-ui/src/stats/, crates/ryn-view/src/stats/,
## crates/ryn-api/src/stats.rs, and the boards Stats*.dc.html, LibraryYearCard.dc.html, and
## YearReview*.dc.html of design/quire/.

# The ranges of the stats.
stats-range-week = Week
stats-range-month = Maand
stats-range-year = Jaar
stats-range-all-time = Altijd

### The rules of the screens: crates/ryn-view/src/stats/mod.rs.

stats-rules-all-time = Altijd
stats-rules-this-week = Deze week
stats-rules-last-week = Vorige week
stats-rules-monday-to-sunday = Maandag tot en met zondag
stats-rules-january-to-december = Januari tot en met december
stats-rules-under-1-min = minder dan 1 min
stats-rules-the-week-before = in de week ervoor
stats-rules-none-yet = Nog geen
stats-rules-no-books-finished = Geen boeken uitgelezen
# The line under Streak if there is no streak. "one" is a streak: read 5 minutes in a day to
# start a streak.
stats-rules-read-5-minutes-start-one = Lees 5 minuten om er een te beginnen
stats-rules-books-finished = Uitgelezen boeken
# The figure of the page counts of the books finished in the range. Its rule stays: the
# pages of a book count when the book is finished.
stats-rules-pages-read = Pagina’s van uitgelezen boeken
stats-rules-streak = Reeks
stats-rules-reading-speed = Leessnelheid
stats-rules-words-per-minute = woorden per minuut
stats-rules-average-rating = Gemiddelde beoordeling
stats-rules-no-books-rated = Geen boeken beoordeeld
stats-rules-no-reading-app-yet = Nog niet gelezen in { -brand-name }
stats-rules-12-am = 0 uur
stats-rules-12-pm = 12 uur
stats-rules-your-top-author = je meest gelezen auteur
stats-rules-short-story-year = Je jaar in een kort verhaal.
stats-rules-hour-of-reading = uur leestijd
stats-rules-hours-of-reading = uur leestijd
stats-rules-minutes-of-reading = minuten leestijd
stats-rules-book-finished = boek uitgelezen
stats-rules-books-finished-2 = boeken uitgelezen
stats-rules-from-january-to-december = Van januari tot en met december
stats-rules-first-book-last = Je eerste en je laatste boek
stats-rules-your-top-author-2 = Je meest gelezen auteur
stats-rules-your-top-genre = Je meest gelezen genre
stats-rules-your-longest-book = Je langste boek
stats-rules-your-fastest-finish = Je snelst uitgelezen boek
stats-rules-your-highest-rated = Je hoogst beoordeelde boek
stats-rules-your-longest-streak = Je langste reeks
stats-rules-days-in-a-row = dagen op rij
stats-rules-when-you-read = Wanneer je las
stats-rules-my-words = Mijn woorden
stats-rules-word-you-saved = woord dat je bewaarde
stats-rules-words-you-saved = woorden die je bewaarde
stats-rules-year-one-card = Je jaar op één kaart
stats-rules-longest-streak = langste reeks
stats-rules-top-author = meest gelezen auteur
stats-rules-top-genre = meest gelezen genre

### The card of the year in the library (LibraryYearCard.dc.html): crates/ryn-view/src/stats/card.rs.

# The labels of the first and the last book that the user finished in the year, on the card
# "Your first book and your last": "First · finished 3 January".
stats-card-first = Eerste
stats-card-last = Laatste

### The screen Stats (Stats*.dc.html): crates/ryn-ui/src/stats/screen.rs.

stats-screen-stats = Statistieken
stats-screen-this-library = Deze bibliotheek
stats-screen-all-libraries = Alle bibliotheken
# The arrow that goes to the range before: the week, the month, or the year before.
stats-screen-previous = Vorige
# The arrow that goes to the range after: the week, the month, or the year after.
stats-screen-next = Volgende
# The button beside the arrows that goes back to the range that holds today. It shows only
# while the range does not hold today (StatsWeekPast.dc.html).
stats-screen-today = Vandaag
stats-screen-time-from-app-reader = Tijd uit de leesweergave van { -brand-name }
stats-screen-books-finished = Uitgelezen boeken
stats-screen-top-authors-genres-series = Meest gelezen auteurs, genres en series
stats-screen-by-time-read = Op leestijd
stats-screen-by-books-finished = Op uitgelezen boeken
stats-screen-top-authors = Meest gelezen auteurs
stats-screen-top-genres = Meest gelezen genres
stats-screen-top-series = Meest gelezen series
stats-screen-year-in-review = Jaaroverzicht
stats-screen-year-books-card-by-card = Je jaar in boeken, kaart voor kaart
stats-screen-by-hour-day = Per uur van de dag
stats-screen-by-day-week = Per dag van de week
# After the time read of the period: "21 h 46 min read".
stats-screen-read = gelezen
# The names of the rows of tabs for a screen reader.
stats-screen-period-tabs = Periode
stats-screen-scope-tabs = Bibliotheken
stats-screen-order-tabs = Volgorde van de toplijsten
# The description of the tabs By time read and By books finished for a screen reader: Orca
# 46 says no name of a row of tabs, and the heading of the top lists is not on the way of
# Tab.
stats-screen-order-tabs-spoken = De volgorde van de meest gelezen auteurs, genres en series
# The names of the arrows for a screen reader: the period that each arrow goes to.
stats-screen-previous-week = Vorige week
stats-screen-previous-month = Vorige maand
stats-screen-previous-year = Vorig jaar
stats-screen-next-week = Volgende week
stats-screen-next-month = Volgende maand
stats-screen-next-year = Volgend jaar

### Year in review (YearReview*.dc.html): crates/ryn-ui/src/stats/story.rs.

stats-story-see-your-year = Bekijk je jaar
stats-story-not-now = Niet nu
stats-story-saved-the-image = Afbeelding bewaard.
stats-story-copied-the-image = Afbeelding gekopieerd.
stats-story-close-esc = Sluit · Esc
stats-story-copy-image = Kopieer afbeelding
stats-story-save-as-image = Bewaar als afbeelding…
# The hint at the bottom of year in review. "move" is to go to the next or the previous card.
# "pause" is to pause and play the story.
stats-story-arrows-move-space-pause-esc-close = ← → om te bladeren · spatiebalk om te pauzeren · Esc om te sluiten
# The names of the buttons of the story for a screen reader, and the key of Close.
stats-story-close = Sluit
stats-story-key-esc = Esc
stats-story-previous = Vorige kaart
stats-story-next = Volgende kaart
stats-story-pause = Pauzeer
stats-story-play = Speel af
stats-story-mute = Demp de muziek
stats-story-unmute = Schakel de muziek in
stats-story-key-play = P
stats-story-key-mute = M
stats-story-pause-tip = Pauzeer · P
stats-story-play-tip = Speel af · P
stats-story-mute-tip = Demp de muziek · M
stats-story-unmute-tip = Schakel de muziek in · M
stats-story-app = { -brand-name }

### The image of a card of year in review: crates/ryn-ui/src/stats/review_image.rs.

stats-image-app = { -brand-name }

### The months, the days, and the texts with an argument of crates/ryn-view/src/stats/mod.rs.

# The name of a month in a date ("20 May 2026", "1–31 May") and in a sentence of the
# stats ("Since May 2026", "in May", "That was May."). A language with cases writes the
# form of a date here: Polish "maja". The month alone is stats-month-alone-1 to -12.
stats-month-1 = januari
stats-month-2 = februari
stats-month-3 = maart
stats-month-4 = april
stats-month-5 = mei
stats-month-6 = juni
stats-month-7 = juli
stats-month-8 = augustus
stats-month-9 = september
stats-month-10 = oktober
stats-month-11 = november
stats-month-12 = december
# The name of a month alone, not in a date or a sentence: the title of a month of the
# stats ("May 2026"), the label of a month on the shelf of year in review ("May"), and the
# months that a screen reader speaks for the shelf. A language with cases writes the
# nominative here: Polish "maj", not "maja". In most languages it is the word of
# stats-month-1 to -12.
stats-month-alone-1 = januari
stats-month-alone-2 = februari
stats-month-alone-3 = maart
stats-month-alone-4 = april
stats-month-alone-5 = mei
stats-month-alone-6 = juni
stats-month-alone-7 = juli
stats-month-alone-8 = augustus
stats-month-alone-9 = september
stats-month-alone-10 = oktober
stats-month-alone-11 = november
stats-month-alone-12 = december
# The title of a month of the stats: "May 2026". $month is stats-month-alone-1 to -12.
stats-month-title = { $month } { $year }
stats-month-short-1 = jan
stats-month-short-2 = feb
stats-month-short-3 = mrt
stats-month-short-4 = apr
stats-month-short-5 = mei
stats-month-short-6 = jun
stats-month-short-7 = jul
stats-month-short-8 = aug
stats-month-short-9 = sep
stats-month-short-10 = okt
stats-month-short-11 = nov
stats-month-short-12 = dec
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
stats-weekday-short-0 = ma
stats-weekday-short-1 = di
stats-weekday-short-2 = wo
stats-weekday-short-3 = do
stats-weekday-short-4 = vr
stats-weekday-short-5 = za
stats-weekday-short-6 = zo
# The caption of the chart of the days. $weekday is 0 for Monday.
stats-most-on = Het meest op { $weekday ->
    [0] maandag
    [1] dinsdag
    [2] woensdag
    [3] donderdag
    [4] vrijdag
    [5] zaterdag
   *[6] zondag
}
# A time: "45 min", "2 h", "1 h 30 min".
stats-time-minutes = { $minutes } min
stats-time-hours = { $hours } u
stats-time-hours-minutes = { $hours } u { $minutes } min
stats-books = { $count ->
    [one] 1 boek
   *[other] { $count } boeken
}
stats-days = { $count ->
    [one] 1 dag
   *[other] { $count } dagen
}
# A time in words: $shown is the count with a thousands separator.
stats-hours = { $count ->
    [one] 1 uur
   *[other] { $shown } uur
}
stats-minutes = { $count ->
    [one] 1 minuut
   *[other] { $count } minuten
}
stats-since-month = Sinds { $month } { $year }
stats-since-year = Sinds { $year }
stats-daily-average = Gemiddeld { $time } per dag
stats-monthly-average = Gemiddeld { $time } per maand
# The range before the range of the stats, after "Up from 3": "in October", "in 2025".
stats-in-month = in { $month }
stats-in-year = in { $year }
# The lines of the figures. $when is "the week before", stats-in-month, or stats-in-year.
stats-up-from = Meer dan de { $before } { $when }
stats-down-from = Minder dan de { $before } { $when }
stats-as-many-as = Evenveel als { $when }
# $range is week, month, year, or all.
stats-none-this = { $range ->
    [week] Deze week
    [month] Deze maand
    [year] Dit jaar
   *[all] Nog
} geen
stats-not-enough = { $range ->
    [week] Deze week
    [month] Deze maand
    [year] Dit jaar
   *[all] Nog
} te weinig gelezen
stats-no-finished = { $range ->
    [week] Deze week
    [month] Deze maand
    [year] Dit jaar
   *[all] Nog
} geen boeken uitgelezen.
stats-no-reading = { $range ->
    [week] Deze week
    [month] Deze maand
    [year] Dit jaar
   *[all] Nog
} niet gelezen in { -brand-name }
# The line under Pages of finished books: "391,000 words", "391,000 words in 3 of 4 books",
# "In 4 books" (the pages come from these books), "In 3 of 4 books". $counted and $paged are
# numbers; $books is a text of stats-books.
stats-words = { $words } woorden
stats-words-in = { $words } woorden in { $counted } van { $books }
stats-in-books = In { $books }
stats-in-some-books = In { $paged } van { $books }
stats-longest-span = Langste: { $days } · { $span }
stats-longest = Langste: { $days }
# The line of Streak when the range has no streak, while a streak goes on today: the figure
# is the streak of today (StatsWeekPast.dc.html). $range is week, month, year, or all.
stats-longest-none = Langste { $range ->
    [week] deze week
    [month] deze maand
    [year] dit jaar
   *[all] ooit
}: geen
stats-rated = { $books } beoordeeld
# A large number of words: "1.2 million". It is $words of stats-words and stats-words-in,
# directly before the word "words": "1.2 million words".
stats-million = { $value } miljoen
stats-finished-on = Uitgelezen op { $date }
# The button at the head of Books finished: it opens the library on the tab Read, with all
# the finished books of every range (the status Read), not only the books of the range.
stats-all-finished-books = Alle uitgelezen boeken
# An hour of the day on a 12-hour clock: $hour is 1 to 11. stats-rules-12-am and
# stats-rules-12-pm are the hours 0 and 12. stats-most-at and stats-busiest-line show it.
stats-hour-am = { $hour } uur
stats-hour-pm = { $hour } p.m.
stats-most-at = Het meest om { $hour }
stats-undated = { $dated } uit de leesweergave van { -brand-name } per maand en { $undated } van de Kobo zonder datum. De staven tonen de tijd met een datum.
# In the place of the empty chart of All time when all the time read comes from the Kobo
# without a date (StatsAllKobo.dc.html).
stats-undated-only = { $undated } van de Kobo zonder datum. De staven tonen alleen de tijd uit de leesweergave van { -brand-name }.
# Under the chart of Week, Month, and Year when the range has no time from the reader and the
# library has time from the Kobo without a date (StatsWeekPast.dc.html).
stats-undated-elsewhere = De tijd van de Kobo heeft geen datums, dus alleen ‘Altijd’ telt die mee.
# The card of year in review over the library: "12 books, 40 hours for an average reader,
# and your top author. A short story of your year." The time is the time that an average
# reader takes for the books finished in the year, not the time read.
stats-list-and = { $rest } en { $last }
stats-card-line = { $list }. Je jaar in een kort verhaal.
# A part of stats-card-line: $time is a text of stats-hours or stats-minutes.
stats-card-time-average = { $time } voor een gemiddelde lezer
stats-year-label = { $year } in boeken
stats-year-title = Je { $year } in boeken
# The place of a card in the story: "3 of 11".
stats-card-place = { $index } van { $count }

### The words of Stats for a screen reader: crates/ryn-view/src/stats/mod.rs.

# The period that Stats shows: "October 2026, 1–31 October". $title is the title of the
# period, and $sub the line under it.
stats-period-spoken = { $title }, { $sub }
# A time read in words, with hours and minutes: "69 hours 23 minutes".
stats-hours-minutes-spoken = { $hours ->
    [one] 1 uur
   *[other] { $hours } uur
} { $minutes ->
    [one] 1 minuut
   *[other] { $minutes } minuten
}
# A rating in words. $full is the number of whole stars, and $half is yes or no.
stats-rating-spoken = { $half ->
    [yes] { $full ->
        [0] een halve ster
        [one] anderhalve ster
       *[other] { $full } en een halve ster
    }
   *[no] { $full ->
        [one] 1 ster
       *[other] { $full } sterren
    }
}
# A book of Books finished: "Dune, finished 1 March 2024, 5 stars". $rating is a text of
# stats-rating-spoken.
stats-finished-spoken = { $title }, uitgelezen op { $date }
stats-finished-rated-spoken = { $title }, uitgelezen op { $date }, { $rating }
# A book of Books finished with its page count: "Walden, finished 30 November 2025, 352
# pages, 5 stars". $pages is a number, and $shown is $pages with a thousands separator.
stats-finished-paged-spoken = { $title }, uitgelezen op { $date }, { $pages ->
    [one] 1 pagina
   *[other] { $shown } pagina’s
}
stats-finished-paged-rated-spoken = { $title }, uitgelezen op { $date }, { $pages ->
    [one] 1 pagina
   *[other] { $shown } pagina’s
}, { $rating }
# The books finished for a screen reader: the name of the group of their tiles, and the
# description of the first tile, with the keys of the group.
stats-finished-group-spoken = Uitgelezen boeken, nieuwste eerst
stats-finished-keys-spoken = Met de pijltoetsen ga je van boek naar boek.
# The keys of a tile of the books finished, after stats-finished-keys-spoken.
stats-finished-open-spoken = De Return-toets opent het boekoverzicht, en de menutoets opent de acties van het boek.
# The description of the first tile of several: $arrows is stats-finished-keys-spoken, and
# $open is stats-finished-open-spoken.
stats-finished-tile-keys-spoken = { $arrows } { $open }
# A row of a top list: "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished".
# $time is a time in words, and $books counts the books finished in the period.
stats-top-spoken = { $place }. { $name }: { $time } gelezen, { $books ->
    [one] 1 boek uitgelezen
   *[other] { $books } boeken uitgelezen
}
# What Stats counted in the period: "21 hours read, 1 book finished, 880 pages of finished
# books". The pages are those of the figure Pages of finished books. $time is a time in
# words, $books and $pages are numbers, and $shown is $pages with a thousands separator.
stats-summary-spoken = { $time } gelezen, { $books ->
    [one] 1 boek uitgelezen
   *[other] { $books } boeken uitgelezen
}, { $pages ->
    [one] 1 pagina van uitgelezen boeken
   *[other] { $shown } pagina’s van uitgelezen boeken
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
stats-story-keys-space-pauses-spoken = Het verhaal speelt vanzelf af: elke kaart blijft een paar seconden staan. Met de pijltoetsen links en rechts ga je van kaart naar kaart. Met de spatiebalk of P pauzeer je het verhaal of speel je het verder af, en met M demp je de muziek. Met de Esc-toets sluit je het verhaal.
# The description of the first row of a top list for a screen reader: the keys of the list.
stats-top-keys-spoken = Met de pijltoetsen omhoog en omlaag ga je door de lijst.

### The cards of year in review.

stats-review-kicker = { $year } in boeken
# The line of the card of the time, under "214 hours of reading". The time is the time that
# an average reader takes for the books finished in the year, not the time read. $books is
# the number of books finished, and $shown the number with a thousands separator. $count is
# the number of pages, and $pages the number with a thousands separator.
stats-totals-average-pages = Zo lang doet een gemiddelde lezer over { $books ->
    [one] je boek van { $count ->
        [one] 1 pagina
       *[other] { $pages } pagina’s
    }
   *[other] je { $shown } boeken met samen { $count ->
        [one] 1 pagina
       *[other] { $pages } pagina’s
    }
}.
stats-totals-average = Zo lang doet een gemiddelde lezer over { $books ->
    [one] je boek
   *[other] je { $shown } boeken
}.
# The pages of the year: $count is the number, and $pages the number with a thousands
# separator.
stats-totals-pages = Dat { $count ->
    [one] is 1 pagina
   *[other] zijn { $pages } pagina’s
}.
# The line under the name of the top author. "their books" are the books of that author
# finished in the year: "22 hours for an average reader, with 4 of their books". $time is
# the time that an average reader takes for them: a text of stats-hours, or of stats-minutes
# under an hour.
stats-author-average = { $time } voor een gemiddelde lezer, met { $books } van de boeken van deze auteur
stats-author-finished = { $books } van de boeken van deze auteur uitgelezen
# The line under the top genre: its share of the time that an average reader takes for the
# books finished in the year. $books is a text of stats-books.
stats-genre-average = { $share }% van je tijd voor een gemiddelde lezer, in { $books }
# The line under a top genre without a finished book: stats-genre-average without its count.
stats-genre-average-time = { $share }% van je tijd voor een gemiddelde lezer
stats-genre-finished = { $share }% van de boeken die je uitlas
stats-longest-book-pages = pagina’s van { $title }
stats-fastest-on = op { $date }
stats-fastest-from-to = van { $from } tot { $to }
stats-fastest-headline = { $days ->
    [one] dag
   *[other] dagen
} over { $title }
stats-fastest-pages = { $pages } pagina’s, { $when }
stats-fastest-read = Gelezen { $when }
# The other books with the highest rating: "★★★★★ · and 2 more books with 5 stars".
stats-rated-others = { $stars } · en nog { $count } { $count ->
    [one] boek
   *[other] boeken
} met { $rating }
# The rating after "with" in stats-rated-others: "4¼ stars", "4½ stars", "4¾ stars",
# "5 stars".
stats-stars-half = { $full }½ sterren
stats-stars-quarter = { $full }¼ sterren
stats-stars-three-quarters = { $full }¾ sterren
stats-stars = { $count ->
    [one] 1 ster
   *[other] { $count } sterren
}
stats-streak-line = Van { $from } tot { $to }, elke dag minstens 5 minuten
stats-busiest-month = Je drukste leesmaand was { $month }
# The line under the busiest month: $time is the time read in the reader in that month
# ("31 hours"), not an estimate.
stats-busiest-line-reader = { $time } in de leesweergave van { -brand-name }. En om { $hour } las je het meest.
stats-read-most-at = Je las het meest om { $hour }
stats-first-word-in = Je eerste was ‘{ $word }’, in { $title }
stats-first-word = Je eerste was ‘{ $word }’
# The labels of the figures of the summary card, under their values. "214 h for an average
# reader" is the time that an average reader takes for the books finished in the year.
stats-summary-average = voor een gemiddelde lezer
stats-summary-pages = pagina’s
# The name of the file of the image of the summary card.
stats-image-name = { -brand-name } { $year } in boeken.png
# The captions of the books on the cards: "First · finished 3 January".
stats-card-finished-label = { $label } · uitgelezen op { $date }
stats-card-finished = Uitgelezen op { $date }
# The error if the image of the summary card does not save.
# $reason is the message of the fault, or shared-choose-another-folder.
stats-story-not-saved = De afbeelding is niet bewaard. { $reason }
# The error if the image of the summary card does not go on the clipboard.
stats-story-not-copied = De afbeelding is niet gekopieerd. Probeer het opnieuw.
# What a screen reader hears after "See your year" of the card of the library: what the story
# holds, where the other years are, and the key that goes there. $year is the year of the
# story: "2026". $back is Shift+Tab on Linux. The sidebar comes last in the Tab order, and
# readers took the status tabs of the library for the sidebar.
stats-story-see-your-year-spoken = Het verhaal van wat je las in { $year }. Elk jaar en de uitgelezen boeken staan in Statistieken, in de navigatiekolom: met { $back } vanuit het zoekveld ga je via de navigatiekolom terug naar Statistieken.
# The framing cards of year in review: words without figures, the same for each reader
# (docs/reading/stats.md, "The cards"). Each card shows its lines one after another.
stats-framing-opening = Laten we terugkijken op je jaar in boeken.
stats-framing-opening-line = Elke pagina die je omsloeg, staat hier ergens.
stats-framing-places = Je bent op plekken geweest die niet bestaan,
stats-framing-places-people = en hebt mensen ontmoet die nooit hebben geleefd.
stats-framing-rain = Regen tegen het raam.
stats-framing-rain-cup = Een kopje dat koud wordt.
stats-framing-rain-page = Nog één pagina.
stats-framing-moments = Ergens in deze pagina’s heb je hardop gelachen.
stats-framing-moments-cried = Ergens heb je een traantje gelaten. Dat mag.
stats-framing-conversation = Een boek is een gesprek met iemand die je misschien nooit ontmoet.
stats-framing-conversation-line = Dit jaar heb je naar veel mensen geluisterd.
# The line of the card "Conversation" in a year with books of one author.
stats-framing-conversation-one = Dit jaar had één stem je volle aandacht.
stats-framing-closing = Ergens ligt je volgende lievelingsboek al op je te wachten.
stats-framing-closing-line = Op naar het volgende hoofdstuk.
# The card of the shelf: the breather, then the covers of the year from December back to
# January, then its last words. $month is the month of the first book: "January".
stats-shelf-breath = Haal even adem.
stats-shelf-breath-line = Denk terug aan waar je was.
stats-shelf-end = Dat was { $month }.
stats-shelf-end-line = Kijk eens hoe ver je bent gekomen.
# The name of a month on the shelf, with the books of the month that the shelf does not
# show: "May · and 3 more".
stats-shelf-month-more = { $month } · en nog { $count }
# The card "Words that stayed with you": one highlight, and its book. $title is the title of
# the book, $author its author.
stats-words-stayed-kicker = Woorden die je bijbleven
stats-words-stayed-book = — { $title }, { $author }
stats-words-stayed-title = — { $title }
# The card "Authors": the number of the authors of the books read in the year.
stats-authors-kicker = Stemmen van dit jaar
stats-authors-headline = auteurs die je las
stats-authors-one-headline = auteur die je las
# The line of a year with books of only one author.
stats-authors-only = { $name }, en verder niemand. Trouw.
stats-authors-two = { $a } en { $b }
stats-authors-three = { $a }, { $b } en { $c }
# The three authors with the most time read, and the others: "Kazuo Ishiguro, Susanna
# Clarke, Ted Chiang, and 20 more".
stats-authors-more = { $names } en nog { $count }
# The pill of the music of the story: the song that plays, and its words for a screen
# reader. The title and the artist are names: keep them.
stats-story-song-title = Bluebonnet
stats-story-song-artist = Kistol
stats-story-song-spoken = Muziek: Bluebonnet van Kistol
# The words of the card of the shelf for a screen reader: the months of the shelf.
stats-shelf-spoken = De boeken van je jaar, maand voor maand: { $months }.
