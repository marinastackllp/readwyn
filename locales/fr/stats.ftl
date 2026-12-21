## Reading stats and year in review: crates/ryn-ui/src/stats/, crates/ryn-view/src/stats/,
## crates/ryn-api/src/stats.rs, and the boards Stats*.dc.html, LibraryYearCard.dc.html, and
## YearReview*.dc.html of design/quire/.

# The ranges of the stats.
stats-range-week = Semaine
stats-range-month = Mois
stats-range-year = Année
stats-range-all-time = Tout

### The rules of the screens: crates/ryn-view/src/stats/mod.rs.

stats-rules-all-time = Depuis le début
stats-rules-this-week = Cette semaine
stats-rules-last-week = La semaine dernière
stats-rules-monday-to-sunday = Du lundi au dimanche
stats-rules-january-to-december = De janvier à décembre
stats-rules-under-1-min = moins d’1 min
stats-rules-the-week-before = la semaine précédente
stats-rules-none-yet = Aucun pour l’instant
stats-rules-no-books-finished = Aucun livre terminé
# The line under Streak if there is no streak. "one" is a streak: read 5 minutes in a day to
# start a streak.
stats-rules-read-5-minutes-start-one = Lisez 5 minutes pour en commencer une
stats-rules-books-finished = Livres terminés
# The figure of the page counts of the books finished in the range. Its rule stays: the
# pages of a book count when the book is finished.
stats-rules-pages-read = Pages des livres terminés
stats-rules-streak = Série de jours
stats-rules-reading-speed = Vitesse de lecture
stats-rules-words-per-minute = mots par minute
stats-rules-average-rating = Évaluation moyenne
stats-rules-no-books-rated = Aucun livre évalué
stats-rules-no-reading-app-yet = Aucune lecture dans { -brand-name } pour l’instant
stats-rules-12-am = minuit
stats-rules-12-pm = midi
stats-rules-your-top-author = votre auteur le plus lu
stats-rules-short-story-year = Un bref récit de votre année.
stats-rules-hour-of-reading = heure de lecture
stats-rules-hours-of-reading = heures de lecture
stats-rules-minutes-of-reading = minutes de lecture
stats-rules-book-finished = livre terminé
stats-rules-books-finished-2 = livres terminés
stats-rules-from-january-to-december = De janvier à décembre
stats-rules-first-book-last = Votre premier et votre dernier livre
stats-rules-your-top-author-2 = Votre auteur le plus lu
stats-rules-your-top-genre = Votre genre le plus lu
stats-rules-your-longest-book = Votre livre le plus long
stats-rules-your-fastest-finish = Votre lecture la plus rapide
stats-rules-your-highest-rated = Votre livre le mieux évalué
stats-rules-your-longest-streak = Votre plus longue série de jours
stats-rules-days-in-a-row = jours d’affilée
stats-rules-when-you-read = Quand vous lisez
stats-rules-my-words = Mes mots
stats-rules-word-you-saved = mot que vous avez enregistré
stats-rules-words-you-saved = mots que vous avez enregistrés
stats-rules-year-one-card = Votre année, en une carte
stats-rules-longest-streak = plus longue série de jours
stats-rules-top-author = auteur le plus lu
stats-rules-top-genre = genre le plus lu

### The card of the year in the library (LibraryYearCard.dc.html): crates/ryn-view/src/stats/card.rs.

# The labels of the first and the last book that the user finished in the year, on the card
# "Your first book and your last": "First · finished 3 January".
stats-card-first = Premier
stats-card-last = Dernier

### The screen Stats (Stats*.dc.html): crates/ryn-ui/src/stats/screen.rs.

