## Reading stats and year in review: crates/ryn-ui/src/stats/, crates/ryn-view/src/stats/,
## crates/ryn-api/src/stats.rs, and the boards Stats*.dc.html, LibraryYearCard.dc.html, and
## YearReview*.dc.html of design/quire/.

# The ranges of the stats.
stats-range-week = Week
stats-range-month = Month
stats-range-year = Year
stats-range-all-time = All time

### The rules of the screens: crates/ryn-view/src/stats/mod.rs.

stats-rules-all-time = All time
stats-rules-this-week = This week
stats-rules-last-week = Last week
stats-rules-monday-to-sunday = Monday to Sunday
stats-rules-january-to-december = January to December
stats-rules-under-1-min = under 1 min
stats-rules-the-week-before = the week before
stats-rules-none-yet = None yet
stats-rules-no-books-finished = No books finished
# The line under Streak if there is no streak. "one" is a streak: read 5 minutes in a day to
# start a streak.
stats-rules-read-5-minutes-start-one = Read 5 minutes to start one
stats-rules-books-finished = Books finished
# The figure of the page counts of the books finished in the range. Its rule stays: the
# pages of a book count when the book is finished.
stats-rules-pages-read = Pages of finished books
stats-rules-streak = Streak
stats-rules-reading-speed = Reading speed
stats-rules-words-per-minute = words per minute
stats-rules-average-rating = Average rating
stats-rules-no-books-rated = No books rated
stats-rules-no-reading-app-yet = No reading in { -brand-name } yet
stats-rules-12-am = 12 am
stats-rules-12-pm = 12 pm
stats-rules-your-top-author = your top author
stats-rules-short-story-year = A short story of your year.
stats-rules-hour-of-reading = hour of reading
stats-rules-hours-of-reading = hours of reading
stats-rules-minutes-of-reading = minutes of reading
stats-rules-book-finished = book finished
stats-rules-books-finished-2 = books finished
stats-rules-from-january-to-december = From January to December
stats-rules-first-book-last = Your first book and your last
stats-rules-your-top-author-2 = Your top author
stats-rules-your-top-genre = Your top genre
stats-rules-your-longest-book = Your longest book
stats-rules-your-fastest-finish = Your fastest finish
stats-rules-your-highest-rated = Your highest rated
stats-rules-your-longest-streak = Your longest streak
stats-rules-days-in-a-row = days in a row
stats-rules-when-you-read = When you read
stats-rules-my-words = My Words
stats-rules-word-you-saved = word you saved
stats-rules-words-you-saved = words you saved
stats-rules-year-one-card = Your year, in one card
stats-rules-longest-streak = longest streak
stats-rules-top-author = top author
stats-rules-top-genre = top genre

### The card of the year in the library (LibraryYearCard.dc.html): crates/ryn-view/src/stats/card.rs.

# The labels of the first and the last book that the user finished in the year, on the card
# "Your first book and your last": "First · finished 3 January".
stats-card-first = First
stats-card-last = Last

### The screen Stats (Stats*.dc.html): crates/ryn-ui/src/stats/screen.rs.

stats-screen-stats = Stats
stats-screen-this-library = This library
stats-screen-all-libraries = All libraries
# The arrow that goes to the range before: the week, the month, or the year before.
stats-screen-previous = Previous
# The arrow that goes to the range after: the week, the month, or the year after.
stats-screen-next = Next
# The button beside the arrows that goes back to the range that holds today. It shows only
# while the range does not hold today (StatsWeekPast.dc.html).
stats-screen-today = Today
stats-screen-time-from-app-reader = Time from the { -brand-name } reader
stats-screen-books-finished = Books finished
stats-screen-top-authors-genres-series = Top authors, genres, and series
stats-screen-by-time-read = By time read
stats-screen-by-books-finished = By books finished
stats-screen-top-authors = Top authors
stats-screen-top-genres = Top genres
stats-screen-top-series = Top series
stats-screen-year-in-review = Year in review
stats-screen-year-books-card-by-card = Your year in books, card by card
stats-screen-by-hour-day = By hour of the day
stats-screen-by-day-week = By day of the week
# After the time read of the period: "21 h 46 min read".
stats-screen-read = read
# The names of the rows of tabs for a screen reader.
stats-screen-period-tabs = Period
stats-screen-scope-tabs = Libraries
stats-screen-order-tabs = Order of the top lists
# The description of the tabs By time read and By books finished for a screen reader: Orca
# 46 says no name of a row of tabs, and the heading of the top lists is not on the way of
# Tab.
stats-screen-order-tabs-spoken = The order of the top authors, genres, and series
# The names of the arrows for a screen reader: the period that each arrow goes to.
stats-screen-previous-week = Previous week
stats-screen-previous-month = Previous month
stats-screen-previous-year = Previous year
stats-screen-next-week = Next week
stats-screen-next-month = Next month
stats-screen-next-year = Next year

