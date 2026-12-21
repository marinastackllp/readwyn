## Reading stats and year in review: crates/ryn-ui/src/stats/, crates/ryn-view/src/stats/,
## crates/ryn-api/src/stats.rs, and the boards Stats*.dc.html, LibraryYearCard.dc.html, and
## YearReview*.dc.html of design/quire/.

# The ranges of the stats.
stats-range-week = 주
stats-range-month = 월
stats-range-year = 연
stats-range-all-time = 전체 기간

### The rules of the screens: crates/ryn-view/src/stats/mod.rs.

stats-rules-all-time = 전체 기간
stats-rules-this-week = 이번 주
stats-rules-last-week = 지난주
stats-rules-monday-to-sunday = 월요일~일요일
stats-rules-january-to-december = 1월~12월
stats-rules-under-1-min = 1분 미만
stats-rules-the-week-before = 전주
stats-rules-none-yet = 아직 없음
stats-rules-no-books-finished = 다 읽은 책 없음
# The line under Streak if there is no streak. "one" is a streak: read 5 minutes in a day to
# start a streak.
stats-rules-read-5-minutes-start-one = 5분 읽으면 연속 독서가 시작됩니다
stats-rules-books-finished = 다 읽은 책
# The figure of the page counts of the books finished in the range. Its rule stays: the
# pages of a book count when the book is finished.
stats-rules-pages-read = 다 읽은 책의 페이지
stats-rules-streak = 연속 독서
stats-rules-reading-speed = 읽기 속도
stats-rules-words-per-minute = 분당 단어 수
stats-rules-average-rating = 평균 평점
stats-rules-no-books-rated = 평점을 매긴 책 없음
stats-rules-no-reading-app-yet = 아직 { -brand-name }에서 읽은 기록 없음
stats-rules-12-am = 오전 12시
stats-rules-12-pm = 오후 12시
stats-rules-your-top-author = 가장 많이 읽은 저자
stats-rules-short-story-year = 한 해의 짧은 이야기입니다.
stats-rules-hour-of-reading = 시간 독서
stats-rules-hours-of-reading = 시간 독서
stats-rules-minutes-of-reading = 분 독서
stats-rules-book-finished = 다 읽은 책
stats-rules-books-finished-2 = 다 읽은 책
stats-rules-from-january-to-december = 1월부터 12월까지
stats-rules-first-book-last = 처음 읽은 책과 마지막 책
stats-rules-your-top-author-2 = 가장 많이 읽은 저자
stats-rules-your-top-genre = 가장 많이 읽은 장르
stats-rules-your-longest-book = 가장 긴 책
stats-rules-your-fastest-finish = 가장 빨리 다 읽은 책
stats-rules-your-highest-rated = 평점이 가장 높은 책
stats-rules-your-longest-streak = 최장 연속 독서
stats-rules-days-in-a-row = 일 연속
stats-rules-when-you-read = 독서 시간대
stats-rules-my-words = 내 단어장
stats-rules-word-you-saved = 저장한 단어
stats-rules-words-you-saved = 저장한 단어
stats-rules-year-one-card = 카드 한 장에 담은 한 해
stats-rules-longest-streak = 최장 연속 독서
stats-rules-top-author = 가장 많이 읽은 저자
stats-rules-top-genre = 가장 많이 읽은 장르

### The card of the year in the library (LibraryYearCard.dc.html): crates/ryn-view/src/stats/card.rs.

# The labels of the first and the last book that the user finished in the year, on the card
# "Your first book and your last": "First · finished 3 January".
stats-card-first = 첫 책
stats-card-last = 마지막 책

### The screen Stats (Stats*.dc.html): crates/ryn-ui/src/stats/screen.rs.

