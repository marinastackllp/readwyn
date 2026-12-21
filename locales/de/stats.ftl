## Reading stats and year in review: crates/ryn-ui/src/stats/, crates/ryn-view/src/stats/,
## crates/ryn-api/src/stats.rs, and the boards Stats*.dc.html, LibraryYearCard.dc.html, and
## YearReview*.dc.html of design/quire/.

# The ranges of the stats.
stats-range-week = Woche
stats-range-month = Monat
stats-range-year = Jahr
stats-range-all-time = Gesamt

### The rules of the screens: crates/ryn-view/src/stats/mod.rs.

stats-rules-all-time = Gesamt
stats-rules-this-week = Diese Woche
stats-rules-last-week = Letzte Woche
stats-rules-monday-to-sunday = Montag bis Sonntag
stats-rules-january-to-december = Januar bis Dezember
stats-rules-under-1-min = unter 1 Min.
stats-rules-the-week-before = in der Woche davor
stats-rules-none-yet = Noch keine
stats-rules-no-books-finished = Keine Bücher ausgelesen
# The line under Streak if there is no streak. "one" is a streak: read 5 minutes in a day to
# start a streak.
stats-rules-read-5-minutes-start-one = Lies 5 Minuten, um eine Serie zu starten
stats-rules-books-finished = Ausgelesene Bücher
# The figure of the page counts of the books finished in the range. Its rule stays: the
# pages of a book count when the book is finished.
stats-rules-pages-read = Seiten ausgelesener Bücher
stats-rules-streak = Serie
stats-rules-reading-speed = Lesegeschwindigkeit
stats-rules-words-per-minute = Wörter pro Minute
stats-rules-average-rating = Durchschnittliche Bewertung
stats-rules-no-books-rated = Keine Bücher bewertet
stats-rules-no-reading-app-yet = Bisher nichts in { -brand-name } gelesen
stats-rules-12-am = 0 Uhr
stats-rules-12-pm = 12 Uhr
stats-rules-your-top-author = dein meistgelesener Autor
stats-rules-short-story-year = Eine kurze Geschichte deines Jahres.
stats-rules-hour-of-reading = Stunde Lesezeit
stats-rules-hours-of-reading = Stunden Lesezeit
stats-rules-minutes-of-reading = Minuten Lesezeit
stats-rules-book-finished = Buch ausgelesen
stats-rules-books-finished-2 = Bücher ausgelesen
stats-rules-from-january-to-december = Von Januar bis Dezember
stats-rules-first-book-last = Dein erstes Buch und dein letztes
stats-rules-your-top-author-2 = Dein meistgelesener Autor
stats-rules-your-top-genre = Dein meistgelesenes Genre
stats-rules-your-longest-book = Dein längstes Buch
stats-rules-your-fastest-finish = Am schnellsten ausgelesen
stats-rules-your-highest-rated = Am besten bewertet
stats-rules-your-longest-streak = Deine längste Serie
stats-rules-days-in-a-row = Tage in Folge
stats-rules-when-you-read = Wann du liest
stats-rules-my-words = Meine Wörter
stats-rules-word-you-saved = gespeichertes Wort
stats-rules-words-you-saved = gespeicherte Wörter
stats-rules-year-one-card = Dein Jahr auf einer Karte
stats-rules-longest-streak = längste Serie
stats-rules-top-author = meistgelesener Autor
stats-rules-top-genre = meistgelesenes Genre

### The card of the year in the library (LibraryYearCard.dc.html): crates/ryn-view/src/stats/card.rs.

# The labels of the first and the last book that the user finished in the year, on the card
# "Your first book and your last": "First · finished 3 January".
stats-card-first = Erstes
stats-card-last = Letztes

### The screen Stats (Stats*.dc.html): crates/ryn-ui/src/stats/screen.rs.

