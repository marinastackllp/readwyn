## Reading stats and year in review: crates/ryn-ui/src/stats/, crates/ryn-view/src/stats/,
## crates/ryn-api/src/stats.rs, and the boards Stats*.dc.html, LibraryYearCard.dc.html, and
## YearReview*.dc.html of design/quire/.

# The ranges of the stats.
stats-range-week = 週
stats-range-month = 月
stats-range-year = 年
stats-range-all-time = 全部時間

### The rules of the screens: crates/ryn-view/src/stats/mod.rs.

stats-rules-all-time = 全部時間
stats-rules-this-week = 本週
stats-rules-last-week = 上週
stats-rules-monday-to-sunday = 星期一到星期日
stats-rules-january-to-december = 1月到12月
stats-rules-under-1-min = 不到 1 分鐘
stats-rules-the-week-before = 前一週
stats-rules-none-yet = 尚無
stats-rules-no-books-finished = 沒有讀完的書籍
# The line under Streak if there is no streak. "one" is a streak: read 5 minutes in a day to
# start a streak.
stats-rules-read-5-minutes-start-one = 閱讀 5 分鐘即可開始連續閱讀
stats-rules-books-finished = 已讀完的書籍
# The figure of the page counts of the books finished in the range. Its rule stays: the
# pages of a book count when the book is finished.
stats-rules-pages-read = 已讀完書籍的頁數
stats-rules-streak = 連續閱讀
stats-rules-reading-speed = 閱讀速度
stats-rules-words-per-minute = 每分鐘字數
stats-rules-average-rating = 平均評分
stats-rules-no-books-rated = 沒有評分過的書籍
stats-rules-no-reading-app-yet = 還沒有在 { -brand-name } 中閱讀
stats-rules-12-am = 上午 12 點
stats-rules-12-pm = 下午 12 點
stats-rules-your-top-author = 你最常讀的作者
stats-rules-short-story-year = 你這一年的小故事。
stats-rules-hour-of-reading = 小時的閱讀時間
stats-rules-hours-of-reading = 小時的閱讀時間
stats-rules-minutes-of-reading = 分鐘的閱讀時間
stats-rules-book-finished = 本讀完的書
stats-rules-books-finished-2 = 本讀完的書
stats-rules-from-january-to-december = 從1月到12月
stats-rules-first-book-last = 你的第一本書和最後一本書
stats-rules-your-top-author-2 = 你最常讀的作者
stats-rules-your-top-genre = 你最常讀的類型
stats-rules-your-longest-book = 你最長的書
stats-rules-your-fastest-finish = 你最快讀完的書
stats-rules-your-highest-rated = 你評分最高的書
stats-rules-your-longest-streak = 你最長的連續閱讀
stats-rules-days-in-a-row = 天連續閱讀
stats-rules-when-you-read = 你何時閱讀
stats-rules-my-words = 我的字詞
stats-rules-word-you-saved = 個你儲存的字詞
stats-rules-words-you-saved = 個你儲存的字詞
stats-rules-year-one-card = 一張卡片看你的這一年
stats-rules-longest-streak = 最長連續閱讀
stats-rules-top-author = 最常讀的作者
stats-rules-top-genre = 最常讀的類型

### The card of the year in the library (LibraryYearCard.dc.html): crates/ryn-view/src/stats/card.rs.

# The labels of the first and the last book that the user finished in the year, on the card
# "Your first book and your last": "First · finished 3 January".
stats-card-first = 第一本
stats-card-last = 最後一本

### The screen Stats (Stats*.dc.html): crates/ryn-ui/src/stats/screen.rs.