stats-screen-stats = Statistiques
stats-screen-this-library = Cette bibliothèque
stats-screen-all-libraries = Toutes les bibliothèques
# The arrow that goes to the range before: the week, the month, or the year before.
stats-screen-previous = Précédent
# The arrow that goes to the range after: the week, the month, or the year after.
stats-screen-next = Suivant
# The button beside the arrows that goes back to the range that holds today. It shows only
# while the range does not hold today (StatsWeekPast.dc.html).
stats-screen-today = Aujourd’hui
stats-screen-time-from-app-reader = Temps dans le lecteur { -brand-name }
stats-screen-books-finished = Livres terminés
stats-screen-top-authors-genres-series = Auteurs, genres et séries les plus lus
stats-screen-by-time-read = Par temps de lecture
stats-screen-by-books-finished = Par livres terminés
stats-screen-top-authors = Auteurs les plus lus
stats-screen-top-genres = Genres les plus lus
stats-screen-top-series = Séries les plus lues
stats-screen-year-in-review = Bilan de l’année
stats-screen-year-books-card-by-card = Votre année en livres, carte par carte
stats-screen-by-hour-day = Par heure de la journée
stats-screen-by-day-week = Par jour de la semaine
# After the time read of the period: "21 h 46 min read".
stats-screen-read = de lecture
# The names of the rows of tabs for a screen reader.
stats-screen-period-tabs = Période
stats-screen-scope-tabs = Bibliothèques
stats-screen-order-tabs = Ordre des classements
# The description of the tabs By time read and By books finished for a screen reader: Orca
# 46 says no name of a row of tabs, and the heading of the top lists is not on the way of
# Tab.
stats-screen-order-tabs-spoken = L’ordre des auteurs, des genres et des séries les plus lus
# The names of the arrows for a screen reader: the period that each arrow goes to.
stats-screen-previous-week = Semaine précédente
stats-screen-previous-month = Mois précédent
stats-screen-previous-year = Année précédente
stats-screen-next-week = Semaine suivante
stats-screen-next-month = Mois suivant
stats-screen-next-year = Année suivante

### Year in review (YearReview*.dc.html): crates/ryn-ui/src/stats/story.rs.

stats-story-see-your-year = Voir votre année
stats-story-not-now = Pas maintenant
stats-story-saved-the-image = Image enregistrée.
stats-story-copied-the-image = Image copiée.
stats-story-close-esc = Fermer · Échap
stats-story-copy-image = Copier l’image
stats-story-save-as-image = Enregistrer comme image…
# The hint at the bottom of year in review. "move" is to go to the next or the previous card.
# "pause" is to pause and play the story.
stats-story-arrows-move-space-pause-esc-close = ← → pour naviguer · Espace pour mettre en pause · Échap pour fermer
# The names of the buttons of the story for a screen reader, and the key of Close.
stats-story-close = Fermer
stats-story-key-esc = Échap
stats-story-previous = Carte précédente
stats-story-next = Carte suivante
stats-story-pause = Pause
stats-story-play = Lire
stats-story-mute = Couper la musique
stats-story-unmute = Activer la musique
stats-story-key-play = P
stats-story-key-mute = M
stats-story-pause-tip = Pause · P
stats-story-play-tip = Lire · P
stats-story-mute-tip = Couper la musique · M
stats-story-unmute-tip = Activer la musique · M
stats-story-app = { -brand-name }

### The image of a card of year in review: crates/ryn-ui/src/stats/review_image.rs.

stats-image-app = { -brand-name }

### The months, the days, and the texts with an argument of crates/ryn-view/src/stats/mod.rs.