stats-screen-stats = 통계
stats-screen-this-library = 이 서재
stats-screen-all-libraries = 모든 서재
# The arrow that goes to the range before: the week, the month, or the year before.
stats-screen-previous = 이전
# The arrow that goes to the range after: the week, the month, or the year after.
stats-screen-next = 다음
# The button beside the arrows that goes back to the range that holds today. It shows only
# while the range does not hold today (StatsWeekPast.dc.html).
stats-screen-today = 오늘
stats-screen-time-from-app-reader = { -brand-name } 리더에서 읽은 시간
stats-screen-books-finished = 다 읽은 책
stats-screen-top-authors-genres-series = 가장 많이 읽은 저자, 장르 및 시리즈
stats-screen-by-time-read = 읽은 시간 기준
stats-screen-by-books-finished = 다 읽은 책 수 기준
stats-screen-top-authors = 가장 많이 읽은 저자
stats-screen-top-genres = 가장 많이 읽은 장르
stats-screen-top-series = 가장 많이 읽은 시리즈
stats-screen-year-in-review = 한 해 돌아보기
stats-screen-year-books-card-by-card = 카드로 보는 한 해의 독서
stats-screen-by-hour-day = 시간대별
stats-screen-by-day-week = 요일별
# After the time read of the period: "21 h 46 min read".
stats-screen-read = 읽음
# The names of the rows of tabs for a screen reader.
stats-screen-period-tabs = 기간
stats-screen-scope-tabs = 서재
stats-screen-order-tabs = 가장 많이 읽은 항목의 순서
# The description of the tabs By time read and By books finished for a screen reader: Orca
# 46 says no name of a row of tabs, and the heading of the top lists is not on the way of
# Tab.
stats-screen-order-tabs-spoken = 가장 많이 읽은 저자, 장르 및 시리즈의 순서
# The names of the arrows for a screen reader: the period that each arrow goes to.
stats-screen-previous-week = 이전 주
stats-screen-previous-month = 이전 달
stats-screen-previous-year = 이전 해
stats-screen-next-week = 다음 주
stats-screen-next-month = 다음 달
stats-screen-next-year = 다음 해

### Year in review (YearReview*.dc.html): crates/ryn-ui/src/stats/story.rs.

stats-story-see-your-year = 한 해 보기
stats-story-not-now = 지금 안 함
stats-story-saved-the-image = 이미지를 저장했습니다.
stats-story-copied-the-image = 이미지를 복사했습니다.
stats-story-close-esc = 닫기 · Esc
stats-story-copy-image = 이미지 복사
stats-story-save-as-image = 이미지로 저장…
# The hint at the bottom of year in review. "move" is to go to the next or the previous card.
# "pause" is to pause and play the story.
stats-story-arrows-move-space-pause-esc-close = ← → 이동 · Space 일시 정지 · Esc 닫기
# The names of the buttons of the story for a screen reader, and the key of Close.
stats-story-close = 닫기
stats-story-key-esc = Esc
stats-story-previous = 이전 카드
stats-story-next = 다음 카드
stats-story-pause = 일시 정지
stats-story-play = 재생
stats-story-mute = 음악 음소거
stats-story-unmute = 음악 켜기
stats-story-key-play = P
stats-story-key-mute = M
stats-story-pause-tip = 일시 정지 · P
stats-story-play-tip = 재생 · P
stats-story-mute-tip = 음악 음소거 · M
stats-story-unmute-tip = 음악 켜기 · M
stats-story-app = { -brand-name }

### The image of a card of year in review: crates/ryn-ui/src/stats/review_image.rs.

stats-image-app = { -brand-name }

### The months, the days, and the texts with an argument of crates/ryn-view/src/stats/mod.rs.