stats-screen-stats = 統計資料
stats-screen-this-library = 此書庫
stats-screen-all-libraries = 所有書庫
# The arrow that goes to the range before: the week, the month, or the year before.
stats-screen-previous = 上一個
# The arrow that goes to the range after: the week, the month, or the year after.
stats-screen-next = 下一個
# The button beside the arrows that goes back to the range that holds today. It shows only
# while the range does not hold today (StatsWeekPast.dc.html).
stats-screen-today = 今天
stats-screen-time-from-app-reader = 來自 { -brand-name } 閱讀器的時間
stats-screen-books-finished = 已讀完的書籍
stats-screen-top-authors-genres-series = 最常讀的作者、類型和系列
stats-screen-by-time-read = 依閱讀時間
stats-screen-by-books-finished = 依讀完的書籍數量
stats-screen-top-authors = 最常讀的作者
stats-screen-top-genres = 最常讀的類型
stats-screen-top-series = 最常讀的系列
stats-screen-year-in-review = 年度回顧
stats-screen-year-books-card-by-card = 逐張卡片回顧你這一年的閱讀
stats-screen-by-hour-day = 依一天中的時段
stats-screen-by-day-week = 依星期幾
# After the time read of the period: "21 h 46 min read".
stats-screen-read = 已閱讀
# The names of the rows of tabs for a screen reader.
stats-screen-period-tabs = 期間
stats-screen-scope-tabs = 書庫
stats-screen-order-tabs = 最常讀清單的順序
# The description of the tabs By time read and By books finished for a screen reader: Orca
# 46 says no name of a row of tabs, and the heading of the top lists is not on the way of
# Tab.
stats-screen-order-tabs-spoken = 最常讀的作者、類型和系列的順序
# The names of the arrows for a screen reader: the period that each arrow goes to.
stats-screen-previous-week = 上一週
stats-screen-previous-month = 上一個月
stats-screen-previous-year = 上一年
stats-screen-next-week = 下一週
stats-screen-next-month = 下一個月
stats-screen-next-year = 下一年

### Year in review (YearReview*.dc.html): crates/ryn-ui/src/stats/story.rs.

stats-story-see-your-year = 查看你的這一年
stats-story-not-now = 現在不要
stats-story-saved-the-image = 已儲存影像。
stats-story-copied-the-image = 已拷貝影像。
stats-story-close-esc = 關閉 · Esc
stats-story-copy-image = 拷貝影像
stats-story-save-as-image = 儲存為影像⋯
# The hint at the bottom of year in review. "move" is to go to the next or the previous card.
# "pause" is to pause and play the story.
stats-story-arrows-move-space-pause-esc-close = ← → 切換 · 空白鍵暫停 · Esc 關閉
# The names of the buttons of the story for a screen reader, and the key of Close.
stats-story-close = 關閉
stats-story-key-esc = Esc
stats-story-previous = 上一張卡片
stats-story-next = 下一張卡片
stats-story-pause = 暫停
stats-story-play = 播放
stats-story-mute = 將音樂靜音
stats-story-unmute = 開啟音樂
stats-story-key-play = P
stats-story-key-mute = M
stats-story-pause-tip = 暫停 · P
stats-story-play-tip = 播放 · P
stats-story-mute-tip = 將音樂靜音 · M
stats-story-unmute-tip = 開啟音樂 · M
stats-story-app = { -brand-name }

### The image of a card of year in review: crates/ryn-ui/src/stats/review_image.rs.

stats-image-app = { -brand-name }

### The months, the days, and the texts with an argument of crates/ryn-view/src/stats/mod.rs.

