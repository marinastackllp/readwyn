## Reading stats and year in review: crates/ryn-ui/src/stats/, crates/ryn-view/src/stats/,
## crates/ryn-api/src/stats.rs, and the boards Stats*.dc.html, LibraryYearCard.dc.html, and
## YearReview*.dc.html of design/quire/.

# The ranges of the stats.
stats-range-week = வாரம்
stats-range-month = மாதம்
stats-range-year = ஆண்டு
stats-range-all-time = எல்லாக் காலமும்

### The rules of the screens: crates/ryn-view/src/stats/mod.rs.

stats-rules-all-time = எல்லாக் காலமும்
stats-rules-this-week = இந்த வாரம்
stats-rules-last-week = கடந்த வாரம்
stats-rules-monday-to-sunday = திங்கள் முதல் ஞாயிறு வரை
stats-rules-january-to-december = ஜனவரி முதல் டிசம்பர் வரை
stats-rules-under-1-min = 1 நிமிடத்துக்கும் குறைவு
stats-rules-the-week-before = முந்தைய வாரத்தில்
stats-rules-none-yet = இன்னும் எதுவுமில்லை
stats-rules-no-books-finished = முடித்த புத்தகங்கள் இல்லை
# The line under Streak if there is no streak. "one" is a streak: read 5 minutes in a day to
# start a streak.
stats-rules-read-5-minutes-start-one = ஒரு தொடர்ச்சியைத் தொடங்க 5 நிமிடங்கள் படிக்கவும்
stats-rules-books-finished = முடித்த புத்தகங்கள்
# The figure of the page counts of the books finished in the range. Its rule stays: the
# pages of a book count when the book is finished.
stats-rules-pages-read = முடித்த புத்தகங்களின் பக்கங்கள்
stats-rules-streak = தொடர்ச்சி
stats-rules-reading-speed = வாசிப்பு வேகம்
stats-rules-words-per-minute = நிமிடத்துக்குச் சொற்கள்
stats-rules-average-rating = சராசரி மதிப்பீடு
stats-rules-no-books-rated = மதிப்பிட்ட புத்தகங்கள் இல்லை
stats-rules-no-reading-app-yet = { -brand-name }-இல் இன்னும் வாசிப்பு இல்லை
stats-rules-12-am = நள்ளிரவு 12
stats-rules-12-pm = நண்பகல் 12
stats-rules-your-top-author = உங்கள் முன்னணி ஆசிரியர்
stats-rules-short-story-year = உங்கள் ஆண்டின் ஒரு சிறு கதை.
stats-rules-hour-of-reading = மணிநேர வாசிப்பு
stats-rules-hours-of-reading = மணிநேர வாசிப்பு
stats-rules-minutes-of-reading = நிமிட வாசிப்பு
stats-rules-book-finished = முடித்த புத்தகம்
stats-rules-books-finished-2 = முடித்த புத்தகங்கள்
stats-rules-from-january-to-december = ஜனவரி முதல் டிசம்பர் வரை
stats-rules-first-book-last = உங்கள் முதல் புத்தகமும் கடைசிப் புத்தகமும்
stats-rules-your-top-author-2 = உங்கள் முன்னணி ஆசிரியர்
stats-rules-your-top-genre = உங்கள் முன்னணி வகை
stats-rules-your-longest-book = உங்கள் மிக நீண்ட புத்தகம்
stats-rules-your-fastest-finish = நீங்கள் மிக விரைவாக முடித்தது
stats-rules-your-highest-rated = நீங்கள் மிக உயர்வாக மதிப்பிட்டது
stats-rules-your-longest-streak = உங்கள் மிக நீண்ட தொடர்ச்சி
stats-rules-days-in-a-row = நாட்கள் தொடர்ச்சியாக
stats-rules-when-you-read = நீங்கள் படிக்கும் நேரம்
stats-rules-my-words = என் சொற்கள்
stats-rules-word-you-saved = நீங்கள் சேமித்த சொல்
stats-rules-words-you-saved = நீங்கள் சேமித்த சொற்கள்
stats-rules-year-one-card = உங்கள் ஆண்டு, ஒரே கார்டில்
stats-rules-longest-streak = மிக நீண்ட தொடர்ச்சி
stats-rules-top-author = முன்னணி ஆசிரியர்
stats-rules-top-genre = முன்னணி வகை