stats-screen-stats = Statistik
stats-screen-this-library = Diese Bibliothek
stats-screen-all-libraries = Alle Bibliotheken
# The arrow that goes to the range before: the week, the month, or the year before.
stats-screen-previous = Vorheriger Zeitraum
# The arrow that goes to the range after: the week, the month, or the year after.
stats-screen-next = Nächster Zeitraum
# The button beside the arrows that goes back to the range that holds today. It shows only
# while the range does not hold today (StatsWeekPast.dc.html).
stats-screen-today = Heute
stats-screen-time-from-app-reader = Zeit aus der Leseansicht von { -brand-name }
stats-screen-books-finished = Ausgelesene Bücher
stats-screen-top-authors-genres-series = Meistgelesene Autoren, Genres und Reihen
stats-screen-by-time-read = Nach Lesezeit
stats-screen-by-books-finished = Nach ausgelesenen Büchern
stats-screen-top-authors = Meistgelesene Autoren
stats-screen-top-genres = Meistgelesene Genres
stats-screen-top-series = Meistgelesene Reihen
stats-screen-year-in-review = Jahresrückblick
stats-screen-year-books-card-by-card = Dein Jahr in Büchern, Karte für Karte
stats-screen-by-hour-day = Nach Uhrzeit
stats-screen-by-day-week = Nach Wochentag
# After the time read of the period: "21 h 46 min read".
stats-screen-read = gelesen
# The names of the rows of tabs for a screen reader.
stats-screen-period-tabs = Zeitraum
stats-screen-scope-tabs = Bibliotheken
stats-screen-order-tabs = Reihenfolge der Ranglisten
# The description of the tabs By time read and By books finished for a screen reader: Orca
# 46 says no name of a row of tabs, and the heading of the top lists is not on the way of
# Tab.
stats-screen-order-tabs-spoken = Die Reihenfolge der meistgelesenen Autoren, Genres und Reihen
# The names of the arrows for a screen reader: the period that each arrow goes to.
stats-screen-previous-week = Vorherige Woche
stats-screen-previous-month = Vorheriger Monat
stats-screen-previous-year = Vorheriges Jahr
stats-screen-next-week = Nächste Woche
stats-screen-next-month = Nächster Monat
stats-screen-next-year = Nächstes Jahr

### Year in review (YearReview*.dc.html): crates/ryn-ui/src/stats/story.rs.

stats-story-see-your-year = Dein Jahr ansehen
stats-story-not-now = Nicht jetzt
stats-story-saved-the-image = Bild gespeichert.
stats-story-copied-the-image = Bild kopiert.
stats-story-close-esc = Schließen · Esc
stats-story-copy-image = Bild kopieren
stats-story-save-as-image = Als Bild speichern …
# The hint at the bottom of year in review. "move" is to go to the next or the previous card.
# "pause" is to pause and play the story.
stats-story-arrows-move-space-pause-esc-close = ← → zum Wechseln · Leertaste zum Pausieren · Esc zum Schließen
# The names of the buttons of the story for a screen reader, and the key of Close.
stats-story-close = Schließen
stats-story-key-esc = Esc
stats-story-previous = Vorherige Karte
stats-story-next = Nächste Karte
stats-story-pause = Pausieren
stats-story-play = Wiedergeben
stats-story-mute = Musik stummschalten
stats-story-unmute = Musik einschalten
stats-story-key-play = P
stats-story-key-mute = M
stats-story-pause-tip = Pausieren · P
stats-story-play-tip = Wiedergeben · P
stats-story-mute-tip = Musik stummschalten · M
stats-story-unmute-tip = Musik einschalten · M
stats-story-app = { -brand-name }

### The image of a card of year in review: crates/ryn-ui/src/stats/review_image.rs.

stats-image-app = { -brand-name }

### The months, the days, and the texts with an argument of crates/ryn-view/src/stats/mod.rs.