# The name of a month in a date ("20 May 2026", "1–31 May") and in a sentence of the
# stats ("Since May 2026", "in May", "That was May."). A language with cases writes the
# form of a date here: Polish "maja". The month alone is stats-month-alone-1 to -12.
stats-month-1 = 1月
stats-month-2 = 2月
stats-month-3 = 3月
stats-month-4 = 4月
stats-month-5 = 5月
stats-month-6 = 6月
stats-month-7 = 7月
stats-month-8 = 8月
stats-month-9 = 9月
stats-month-10 = 10月
stats-month-11 = 11月
stats-month-12 = 12月
# The name of a month alone, not in a date or a sentence: the title of a month of the
# stats ("May 2026"), the label of a month on the shelf of year in review ("May"), and the
# months that a screen reader speaks for the shelf. A language with cases writes the
# nominative here: Polish "maj", not "maja". In most languages it is the word of
# stats-month-1 to -12.
stats-month-alone-1 = 1月
stats-month-alone-2 = 2月
stats-month-alone-3 = 3月
stats-month-alone-4 = 4月
stats-month-alone-5 = 5月
stats-month-alone-6 = 6月
stats-month-alone-7 = 7月
stats-month-alone-8 = 8月
stats-month-alone-9 = 9月
stats-month-alone-10 = 10月
stats-month-alone-11 = 11月
stats-month-alone-12 = 12月
# The title of a month of the stats: "May 2026". $month is stats-month-alone-1 to -12.
stats-month-title = { $year }年{ $month }
stats-month-short-1 = 1月
stats-month-short-2 = 2月
stats-month-short-3 = 3月
stats-month-short-4 = 4月
stats-month-short-5 = 5月
stats-month-short-6 = 6月
stats-month-short-7 = 7月
stats-month-short-8 = 8月
stats-month-short-9 = 9月
stats-month-short-10 = 10月
stats-month-short-11 = 11月
stats-month-short-12 = 12月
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
stats-weekday-short-0 = 週一
stats-weekday-short-1 = 週二
stats-weekday-short-2 = 週三
stats-weekday-short-3 = 週四
stats-weekday-short-4 = 週五
stats-weekday-short-5 = 週六
stats-weekday-short-6 = 週日
# The caption of the chart of the days. $weekday is 0 for Monday.
stats-most-on = { $weekday ->
    [0] 星期一
    [1] 星期二
    [2] 星期三
    [3] 星期四
    [4] 星期五
    [5] 星期六
   *[6] 星期日
}最多
# A time: "45 min", "2 h", "1 h 30 min".
stats-time-minutes = { $minutes } 分鐘
stats-time-hours = { $hours } 小時
stats-time-hours-minutes = { $hours } 小時 { $minutes } 分鐘
stats-books = { $count ->
   *[other] { $count } 本書
}
stats-days = { $count ->
   *[other] { $count } 天
}
# A time in words: $shown is the count with a thousands separator.
stats-hours = { $count ->
   *[other] { $shown } 小時
}
stats-minutes = { $count ->
   *[other] { $count } 分鐘
}
stats-since-month = 自 { $year }年{ $month }起
stats-since-year = 自 { $year }年起
stats-daily-average = 每日平均 { $time }
stats-monthly-average = 每月平均 { $time }
# The range before the range of the stats, after "Up from 3": "in October", "in 2025".
stats-in-month = { $month }
stats-in-year = { $year }年
# The lines of the figures. $when is "the week before", stats-in-month, or stats-in-year.
stats-up-from = 比{ $when }的 { $before } 本多
stats-down-from = 比{ $when }的 { $before } 本少
stats-as-many-as = 與{ $when }一樣多
# $range is week, month, year, or all.
stats-none-this = { $range ->
    [week] 這週
    [month] 這個月
    [year] 這一年
   *[all] 目前
}沒有
stats-not-enough = { $range ->
    [week] 這週
    [month] 這個月
    [year] 這一年
   *[all] 目前
}的閱讀量不足
stats-no-finished = { $range ->
    [week] 這週
    [month] 這個月
    [year] 這一年
   *[all] 目前
}沒有讀完的書籍。
stats-no-reading = { $range ->
    [week] 這週
    [month] 這個月
    [year] 這一年
   *[all] 目前
}沒有在 { -brand-name } 中閱讀
# The line under Pages of finished books: "391,000 words", "391,000 words in 3 of 4 books",
# "In 4 books" (the pages come from these books), "In 3 of 4 books". $counted and $paged are
# numbers; $books is a text of stats-books.
stats-words = { $words } 字
stats-words-in = { $books }中的 { $counted } 本，共 { $words } 字
stats-in-books = 來自 { $books }
stats-in-some-books = 來自 { $books }中的 { $paged } 本
stats-longest-span = 最長 { $days } · { $span }
stats-longest = 最長 { $days }
# The line of Streak when the range has no streak, while a streak goes on today: the figure
# is the streak of today (StatsWeekPast.dc.html). $range is week, month, year, or all.
stats-longest-none = { $range ->
    [week] 這週
    [month] 這個月
    [year] 這一年
   *[all] 目前
}最長：無
stats-rated = 已評分 { $books }
# A large number of words: "1.2 million". It is $words of stats-words and stats-words-in,
# directly before the word "words": "1.2 million words".
stats-million = { $value } ⁠百⁠萬
stats-finished-on = { $date } 讀完
# The button at the head of Books finished: it opens the library on the tab Read, with all
# the finished books of every range (the status Read), not only the books of the range.
stats-all-finished-books = 所有已讀完的書籍
# An hour of the day on a 12-hour clock: $hour is 1 to 11. stats-rules-12-am and
# stats-rules-12-pm are the hours 0 and 12. stats-most-at and stats-busiest-line show it.
stats-hour-am = 上午 { $hour } 點
stats-hour-pm = 下午 { $hour } 點
stats-most-at = { $hour }最多
stats-undated = { $dated }來自 { -brand-name } 閱讀器，依月份顯示；{ $undated }來自 Kobo，沒有日期。長條只顯示有日期的時間。
# In the place of the empty chart of All time when all the time read comes from the Kobo
# without a date (StatsAllKobo.dc.html).
stats-undated-only = { $undated }來自 Kobo，沒有日期。長條只顯示來自 { -brand-name } 閱讀器的時間。
# Under the chart of Week, Month, and Year when the range has no time from the reader and the
# library has time from the Kobo without a date (StatsWeekPast.dc.html).
stats-undated-elsewhere = 來自 Kobo 的時間沒有日期，因此只計入全部時間。
# The card of year in review over the library: "12 books, 40 hours for an average reader,
# and your top author. A short story of your year." The time is the time that an average
# reader takes for the books finished in the year, not the time read.
stats-list-and = { $rest }和{ $last }
stats-card-line = { $list }。你這一年的小故事。
# A part of stats-card-line: $time is a text of stats-hours or stats-minutes.
stats-card-time-average = 以一般讀者計 { $time }
stats-year-label = { $year }年的閱讀
stats-year-title = 你在 { $year }年的閱讀
# The place of a card in the story: "3 of 11".
stats-card-place = 第 { $index } 張，共 { $count } 張

