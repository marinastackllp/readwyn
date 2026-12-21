## Reading stats and year in review: crates/ryn-ui/src/stats/, crates/ryn-view/src/stats/,
## crates/ryn-api/src/stats.rs, and the boards Stats*.dc.html, LibraryYearCard.dc.html, and
## YearReview*.dc.html of design/quire/.

# The ranges of the stats.
stats-range-week = Tydzień
stats-range-month = Miesiąc
stats-range-year = Rok
stats-range-all-time = Cały okres

### The rules of the screens: crates/ryn-view/src/stats/mod.rs.

stats-rules-all-time = Cały okres
stats-rules-this-week = Ten tydzień
stats-rules-last-week = Poprzedni tydzień
stats-rules-monday-to-sunday = Od poniedziałku do niedzieli
stats-rules-january-to-december = Od stycznia do grudnia
stats-rules-under-1-min = poniżej 1 min
stats-rules-the-week-before = w poprzednim tygodniu
stats-rules-none-yet = Na razie brak
stats-rules-no-books-finished = Brak ukończonych książek
# The line under Streak if there is no streak. "one" is a streak: read 5 minutes in a day to
# start a streak.
stats-rules-read-5-minutes-start-one = Czytaj przez 5 minut, aby rozpocząć passę
stats-rules-books-finished = Ukończone książki
# The figure of the page counts of the books finished in the range. Its rule stays: the
# pages of a book count when the book is finished.
stats-rules-pages-read = Strony ukończonych książek
stats-rules-streak = Passa
stats-rules-reading-speed = Szybkość czytania
stats-rules-words-per-minute = słowa na minutę
stats-rules-average-rating = Średnia ocena
stats-rules-no-books-rated = Brak ocenionych książek
stats-rules-no-reading-app-yet = Na razie brak czytania w aplikacji { -brand-name }
stats-rules-12-am = 0:00
stats-rules-12-pm = 12:00
stats-rules-your-top-author = Twój najczęściej czytany autor
stats-rules-short-story-year = Krótka historia Twojego roku.
stats-rules-hour-of-reading = godzina czytania
stats-rules-hours-of-reading = godz. czytania
stats-rules-minutes-of-reading = min czytania
stats-rules-book-finished = ukończona książka
stats-rules-books-finished-2 = ukończone książki
stats-rules-from-january-to-december = Od stycznia do grudnia
stats-rules-first-book-last = Twoja pierwsza i ostatnia książka
stats-rules-your-top-author-2 = Twój najczęściej czytany autor
stats-rules-your-top-genre = Twój najczęściej czytany gatunek
stats-rules-your-longest-book = Twoja najdłuższa książka
stats-rules-your-fastest-finish = Twoja najszybciej ukończona książka
stats-rules-your-highest-rated = Twoja najwyżej oceniona książka
stats-rules-your-longest-streak = Twoja najdłuższa passa
stats-rules-days-in-a-row = dni z rzędu
stats-rules-when-you-read = Kiedy czytasz
stats-rules-my-words = Moje słowa
stats-rules-word-you-saved = zapisane słowo
stats-rules-words-you-saved = zapisane słowa
stats-rules-year-one-card = Twój rok na jednej karcie
stats-rules-longest-streak = najdłuższa passa
stats-rules-top-author = najczęściej czytany autor
stats-rules-top-genre = najczęściej czytany gatunek

### The card of the year in the library (LibraryYearCard.dc.html): crates/ryn-view/src/stats/card.rs.

# The labels of the first and the last book that the user finished in the year, on the card
# "Your first book and your last": "First · finished 3 January".
stats-card-first = Pierwsza
stats-card-last = Ostatnia

### The screen Stats (Stats*.dc.html): crates/ryn-ui/src/stats/screen.rs.