### Year in review (YearReview*.dc.html): crates/ryn-ui/src/stats/story.rs.

stats-story-see-your-year = See your year
stats-story-not-now = Not now
stats-story-saved-the-image = Saved the image.
stats-story-copied-the-image = Copied the image.
stats-story-close-esc = Close · Esc
stats-story-copy-image = Copy image
stats-story-save-as-image = Save as image…
# The hint at the bottom of year in review. "move" is to go to the next or the previous card.
# "pause" is to pause and play the story.
stats-story-arrows-move-space-pause-esc-close = ← → to move · Space to pause · Esc to close
# The names of the buttons of the story for a screen reader, and the key of Close.
stats-story-close = Close
stats-story-key-esc = Esc
stats-story-previous = Previous card
stats-story-next = Next card
stats-story-pause = Pause
stats-story-play = Play
stats-story-mute = Mute the music
stats-story-unmute = Turn on the music
stats-story-key-play = P
stats-story-key-mute = M
stats-story-pause-tip = Pause · P
stats-story-play-tip = Play · P
stats-story-mute-tip = Mute the music · M
stats-story-unmute-tip = Turn on the music · M
stats-story-app = { -brand-name }

### The image of a card of year in review: crates/ryn-ui/src/stats/review_image.rs.

stats-image-app = { -brand-name }

### The months, the days, and the texts with an argument of crates/ryn-view/src/stats/mod.rs.