### The words of Stats for a screen reader: crates/ryn-view/src/stats/mod.rs.

# The period that Stats shows: "October 2026, 1–31 October". $title is the title of the
# period, and $sub the line under it.
stats-period-spoken = { $title }，{ $sub }
# A time read in words, with hours and minutes: "69 hours 23 minutes".
stats-hours-minutes-spoken = { $hours ->
   *[other] { $hours } 小時
} { $minutes ->
   *[other] { $minutes } 分鐘
}
# A rating in words. $full is the number of whole stars, and $half is yes or no.
stats-rating-spoken = { $half ->
    [yes] { $full ->
        [0] 半顆星
       *[other] { $full } 顆半星
    }
   *[no] { $full ->
       *[other] { $full } 顆星
    }
}
# A book of Books finished: "Dune, finished 1 March 2024, 5 stars". $rating is a text of
# stats-rating-spoken.
stats-finished-spoken = { $title }，{ $date } 讀完
stats-finished-rated-spoken = { $title }，{ $date } 讀完，{ $rating }
# A book of Books finished with its page count: "Walden, finished 30 November 2025, 352
# pages, 5 stars". $pages is a number, and $shown is $pages with a thousands separator.
stats-finished-paged-spoken = { $title }，{ $date } 讀完，{ $pages ->
   *[other] { $shown } 頁
}
stats-finished-paged-rated-spoken = { $title }，{ $date } 讀完，{ $pages ->
   *[other] { $shown } 頁
}，{ $rating }
# The books finished for a screen reader: the name of the group of their tiles, and the
# description of the first tile, with the keys of the group.
stats-finished-group-spoken = 已讀完的書籍，最新的在前
stats-finished-keys-spoken = 方向鍵可在書與書之間移動。
# The keys of a tile of the books finished, after stats-finished-keys-spoken.
stats-finished-open-spoken = 按 Return 鍵會打開書籍頁面，按選單鍵會打開它的動作。
# The description of the first tile of several: $arrows is stats-finished-keys-spoken, and
# $open is stats-finished-open-spoken.
stats-finished-tile-keys-spoken = { $arrows }{ $open }
# A row of a top list: "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished".
# $time is a time in words, and $books counts the books finished in the period.
stats-top-spoken = 第 { $place } 名，{ $name }：已閱讀 { $time }，{ $books ->
   *[other] 讀完 { $books } 本書
}
# What Stats counted in the period: "21 hours read, 1 book finished, 880 pages of finished
# books". The pages are those of the figure Pages of finished books. $time is a time in
# words, $books and $pages are numbers, and $shown is $pages with a thousands separator.
stats-summary-spoken = 已閱讀 { $time }，{ $books ->
   *[other] 讀完 { $books } 本書
}，{ $pages ->
   *[other] 讀完的書籍共 { $shown } 頁
}
# The live status of Stats: "October 2026, 1–31 October. 21 hours read, 1 book finished,
# 880 pages of finished books". $period is a text of stats-period-spoken, and $summary of
# stats-summary-spoken.
stats-period-status-spoken = { $period }。{ $summary }
# A part of the words of a card of year in review that has no end mark: it ends as a
# sentence.
stats-spoken-sentence = { $text }。
# A book under a card of year in review: its bold line and its small line ("Dune, First ·
# finished 3 January").
stats-card-caption-spoken = { $title }，{ $line }
# The description of year in review for a screen reader: the keys of the story.
stats-story-keys-space-pauses-spoken = 故事會自動播放：每張卡片會顯示幾秒鐘。左右方向鍵可在卡片之間切換。空白鍵或 P 可暫停和播放故事，M 可將音樂靜音。按 Escape 鍵會關閉。
# The description of the first row of a top list for a screen reader: the keys of the list.
stats-top-keys-spoken = 上下方向鍵可在列表中移動。