# The name of a month in a date ("20 May 2026", "1–31 May") and in a sentence of the
# stats ("Since May 2026", "in May", "That was May."). A language with cases writes the
# form of a date here: Polish "maja". The month alone is stats-month-alone-1 to -12.
stats-month-1 = janvier
stats-month-2 = février
stats-month-3 = mars
stats-month-4 = avril
stats-month-5 = mai
stats-month-6 = juin
stats-month-7 = juillet
stats-month-8 = août
stats-month-9 = septembre
stats-month-10 = octobre
stats-month-11 = novembre
stats-month-12 = décembre
# The name of a month alone, not in a date or a sentence: the title of a month of the
# stats ("May 2026"), the label of a month on the shelf of year in review ("May"), and the
# months that a screen reader speaks for the shelf. A language with cases writes the
# nominative here: Polish "maj", not "maja". In most languages it is the word of
# stats-month-1 to -12.
stats-month-alone-1 = janvier
stats-month-alone-2 = février
stats-month-alone-3 = mars
stats-month-alone-4 = avril
stats-month-alone-5 = mai
stats-month-alone-6 = juin
stats-month-alone-7 = juillet
stats-month-alone-8 = août
stats-month-alone-9 = septembre
stats-month-alone-10 = octobre
stats-month-alone-11 = novembre
stats-month-alone-12 = décembre
# The title of a month of the stats: "May 2026". $month is stats-month-alone-1 to -12.
stats-month-title = { $month } { $year }
stats-month-short-1 = janv.
stats-month-short-2 = févr.
stats-month-short-3 = mars
stats-month-short-4 = avr.
stats-month-short-5 = mai
stats-month-short-6 = juin
stats-month-short-7 = juil.
stats-month-short-8 = août
stats-month-short-9 = sept.
stats-month-short-10 = oct.
stats-month-short-11 = nov.
stats-month-short-12 = déc.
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
stats-weekday-short-0 = lun.
stats-weekday-short-1 = mar.
stats-weekday-short-2 = mer.
stats-weekday-short-3 = jeu.
stats-weekday-short-4 = ven.
stats-weekday-short-5 = sam.
stats-weekday-short-6 = dim.
# The caption of the chart of the days. $weekday is 0 for Monday.
stats-most-on = Surtout le { $weekday ->
    [0] lundi
    [1] mardi
    [2] mercredi
    [3] jeudi
    [4] vendredi
    [5] samedi
   *[6] dimanche
}
# A time: "45 min", "2 h", "1 h 30 min".
stats-time-minutes = { $minutes } min
stats-time-hours = { $hours } h
stats-time-hours-minutes = { $hours } h { $minutes } min
stats-books = { $count ->
    [one] { $count } livre
    [many] { $count } livres
   *[other] { $count } livres
}
stats-days = { $count ->
    [one] { $count } jour
    [many] { $count } jours
   *[other] { $count } jours
}
# A time in words: $shown is the count with a thousands separator.
stats-hours = { $count ->
    [one] { $shown } heure
    [many] { $shown } heures
   *[other] { $shown } heures
}
stats-minutes = { $count ->
    [one] { $count } minute
    [many] { $count } minutes
   *[other] { $count } minutes
}
stats-since-month = Depuis { $month } { $year }
stats-since-year = Depuis { $year }
stats-daily-average = Moyenne par jour : { $time }
stats-monthly-average = Moyenne par mois : { $time }
# The range before the range of the stats, after "Up from 3": "in October", "in 2025".
stats-in-month = en { $month }
stats-in-year = en { $year }
# The lines of the figures. $when is "the week before", stats-in-month, or stats-in-year.
stats-up-from = En hausse, contre { $before } { $when }
stats-down-from = En baisse, contre { $before } { $when }
stats-as-many-as = Comme { $when }
# $range is week, month, year, or all.
stats-none-this = Rien { $range ->
    [week] cette semaine
    [month] ce mois-ci
    [year] cette année
   *[all] jusqu’ici
}
stats-not-enough = Pas assez de lecture { $range ->
    [week] cette semaine
    [month] ce mois-ci
    [year] cette année
   *[all] jusqu’ici
}
stats-no-finished = Aucun livre terminé { $range ->
    [week] cette semaine
    [month] ce mois-ci
    [year] cette année
   *[all] jusqu’ici
}.
stats-no-reading = Aucune lecture dans { -brand-name } { $range ->
    [week] cette semaine
    [month] ce mois-ci
    [year] cette année
   *[all] jusqu’ici
}
# The line under Pages of finished books: "391,000 words", "391,000 words in 3 of 4 books",
# "In 4 books" (the pages come from these books), "In 3 of 4 books". $counted and $paged are
# numbers; $books is a text of stats-books.
stats-words = { $words } mots
stats-words-in = { $words } mots dans { $counted } des { $books }
stats-in-books = Dans { $books }
stats-in-some-books = Dans { $paged } des { $books }
stats-longest-span = Record : { $days } · { $span }
stats-longest = Record : { $days }
# The line of Streak when the range has no streak, while a streak goes on today: the figure
# is the streak of today (StatsWeekPast.dc.html). $range is week, month, year, or all.
stats-longest-none = Record { $range ->
    [week] de la semaine
    [month] du mois
    [year] de l’année
   *[all] absolu
} : aucun
stats-rated = { $books } avec une évaluation
# A large number of words: "1.2 million". It is $words of stats-words and stats-words-in,
# directly before the word "words": "1.2 million words".
stats-million = { $value } million de
stats-finished-on = Terminé le { $date }
# The button at the head of Books finished: it opens the library on the tab Read, with all
# the finished books of every range (the status Read), not only the books of the range.
stats-all-finished-books = Tous les livres terminés
# An hour of the day on a 12-hour clock: $hour is 1 to 11. stats-rules-12-am and
# stats-rules-12-pm are the hours 0 and 12. stats-most-at and stats-busiest-line show it.
stats-hour-am = { $hour } h
stats-hour-pm = { $hour } h du soir
stats-most-at = Surtout à { $hour }
stats-undated = { $dated } dans le lecteur { -brand-name }, par mois, et { $undated } sur votre Kobo, sans date. Les barres montrent le temps qui a une date.
# In the place of the empty chart of All time when all the time read comes from the Kobo
# without a date (StatsAllKobo.dc.html).
stats-undated-only = { $undated } sur votre Kobo, sans date. Les barres ne montrent que le temps du lecteur { -brand-name }.
# Under the chart of Week, Month, and Year when the range has no time from the reader and the
# library has time from the Kobo without a date (StatsWeekPast.dc.html).
stats-undated-elsewhere = Le temps de votre Kobo n’a pas de date : seul « Tout » le compte.
# The card of year in review over the library: "12 books, 40 hours for an average reader,
# and your top author. A short story of your year." The time is the time that an average
# reader takes for the books finished in the year, not the time read.
stats-list-and = { $rest } et { $last }
stats-card-line = { $list }. Un bref récit de votre année.
# A part of stats-card-line: $time is a text of stats-hours or stats-minutes.
stats-card-time-average = { $time } pour un lecteur moyen
stats-year-label = { $year } en livres
stats-year-title = Votre année { $year } en livres
# The place of a card in the story: "3 of 11".
stats-card-place = { $index } sur { $count }