# The name of a month in a date ("20 May 2026", "1–31 May") and in a sentence of the
# stats ("Since May 2026", "in May", "That was May."). A language with cases writes the
# form of a date here: Polish "maja". The month alone is stats-month-alone-1 to -12.
stats-month-1 = Januar
stats-month-2 = Februar
stats-month-3 = März
stats-month-4 = April
stats-month-5 = Mai
stats-month-6 = Juni
stats-month-7 = Juli
stats-month-8 = August
stats-month-9 = September
stats-month-10 = Oktober
stats-month-11 = November
stats-month-12 = Dezember
# The name of a month alone, not in a date or a sentence: the title of a month of the
# stats ("May 2026"), the label of a month on the shelf of year in review ("May"), and the
# months that a screen reader speaks for the shelf. A language with cases writes the
# nominative here: Polish "maj", not "maja". In most languages it is the word of
# stats-month-1 to -12.
stats-month-alone-1 = Januar
stats-month-alone-2 = Februar
stats-month-alone-3 = März
stats-month-alone-4 = April
stats-month-alone-5 = Mai
stats-month-alone-6 = Juni
stats-month-alone-7 = Juli
stats-month-alone-8 = August
stats-month-alone-9 = September
stats-month-alone-10 = Oktober
stats-month-alone-11 = November
stats-month-alone-12 = Dezember
# The title of a month of the stats: "May 2026". $month is stats-month-alone-1 to -12.
stats-month-title = { $month } { $year }
stats-month-short-1 = Jan.
stats-month-short-2 = Feb.
stats-month-short-3 = März
stats-month-short-4 = Apr.
stats-month-short-5 = Mai
stats-month-short-6 = Juni
stats-month-short-7 = Juli
stats-month-short-8 = Aug.
stats-month-short-9 = Sept.
stats-month-short-10 = Okt.
stats-month-short-11 = Nov.
stats-month-short-12 = Dez.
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
stats-weekday-short-0 = Mo
stats-weekday-short-1 = Di
stats-weekday-short-2 = Mi
stats-weekday-short-3 = Do
stats-weekday-short-4 = Fr
stats-weekday-short-5 = Sa
stats-weekday-short-6 = So
# The caption of the chart of the days. $weekday is 0 for Monday.
stats-most-on = Am meisten { $weekday ->
    [0] montags
    [1] dienstags
    [2] mittwochs
    [3] donnerstags
    [4] freitags
    [5] samstags
   *[6] sonntags
}
# A time: "45 min", "2 h", "1 h 30 min".
stats-time-minutes = { $minutes } Min.
stats-time-hours = { $hours } Std.
stats-time-hours-minutes = { $hours } Std. { $minutes } Min.
stats-books = { $count ->
    [one] 1 Buch
   *[other] { $count } Bücher
}
stats-days = { $count ->
    [one] 1 Tag
   *[other] { $count } Tage
}
# A time in words: $shown is the count with a thousands separator.
stats-hours = { $count ->
    [one] 1 Stunde
   *[other] { $shown } Stunden
}
stats-minutes = { $count ->
    [one] 1 Minute
   *[other] { $count } Minuten
}
stats-since-month = Seit { $month } { $year }
stats-since-year = Seit { $year }
stats-daily-average = Pro Tag im Schnitt { $time }
stats-monthly-average = Pro Monat im Schnitt { $time }
# The range before the range of the stats, after "Up from 3": "in October", "in 2025".
stats-in-month = im { $month }
stats-in-year = im Jahr { $year }
# The lines of the figures. $when is "the week before", stats-in-month, or stats-in-year.
stats-up-from = Mehr als { $when } ({ $before })
stats-down-from = Weniger als { $when } ({ $before })
stats-as-many-as = So viele wie { $when }
# $range is week, month, year, or all.
stats-none-this = { $range ->
    [week] Keine in dieser Woche
    [month] Keine in diesem Monat
    [year] Keine in diesem Jahr
   *[all] Bisher keine
}
stats-not-enough = { $range ->
    [week] In dieser Woche
    [month] In diesem Monat
    [year] In diesem Jahr
   *[all] Bisher
} zu wenig gelesen
stats-no-finished = { $range ->
    [week] In dieser Woche
    [month] In diesem Monat
    [year] In diesem Jahr
   *[all] Bisher
} keine Bücher ausgelesen.
stats-no-reading = { $range ->
    [week] In dieser Woche
    [month] In diesem Monat
    [year] In diesem Jahr
   *[all] Bisher
} nichts in { -brand-name } gelesen
# The line under Pages of finished books: "391,000 words", "391,000 words in 3 of 4 books",
# "In 4 books" (the pages come from these books), "In 3 of 4 books". $counted and $paged are
# numbers; $books is a text of stats-books.
stats-words = { $words } Wörter
stats-words-in = { $words } Wörter in { $counted } der { $books }
stats-in-books = Verteilt auf { $books }
stats-in-some-books = In { $paged } der { $books }
stats-longest-span = Längste: { $days } · { $span }
stats-longest = Längste: { $days }
# The line of Streak when the range has no streak, while a streak goes on today: the figure
# is the streak of today (StatsWeekPast.dc.html). $range is week, month, year, or all.
stats-longest-none = Längste { $range ->
    [week] in dieser Woche
    [month] in diesem Monat
    [year] in diesem Jahr
   *[all] insgesamt
}: keine
stats-rated = Bewertet: { $books }
# A large number of words: "1.2 million". It is $words of stats-words and stats-words-in,
# directly before the word "words": "1.2 million words".
stats-million = { $value } Mio.
stats-finished-on = Ausgelesen am { $date }
# The button at the head of Books finished: it opens the library on the tab Read, with all
# the finished books of every range (the status Read), not only the books of the range.
stats-all-finished-books = Alle ausgelesenen Bücher
# An hour of the day on a 12-hour clock: $hour is 1 to 11. stats-rules-12-am and
# stats-rules-12-pm are the hours 0 and 12. stats-most-at and stats-busiest-line show it.
stats-hour-am = { $hour } Uhr
stats-hour-pm = { $hour } Uhr abends
stats-most-at = Am meisten um { $hour }
stats-undated = { $dated } aus der Leseansicht von { -brand-name } nach Monat und { $undated } vom Kobo ohne Datum. Die Balken zeigen die Zeit mit Datum.
# In the place of the empty chart of All time when all the time read comes from the Kobo
# without a date (StatsAllKobo.dc.html).
stats-undated-only = { $undated } vom Kobo ohne Datum. Die Balken zeigen nur die Zeit aus der Leseansicht von { -brand-name }.
# Under the chart of Week, Month, and Year when the range has no time from the reader and the
# library has time from the Kobo without a date (StatsWeekPast.dc.html).
stats-undated-elsewhere = Die Zeit vom Kobo hat kein Datum, deshalb zählt nur „Gesamt“ sie mit.
# The card of year in review over the library: "12 books, 40 hours for an average reader,
# and your top author. A short story of your year." The time is the time that an average
# reader takes for the books finished in the year, not the time read.
stats-list-and = { $rest } und { $last }
stats-card-line = { $list }. Eine kurze Geschichte deines Jahres.
# A part of stats-card-line: $time is a text of stats-hours or stats-minutes.
stats-card-time-average = { $time } für einen durchschnittlichen Leser
stats-year-label = { $year } in Büchern
stats-year-title = Dein Jahr { $year } in Büchern
# The place of a card in the story: "3 of 11".
stats-card-place = { $index } von { $count }