### The cards of year in review.

stats-review-kicker = { $year }年的閱讀
# The line of the card of the time, under "214 hours of reading". The time is the time that
# an average reader takes for the books finished in the year, not the time read. $books is
# the number of books finished, and $shown the number with a thousands separator. $count is
# the number of pages, and $pages the number with a thousands separator.
stats-totals-average-pages = 這是一般讀者讀完{ $books ->
   *[other] 你的 { $shown } 本書（共 { $count ->
        *[other] { $pages } 頁
    }）
}所需的時間。
stats-totals-average = 這是一般讀者讀完{ $books ->
   *[other] 你的 { $shown } 本書
}所需的時間。
# The pages of the year: $count is the number, and $pages the number with a thousands
# separator.
stats-totals-pages = 共 { $count ->
   *[other] { $pages } 頁
}。
# The line under the name of the top author. "their books" are the books of that author
# finished in the year: "22 hours for an average reader, with 4 of their books". $time is
# the time that an average reader takes for them: a text of stats-hours, or of stats-minutes
# under an hour.
stats-author-average = 一般讀者讀這位作者的 { $books } 本書需要 { $time }
stats-author-finished = 讀完這位作者的 { $books } 本書
# The line under the top genre: its share of the time that an average reader takes for the
# books finished in the year. $books is a text of stats-books.
stats-genre-average = 以一般讀者計，佔你時間的 { $share }%，來自 { $books }
# The line under a top genre without a finished book: stats-genre-average without its count.
stats-genre-average-time = 以一般讀者計，佔你時間的 { $share }%
stats-genre-finished = 佔你讀完書籍的 { $share }%
stats-longest-book-pages = 頁的《{ $title }》
stats-fastest-on = 在 { $date }
stats-fastest-from-to = 從 { $from } 到 { $to }
stats-fastest-headline = { $days ->
   *[other] 天讀完
}《{ $title }》
stats-fastest-pages = { $pages } 頁，{ $when }
stats-fastest-read = { $when }讀完
# The other books with the highest rating: "★★★★★ · and 2 more books with 5 stars".
stats-rated-others = { $stars } · 另有 { $count } { $count ->
   *[other] 本書獲得
} { $rating }
# The rating after "with" in stats-rated-others: "4¼ stars", "4½ stars", "4¾ stars",
# "5 stars".
stats-stars-half = { $full }½ 顆星
stats-stars-quarter = { $full }¼ 顆星
stats-stars-three-quarters = { $full }¾ 顆星
stats-stars = { $count ->
   *[other] { $count } 顆星
}
stats-streak-line = 從 { $from } 到 { $to }，每天至少 5 分鐘
stats-busiest-month = { $month }是你閱讀最多的月份
# The line under the busiest month: $time is the time read in the reader in that month
# ("31 hours"), not an estimate.
stats-busiest-line-reader = 在 { -brand-name } 閱讀器中閱讀了 { $time }。你最常在{ $hour }閱讀。
stats-read-most-at = 你最常在{ $hour }閱讀
stats-first-word-in = 你的第一個字詞是「{ $word }」，出自《{ $title }》
stats-first-word = 你的第一個字詞是「{ $word }」
# The labels of the figures of the summary card, under their values. "214 h for an average
# reader" is the time that an average reader takes for the books finished in the year.
stats-summary-average = 以一般讀者計
stats-summary-pages = 頁
# The name of the file of the image of the summary card.
stats-image-name = { -brand-name } { $year }年的閱讀.png
# The captions of the books on the cards: "First · finished 3 January".
stats-card-finished-label = { $label } · { $date } 讀完
stats-card-finished = { $date } 讀完
# The error if the image of the summary card does not save.
# $reason is the message of the fault, or shared-choose-another-folder.
stats-story-not-saved = 影像未儲存。{ $reason }
# The error if the image of the summary card does not go on the clipboard.
stats-story-not-copied = 影像未拷貝。請再試一次。
# What a screen reader hears after "See your year" of the card of the library: what the story
# holds, where the other years are, and the key that goes there. $year is the year of the
# story: "2026". $back is Shift+Tab on Linux. The sidebar comes last in the Tab order, and
# readers took the status tabs of the library for the sidebar.
stats-story-see-your-year-spoken = 你在 { $year }年的閱讀故事。側邊欄中的統計資料列出每一年和已讀完的書籍：從搜尋欄按 { $back } 可經由側邊欄返回統計資料。
# The framing cards of year in review: words without figures, the same for each reader
# (docs/reading/stats.md, "The cards"). Each card shows its lines one after another.
stats-framing-opening = 一起回顧你這一年的閱讀吧。
stats-framing-opening-line = 你翻過的每一頁，都藏在這裡的某個角落。
stats-framing-places = 你去過不存在的地方，
stats-framing-places-people = 遇見過從未活過的人。
stats-framing-rain = 雨落在窗上。
stats-framing-rain-cup = 杯子漸漸涼了。
stats-framing-rain-page = 再讀一頁。
stats-framing-moments = 在這些書頁間的某處，你笑出了聲。
stats-framing-moments-cried = 在某處，你也悄悄哭了一會兒。哭也沒關係。
stats-framing-conversation = 一本書，是與一個你也許永遠不會遇見的人的對話。
stats-framing-conversation-line = 這一年，你傾聽了許多人。
# The line of the card "Conversation" in a year with books of one author.
stats-framing-conversation-one = 這一年，一個聲音佔據了你全部的注意力。
stats-framing-closing = 在某處，你的下一本最愛已經在等你了。
stats-framing-closing-line = 敬下一個篇章。
# The card of the shelf: the breather, then the covers of the year from December back to
# January, then its last words. $month is the month of the first book: "January".
stats-shelf-breath = 深呼吸。
stats-shelf-breath-line = 想想那時的你身在何處。
stats-shelf-end = 那是{ $month }。
stats-shelf-end-line = 看看你已經走了多遠。
# The name of a month on the shelf, with the books of the month that the shelf does not
# show: "May · and 3 more".
stats-shelf-month-more = { $month } · 另有 { $count } 本
# The card "Words that stayed with you": one highlight, and its book. $title is the title of
# the book, $author its author.
stats-words-stayed-kicker = 留在你心裡的文字
stats-words-stayed-book = ——《{ $title }》，{ $author }
stats-words-stayed-title = ——《{ $title }》
# The card "Authors": the number of the authors of the books read in the year.
stats-authors-kicker = 今年的聲音
stats-authors-headline = 位你讀過的作者
stats-authors-one-headline = 位你讀過的作者
# The line of a year with books of only one author.
stats-authors-only = 只有 { $name }，沒有別人。真是忠實。
stats-authors-two = { $a } 和 { $b }
stats-authors-three = { $a }、{ $b } 和 { $c }
# The three authors with the most time read, and the others: "Kazuo Ishiguro, Susanna
# Clarke, Ted Chiang, and 20 more".
stats-authors-more = { $names }，以及另外 { $count } 位
# The pill of the music of the story: the song that plays, and its words for a screen
# reader. The title and the artist are names: keep them.
stats-story-song-title = Bluebonnet
stats-story-song-artist = Kistol
stats-story-song-spoken = 音樂：Kistol 的 Bluebonnet
# The words of the card of the shelf for a screen reader: the months of the shelf.
stats-shelf-spoken = 你這一年的書，依月份排列：{ $months }。