stats-screen-stats = Statystyki
stats-screen-this-library = Ta biblioteka
stats-screen-all-libraries = Wszystkie biblioteki
# The arrow that goes to the range before: the week, the month, or the year before.
stats-screen-previous = Poprzedni okres
# The arrow that goes to the range after: the week, the month, or the year after.
stats-screen-next = Następny okres
# The button beside the arrows that goes back to the range that holds today. It shows only
# while the range does not hold today (StatsWeekPast.dc.html).
stats-screen-today = Dzisiaj
stats-screen-time-from-app-reader = Czas z widoku czytania w aplikacji { -brand-name }
stats-screen-books-finished = Ukończone książki
stats-screen-top-authors-genres-series = Najczęściej czytani autorzy, gatunki i serie
stats-screen-by-time-read = Według czasu czytania
stats-screen-by-books-finished = Według ukończonych książek
stats-screen-top-authors = Najczęściej czytani autorzy
stats-screen-top-genres = Najczęściej czytane gatunki
stats-screen-top-series = Najczęściej czytane serie
stats-screen-year-in-review = Podsumowanie roku
stats-screen-year-books-card-by-card = Twój rok w książkach, karta po karcie
stats-screen-by-hour-day = Według godziny
stats-screen-by-day-week = Według dnia tygodnia
# After the time read of the period: "21 h 46 min read".
stats-screen-read = czytania
# The names of the rows of tabs for a screen reader.
stats-screen-period-tabs = Okres
stats-screen-scope-tabs = Biblioteki
stats-screen-order-tabs = Kolejność list najczęściej czytanych
# The description of the tabs By time read and By books finished for a screen reader: Orca
# 46 says no name of a row of tabs, and the heading of the top lists is not on the way of
# Tab.
stats-screen-order-tabs-spoken = Kolejność najczęściej czytanych autorów, gatunków i serii
# The names of the arrows for a screen reader: the period that each arrow goes to.
stats-screen-previous-week = Poprzedni tydzień
stats-screen-previous-month = Poprzedni miesiąc
stats-screen-previous-year = Poprzedni rok
stats-screen-next-week = Następny tydzień
stats-screen-next-month = Następny miesiąc
stats-screen-next-year = Następny rok

### Year in review (YearReview*.dc.html): crates/ryn-ui/src/stats/story.rs.

stats-story-see-your-year = Zobacz swój rok
stats-story-not-now = Nie teraz
stats-story-saved-the-image = Zapisano obraz.
stats-story-copied-the-image = Skopiowano obraz.
stats-story-close-esc = Zamknij · Esc
stats-story-copy-image = Kopiuj obraz
stats-story-save-as-image = Zapisz jako obraz…
# The hint at the bottom of year in review. "move" is to go to the next or the previous card.
# "pause" is to pause and play the story.
stats-story-arrows-move-space-pause-esc-close = ← →, aby przejść · Spacja, aby wstrzymać · Esc, aby zamknąć
# The names of the buttons of the story for a screen reader, and the key of Close.
stats-story-close = Zamknij
stats-story-key-esc = Esc
stats-story-previous = Poprzednia karta
stats-story-next = Następna karta
stats-story-pause = Wstrzymaj
stats-story-play = Odtwórz
stats-story-mute = Wycisz muzykę
stats-story-unmute = Włącz muzykę
stats-story-key-play = P
stats-story-key-mute = M
stats-story-pause-tip = Wstrzymaj · P
stats-story-play-tip = Odtwórz · P
stats-story-mute-tip = Wycisz muzykę · M
stats-story-unmute-tip = Włącz muzykę · M
stats-story-app = { -brand-name }

### The image of a card of year in review: crates/ryn-ui/src/stats/review_image.rs.

stats-image-app = { -brand-name }

### The months, the days, and the texts with an argument of crates/ryn-view/src/stats/mod.rs.