# The name of a month in a date ("20 May 2026", "1–31 May") and in a sentence of the
# stats ("Since May 2026", "in May", "That was May."). A language with cases writes the
# form of a date here: Polish "maja". The month alone is stats-month-alone-1 to -12.
stats-month-1 = January
stats-month-2 = February
stats-month-3 = March
stats-month-4 = April
stats-month-5 = May
stats-month-6 = June
stats-month-7 = July
stats-month-8 = August
stats-month-9 = September
stats-month-10 = October
stats-month-11 = November
stats-month-12 = December
# The name of a month alone, not in a date or a sentence: the title of a month of the
# stats ("May 2026"), the label of a month on the shelf of year in review ("May"), and the
# months that a screen reader speaks for the shelf. A language with cases writes the
# nominative here: Polish "maj", not "maja". In most languages it is the word of
# stats-month-1 to -12.
stats-month-alone-1 = January
stats-month-alone-2 = February
stats-month-alone-3 = March
stats-month-alone-4 = April
stats-month-alone-5 = May
stats-month-alone-6 = June
stats-month-alone-7 = July
stats-month-alone-8 = August
stats-month-alone-9 = September
stats-month-alone-10 = October
stats-month-alone-11 = November
stats-month-alone-12 = December
# The title of a month of the stats: "May 2026". $month is stats-month-alone-1 to -12.
stats-month-title = { $month } { $year }
stats-month-short-1 = Jan
stats-month-short-2 = Feb
stats-month-short-3 = Mar
stats-month-short-4 = Apr
stats-month-short-5 = May
stats-month-short-6 = Jun
stats-month-short-7 = Jul
stats-month-short-8 = Aug
stats-month-short-9 = Sep
stats-month-short-10 = Oct
stats-month-short-11 = Nov
stats-month-short-12 = Dec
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
stats-weekday-short-0 = Mon
stats-weekday-short-1 = Tue
stats-weekday-short-2 = Wed
stats-weekday-short-3 = Thu
stats-weekday-short-4 = Fri
stats-weekday-short-5 = Sat
stats-weekday-short-6 = Sun
# The caption of the chart of the days. $weekday is 0 for Monday.
stats-most-on = Most on { $weekday ->
    [0] Mondays
    [1] Tuesdays
    [2] Wednesdays
    [3] Thursdays
    [4] Fridays
    [5] Saturdays
   *[6] Sundays
}
# A time: "45 min", "2 h", "1 h 30 min".
stats-time-minutes = { $minutes } min
stats-time-hours = { $hours } h
stats-time-hours-minutes = { $hours } h { $minutes } min
stats-books = { $count ->
    [one] 1 book
   *[other] { $count } books
}
stats-days = { $count ->
    [one] 1 day
   *[other] { $count } days
}
# A time in words: $shown is the count with a thousands separator.
stats-hours = { $count ->
    [one] 1 hour
   *[other] { $shown } hours
}
stats-minutes = { $count ->
    [one] 1 minute
   *[other] { $count } minutes
}
stats-since-month = Since { $month } { $year }
stats-since-year = Since { $year }
stats-daily-average = Daily average { $time }
stats-monthly-average = Monthly average { $time }
# The range before the range of the stats, after "Up from 3": "in October", "in 2025".
stats-in-month = in { $month }
stats-in-year = in { $year }
# The lines of the figures. $when is "the week before", stats-in-month, or stats-in-year.
stats-up-from = Up from { $before } { $when }
stats-down-from = Down from { $before } { $when }
stats-as-many-as = As many as { $when }
# $range is week, month, year, or all.
stats-none-this = None this { $range ->
    [week] week
    [month] month
    [year] year
   *[all] time
}
stats-not-enough = Not enough reading this { $range ->
    [week] week
    [month] month
    [year] year
   *[all] time
}
stats-no-finished = No books finished this { $range ->
    [week] week
    [month] month
    [year] year
   *[all] time
}.
stats-no-reading = No reading in { -brand-name } this { $range ->
    [week] week
    [month] month
    [year] year
   *[all] time
}
# The line under Pages of finished books: "391,000 words", "391,000 words in 3 of 4 books",
# "In 4 books" (the pages come from these books), "In 3 of 4 books". $counted and $paged are
# numbers; $books is a text of stats-books.
stats-words = { $words } words
stats-words-in = { $words } words in { $counted } of { $books }
stats-in-books = In { $books }
stats-in-some-books = In { $paged } of { $books }
stats-longest-span = Longest { $days } · { $span }
stats-longest = Longest { $days }
# The line of Streak when the range has no streak, while a streak goes on today: the figure
# is the streak of today (StatsWeekPast.dc.html). $range is week, month, year, or all.
stats-longest-none = Longest this { $range ->
    [week] week
    [month] month
    [year] year
   *[all] time
}: none
stats-rated = { $books } rated
# A large number of words: "1.2 million". It is $words of stats-words and stats-words-in,
# directly before the word "words": "1.2 million words".
stats-million = { $value } million
stats-finished-on = Finished { $date }
# The button at the head of Books finished: it opens the library on the tab Read, with all
# the finished books of every range (the status Read), not only the books of the range.
stats-all-finished-books = All finished books
# An hour of the day on a 12-hour clock: $hour is 1 to 11. stats-rules-12-am and
# stats-rules-12-pm are the hours 0 and 12. stats-most-at and stats-busiest-line show it.
stats-hour-am = { $hour } am
stats-hour-pm = { $hour } pm
stats-most-at = Most at { $hour }
stats-undated = { $dated } from the { -brand-name } reader by month, and { $undated } from the e-reader without a date. The bars show the time with a date.
# In the place of the empty chart of All time when all the time read comes from the e-reader
# without a date (StatsAllKobo.dc.html).
stats-undated-only = { $undated } from the e-reader without a date. The bars show only the time from the { -brand-name } reader.
# Under the chart of Week, Month, and Year when the range has no time from the reader and the
# library has time from the e-reader without a date (StatsWeekPast.dc.html).
stats-undated-elsewhere = The time from the e-reader has no dates, so only All time counts it.
# The card of year in review over the library: "12 books, 40 hours for an average reader,
# and your top author. A short story of your year." The time is the time that an average
# reader takes for the books finished in the year, not the time read.
stats-list-and = { $rest }, and { $last }
stats-card-line = { $list }. A short story of your year.
# A part of stats-card-line: $time is a text of stats-hours or stats-minutes.
stats-card-time-average = { $time } for an average reader
stats-year-label = { $year } in books
stats-year-title = Your { $year } in books
# The place of a card in the story: "3 of 11".
stats-card-place = { $index } of { $count }

### The words of Stats for a screen reader: crates/ryn-view/src/stats/mod.rs.