# The name of a month in a date ("20 May 2026", "1–31 May") and in a sentence of the
# stats ("Since May 2026", "in May", "That was May."). A language with cases writes the
# form of a date here: Polish "maja". The month alone is stats-month-alone-1 to -12.
stats-month-1 = 1월
stats-month-2 = 2월
stats-month-3 = 3월
stats-month-4 = 4월
stats-month-5 = 5월
stats-month-6 = 6월
stats-month-7 = 7월
stats-month-8 = 8월
stats-month-9 = 9월
stats-month-10 = 10월
stats-month-11 = 11월
stats-month-12 = 12월
# The name of a month alone, not in a date or a sentence: the title of a month of the
# stats ("May 2026"), the label of a month on the shelf of year in review ("May"), and the
# months that a screen reader speaks for the shelf. A language with cases writes the
# nominative here: Polish "maj", not "maja". In most languages it is the word of
# stats-month-1 to -12.
stats-month-alone-1 = 1월
stats-month-alone-2 = 2월
stats-month-alone-3 = 3월
stats-month-alone-4 = 4월
stats-month-alone-5 = 5월
stats-month-alone-6 = 6월
stats-month-alone-7 = 7월
stats-month-alone-8 = 8월
stats-month-alone-9 = 9월
stats-month-alone-10 = 10월
stats-month-alone-11 = 11월
stats-month-alone-12 = 12월
# The title of a month of the stats: "May 2026". $month is stats-month-alone-1 to -12.
stats-month-title = { $year }년 { $month }
stats-month-short-1 = 1월
stats-month-short-2 = 2월
stats-month-short-3 = 3월
stats-month-short-4 = 4월
stats-month-short-5 = 5월
stats-month-short-6 = 6월
stats-month-short-7 = 7월
stats-month-short-8 = 8월
stats-month-short-9 = 9월
stats-month-short-10 = 10월
stats-month-short-11 = 11월
stats-month-short-12 = 12월
# The label of each month under the bars of the story card of the busiest month:
# the first letter of the month, "J F M A M J J A S O N D". 1 is January.
stats-month-letter-1 = 1
stats-month-letter-2 = 2
stats-month-letter-3 = 3
stats-month-letter-4 = 4
stats-month-letter-5 = 5
stats-month-letter-6 = 6
stats-month-letter-7 = 7
stats-month-letter-8 = 8
stats-month-letter-9 = 9
stats-month-letter-10 = 10
stats-month-letter-11 = 11
stats-month-letter-12 = 12
# The days of the week under the bars of Week. 0 is Monday.
stats-weekday-short-0 = 월
stats-weekday-short-1 = 화
stats-weekday-short-2 = 수
stats-weekday-short-3 = 목
stats-weekday-short-4 = 금
stats-weekday-short-5 = 토
stats-weekday-short-6 = 일
# The caption of the chart of the days. $weekday is 0 for Monday.
stats-most-on = { $weekday ->
    [0] 월요일
    [1] 화요일
    [2] 수요일
    [3] 목요일
    [4] 금요일
    [5] 토요일
   *[6] 일요일
}에 가장 많이 읽음
# A time: "45 min", "2 h", "1 h 30 min".
stats-time-minutes = { $minutes }분
stats-time-hours = { $hours }시간
stats-time-hours-minutes = { $hours }시간 { $minutes }분
stats-books = { $count ->
   *[other] 책 { $count }권
}
stats-days = { $count ->
   *[other] { $count }일
}
# A time in words: $shown is the count with a thousands separator.
stats-hours = { $count ->
   *[other] { $shown }시간
}
stats-minutes = { $count ->
   *[other] { $count }분
}
stats-since-month = { $year }년 { $month }부터
stats-since-year = { $year }년부터
stats-daily-average = 일 평균 { $time }
stats-monthly-average = 월 평균 { $time }
# The range before the range of the stats, after "Up from 3": "in October", "in 2025".
stats-in-month = { $month }
stats-in-year = { $year }년
# The lines of the figures. $when is "the week before", stats-in-month, or stats-in-year.
stats-up-from = { $when } { $before }권에서 증가
stats-down-from = { $when } { $before }권에서 감소
stats-as-many-as = { $when } 대비 동일
# $range is week, month, year, or all.
stats-none-this = { $range ->
    [week] 이번 주
    [month] 이번 달
    [year] 올해
   *[all] 지금까지
} 없음
stats-not-enough = { $range ->
    [week] 이번 주
    [month] 이번 달
    [year] 올해
   *[all] 지금까지
} 읽은 양이 부족함
stats-no-finished = { $range ->
    [week] 이번 주
    [month] 이번 달
    [year] 올해
   *[all] 지금까지
} 다 읽은 책이 없습니다.
stats-no-reading = { $range ->
    [week] 이번 주
    [month] 이번 달
    [year] 올해
   *[all] 지금까지
} { -brand-name }에서 읽은 기록 없음
# The line under Pages of finished books: "391,000 words", "391,000 words in 3 of 4 books",
# "In 4 books" (the pages come from these books), "In 3 of 4 books". $counted and $paged are
# numbers; $books is a text of stats-books.
stats-words = { $words }단어
stats-words-in = { $books } 중 { $counted }권에서 { $words }단어
stats-in-books = { $books } 기준
stats-in-some-books = { $books } 중 { $paged }권 기준
stats-longest-span = 최장 { $days } · { $span }
stats-longest = 최장 { $days }
# The line of Streak when the range has no streak, while a streak goes on today: the figure
# is the streak of today (StatsWeekPast.dc.html). $range is week, month, year, or all.
stats-longest-none = { $range ->
    [week] 이번 주
    [month] 이번 달
    [year] 올해
   *[all] 지금까지
} 최장: 없음
stats-rated = { $books }에 평점을 매김
# A large number of words: "1.2 million". It is $words of stats-words and stats-words-in,
# directly before the word "words": "1.2 million words".
stats-million = { $value }백만
stats-finished-on = { $date }에 다 읽음
# The button at the head of Books finished: it opens the library on the tab Read, with all
# the finished books of every range (the status Read), not only the books of the range.
stats-all-finished-books = 다 읽은 책 전체
# An hour of the day on a 12-hour clock: $hour is 1 to 11. stats-rules-12-am and
# stats-rules-12-pm are the hours 0 and 12. stats-most-at and stats-busiest-line show it.
stats-hour-am = 오전 { $hour }시
stats-hour-pm = 오후 { $hour }시
stats-most-at = { $hour }에 가장 많이 읽음
stats-undated = { -brand-name } 리더에서 월별로 { $dated }, Kobo에서 날짜 없이 { $undated }을 읽었습니다. 막대는 날짜가 있는 시간을 표시합니다.
# In the place of the empty chart of All time when all the time read comes from the Kobo
# without a date (StatsAllKobo.dc.html).
stats-undated-only = Kobo에서 날짜 없이 { $undated }을 읽었습니다. 막대는 { -brand-name } 리더에서 읽은 시간만 표시합니다.
# Under the chart of Week, Month, and Year when the range has no time from the reader and the
# library has time from the Kobo without a date (StatsWeekPast.dc.html).
stats-undated-elsewhere = Kobo의 시간에는 날짜가 없어서 전체 기간에서만 계산됩니다.
# The card of year in review over the library: "12 books, 40 hours for an average reader,
# and your top author. A short story of your year." The time is the time that an average
# reader takes for the books finished in the year, not the time read.
stats-list-and = { $rest } 및 { $last }
stats-card-line = { $list }. 한 해의 짧은 이야기입니다.
# A part of stats-card-line: $time is a text of stats-hours or stats-minutes.
stats-card-time-average = 평균적인 독자 기준 { $time }
stats-year-label = { $year }년 독서
stats-year-title = { $year }년의 독서
# The place of a card in the story: "3 of 11".
stats-card-place = { $index }/{ $count }