# The name of a month in a date ("20 May 2026", "1–31 May") and in a sentence of the
# stats ("Since May 2026", "in May", "That was May."). A language with cases writes the
# form of a date here: Polish "maja". The month alone is stats-month-alone-1 to -12.
stats-month-1 = stycznia
stats-month-2 = lutego
stats-month-3 = marca
stats-month-4 = kwietnia
stats-month-5 = maja
stats-month-6 = czerwca
stats-month-7 = lipca
stats-month-8 = sierpnia
stats-month-9 = września
stats-month-10 = października
stats-month-11 = listopada
stats-month-12 = grudnia
# The name of a month alone, not in a date or a sentence: the title of a month of the
# stats ("May 2026"), the label of a month on the shelf of year in review ("May"), and the
# months that a screen reader speaks for the shelf. A language with cases writes the
# nominative here: Polish "maj", not "maja". In most languages it is the word of
# stats-month-1 to -12.
stats-month-alone-1 = styczeń
stats-month-alone-2 = luty
stats-month-alone-3 = marzec
stats-month-alone-4 = kwiecień
stats-month-alone-5 = maj
stats-month-alone-6 = czerwiec
stats-month-alone-7 = lipiec
stats-month-alone-8 = sierpień
stats-month-alone-9 = wrzesień
stats-month-alone-10 = październik
stats-month-alone-11 = listopad
stats-month-alone-12 = grudzień
# The title of a month of the stats: "May 2026". $month is stats-month-alone-1 to -12.
stats-month-title = { $month } { $year }
stats-month-short-1 = sty
stats-month-short-2 = lut
stats-month-short-3 = mar
stats-month-short-4 = kwi
stats-month-short-5 = maj
stats-month-short-6 = cze
stats-month-short-7 = lip
stats-month-short-8 = sie
stats-month-short-9 = wrz
stats-month-short-10 = paź
stats-month-short-11 = lis
stats-month-short-12 = gru
# The label of each month under the bars of the story card of the busiest month:
# the first letter of the month, "J F M A M J J A S O N D". 1 is January.
stats-month-letter-1 = S
stats-month-letter-2 = L
stats-month-letter-3 = M
stats-month-letter-4 = K
stats-month-letter-5 = M
stats-month-letter-6 = C
stats-month-letter-7 = L
stats-month-letter-8 = S
stats-month-letter-9 = W
stats-month-letter-10 = P
stats-month-letter-11 = L
stats-month-letter-12 = G
# The days of the week under the bars of Week. 0 is Monday.
stats-weekday-short-0 = Pn
stats-weekday-short-1 = Wt
stats-weekday-short-2 = Śr
stats-weekday-short-3 = Cz
stats-weekday-short-4 = Pt
stats-weekday-short-5 = So
stats-weekday-short-6 = Nd
# The caption of the chart of the days. $weekday is 0 for Monday.
stats-most-on = Najwięcej { $weekday ->
    [0] w poniedziałki
    [1] we wtorki
    [2] w środy
    [3] w czwartki
    [4] w piątki
    [5] w soboty
   *[6] w niedziele
}
# A time: "45 min", "2 h", "1 h 30 min".
stats-time-minutes = { $minutes } min
stats-time-hours = { $hours } godz.
stats-time-hours-minutes = { $hours } godz. { $minutes } min
stats-books = { $count ->
    [one] 1 książka
    [few] { $count } książki
    [many] { $count } książek
   *[other] { $count } książki
}
stats-days = { $count ->
    [one] 1 dzień
    [few] { $count } dni
    [many] { $count } dni
   *[other] { $count } dnia
}
# A time in words: $shown is the count with a thousands separator.
stats-hours = { $count ->
    [one] 1 godzina
    [few] { $shown } godziny
    [many] { $shown } godzin
   *[other] { $shown } godziny
}
stats-minutes = { $count ->
    [one] 1 minuta
    [few] { $count } minuty
    [many] { $count } minut
   *[other] { $count } minuty
}
stats-since-month = Od { $month } { $year }
stats-since-year = Od { $year }
stats-daily-average = Średnio dziennie: { $time }
stats-monthly-average = Średnio miesięcznie: { $time }
# The range before the range of the stats, after "Up from 3": "in October", "in 2025".
stats-in-month = w ciągu { $month }
stats-in-year = w roku { $year }
# The lines of the figures. $when is "the week before", stats-in-month, or stats-in-year.
stats-up-from = Wzrost z { $before } { $when }
stats-down-from = Spadek z { $before } { $when }
stats-as-many-as = Tyle samo co { $when }
# $range is week, month, year, or all.
stats-none-this = Brak { $range ->
    [week] w tym tygodniu
    [month] w tym miesiącu
    [year] w tym roku
   *[all] do tej pory
}
stats-not-enough = Za mało czytania { $range ->
    [week] w tym tygodniu
    [month] w tym miesiącu
    [year] w tym roku
   *[all] do tej pory
}
stats-no-finished = Brak ukończonych książek { $range ->
    [week] w tym tygodniu
    [month] w tym miesiącu
    [year] w tym roku
   *[all] do tej pory
}.
stats-no-reading = Brak czytania w aplikacji { -brand-name } { $range ->
    [week] w tym tygodniu
    [month] w tym miesiącu
    [year] w tym roku
   *[all] do tej pory
}
# The line under Pages of finished books: "391,000 words", "391,000 words in 3 of 4 books",
# "In 4 books" (the pages come from these books), "In 3 of 4 books". $counted and $paged are
# numbers; $books is a text of stats-books.
stats-words = { $words } słów
stats-words-in = { $words } słów, policzono { $counted } na { $books }
stats-in-books = Łącznie: { $books }
stats-in-some-books = Policzono { $paged } na { $books }
stats-longest-span = Najdłuższa: { $days } · { $span }
stats-longest = Najdłuższa: { $days }
# The line of Streak when the range has no streak, while a streak goes on today: the figure
# is the streak of today (StatsWeekPast.dc.html). $range is week, month, year, or all.
stats-longest-none = Najdłuższa { $range ->
    [week] w tym tygodniu
    [month] w tym miesiącu
    [year] w tym roku
   *[all] do tej pory
}: brak
stats-rated = Oceniono: { $books }
# A large number of words: "1.2 million". It is $words of stats-words and stats-words-in,
# directly before the word "words": "1.2 million words".
stats-million = { $value } mln
stats-finished-on = Ukończono: { $date }
# The button at the head of Books finished: it opens the library on the tab Read, with all
# the finished books of every range (the status Read), not only the books of the range.
stats-all-finished-books = Wszystkie ukończone książki
# An hour of the day on a 12-hour clock: $hour is 1 to 11. stats-rules-12-am and
# stats-rules-12-pm are the hours 0 and 12. stats-most-at and stats-busiest-line show it.
stats-hour-am = { $hour }:00
stats-hour-pm = { $hour } po południu
stats-most-at = Najwięcej o { $hour }
stats-undated = { $dated } z widoku czytania w aplikacji { -brand-name } według miesięcy i { $undated } z czytnika Kobo bez daty. Słupki pokazują czas z datą.
# In the place of the empty chart of All time when all the time read comes from the Kobo
# without a date (StatsAllKobo.dc.html).
stats-undated-only = { $undated } z czytnika Kobo bez daty. Słupki pokazują tylko czas z widoku czytania w aplikacji { -brand-name }.
# Under the chart of Week, Month, and Year when the range has no time from the reader and the
# library has time from the Kobo without a date (StatsWeekPast.dc.html).
stats-undated-elsewhere = Czas z czytnika Kobo nie ma dat, więc liczy go tylko zakres „Cały okres”.
# The card of year in review over the library: "12 books, 40 hours for an average reader,
# and your top author. A short story of your year." The time is the time that an average
# reader takes for the books finished in the year, not the time read.
stats-list-and = { $rest } i { $last }
stats-card-line = { $list }. Krótka historia Twojego roku.
# A part of stats-card-line: $time is a text of stats-hours or stats-minutes.
stats-card-time-average = { $time } dla przeciętnego czytelnika
stats-year-label = { $year } w książkach
stats-year-title = Twój rok { $year } w książkach
# The place of a card in the story: "3 of 11".
stats-card-place = { $index } z { $count }