### The words of Stats for a screen reader: crates/ryn-view/src/stats/mod.rs.

# The period that Stats shows: "October 2026, 1–31 October". $title is the title of the
# period, and $sub the line under it.
stats-period-spoken = { $title }, { $sub }
# A time read in words, with hours and minutes: "69 hours 23 minutes".
stats-hours-minutes-spoken = { $hours ->
    [one] { $hours } heure
    [many] { $hours } heures
   *[other] { $hours } heures
} { $minutes ->
    [one] { $minutes } minute
    [many] { $minutes } minutes
   *[other] { $minutes } minutes
}
# A rating in words. $full is the number of whole stars, and $half is yes or no.
stats-rating-spoken = { $half ->
    [yes] { $full ->
        [0] une demi-étoile
        [one] { $full } étoile et demie
        [many] { $full } étoiles et demie
       *[other] { $full } étoiles et demie
    }
   *[no] { $full ->
        [one] { $full } étoile
        [many] { $full } étoiles
       *[other] { $full } étoiles
    }
}
# A book of Books finished: "Dune, finished 1 March 2024, 5 stars". $rating is a text of
# stats-rating-spoken.
stats-finished-spoken = { $title }, terminé le { $date }
stats-finished-rated-spoken = { $title }, terminé le { $date }, { $rating }
# A book of Books finished with its page count: "Walden, finished 30 November 2025, 352
# pages, 5 stars". $pages is a number, and $shown is $pages with a thousands separator.
stats-finished-paged-spoken = { $title }, terminé le { $date }, { $pages ->
    [one] { $shown } page
    [many] { $shown } pages
   *[other] { $shown } pages
}
stats-finished-paged-rated-spoken = { $title }, terminé le { $date }, { $pages ->
    [one] { $shown } page
    [many] { $shown } pages
   *[other] { $shown } pages
}, { $rating }
# The books finished for a screen reader: the name of the group of their tiles, and the
# description of the first tile, with the keys of the group.
stats-finished-group-spoken = Livres terminés, du plus récent au plus ancien
stats-finished-keys-spoken = Les touches fléchées passent d’un livre à l’autre.
# The keys of a tile of the books finished, after stats-finished-keys-spoken.
stats-finished-open-spoken = Retour ouvre la page du livre, et la touche Menu ouvre ses actions.
# The description of the first tile of several: $arrows is stats-finished-keys-spoken, and
# $open is stats-finished-open-spoken.
stats-finished-tile-keys-spoken = { $arrows } { $open }
# A row of a top list: "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished".
# $time is a time in words, and $books counts the books finished in the period.
stats-top-spoken = { $place }. { $name } : { $time } de lecture, { $books ->
    [one] { $books } livre terminé
    [many] { $books } livres terminés
   *[other] { $books } livres terminés
}
# What Stats counted in the period: "21 hours read, 1 book finished, 880 pages of finished
# books". The pages are those of the figure Pages of finished books. $time is a time in
# words, $books and $pages are numbers, and $shown is $pages with a thousands separator.
stats-summary-spoken = { $time } de lecture, { $books ->
    [one] { $books } livre terminé
    [many] { $books } livres terminés
   *[other] { $books } livres terminés
}, { $pages ->
    [one] { $shown } page de livres terminés
    [many] { $shown } pages de livres terminés
   *[other] { $shown } pages de livres terminés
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
stats-story-keys-space-pauses-spoken = Le récit défile tout seul : chaque carte s’affiche quelques secondes. Les flèches gauche et droite passent d’une carte à l’autre. Espace ou P met le récit en pause et le relance, et M coupe la musique. Échap ferme le récit.
# The description of the first row of a top list for a screen reader: the keys of the list.
stats-top-keys-spoken = Les touches Flèche haut et Flèche bas permettent de se déplacer dans la liste.

### The cards of year in review.

stats-review-kicker = { $year } en livres
# The line of the card of the time, under "214 hours of reading". The time is the time that
# an average reader takes for the books finished in the year, not the time read. $books is
# the number of books finished, and $shown the number with a thousands separator. $count is
# the number of pages, and $pages the number with a thousands separator.
stats-totals-average-pages = C’est le temps que met un lecteur moyen pour { $books ->
    [one] votre livre et ses { $count ->
        [one] { $pages } page
        [many] { $pages } pages
       *[other] { $pages } pages
    }
    [many] vos { $shown } livres et leurs { $count ->
        [one] { $pages } page
        [many] { $pages } pages
       *[other] { $pages } pages
    }
   *[other] vos { $shown } livres et leurs { $count ->
        [one] { $pages } page
        [many] { $pages } pages
       *[other] { $pages } pages
    }
}.
stats-totals-average = C’est le temps que met un lecteur moyen pour { $books ->
    [one] votre livre
    [many] vos { $shown } livres
   *[other] vos { $shown } livres
}.
# The pages of the year: $count is the number, and $pages the number with a thousands
# separator.
stats-totals-pages = Soit { $count ->
    [one] { $pages } page
    [many] { $pages } pages
   *[other] { $pages } pages
}.
# The line under the name of the top author. "their books" are the books of that author
# finished in the year: "22 hours for an average reader, with 4 of their books". $time is
# the time that an average reader takes for them: a text of stats-hours, or of stats-minutes
# under an hour.
stats-author-average = { $time } pour un lecteur moyen, avec { $books } de ses livres
stats-author-finished = Vous avez terminé { $books } de ses livres
# The line under the top genre: its share of the time that an average reader takes for the
# books finished in the year. $books is a text of stats-books.
stats-genre-average = { $share } % de votre temps pour un lecteur moyen, sur { $books }
# The line under a top genre without a finished book: stats-genre-average without its count.
stats-genre-average-time = { $share } % de votre temps pour un lecteur moyen
stats-genre-finished = { $share } % des livres que vous avez terminés
stats-longest-book-pages = pages de « { $title } »
stats-fastest-on = le { $date }
stats-fastest-from-to = du { $from } au { $to }
stats-fastest-headline = { $days ->
    [one] jour
    [many] jours
   *[other] jours
} pour « { $title } »
stats-fastest-pages = { $pages } pages, { $when }
stats-fastest-read = Lu { $when }
# The other books with the highest rating: "★★★★★ · and 2 more books with 5 stars".
stats-rated-others = { $stars } · et { $count } { $count ->
    [one] autre livre
    [many] autres livres
   *[other] autres livres
} avec { $rating }
# The rating after "with" in stats-rated-others: "4¼ stars", "4½ stars", "4¾ stars",
# "5 stars".
stats-stars-half = { $full }½ étoiles
stats-stars-quarter = { $full }¼ étoiles
stats-stars-three-quarters = { $full }¾ étoiles
stats-stars = { $count ->
    [one] { $count } étoile
    [many] { $count } étoiles
   *[other] { $count } étoiles
}
stats-streak-line = Du { $from } au { $to }, au moins 5 minutes par jour
stats-busiest-month = C’est en { $month } que vous avez le plus lu
# The line under the busiest month: $time is the time read in the reader in that month
# ("31 hours"), not an estimate.
stats-busiest-line-reader = { $time } dans le lecteur { -brand-name }. Et vous avez surtout lu à { $hour }.
stats-read-most-at = Vous avez surtout lu à { $hour }
stats-first-word-in = Votre premier mot était « { $word } », dans « { $title } »
stats-first-word = Votre premier mot était « { $word } »
# The labels of the figures of the summary card, under their values. "214 h for an average
# reader" is the time that an average reader takes for the books finished in the year.
stats-summary-average = pour un lecteur moyen
stats-summary-pages = pages
# The name of the file of the image of the summary card.
stats-image-name = { -brand-name } { $year } en livres.png
# The captions of the books on the cards: "First · finished 3 January".
stats-card-finished-label = { $label } · terminé le { $date }
stats-card-finished = Terminé le { $date }
# The error if the image of the summary card does not save.
# $reason is the message of the fault, or shared-choose-another-folder.
stats-story-not-saved = L’image n’a pas été enregistrée. { $reason }
# The error if the image of the summary card does not go on the clipboard.
stats-story-not-copied = L’image n’a pas été copiée. Réessayez.
# What a screen reader hears after "See your year" of the card of the library: what the story
# holds, where the other years are, and the key that goes there. $year is the year of the
# story: "2026". $back is Shift+Tab on Linux. The sidebar comes last in the Tab order, and
# readers took the status tabs of the library for the sidebar.
stats-story-see-your-year-spoken = Le récit de votre lecture en { $year }. Statistiques, dans la barre latérale, donne chaque année et les livres terminés : { $back } depuis la recherche revient par la barre latérale jusqu’à Statistiques.
# The framing cards of year in review: words without figures, the same for each reader
# (docs/reading/stats.md, "The cards"). Each card shows its lines one after another.
stats-framing-opening = Revenons sur votre année en livres.
stats-framing-opening-line = Chaque page que vous avez tournée est ici, quelque part.
stats-framing-places = Vous avez visité des lieux qui n’existent pas,
stats-framing-places-people = et rencontré des gens qui n’ont jamais vécu.
stats-framing-rain = La pluie contre la vitre.
stats-framing-rain-cup = Une tasse qui refroidit.
stats-framing-rain-page = Encore une page.
stats-framing-moments = Quelque part dans ces pages, vous avez ri aux éclats.
stats-framing-moments-cried = Quelque part, vous avez un peu pleuré. C’est permis.
stats-framing-conversation = Un livre est une conversation avec quelqu’un que vous ne rencontrerez peut-être jamais.
stats-framing-conversation-line = Cette année, vous avez écouté beaucoup de monde.
# The line of the card "Conversation" in a year with books of one author.
stats-framing-conversation-one = Cette année, une seule voix a eu toute votre attention.
stats-framing-closing = Quelque part, votre prochain livre préféré vous attend déjà.
stats-framing-closing-line = Au prochain chapitre !
# The card of the shelf: the breather, then the covers of the year from December back to
# January, then its last words. $month is the month of the first book: "January".
stats-shelf-breath = Respirez un instant.
stats-shelf-breath-line = Souvenez-vous d’où vous étiez.
stats-shelf-end = C’était { $month }.
stats-shelf-end-line = Voyez tout le chemin parcouru.
# The name of a month on the shelf, with the books of the month that the shelf does not
# show: "May · and 3 more".
stats-shelf-month-more = { $count ->
    [one] { $month } · et { $count } autre
    [many] { $month } · et { $count } autres
   *[other] { $month } · et { $count } autres
}
# The card "Words that stayed with you": one highlight, and its book. $title is the title of
# the book, $author its author.
stats-words-stayed-kicker = Les mots qui vous sont restés
stats-words-stayed-book = — { $title }, { $author }
stats-words-stayed-title = — { $title }
# The card "Authors": the number of the authors of the books read in the year.
stats-authors-kicker = Les voix de l’année
stats-authors-headline = auteurs lus
stats-authors-one-headline = auteur lu
# The line of a year with books of only one author.
stats-authors-only = { $name }, et personne d’autre. Fidèle.
stats-authors-two = { $a } et { $b }
stats-authors-three = { $a }, { $b } et { $c }
# The three authors with the most time read, and the others: "Kazuo Ishiguro, Susanna
# Clarke, Ted Chiang, and 20 more".
stats-authors-more = { $count ->
    [one] { $names } et { $count } autre
    [many] { $names } et { $count } autres
   *[other] { $names } et { $count } autres
}
# The pill of the music of the story: the song that plays, and its words for a screen
# reader. The title and the artist are names: keep them.
stats-story-song-title = Bluebonnet
stats-story-song-artist = Kistol
stats-story-song-spoken = Musique : Bluebonnet de Kistol
# The words of the card of the shelf for a screen reader: the months of the shelf.
stats-shelf-spoken = Les livres de votre année, mois par mois : { $months }.