### The card of the year in the library (LibraryYearCard.dc.html): crates/ryn-view/src/stats/card.rs.

# The labels of the first and the last book that the user finished in the year, on the card
# "Your first book and your last": "First · finished 3 January".
stats-card-first = முதல்
stats-card-last = கடைசி

### The screen Stats (Stats*.dc.html): crates/ryn-ui/src/stats/screen.rs.

stats-screen-stats = புள்ளிவிவரங்கள்
stats-screen-this-library = இந்த நூலகம்
stats-screen-all-libraries = அனைத்து நூலகங்களும்
# The arrow that goes to the range before: the week, the month, or the year before.
stats-screen-previous = முந்தையது
# The arrow that goes to the range after: the week, the month, or the year after.
stats-screen-next = அடுத்து
# The button beside the arrows that goes back to the range that holds today. It shows only
# while the range does not hold today (StatsWeekPast.dc.html).
stats-screen-today = இன்று
stats-screen-time-from-app-reader = { -brand-name } ரீடரில் படித்த நேரம்
stats-screen-books-finished = முடித்த புத்தகங்கள்
stats-screen-top-authors-genres-series = முன்னணி ஆசிரியர்கள், வகைகள், தொடர்கள்
stats-screen-by-time-read = படித்த நேரப்படி
stats-screen-by-books-finished = முடித்த புத்தகங்களின்படி
stats-screen-top-authors = முன்னணி ஆசிரியர்கள்
stats-screen-top-genres = முன்னணி வகைகள்
stats-screen-top-series = முன்னணி தொடர்கள்
stats-screen-year-in-review = ஆண்டு ஒரு பார்வை
stats-screen-year-books-card-by-card = புத்தகங்களில் உங்கள் ஆண்டு, ஒவ்வொரு கார்டாக
stats-screen-by-hour-day = நாளின் நேரப்படி
stats-screen-by-day-week = வாரத்தின் நாள்படி
# After the time read of the period: "21 h 46 min read".
stats-screen-read = படித்தது
# The names of the rows of tabs for a screen reader.
stats-screen-period-tabs = காலம்
stats-screen-scope-tabs = நூலகங்கள்
stats-screen-order-tabs = முன்னணி பட்டியல்களின் வரிசை
# The description of the tabs By time read and By books finished for a screen reader: Orca
# 46 says no name of a row of tabs, and the heading of the top lists is not on the way of
# Tab.
stats-screen-order-tabs-spoken = முன்னணி ஆசிரியர்கள், வகைகள், தொடர்களின் வரிசை
# The names of the arrows for a screen reader: the period that each arrow goes to.
stats-screen-previous-week = முந்தைய வாரம்
stats-screen-previous-month = முந்தைய மாதம்
stats-screen-previous-year = முந்தைய ஆண்டு
stats-screen-next-week = அடுத்த வாரம்
stats-screen-next-month = அடுத்த மாதம்
stats-screen-next-year = அடுத்த ஆண்டு

### Year in review (YearReview*.dc.html): crates/ryn-ui/src/stats/story.rs.

stats-story-see-your-year = உங்கள் ஆண்டைப் பார்
stats-story-not-now = இப்போது வேண்டாம்
stats-story-saved-the-image = படம் சேமிக்கப்பட்டது.
stats-story-copied-the-image = படம் நகலெடுக்கப்பட்டது.
stats-story-close-esc = மூடு · Esc
stats-story-copy-image = படத்தை நகலெடு
stats-story-save-as-image = படமாகச் சேமி…
# The hint at the bottom of year in review. "move" is to go to the next or the previous card.
# "pause" is to pause and play the story.
stats-story-arrows-move-space-pause-esc-close = ← → நகர · Space இடைநிறுத்த · Esc மூட
# The names of the buttons of the story for a screen reader, and the key of Close.
stats-story-close = மூடு
stats-story-key-esc = Esc
stats-story-previous = முந்தைய கார்டு
stats-story-next = அடுத்த கார்டு
stats-story-pause = இடைநிறுத்து
stats-story-play = இயக்கு
stats-story-mute = இசையை ஒலியடக்கு
stats-story-unmute = இசையை இயக்கு
stats-story-key-play = P
stats-story-key-mute = M
stats-story-pause-tip = இடைநிறுத்து · P
stats-story-play-tip = இயக்கு · P
stats-story-mute-tip = இசையை ஒலியடக்கு · M
stats-story-unmute-tip = இசையை இயக்கு · M
stats-story-app = { -brand-name }