### The words of Stats for a screen reader: crates/ryn-view/src/stats/mod.rs.

# The period that Stats shows: "October 2026, 1–31 October". $title is the title of the
# period, and $sub the line under it.
stats-period-spoken = { $title }, { $sub }
# A time read in words, with hours and minutes: "69 hours 23 minutes".
stats-hours-minutes-spoken = { $hours ->
    [one] 1 Stunde
   *[other] { $hours } Stunden
} { $minutes ->
    [one] 1 Minute
   *[other] { $minutes } Minuten
}
# A rating in words. $full is the number of whole stars, and $half is yes or no.
stats-rating-spoken = { $half ->
    [yes] { $full ->
        [0] ein halber Stern
        [one] eineinhalb Sterne
       *[other] { $full },5 Sterne
    }
   *[no] { $full ->
        [one] 1 Stern
       *[other] { $full } Sterne
    }
}
# A book of Books finished: "Dune, finished 1 March 2024, 5 stars". $rating is a text of
# stats-rating-spoken.
stats-finished-spoken = { $title }, ausgelesen am { $date }
stats-finished-rated-spoken = { $title }, ausgelesen am { $date }, { $rating }
# A book of Books finished with its page count: "Walden, finished 30 November 2025, 352
# pages, 5 stars". $pages is a number, and $shown is $pages with a thousands separator.
stats-finished-paged-spoken = { $title }, ausgelesen am { $date }, { $pages ->
    [one] 1 Seite
   *[other] { $shown } Seiten
}
stats-finished-paged-rated-spoken = { $title }, ausgelesen am { $date }, { $pages ->
    [one] 1 Seite
   *[other] { $shown } Seiten
}, { $rating }
# The books finished for a screen reader: the name of the group of their tiles, and the
# description of the first tile, with the keys of the group.
stats-finished-group-spoken = Ausgelesene Bücher, das zuletzt ausgelesene zuerst
stats-finished-keys-spoken = Die Pfeiltasten führen von Buch zu Buch.
# The keys of a tile of the books finished, after stats-finished-keys-spoken.
stats-finished-open-spoken = Die Eingabetaste öffnet die Buchansicht, und die Menütaste öffnet die Aktionen des Buchs.
# The description of the first tile of several: $arrows is stats-finished-keys-spoken, and
# $open is stats-finished-open-spoken.
stats-finished-tile-keys-spoken = { $arrows } { $open }
# A row of a top list: "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished".
# $time is a time in words, and $books counts the books finished in the period.
stats-top-spoken = { $place }. { $name }: { $time } gelesen, { $books ->
    [one] 1 Buch ausgelesen
   *[other] { $books } Bücher ausgelesen
}
# What Stats counted in the period: "21 hours read, 1 book finished, 880 pages of finished
# books". The pages are those of the figure Pages of finished books. $time is a time in
# words, $books and $pages are numbers, and $shown is $pages with a thousands separator.
stats-summary-spoken = { $time } gelesen, { $books ->
    [one] 1 Buch ausgelesen
   *[other] { $books } Bücher ausgelesen
}, { $pages ->
    [one] 1 Seite ausgelesener Bücher
   *[other] { $shown } Seiten ausgelesener Bücher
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
stats-story-keys-space-pauses-spoken = Die Geschichte läuft von selbst: Jede Karte erscheint für einige Sekunden. Die Pfeiltasten nach links und rechts wechseln von Karte zu Karte. Die Leertaste oder P pausiert die Geschichte und spielt sie weiter, und M schaltet die Musik stumm. Escape schließt sie.
# The description of the first row of a top list for a screen reader: the keys of the list.
stats-top-keys-spoken = Die Pfeiltasten nach oben und unten führen durch die Liste.

### The cards of year in review.

stats-review-kicker = { $year } in Büchern
# The line of the card of the time, under "214 hours of reading". The time is the time that
# an average reader takes for the books finished in the year, not the time read. $books is
# the number of books finished, and $shown the number with a thousands separator. $count is
# the number of pages, and $pages the number with a thousands separator.
stats-totals-average-pages = So lange braucht ein durchschnittlicher Leser für { $books ->
    [one] dein Buch und seine { $count ->
        [one] 1 Seite
       *[other] { $pages } Seiten
    }
   *[other] deine { $shown } Bücher und ihre { $count ->
        [one] 1 Seite
       *[other] { $pages } Seiten
    }
}.
stats-totals-average = So lange braucht ein durchschnittlicher Leser für { $books ->
    [one] dein Buch
   *[other] deine { $shown } Bücher
}.
# The pages of the year: $count is the number, and $pages the number with a thousands
# separator.
stats-totals-pages = Das { $count ->
    [one] ist 1 Seite
   *[other] sind { $pages } Seiten
}.
# The line under the name of the top author. "their books" are the books of that author
# finished in the year: "22 hours for an average reader, with 4 of their books". $time is
# the time that an average reader takes for them: a text of stats-hours, or of stats-minutes
# under an hour.
stats-author-average = { $time } für einen durchschnittlichen Leser, mit { $books } der Bücher dieses Autors
stats-author-finished = { $books } der Bücher dieses Autors ausgelesen
# The line under the top genre: its share of the time that an average reader takes for the
# books finished in the year. $books is a text of stats-books.
stats-genre-average = { $share } % deiner Zeit für einen durchschnittlichen Leser, verteilt auf { $books }
# The line under a top genre without a finished book: stats-genre-average without its count.
stats-genre-average-time = { $share } % deiner Zeit für einen durchschnittlichen Leser
stats-genre-finished = { $share } % der Bücher, die du ausgelesen hast
stats-longest-book-pages = Seiten von { $title }
stats-fastest-on = am { $date }
stats-fastest-from-to = vom { $from } bis { $to }
stats-fastest-headline = { $days ->
    [one] Tag
   *[other] Tage
} für { $title }
stats-fastest-pages = { $pages } Seiten, { $when }
stats-fastest-read = Gelesen { $when }
# The other books with the highest rating: "★★★★★ · and 2 more books with 5 stars".
stats-rated-others = { $stars } · und { $count } { $count ->
    [one] weiteres Buch
   *[other] weitere Bücher
} mit { $rating }
# The rating after "with" in stats-rated-others: "4¼ stars", "4½ stars", "4¾ stars",
# "5 stars".
stats-stars-half = { $full }½ Sternen
stats-stars-quarter = { $full }¼ Sternen
stats-stars-three-quarters = { $full }¾ Sternen
stats-stars = { $count ->
    [one] 1 Stern
   *[other] { $count } Sternen
}
stats-streak-line = Vom { $from } bis { $to }, jeden Tag mindestens 5 Minuten
stats-busiest-month = Im { $month } hast du am meisten gelesen
# The line under the busiest month: $time is the time read in the reader in that month
# ("31 hours"), not an estimate.
stats-busiest-line-reader = { $time } in der Leseansicht von { -brand-name }. Und am meisten liest du um { $hour }.
stats-read-most-at = Am meisten liest du um { $hour }
stats-first-word-in = Dein erstes Wort war „{ $word }“, in { $title }
stats-first-word = Dein erstes Wort war „{ $word }“
# The labels of the figures of the summary card, under their values. "214 h for an average
# reader" is the time that an average reader takes for the books finished in the year.
stats-summary-average = für einen durchschnittlichen Leser
stats-summary-pages = Seiten
# The name of the file of the image of the summary card.
stats-image-name = { -brand-name } { $year } in Büchern.png
# The captions of the books on the cards: "First · finished 3 January".
stats-card-finished-label = { $label } · ausgelesen am { $date }
stats-card-finished = Ausgelesen am { $date }
# The error if the image of the summary card does not save.
# $reason is the message of the fault, or shared-choose-another-folder.
stats-story-not-saved = Das Bild wurde nicht gespeichert. { $reason }
# The error if the image of the summary card does not go on the clipboard.
stats-story-not-copied = Das Bild wurde nicht kopiert. Versuche es erneut.
# What a screen reader hears after "See your year" of the card of the library: what the story
# holds, where the other years are, and the key that goes there. $year is the year of the
# story: "2026". $back is Shift+Tab on Linux. The sidebar comes last in the Tab order, and
# readers took the status tabs of the library for the sidebar.
stats-story-see-your-year-spoken = Die Geschichte deines Lesens im Jahr { $year }. „Statistik“ in der Seitenleiste zeigt jedes Jahr und die ausgelesenen Bücher: { $back } führt von der Suche zurück durch die Seitenleiste zu „Statistik“.
# The framing cards of year in review: words without figures, the same for each reader
# (docs/reading/stats.md, "The cards"). Each card shows its lines one after another.
stats-framing-opening = Lass uns auf dein Jahr in Büchern zurückblicken.
stats-framing-opening-line = Jede Seite, die du umgeblättert hast, steckt hier irgendwo drin.
stats-framing-places = Du warst an Orten, die es nicht gibt,
stats-framing-places-people = und hast Menschen getroffen, die nie gelebt haben.
stats-framing-rain = Regen am Fenster.
stats-framing-rain-cup = Eine Tasse, die kalt wird.
stats-framing-rain-page = Noch eine Seite.
stats-framing-moments = Irgendwo auf diesen Seiten hast du laut gelacht.
stats-framing-moments-cried = Irgendwo hast du ein bisschen geweint. Das ist erlaubt.
stats-framing-conversation = Ein Buch ist ein Gespräch mit jemandem, den du vielleicht nie triffst.
stats-framing-conversation-line = Dieses Jahr hast du vielen Menschen zugehört.
# The line of the card "Conversation" in a year with books of one author.
stats-framing-conversation-one = Dieses Jahr hatte eine Stimme deine volle Aufmerksamkeit.
stats-framing-closing = Irgendwo wartet schon dein nächstes Lieblingsbuch.
stats-framing-closing-line = Auf das nächste Kapitel.
# The card of the shelf: the breather, then the covers of the year from December back to
# January, then its last words. $month is the month of the first book: "January".
stats-shelf-breath = Atme einmal durch.
stats-shelf-breath-line = Erinnere dich, wo du warst.
stats-shelf-end = Das war der { $month }.
stats-shelf-end-line = Sieh nur, wie weit du gekommen bist.
# The name of a month on the shelf, with the books of the month that the shelf does not
# show: "May · and 3 more".
stats-shelf-month-more = { $month } · und { $count } weitere
# The card "Words that stayed with you": one highlight, and its book. $title is the title of
# the book, $author its author.
stats-words-stayed-kicker = Worte, die dir geblieben sind
stats-words-stayed-book = — { $title }, { $author }
stats-words-stayed-title = — { $title }
# The card "Authors": the number of the authors of the books read in the year.
stats-authors-kicker = Stimmen dieses Jahres
stats-authors-headline = gelesene Autoren
stats-authors-one-headline = gelesener Autor
# The line of a year with books of only one author.
stats-authors-only = { $name } und sonst niemand. Treu.
stats-authors-two = { $a } und { $b }
stats-authors-three = { $a }, { $b } und { $c }
# The three authors with the most time read, and the others: "Kazuo Ishiguro, Susanna
# Clarke, Ted Chiang, and 20 more".
stats-authors-more = { $names } und { $count } weitere
# The pill of the music of the story: the song that plays, and its words for a screen
# reader. The title and the artist are names: keep them.
stats-story-song-title = Bluebonnet
stats-story-song-artist = Kistol
stats-story-song-spoken = Musik: Bluebonnet von Kistol
# The words of the card of the shelf for a screen reader: the months of the shelf.
stats-shelf-spoken = Die Bücher deines Jahres, Monat für Monat: { $months }.