### The words of Stats for a screen reader: crates/ryn-view/src/stats/mod.rs.

# The period that Stats shows: "October 2026, 1–31 October". $title is the title of the
# period, and $sub the line under it.
stats-period-spoken = { $title }, { $sub }
# A time read in words, with hours and minutes: "69 hours 23 minutes".
stats-hours-minutes-spoken = { $hours ->
   *[other] { $hours }시간
} { $minutes ->
   *[other] { $minutes }분
}
# A rating in words. $full is the number of whole stars, and $half is yes or no.
stats-rating-spoken = { $half ->
    [yes] { $full ->
        [0] 별 반 개
       *[other] 별 { $full }개 반
    }
   *[no] { $full ->
       *[other] 별 { $full }개
    }
}
# A book of Books finished: "Dune, finished 1 March 2024, 5 stars". $rating is a text of
# stats-rating-spoken.
stats-finished-spoken = { $title }, { $date }에 다 읽음
stats-finished-rated-spoken = { $title }, { $date }에 다 읽음, { $rating }
# A book of Books finished with its page count: "Walden, finished 30 November 2025, 352
# pages, 5 stars". $pages is a number, and $shown is $pages with a thousands separator.
stats-finished-paged-spoken = { $title }, { $date }에 다 읽음, { $pages ->
   *[other] { $shown }페이지
}
stats-finished-paged-rated-spoken = { $title }, { $date }에 다 읽음, { $pages ->
   *[other] { $shown }페이지
}, { $rating }
# The books finished for a screen reader: the name of the group of their tiles, and the
# description of the first tile, with the keys of the group.
stats-finished-group-spoken = 다 읽은 책, 최신순
stats-finished-keys-spoken = 화살표 키로 책과 책 사이를 이동합니다.
# The keys of a tile of the books finished, after stats-finished-keys-spoken.
stats-finished-open-spoken = Return 키를 누르면 책 페이지가 열리고, 메뉴 키를 누르면 책의 동작이 열립니다.
# The description of the first tile of several: $arrows is stats-finished-keys-spoken, and
# $open is stats-finished-open-spoken.
stats-finished-tile-keys-spoken = { $arrows } { $open }
# A row of a top list: "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished".
# $time is a time in words, and $books counts the books finished in the period.
stats-top-spoken = { $place }. { $name }: { $time } 읽음, { $books ->
   *[other] 다 읽은 책 { $books }권
}
# What Stats counted in the period: "21 hours read, 1 book finished, 880 pages of finished
# books". The pages are those of the figure Pages of finished books. $time is a time in
# words, $books and $pages are numbers, and $shown is $pages with a thousands separator.
stats-summary-spoken = { $time } 읽음, { $books ->
   *[other] 다 읽은 책 { $books }권
}, { $pages ->
   *[other] 다 읽은 책의 { $shown }페이지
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
stats-story-keys-space-pauses-spoken = 이야기는 자동으로 재생되며, 각 카드는 몇 초 동안 표시됩니다. 왼쪽 및 오른쪽 화살표 키로 카드 사이를 이동합니다. Space 또는 P 키로 이야기를 일시 정지하거나 재생하고, M 키로 음악을 음소거합니다. Escape 키를 누르면 닫힙니다.
# The description of the first row of a top list for a screen reader: the keys of the list.
stats-top-keys-spoken = 위쪽 및 아래쪽 화살표 키로 목록 안을 이동합니다.

### The cards of year in review.

stats-review-kicker = { $year }년 독서
# The line of the card of the time, under "214 hours of reading". The time is the time that
# an average reader takes for the books finished in the year, not the time read. $books is
# the number of books finished, and $shown the number with a thousands separator. $count is
# the number of pages, and $pages the number with a thousands separator.
stats-totals-average-pages = 평균적인 독자가 { $books ->
   *[other] 책 { $shown }권, { $count ->
       *[other] { $pages }페이지
    }
}를 읽는 데 걸리는 시간입니다.
stats-totals-average = 평균적인 독자가 { $books ->
   *[other] 책 { $shown }권
}을 읽는 데 걸리는 시간입니다.
# The pages of the year: $count is the number, and $pages the number with a thousands
# separator.
stats-totals-pages = 모두 { $count ->
   *[other] { $pages }페이지
}입니다.
# The line under the name of the top author. "their books" are the books of that author
# finished in the year: "22 hours for an average reader, with 4 of their books". $time is
# the time that an average reader takes for them: a text of stats-hours, or of stats-minutes
# under an hour.
stats-author-average = 평균적인 독자 기준 { $time }, 이 저자의 책 { $books }권
stats-author-finished = 이 저자의 책 { $books }권을 다 읽음
# The line under the top genre: its share of the time that an average reader takes for the
# books finished in the year. $books is a text of stats-books.
stats-genre-average = 평균적인 독자 기준 독서 시간의 { $share }%, { $books }
# The line under a top genre without a finished book: stats-genre-average without its count.
stats-genre-average-time = 평균적인 독자 기준 독서 시간의 { $share }%
stats-genre-finished = 다 읽은 책의 { $share }%
stats-longest-book-pages = 페이지 분량의 { $title }
stats-fastest-on = { $date }에
stats-fastest-from-to = { $from }부터 { $to }까지
stats-fastest-headline = { $days ->
   *[other] 일
} 만에 다 읽은 { $title }
stats-fastest-pages = { $pages }페이지, { $when }
stats-fastest-read = { $when } 읽음
# The other books with the highest rating: "★★★★★ · and 2 more books with 5 stars".
stats-rated-others = { $stars } · { $rating }를 준 { $count ->
   *[other] 책
} { $count }권 더
# The rating after "with" in stats-rated-others: "4¼ stars", "4½ stars", "4¾ stars",
# "5 stars".
stats-stars-half = 별 { $full }½개
stats-stars-quarter = 별 { $full }¼개
stats-stars-three-quarters = 별 { $full }¾개
stats-stars = { $count ->
   *[other] 별 { $count }개
}
stats-streak-line = { $from }부터 { $to }까지 매일 5분 이상
stats-busiest-month = 가장 많이 읽은 달은 { $month }
# The line under the busiest month: $time is the time read in the reader in that month
# ("31 hours"), not an estimate.
stats-busiest-line-reader = { -brand-name } 리더에서 { $time } 읽었습니다. 가장 많이 읽은 시간은 { $hour }입니다.
stats-read-most-at = 가장 많이 읽은 시간은 { $hour }
stats-first-word-in = 첫 단어는 { $title }에서 저장한 “{ $word }”
stats-first-word = 첫 단어는 “{ $word }”
# The labels of the figures of the summary card, under their values. "214 h for an average
# reader" is the time that an average reader takes for the books finished in the year.
stats-summary-average = 평균적인 독자 기준
stats-summary-pages = 페이지
# The name of the file of the image of the summary card.
stats-image-name = { -brand-name } { $year }년 독서.png
# The captions of the books on the cards: "First · finished 3 January".
stats-card-finished-label = { $label } · { $date }에 다 읽음
stats-card-finished = { $date }에 다 읽음
# The error if the image of the summary card does not save.
# $reason is the message of the fault, or shared-choose-another-folder.
stats-story-not-saved = 이미지를 저장하지 못했습니다. { $reason }
# The error if the image of the summary card does not go on the clipboard.
stats-story-not-copied = 이미지를 복사하지 못했습니다. 다시 시도하십시오.
# What a screen reader hears after "See your year" of the card of the library: what the story
# holds, where the other years are, and the key that goes there. $year is the year of the
# story: "2026". $back is Shift+Tab on Linux. The sidebar comes last in the Tab order, and
# readers took the status tabs of the library for the sidebar.
stats-story-see-your-year-spoken = { $year }년 독서 이야기입니다. 사이드바의 “통계”에서 연도별 기록과 다 읽은 책을 볼 수 있습니다. 검색에서 { $back } 키를 누르면 사이드바를 거쳐 “통계”로 돌아갑니다.
# The framing cards of year in review: words without figures, the same for each reader
# (docs/reading/stats.md, "The cards"). Each card shows its lines one after another.
stats-framing-opening = 책과 함께한 한 해를 돌아봅시다.
stats-framing-opening-line = 넘긴 모든 페이지가 여기 어딘가에 있습니다.
stats-framing-places = 존재하지 않는 곳에 다녀왔고,
stats-framing-places-people = 실재한 적 없는 사람들을 만났습니다.
stats-framing-rain = 창문을 두드리는 비.
stats-framing-rain-cup = 식어 가는 찻잔.
stats-framing-rain-page = 한 페이지만 더.
stats-framing-moments = 이 페이지들 어딘가에서 소리 내어 웃었습니다.
stats-framing-moments-cried = 어딘가에서는 조금 울기도 했습니다. 그래도 괜찮습니다.
stats-framing-conversation = 책은 어쩌면 만나지 못할 누군가와 나누는 대화입니다.
stats-framing-conversation-line = 올해 많은 사람의 이야기에 귀 기울였습니다.
# The line of the card "Conversation" in a year with books of one author.
stats-framing-conversation-one = 올해는 한 목소리에 온전히 귀 기울였습니다.
stats-framing-closing = 다음으로 좋아하게 될 책이 어딘가에서 이미 기다리고 있습니다.
stats-framing-closing-line = 다음 장을 위하여.
# The card of the shelf: the breather, then the covers of the year from December back to
# January, then its last words. $month is the month of the first book: "January".
stats-shelf-breath = 잠시 숨을 고르세요.
stats-shelf-breath-line = 그때 어디에 있었는지 떠올려 보세요.
stats-shelf-end = 그때가 { $month }이었습니다.
stats-shelf-end-line = 얼마나 멀리 왔는지 보세요.
# The name of a month on the shelf, with the books of the month that the shelf does not
# show: "May · and 3 more".
stats-shelf-month-more = { $month } · 외 { $count }권
# The card "Words that stayed with you": one highlight, and its book. $title is the title of
# the book, $author its author.
stats-words-stayed-kicker = 마음에 남은 문장
stats-words-stayed-book = — { $title }, { $author }
stats-words-stayed-title = — { $title }
# The card "Authors": the number of the authors of the books read in the year.
stats-authors-kicker = 올해의 목소리
stats-authors-headline = 읽은 저자
stats-authors-one-headline = 읽은 저자
# The line of a year with books of only one author.
stats-authors-only = 오직 { $name }뿐. 한결같습니다.
stats-authors-two = { $a } 및 { $b }
stats-authors-three = { $a }, { $b } 및 { $c }
# The three authors with the most time read, and the others: "Kazuo Ishiguro, Susanna
# Clarke, Ted Chiang, and 20 more".
stats-authors-more = { $names } 외 { $count }명
# The pill of the music of the story: the song that plays, and its words for a screen
# reader. The title and the artist are names: keep them.
stats-story-song-title = Bluebonnet
stats-story-song-artist = Kistol
stats-story-song-spoken = 음악: Kistol의 Bluebonnet
# The words of the card of the shelf for a screen reader: the months of the shelf.
stats-shelf-spoken = 한 해 동안 읽은 책, 월별: { $months }.