### The image of a card of year in review: crates/ryn-ui/src/stats/review_image.rs.

stats-image-app = { -brand-name }

### The months, the days, and the texts with an argument of crates/ryn-view/src/stats/mod.rs.

# The name of a month in a date ("20 May 2026", "1–31 May") and in a sentence of the
# stats ("Since May 2026", "in May", "That was May."). A language with cases writes the
# form of a date here: Polish "maja". The month alone is stats-month-alone-1 to -12.
stats-month-1 = ஜனவரி
stats-month-2 = பிப்ரவரி
stats-month-3 = மார்ச்
stats-month-4 = ஏப்ரல்
stats-month-5 = மே
stats-month-6 = ஜூன்
stats-month-7 = ஜூலை
stats-month-8 = ஆகஸ்ட்
stats-month-9 = செப்டம்பர்
stats-month-10 = அக்டோபர்
stats-month-11 = நவம்பர்
stats-month-12 = டிசம்பர்
# The name of a month alone, not in a date or a sentence: the title of a month of the
# stats ("May 2026"), the label of a month on the shelf of year in review ("May"), and the
# months that a screen reader speaks for the shelf. A language with cases writes the
# nominative here: Polish "maj", not "maja". In most languages it is the word of
# stats-month-1 to -12.
stats-month-alone-1 = ஜனவரி
stats-month-alone-2 = பிப்ரவரி
stats-month-alone-3 = மார்ச்
stats-month-alone-4 = ஏப்ரல்
stats-month-alone-5 = மே
stats-month-alone-6 = ஜூன்
stats-month-alone-7 = ஜூலை
stats-month-alone-8 = ஆகஸ்ட்
stats-month-alone-9 = செப்டம்பர்
stats-month-alone-10 = அக்டோபர்
stats-month-alone-11 = நவம்பர்
stats-month-alone-12 = டிசம்பர்
# The title of a month of the stats: "May 2026". $month is stats-month-alone-1 to -12.
stats-month-title = { $month } { $year }
stats-month-short-1 = ஜன.
stats-month-short-2 = பிப்.
stats-month-short-3 = மார்.
stats-month-short-4 = ஏப்.
stats-month-short-5 = மே
stats-month-short-6 = ஜூன்
stats-month-short-7 = ஜூலை
stats-month-short-8 = ஆக.
stats-month-short-9 = செப்.
stats-month-short-10 = அக்.
stats-month-short-11 = நவ.
stats-month-short-12 = டிச.
# The label of each month under the bars of the story card of the busiest month:
# the first letter of the month, "J F M A M J J A S O N D". 1 is January.
stats-month-letter-1 = ஜ
stats-month-letter-2 = பி
stats-month-letter-3 = மா
stats-month-letter-4 = ஏ
stats-month-letter-5 = மே
stats-month-letter-6 = ஜூ
stats-month-letter-7 = ஜூ
stats-month-letter-8 = ஆ
stats-month-letter-9 = செ
stats-month-letter-10 = அ
stats-month-letter-11 = ந
stats-month-letter-12 = டி
# The days of the week under the bars of Week. 0 is Monday.
stats-weekday-short-0 = திங்.
stats-weekday-short-1 = செவ்.
stats-weekday-short-2 = புத.
stats-weekday-short-3 = வியா.
stats-weekday-short-4 = வெள்.
stats-weekday-short-5 = சனி
stats-weekday-short-6 = ஞாயி.
# The caption of the chart of the days. $weekday is 0 for Monday.
stats-most-on = { $weekday ->
    [0] திங்கட்கிழமைகளில்
    [1] செவ்வாய்க்கிழமைகளில்
    [2] புதன்கிழமைகளில்
    [3] வியாழக்கிழமைகளில்
    [4] வெள்ளிக்கிழமைகளில்
    [5] சனிக்கிழமைகளில்
   *[6] ஞாயிற்றுக்கிழமைகளில்
} அதிகம்
# A time: "45 min", "2 h", "1 h 30 min".
stats-time-minutes = { $minutes } நிமி.
stats-time-hours = { $hours } ம.நே.
stats-time-hours-minutes = { $hours } ம.நே. { $minutes } நிமி.
stats-books = { $count ->
    [one] 1 புத்தகம்
   *[other] { $count } புத்தகங்கள்
}
stats-days = { $count ->
    [one] 1 நாள்
   *[other] { $count } நாட்கள்
}
# A time in words: $shown is the count with a thousands separator.
stats-hours = { $count ->
    [one] 1 மணிநேரம்
   *[other] { $shown } மணிநேரங்கள்
}
stats-minutes = { $count ->
    [one] 1 நிமிடம்
   *[other] { $count } நிமிடங்கள்
}
stats-since-month = { $month } { $year } முதல்
stats-since-year = { $year } முதல்
stats-daily-average = தினசரி சராசரி { $time }
stats-monthly-average = மாதாந்திர சராசரி { $time }
# The range before the range of the stats, after "Up from 3": "in October", "in 2025".
stats-in-month = { $month } மாதத்தில்
stats-in-year = { $year }-இல்
# The lines of the figures. $when is "the week before", stats-in-month, or stats-in-year.
stats-up-from = { $when } இருந்த { $before }-ஐவிட அதிகம்
stats-down-from = { $when } இருந்த { $before }-ஐவிடக் குறைவு
stats-as-many-as = { $when } இருந்த அளவே
# $range is week, month, year, or all.
stats-none-this = { $range ->
    [week] இந்த வாரம் எதுவுமில்லை
    [month] இந்த மாதம் எதுவுமில்லை
    [year] இந்த ஆண்டு எதுவுமில்லை
   *[all] இதுவரை எதுவுமில்லை
}
stats-not-enough = { $range ->
    [week] இந்த வாரம் போதுமான வாசிப்பு இல்லை
    [month] இந்த மாதம் போதுமான வாசிப்பு இல்லை
    [year] இந்த ஆண்டு போதுமான வாசிப்பு இல்லை
   *[all] இதுவரை போதுமான வாசிப்பு இல்லை
}
stats-no-finished = { $range ->
    [week] இந்த வாரம்
    [month] இந்த மாதம்
    [year] இந்த ஆண்டு
   *[all] இதுவரை
} எந்தப் புத்தகமும் முடிக்கப்படவில்லை.
stats-no-reading = { $range ->
    [week] இந்த வாரம்
    [month] இந்த மாதம்
    [year] இந்த ஆண்டு
   *[all] இதுவரை
} { -brand-name }-இல் வாசிப்பு இல்லை
# The line under Pages of finished books: "391,000 words", "391,000 words in 3 of 4 books",
# "In 4 books" (the pages come from these books), "In 3 of 4 books". $counted and $paged are
# numbers; $books is a text of stats-books.
stats-words = { $words } சொற்கள்
stats-words-in = மொத்தம் { $books }, அவற்றில் { $counted }-இல் { $words } சொற்கள்
stats-in-books = மொத்தம் { $books }
stats-in-some-books = மொத்தம் { $books }, அவற்றில் { $paged }-இல்
stats-longest-span = மிக நீண்டது { $days } · { $span }
stats-longest = மிக நீண்டது { $days }
# The line of Streak when the range has no streak, while a streak goes on today: the figure
# is the streak of today (StatsWeekPast.dc.html). $range is week, month, year, or all.
stats-longest-none = { $range ->
    [week] இந்த வாரம்
    [month] இந்த மாதம்
    [year] இந்த ஆண்டு
   *[all] இதுவரை
} மிக நீண்டது: எதுவுமில்லை
stats-rated = மதிப்பிட்டவை: { $books }
# A large number of words: "1.2 million". It is $words of stats-words and stats-words-in,
# directly before the word "words": "1.2 million words".
stats-million = { $value } மில்லியன்
stats-finished-on = { $date } அன்று முடித்தது
# The button at the head of Books finished: it opens the library on the tab Read, with all
# the finished books of every range (the status Read), not only the books of the range.
stats-all-finished-books = முடித்த அனைத்துப் புத்தகங்களும்
# An hour of the day on a 12-hour clock: $hour is 1 to 11. stats-rules-12-am and
# stats-rules-12-pm are the hours 0 and 12. stats-most-at and stats-busiest-line show it.
stats-hour-am = முற்பகல் { $hour }
stats-hour-pm = பிற்பகல் { $hour }
stats-most-at = { $hour } மணிக்கு அதிகம்
stats-undated = { -brand-name } ரீடரிலிருந்து { $dated } மாத வாரியாகவும், Kobo-இலிருந்து { $undated } தேதி இல்லாமலும் உள்ளன. பட்டைகள் தேதியுள்ள நேரத்தைக் காட்டுகின்றன.
# In the place of the empty chart of All time when all the time read comes from the Kobo
# without a date (StatsAllKobo.dc.html).
stats-undated-only = Kobo-இலிருந்து { $undated } தேதி இல்லாமல் வந்தது. பட்டைகள் { -brand-name } ரீடரிலிருந்து வந்த நேரத்தை மட்டுமே காட்டுகின்றன.
# Under the chart of Week, Month, and Year when the range has no time from the reader and the
# library has time from the Kobo without a date (StatsWeekPast.dc.html).
stats-undated-elsewhere = Kobo-இலிருந்து வந்த நேரத்துக்குத் தேதிகள் இல்லை, எனவே “எல்லாக் காலமும்” மட்டுமே அதைக் கணக்கில் கொள்கிறது.
# The card of year in review over the library: "12 books, 40 hours for an average reader,
# and your top author. A short story of your year." The time is the time that an average
# reader takes for the books finished in the year, not the time read.
stats-list-and = { $rest } மற்றும் { $last }
stats-card-line = { $list }. உங்கள் ஆண்டின் ஒரு சிறு கதை.
# A part of stats-card-line: $time is a text of stats-hours or stats-minutes.
stats-card-time-average = சராசரி வாசகருக்கு { $time }
stats-year-label = புத்தகங்களில் { $year }
stats-year-title = புத்தகங்களில் உங்கள் { $year }
# The place of a card in the story: "3 of 11".
stats-card-place = { $count }-இல் { $index }