### The words of Stats for a screen reader: crates/ryn-view/src/stats/mod.rs.

# The period that Stats shows: "October 2026, 1–31 October". $title is the title of the
# period, and $sub the line under it.
stats-period-spoken = { $title }, { $sub }
# A time read in words, with hours and minutes: "69 hours 23 minutes".
stats-hours-minutes-spoken = { $hours ->
    [one] 1 godzina
    [few] { $hours } godziny
    [many] { $hours } godzin
   *[other] { $hours } godziny
} { $minutes ->
    [one] 1 minuta
    [few] { $minutes } minuty
    [many] { $minutes } minut
   *[other] { $minutes } minuty
}
# A rating in words. $full is the number of whole stars, and $half is yes or no.
stats-rating-spoken = { $half ->
    [yes] { $full ->
        [0] pół gwiazdki
        [one] 1 i pół gwiazdki
        [few] { $full } i pół gwiazdki
        [many] { $full } i pół gwiazdki
       *[other] { $full } i pół gwiazdki
    }
   *[no] { $full ->
        [one] 1 gwiazdka
        [few] { $full } gwiazdki
        [many] { $full } gwiazdek
       *[other] { $full } gwiazdki
    }
}
# A book of Books finished: "Dune, finished 1 March 2024, 5 stars". $rating is a text of
# stats-rating-spoken.
stats-finished-spoken = { $title }, ukończono { $date }
stats-finished-rated-spoken = { $title }, ukończono { $date }, { $rating }
# A book of Books finished with its page count: "Walden, finished 30 November 2025, 352
# pages, 5 stars". $pages is a number, and $shown is $pages with a thousands separator.
stats-finished-paged-spoken = { $title }, ukończono { $date }, { $pages ->
    [one] 1 strona
    [few] { $shown } strony
    [many] { $shown } stron
   *[other] { $shown } strony
}
stats-finished-paged-rated-spoken = { $title }, ukończono { $date }, { $pages ->
    [one] 1 strona
    [few] { $shown } strony
    [many] { $shown } stron
   *[other] { $shown } strony
}, { $rating }
# The books finished for a screen reader: the name of the group of their tiles, and the
# description of the first tile, with the keys of the group.
stats-finished-group-spoken = Ukończone książki, od najnowszej
stats-finished-keys-spoken = Klawisze strzałek przechodzą od książki do książki.
# The keys of a tile of the books finished, after stats-finished-keys-spoken.
stats-finished-open-spoken = Klawisz Return otwiera kartę książki, a klawisz Menu otwiera jej czynności.
# The description of the first tile of several: $arrows is stats-finished-keys-spoken, and
# $open is stats-finished-open-spoken.
stats-finished-tile-keys-spoken = { $arrows } { $open }
# A row of a top list: "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished".
# $time is a time in words, and $books counts the books finished in the period.
stats-top-spoken = { $place }. { $name }: { $time } czytania, { $books ->
    [one] 1 ukończona książka
    [few] { $books } ukończone książki
    [many] { $books } ukończonych książek
   *[other] { $books } ukończonej książki
}
# What Stats counted in the period: "21 hours read, 1 book finished, 880 pages of finished
# books". The pages are those of the figure Pages of finished books. $time is a time in
# words, $books and $pages are numbers, and $shown is $pages with a thousands separator.
stats-summary-spoken = { $time } czytania, { $books ->
    [one] 1 ukończona książka
    [few] { $books } ukończone książki
    [many] { $books } ukończonych książek
   *[other] { $books } ukończonej książki
}, { $pages ->
    [one] 1 strona ukończonych książek
    [few] { $shown } strony ukończonych książek
    [many] { $shown } stron ukończonych książek
   *[other] { $shown } strony ukończonych książek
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
stats-story-keys-space-pauses-spoken = Historia odtwarza się sama: każda karta jest widoczna przez kilka sekund. Klawisze strzałek w lewo i w prawo przechodzą między kartami. Spacja lub klawisz P wstrzymuje i wznawia historię, a klawisz M wycisza muzykę. Klawisz Esc zamyka historię.
# The description of the first row of a top list for a screen reader: the keys of the list.
stats-top-keys-spoken = Klawisze strzałek w górę i w dół przechodzą po liście.

### The cards of year in review.

stats-review-kicker = { $year } w książkach
# The line of the card of the time, under "214 hours of reading". The time is the time that
# an average reader takes for the books finished in the year, not the time read. $books is
# the number of books finished, and $shown the number with a thousands separator. $count is
# the number of pages, and $pages the number with a thousands separator.
stats-totals-average-pages = Tyle czasu przeciętny czytelnik potrzebuje na { $books ->
    [one] Twoją książkę i jej { $count ->
        [one] 1 stronę
        [few] { $pages } strony
        [many] { $pages } stron
       *[other] { $pages } strony
    }
    [few] { $shown } Twoje książki i ich { $count ->
        [one] 1 stronę
        [few] { $pages } strony
        [many] { $pages } stron
       *[other] { $pages } strony
    }
    [many] { $shown } Twoich książek i ich { $count ->
        [one] 1 stronę
        [few] { $pages } strony
        [many] { $pages } stron
       *[other] { $pages } strony
    }
   *[other] { $shown } Twojej książki i jej { $count ->
        [one] 1 stronę
        [few] { $pages } strony
        [many] { $pages } stron
       *[other] { $pages } strony
    }
}.
stats-totals-average = Tyle czasu przeciętny czytelnik potrzebuje na { $books ->
    [one] Twoją książkę
    [few] { $shown } Twoje książki
    [many] { $shown } Twoich książek
   *[other] { $shown } Twojej książki
}.
# The pages of the year: $count is the number, and $pages the number with a thousands
# separator.
stats-totals-pages = Łącznie { $count ->
    [one] 1 strona
    [few] { $pages } strony
    [many] { $pages } stron
   *[other] { $pages } strony
}.
# The line under the name of the top author. "their books" are the books of that author
# finished in the year: "22 hours for an average reader, with 4 of their books". $time is
# the time that an average reader takes for them: a text of stats-hours, or of stats-minutes
# under an hour.
stats-author-average = { $time } dla przeciętnego czytelnika, książki tego autora: { $books }
stats-author-finished = Ukończone książki tego autora: { $books }
# The line under the top genre: its share of the time that an average reader takes for the
# books finished in the year. $books is a text of stats-books.
stats-genre-average = { $share }% Twojego czasu dla przeciętnego czytelnika ({ $books })
# The line under a top genre without a finished book: stats-genre-average without its count.
stats-genre-average-time = { $share }% Twojego czasu dla przeciętnego czytelnika
stats-genre-finished = { $share }% ukończonych przez Ciebie książek
stats-longest-book-pages = str. w książce „{ $title }”
stats-fastest-on = { $date }
stats-fastest-from-to = od { $from } do { $to }
stats-fastest-headline = { $days ->
    [one] dzień
    [few] dni
    [many] dni
   *[other] dnia
} na książkę „{ $title }”
stats-fastest-pages = { $pages } str., { $when }
stats-fastest-read = Przeczytano { $when }
# The other books with the highest rating: "★★★★★ · and 2 more books with 5 stars".
stats-rated-others = { $stars } · i jeszcze { $count } { $count ->
    [one] książka
    [few] książki
    [many] książek
   *[other] książki
} z oceną { $rating }
# The rating after "with" in stats-rated-others: "4¼ stars", "4½ stars", "4¾ stars",
# "5 stars".
stats-stars-half = { $full }½ gwiazdki
stats-stars-quarter = { $full }¼ gwiazdki
stats-stars-three-quarters = { $full }¾ gwiazdki
stats-stars = { $count ->
    [one] 1 gwiazdka
    [few] { $count } gwiazdki
    [many] { $count } gwiazdek
   *[other] { $count } gwiazdki
}
stats-streak-line = Od { $from } do { $to }, co najmniej 5 minut dziennie
stats-busiest-month = Najwięcej czytania w ciągu { $month }
# The line under the busiest month: $time is the time read in the reader in that month
# ("31 hours"), not an estimate.
stats-busiest-line-reader = { $time } w widoku czytania w aplikacji { -brand-name }. A najczęściej czytasz o { $hour }.
stats-read-most-at = Najczęściej czytasz o { $hour }
stats-first-word-in = Twoje pierwsze słowo to „{ $word }” z książki „{ $title }”
stats-first-word = Twoje pierwsze słowo to „{ $word }”
# The labels of the figures of the summary card, under their values. "214 h for an average
# reader" is the time that an average reader takes for the books finished in the year.
stats-summary-average = dla przeciętnego czytelnika
stats-summary-pages = strony
# The name of the file of the image of the summary card.
stats-image-name = { -brand-name } { $year } w książkach.png
# The captions of the books on the cards: "First · finished 3 January".
stats-card-finished-label = { $label } · ukończono: { $date }
stats-card-finished = Ukończono: { $date }
# The error if the image of the summary card does not save.
# $reason is the message of the fault, or shared-choose-another-folder.
stats-story-not-saved = Obraz nie został zapisany. { $reason }
# The error if the image of the summary card does not go on the clipboard.
stats-story-not-copied = Obraz nie został skopiowany. Spróbuj ponownie.
# What a screen reader hears after "See your year" of the card of the library: what the story
# holds, where the other years are, and the key that goes there. $year is the year of the
# story: "2026". $back is Shift+Tab on Linux. The sidebar comes last in the Tab order, and
# readers took the status tabs of the library for the sidebar.
stats-story-see-your-year-spoken = Historia Twojego czytania w roku { $year }. Ekran „Statystyki” na pasku bocznym pokazuje każdy rok i ukończone książki: skrót { $back } z pola wyszukiwania prowadzi przez pasek boczny z powrotem do ekranu „Statystyki”.
# The framing cards of year in review: words without figures, the same for each reader
# (docs/reading/stats.md, "The cards"). Each card shows its lines one after another.
stats-framing-opening = Spójrzmy wstecz na Twój rok w książkach.
stats-framing-opening-line = Każda przewrócona strona jest gdzieś tutaj.
stats-framing-places = Bywasz w miejscach, które nie istnieją,
stats-framing-places-people = i poznajesz ludzi, którzy nigdy nie żyli.
stats-framing-rain = Deszcz za oknem.
stats-framing-rain-cup = Stygnąca herbata.
stats-framing-rain-page = Jeszcze jedna strona.
stats-framing-moments = Gdzieś na tych stronach zdarzyło Ci się śmiać na głos.
stats-framing-moments-cried = Gdzieś zdarzyło Ci się trochę popłakać. I to jest w porządku.
stats-framing-conversation = Książka to rozmowa z kimś, kogo być może nigdy nie spotkasz.
stats-framing-conversation-line = W tym roku przemówiło do Ciebie wielu ludzi.
# The line of the card "Conversation" in a year with books of one author.
stats-framing-conversation-one = W tym roku jeden głos skupiał całą Twoją uwagę.
stats-framing-closing = Gdzieś już czeka Twoja następna ulubiona książka.
stats-framing-closing-line = Za następny rozdział!
# The card of the shelf: the breather, then the covers of the year from December back to
# January, then its last words. $month is the month of the first book: "January".
stats-shelf-breath = Weź oddech.
stats-shelf-breath-line = Przypomnij sobie tamte chwile.
stats-shelf-end = Z powrotem do { $month }.
stats-shelf-end-line = Spójrz, ile już za Tobą.
# The name of a month on the shelf, with the books of the month that the shelf does not
# show: "May · and 3 more".
stats-shelf-month-more = { $month } · i jeszcze { $count }
# The card "Words that stayed with you": one highlight, and its book. $title is the title of
# the book, $author its author.
stats-words-stayed-kicker = Słowa, które zostały z Tobą
stats-words-stayed-book = — { $title }, { $author }
stats-words-stayed-title = — { $title }
# The card "Authors": the number of the authors of the books read in the year.
stats-authors-kicker = Głosy tego roku
stats-authors-headline = autorów w Twoich lekturach
stats-authors-one-headline = autor w Twoich lekturach
# The line of a year with books of only one author.
stats-authors-only = { $name } i nikt inny. Wierność.
stats-authors-two = { $a } i { $b }
stats-authors-three = { $a }, { $b } i { $c }
# The three authors with the most time read, and the others: "Kazuo Ishiguro, Susanna
# Clarke, Ted Chiang, and 20 more".
stats-authors-more = { $names } i jeszcze { $count }
# The pill of the music of the story: the song that plays, and its words for a screen
# reader. The title and the artist are names: keep them.
stats-story-song-title = Bluebonnet
stats-story-song-artist = Kistol
stats-story-song-spoken = Muzyka: Bluebonnet, wykonawca: Kistol
# The words of the card of the shelf for a screen reader: the months of the shelf.
stats-shelf-spoken = Książki Twojego roku, miesiąc po miesiącu: { $months }.