# The period that Stats shows: "October 2026, 1–31 October". $title is the title of the
# period, and $sub the line under it.
stats-period-spoken = { $title }, { $sub }
# A time read in words, with hours and minutes: "69 hours 23 minutes".
stats-hours-minutes-spoken = { $hours ->
    [one] 1 hour
   *[other] { $hours } hours
} { $minutes ->
    [one] 1 minute
   *[other] { $minutes } minutes
}
# A rating in words. $full is the number of whole stars, and $half is yes or no.
stats-rating-spoken = { $half ->
    [yes] { $full ->
        [0] half a star
       *[other] { $full } and a half stars
    }
   *[no] { $full ->
        [one] 1 star
       *[other] { $full } stars
    }
}
# A book of Books finished: "Dune, finished 1 March 2024, 5 stars". $rating is a text of
# stats-rating-spoken.
stats-finished-spoken = { $title }, finished { $date }
stats-finished-rated-spoken = { $title }, finished { $date }, { $rating }
# A book of Books finished with its page count: "Walden, finished 30 November 2025, 352
# pages, 5 stars". $pages is a number, and $shown is $pages with a thousands separator.
stats-finished-paged-spoken = { $title }, finished { $date }, { $pages ->
    [one] 1 page
   *[other] { $shown } pages
}
stats-finished-paged-rated-spoken = { $title }, finished { $date }, { $pages ->
    [one] 1 page
   *[other] { $shown } pages
}, { $rating }
# The books finished for a screen reader: the name of the group of their tiles, and the
# description of the first tile, with the keys of the group.
stats-finished-group-spoken = Books finished, the latest first
stats-finished-keys-spoken = The arrow keys move from book to book.
# The keys of a tile of the books finished, after stats-finished-keys-spoken.
stats-finished-open-spoken = Return opens the page of the book, and the Menu key opens its actions.
# The description of the first tile of several: $arrows is stats-finished-keys-spoken, and
# $open is stats-finished-open-spoken.
stats-finished-tile-keys-spoken = { $arrows } { $open }
# A row of a top list: "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished".
# $time is a time in words, and $books counts the books finished in the period.
stats-top-spoken = { $place }. { $name }: { $time } read, { $books ->
    [one] 1 book finished
   *[other] { $books } books finished
}
# What Stats counted in the period: "21 hours read, 1 book finished, 880 pages of finished
# books". The pages are those of the figure Pages of finished books. $time is a time in
# words, $books and $pages are numbers, and $shown is $pages with a thousands separator.
stats-summary-spoken = { $time } read, { $books ->
    [one] 1 book finished
   *[other] { $books } books finished
}, { $pages ->
    [one] 1 page of finished books
   *[other] { $shown } pages of finished books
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
stats-story-keys-space-pauses-spoken = The story plays by itself: each card shows for a few seconds. The Left and Right arrow keys go from card to card. Space or P pauses and plays the story, and M mutes the music. Escape closes.
# The description of the first row of a top list for a screen reader: the keys of the list.
stats-top-keys-spoken = Up and Down arrows move in the list.

### The cards of year in review.

stats-review-kicker = { $year } in books
# The line of the card of the time, under "214 hours of reading". The time is the time that
# an average reader takes for the books finished in the year, not the time read. $books is
# the number of books finished, and $shown the number with a thousands separator. $count is
# the number of pages, and $pages the number with a thousands separator.
stats-totals-average-pages = That is how long an average reader takes for { $books ->
    [one] your book and its { $count ->
        [one] 1 page
       *[other] { $pages } pages
    }
   *[other] your { $shown } books and their { $count ->
        [one] 1 page
       *[other] { $pages } pages
    }
}.
stats-totals-average = That is how long an average reader takes for { $books ->
    [one] your book
   *[other] your { $shown } books
}.
# The pages of the year: $count is the number, and $pages the number with a thousands
# separator.
stats-totals-pages = That is { $count ->
    [one] 1 page
   *[other] { $pages } pages
}.
# The line under the name of the top author. "their books" are the books of that author
# finished in the year: "22 hours for an average reader, with 4 of their books". $time is
# the time that an average reader takes for them: a text of stats-hours, or of stats-minutes
# under an hour.
stats-author-average = { $time } for an average reader, with { $books } of their books
stats-author-finished = { $books } of their books finished
# The line under the top genre: its share of the time that an average reader takes for the
# books finished in the year. $books is a text of stats-books.
stats-genre-average = { $share }% of your time for an average reader, in { $books }
# The line under a top genre without a finished book: stats-genre-average without its count.
stats-genre-average-time = { $share }% of your time for an average reader
stats-genre-finished = { $share }% of the books you finished
stats-longest-book-pages = pages of { $title }
stats-fastest-on = on { $date }
stats-fastest-from-to = from { $from } to { $to }
stats-fastest-headline = { $days ->
    [one] day
   *[other] days
} for { $title }
stats-fastest-pages = { $pages } pages, { $when }
stats-fastest-read = Read { $when }
# The other books with the highest rating: "★★★★★ · and 2 more books with 5 stars".
stats-rated-others = { $stars } · and { $count } more { $count ->
    [one] book
   *[other] books
} with { $rating }
# The rating after "with" in stats-rated-others: "4¼ stars", "4½ stars", "4¾ stars",
# "5 stars".
stats-stars-half = { $full }½ stars
stats-stars-quarter = { $full }¼ stars
stats-stars-three-quarters = { $full }¾ stars
stats-stars = { $count ->
    [one] 1 star
   *[other] { $count } stars
}
stats-streak-line = From { $from } to { $to }, at least 5 minutes each day
stats-busiest-month = { $month } was your busiest month
# The line under the busiest month: $time is the time read in the reader in that month
# ("31 hours"), not an estimate.
stats-busiest-line-reader = { $time } in the { -brand-name } reader. And you read most at { $hour }.
stats-read-most-at = You read most at { $hour }
stats-first-word-in = Your first was “{ $word }”, in { $title }
stats-first-word = Your first was “{ $word }”
# The labels of the figures of the summary card, under their values. "214 h for an average
# reader" is the time that an average reader takes for the books finished in the year.
stats-summary-average = for an average reader
stats-summary-pages = pages
# The name of the file of the image of the summary card.
stats-image-name = { -brand-name } { $year } in books.png
# The captions of the books on the cards: "First · finished 3 January".
stats-card-finished-label = { $label } · finished { $date }
stats-card-finished = Finished { $date }
# The error if the image of the summary card does not save.
# $reason is the message of the fault, or shared-choose-another-folder.
stats-story-not-saved = The image was not saved. { $reason }
# The error if the image of the summary card does not go on the clipboard.
stats-story-not-copied = The image was not copied. Try again.
# What a screen reader hears after "See your year" of the card of the library: what the story
# holds, where the other years are, and the key that goes there. $year is the year of the
# story: "2026". $back is Shift+Tab on Linux. The sidebar comes last in the Tab order, and
# readers took the status tabs of the library for the sidebar.
stats-story-see-your-year-spoken = The story of your reading in { $year }. Stats, in the sidebar, gives each year and the books finished: { $back } from the search goes back through the sidebar to Stats.
# The framing cards of year in review: words without figures, the same for each reader.
# Each card shows its lines one after another.
stats-framing-opening = Let’s look back at your year in books.
stats-framing-opening-line = Every page you turned is in here somewhere.
stats-framing-places = You’ve been to places that don’t exist,
stats-framing-places-people = and met people who never lived.
stats-framing-rain = Rain on the window.
stats-framing-rain-cup = A cup going cold.
stats-framing-rain-page = One more page.
stats-framing-moments = Somewhere in these pages, you laughed out loud.
stats-framing-moments-cried = Somewhere, you cried a little. That’s allowed.
stats-framing-conversation = A book is a conversation with someone you may never meet.
stats-framing-conversation-line = This year, you listened to a lot of people.
# The line of the card "Conversation" in a year with books of one author.
stats-framing-conversation-one = This year, one voice had your full attention.
stats-framing-closing = Somewhere, your next favourite book is already waiting.
stats-framing-closing-line = Here’s to the next chapter.
# The card of the shelf: the breather, then the covers of the year from December back to
# January, then its last words. $month is the month of the first book: "January".
stats-shelf-breath = Take a breath.
stats-shelf-breath-line = Remember where you were.
stats-shelf-end = That was { $month }.
stats-shelf-end-line = Look how far you’ve come.
# The name of a month on the shelf, with the books of the month that the shelf does not
# show: "May · and 3 more".
stats-shelf-month-more = { $month } · and { $count } more
# The card "Words that stayed with you": one highlight, and its book. $title is the title of
# the book, $author its author.
stats-words-stayed-kicker = Words that stayed with you
stats-words-stayed-book = — { $title }, { $author }
stats-words-stayed-title = — { $title }
# The card "Authors": the number of the authors of the books read in the year.
stats-authors-kicker = Voices this year
stats-authors-headline = authors you read
stats-authors-one-headline = author you read
# The line of a year with books of only one author.
stats-authors-only = { $name }, and nobody else. Loyal.
stats-authors-two = { $a } and { $b }
stats-authors-three = { $a }, { $b }, and { $c }
# The three authors with the most time read, and the others: "Kazuo Ishiguro, Susanna
# Clarke, Ted Chiang, and 20 more".
stats-authors-more = { $names }, and { $count } more
# The pill of the music of the story: the song that plays, and its words for a screen
# reader. The title and the artist are names: keep them.
stats-story-song-title = Bluebonnet
stats-story-song-artist = Kistol
stats-story-song-spoken = Music: Bluebonnet by Kistol
# The words of the card of the shelf for a screen reader: the months of the shelf.
stats-shelf-spoken = The books of your year, month by month: { $months }.
# The error of the screen Stats.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
stats-not-loaded = The stats did not load. { $reason }
# The error of the story of a year.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
stats-story-not-loaded = Your year in books did not load. { $reason }