### The words of Stats for a screen reader: crates/ryn-view/src/stats/mod.rs.

# The period that Stats shows: "October 2026, 1–31 October". $title is the title of the
# period, and $sub the line under it.
stats-period-spoken = { $title }, { $sub }
# A time read in words, with hours and minutes: "69 hours 23 minutes".
stats-hours-minutes-spoken = { $hours ->
    [one] 1 மணிநேரம்
   *[other] { $hours } மணிநேரங்கள்
} { $minutes ->
    [one] 1 நிமிடம்
   *[other] { $minutes } நிமிடங்கள்
}
# A rating in words. $full is the number of whole stars, and $half is yes or no.
stats-rating-spoken = { $half ->
    [yes] { $full ->
        [0] அரை நட்சத்திரம்
        [one] ஒன்றரை நட்சத்திரங்கள்
       *[other] { $full } மற்றும் அரை நட்சத்திரங்கள்
    }
   *[no] { $full ->
        [one] 1 நட்சத்திரம்
       *[other] { $full } நட்சத்திரங்கள்
    }
}
# A book of Books finished: "Dune, finished 1 March 2024, 5 stars". $rating is a text of
# stats-rating-spoken.
stats-finished-spoken = { $title }, { $date } அன்று முடித்தது
stats-finished-rated-spoken = { $title }, { $date } அன்று முடித்தது, { $rating }
# A book of Books finished with its page count: "Walden, finished 30 November 2025, 352
# pages, 5 stars". $pages is a number, and $shown is $pages with a thousands separator.
stats-finished-paged-spoken = { $title }, { $date } அன்று முடித்தது, { $pages ->
    [one] 1 பக்கம்
   *[other] { $shown } பக்கங்கள்
}
stats-finished-paged-rated-spoken = { $title }, { $date } அன்று முடித்தது, { $pages ->
    [one] 1 பக்கம்
   *[other] { $shown } பக்கங்கள்
}, { $rating }
# The books finished for a screen reader: the name of the group of their tiles, and the
# description of the first tile, with the keys of the group.
stats-finished-group-spoken = முடித்த புத்தகங்கள், சமீபத்தியவை முதலில்
stats-finished-keys-spoken = அம்புக்குறி விசைகள் புத்தகத்திலிருந்து புத்தகத்துக்குச் செல்லும்.
# The keys of a tile of the books finished, after stats-finished-keys-spoken.
stats-finished-open-spoken = Return புத்தகப் பக்கத்தைத் திறக்கும், மெனு விசை அதன் செயல்களைத் திறக்கும்.
# The description of the first tile of several: $arrows is stats-finished-keys-spoken, and
# $open is stats-finished-open-spoken.
stats-finished-tile-keys-spoken = { $arrows } { $open }
# A row of a top list: "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished".
# $time is a time in words, and $books counts the books finished in the period.
stats-top-spoken = { $place }. { $name }: { $time } படித்தது, { $books ->
    [one] 1 புத்தகம் முடிக்கப்பட்டது
   *[other] { $books } புத்தகங்கள் முடிக்கப்பட்டன
}
# What Stats counted in the period: "21 hours read, 1 book finished, 880 pages of finished
# books". The pages are those of the figure Pages of finished books. $time is a time in
# words, $books and $pages are numbers, and $shown is $pages with a thousands separator.
stats-summary-spoken = { $time } படித்தது, { $books ->
    [one] 1 புத்தகம் முடிக்கப்பட்டது
   *[other] { $books } புத்தகங்கள் முடிக்கப்பட்டன
}, { $pages ->
    [one] முடித்த புத்தகங்களில் 1 பக்கம்
   *[other] முடித்த புத்தகங்களில் { $shown } பக்கங்கள்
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
stats-story-keys-space-pauses-spoken = கதை தானாக இயங்கும்: ஒவ்வொரு கார்டும் சில வினாடிகள் தெரியும். இடது, வலது அம்புக்குறி விசைகள் கார்டிலிருந்து கார்டுக்குச் செல்லும். Space அல்லது P கதையை இடைநிறுத்தும், மீண்டும் இயக்கும், M இசையை ஒலியடக்கும். Escape மூடும்.
# The description of the first row of a top list for a screen reader: the keys of the list.
stats-top-keys-spoken = மேல், கீழ் அம்புக்குறி விசைகள் பட்டியலில் நகரும்.

### The cards of year in review.

stats-review-kicker = புத்தகங்களில் { $year }
# The line of the card of the time, under "214 hours of reading". The time is the time that
# an average reader takes for the books finished in the year, not the time read. $books is
# the number of books finished, and $shown the number with a thousands separator. $count is
# the number of pages, and $pages the number with a thousands separator.
stats-totals-average-pages = { $books ->
    [one] உங்கள் புத்தகத்தையும் அதன் { $count ->
        [one] 1 பக்கத்தையும்
       *[other] { $pages } பக்கங்களையும்
    }
   *[other] உங்கள் { $shown } புத்தகங்களையும் அவற்றின் { $count ->
        [one] 1 பக்கத்தையும்
       *[other] { $pages } பக்கங்களையும்
    }
} படிக்கச் சராசரி வாசகருக்கு ஆகும் நேரம் இது.
stats-totals-average = { $books ->
    [one] உங்கள் புத்தகத்தைப்
   *[other] உங்கள் { $shown } புத்தகங்களைப்
} படிக்கச் சராசரி வாசகருக்கு ஆகும் நேரம் இது.
# The pages of the year: $count is the number, and $pages the number with a thousands
# separator.
stats-totals-pages = மொத்தம் { $count ->
    [one] 1 பக்கம்
   *[other] { $pages } பக்கங்கள்
}.
# The line under the name of the top author. "their books" are the books of that author
# finished in the year: "22 hours for an average reader, with 4 of their books". $time is
# the time that an average reader takes for them: a text of stats-hours, or of stats-minutes
# under an hour.
stats-author-average = சராசரி வாசகருக்கு { $time }, அவருடைய புத்தகங்களில் { $books }
stats-author-finished = அவருடைய புத்தகங்களில் { $books } முடித்தீர்கள்
# The line under the top genre: its share of the time that an average reader takes for the
# books finished in the year. $books is a text of stats-books.
stats-genre-average = சராசரி வாசகருக்கான உங்கள் நேரத்தில் { $share }%, மொத்தம் { $books }
# The line under a top genre without a finished book: stats-genre-average without its count.
stats-genre-average-time = சராசரி வாசகருக்கான உங்கள் நேரத்தில் { $share }%
stats-genre-finished = நீங்கள் முடித்த புத்தகங்களில் { $share }%
stats-longest-book-pages = { $title }-இன் பக்கங்கள்
stats-fastest-on = { $date } அன்று
stats-fastest-from-to = { $from } முதல் { $to } வரை
stats-fastest-headline = { $days ->
    [one] நாளில்
   *[other] நாட்களில்
} { $title }
stats-fastest-pages = { $pages } பக்கங்கள், { $when }
stats-fastest-read = { $when } படித்தது
# The other books with the highest rating: "★★★★★ · and 2 more books with 5 stars".
stats-rated-others = { $stars } · மேலும் { $rating } பெற்ற { $count } { $count ->
    [one] புத்தகம்
   *[other] புத்தகங்கள்
}
# The rating after "with" in stats-rated-others: "4¼ stars", "4½ stars", "4¾ stars",
# "5 stars".
stats-stars-half = { $full }½ நட்சத்திரங்கள்
stats-stars-quarter = { $full }¼ நட்சத்திரங்கள்
stats-stars-three-quarters = { $full }¾ நட்சத்திரங்கள்
stats-stars = { $count ->
    [one] 1 நட்சத்திரம்
   *[other] { $count } நட்சத்திரங்கள்
}
stats-streak-line = { $from } முதல் { $to } வரை, ஒவ்வொரு நாளும் குறைந்தது 5 நிமிடங்கள்
stats-busiest-month = நீங்கள் அதிகம் படித்த மாதம் { $month }
# The line under the busiest month: $time is the time read in the reader in that month
# ("31 hours"), not an estimate.
stats-busiest-line-reader = { -brand-name } ரீடரில் { $time }. மேலும், நீங்கள் { $hour } மணிக்கு அதிகம் படித்தீர்கள்.
stats-read-most-at = நீங்கள் { $hour } மணிக்கு அதிகம் படித்தீர்கள்
stats-first-word-in = உங்கள் முதல் சொல் “{ $word }”, { $title }-இல்
stats-first-word = உங்கள் முதல் சொல் “{ $word }”
# The labels of the figures of the summary card, under their values. "214 h for an average
# reader" is the time that an average reader takes for the books finished in the year.
stats-summary-average = சராசரி வாசகருக்கு
stats-summary-pages = பக்கங்கள்
# The name of the file of the image of the summary card.
stats-image-name = { -brand-name } புத்தகங்களில் { $year }.png
# The captions of the books on the cards: "First · finished 3 January".
stats-card-finished-label = { $label } · { $date } அன்று முடித்தது
stats-card-finished = { $date } அன்று முடித்தது
# The error if the image of the summary card does not save.
# $reason is the message of the fault, or shared-choose-another-folder.
stats-story-not-saved = படம் சேமிக்கப்படவில்லை. { $reason }
# The error if the image of the summary card does not go on the clipboard.
stats-story-not-copied = படம் நகலெடுக்கப்படவில்லை. மீண்டும் முயலவும்.
# What a screen reader hears after "See your year" of the card of the library: what the story
# holds, where the other years are, and the key that goes there. $year is the year of the
# story: "2026". $back is Shift+Tab on Linux. The sidebar comes last in the Tab order, and
# readers took the status tabs of the library for the sidebar.
stats-story-see-your-year-spoken = { $year }-இல் உங்கள் வாசிப்பின் கதை. பக்கப்பட்டியில் உள்ள புள்ளிவிவரங்கள் ஒவ்வோர் ஆண்டையும் முடித்த புத்தகங்களையும் காட்டுகிறது: தேடலிலிருந்து { $back } பக்கப்பட்டி வழியாகப் புள்ளிவிவரங்களுக்குத் திரும்பிச் செல்லும்.
# The framing cards of year in review: words without figures, the same for each reader
# (docs/reading/stats.md, "The cards"). Each card shows its lines one after another.
stats-framing-opening = புத்தகங்களில் உங்கள் ஆண்டைத் திரும்பிப் பார்ப்போம்.
stats-framing-opening-line = நீங்கள் புரட்டிய ஒவ்வொரு பக்கமும் இங்கே எங்கோ இருக்கிறது.
stats-framing-places = இல்லாத இடங்களுக்குச் சென்று வந்திருக்கிறீர்கள்,
stats-framing-places-people = ஒருபோதும் வாழாத மனிதர்களைச் சந்தித்திருக்கிறீர்கள்.
stats-framing-rain = ஜன்னலில் மழை.
stats-framing-rain-cup = ஆறிக்கொண்டிருக்கும் ஒரு கோப்பை.
stats-framing-rain-page = இன்னும் ஒரு பக்கம்.
stats-framing-moments = இந்தப் பக்கங்களில் எங்கோ, நீங்கள் வாய்விட்டுச் சிரித்தீர்கள்.
stats-framing-moments-cried = எங்கோ, கொஞ்சம் அழுதீர்கள். அதில் தவறில்லை.
stats-framing-conversation = ஒரு புத்தகம் என்பது நீங்கள் ஒருபோதும் சந்திக்காமல் போகக்கூடிய ஒருவருடனான உரையாடல்.
stats-framing-conversation-line = இந்த ஆண்டு, நீங்கள் பலருக்குச் செவிசாய்த்தீர்கள்.
# The line of the card "Conversation" in a year with books of one author.
stats-framing-conversation-one = இந்த ஆண்டு, ஒரே குரல் உங்கள் முழுக் கவனத்தையும் பெற்றது.
stats-framing-closing = எங்கோ, உங்கள் அடுத்த விருப்பமான புத்தகம் ஏற்கெனவே காத்திருக்கிறது.
stats-framing-closing-line = அடுத்த அத்தியாயத்தை நோக்கி.
# The card of the shelf: the breather, then the covers of the year from December back to
# January, then its last words. $month is the month of the first book: "January".
stats-shelf-breath = ஆழமாக மூச்சு விடுங்கள்.
stats-shelf-breath-line = அப்போது நீங்கள் எங்கே இருந்தீர்கள் என்று நினைத்துப் பாருங்கள்.
stats-shelf-end = அது { $month }.
stats-shelf-end-line = நீங்கள் எவ்வளவு தூரம் வந்திருக்கிறீர்கள் என்று பாருங்கள்.
# The name of a month on the shelf, with the books of the month that the shelf does not
# show: "May · and 3 more".
stats-shelf-month-more = { $month } · மேலும் { $count }
# The card "Words that stayed with you": one highlight, and its book. $title is the title of
# the book, $author its author.
stats-words-stayed-kicker = உங்கள் மனதில் தங்கிய சொற்கள்
stats-words-stayed-book = — { $title }, { $author }
stats-words-stayed-title = — { $title }
# The card "Authors": the number of the authors of the books read in the year.
stats-authors-kicker = இந்த ஆண்டின் குரல்கள்
stats-authors-headline = நீங்கள் படித்த ஆசிரியர்கள்
stats-authors-one-headline = நீங்கள் படித்த ஆசிரியர்
# The line of a year with books of only one author.
stats-authors-only = { $name } மட்டும், வேறு யாருமில்லை. என்ன ஒரு விசுவாசம்.
stats-authors-two = { $a } மற்றும் { $b }
stats-authors-three = { $a }, { $b } மற்றும் { $c }
# The three authors with the most time read, and the others: "Kazuo Ishiguro, Susanna
# Clarke, Ted Chiang, and 20 more".
stats-authors-more = { $names } மற்றும் மேலும் { $count } பேர்
# The pill of the music of the story: the song that plays, and its words for a screen
# reader. The title and the artist are names: keep them.
stats-story-song-title = Bluebonnet
stats-story-song-artist = Kistol
stats-story-song-spoken = இசை: Kistol-இன் Bluebonnet
# The words of the card of the shelf for a screen reader: the months of the shelf.
stats-shelf-spoken = உங்கள் ஆண்டின் புத்தகங்கள், மாதவாரியாக: { $months }.
