## Reading stats and year in review: crates/ryn-ui/src/stats/, crates/ryn-view/src/stats/,
## crates/ryn-api/src/stats.rs, and the boards Stats*.dc.html, LibraryYearCard.dc.html, and
## YearReview*.dc.html of design/quire/.

# The ranges of the stats.
stats-range-week = 週
stats-range-month = 月
stats-range-year = 年
stats-range-all-time = 全期間

### The rules of the screens: crates/ryn-view/src/stats/mod.rs.

stats-rules-all-time = 全期間
stats-rules-this-week = 今週
stats-rules-last-week = 先週
stats-rules-monday-to-sunday = 月曜日～日曜日
stats-rules-january-to-december = 1月～12月
stats-rules-under-1-min = 1分未満
stats-rules-the-week-before = 前の週
stats-rules-none-yet = まだありません
stats-rules-no-books-finished = 読了した本はありません
# The line under Streak if there is no streak. "one" is a streak: read 5 minutes in a day to
# start a streak.
stats-rules-read-5-minutes-start-one = 5分読むと連続記録が始まります
stats-rules-books-finished = 読了した本
# The figure of the page counts of the books finished in the range. Its rule stays: the
# pages of a book count when the book is finished.
stats-rules-pages-read = 読了した本のページ数
stats-rules-streak = 連続記録
stats-rules-reading-speed = 読書速度
stats-rules-words-per-minute = 1分あたりの語数
stats-rules-average-rating = 平均評価
stats-rules-no-books-rated = 評価した本はありません
stats-rules-no-reading-app-yet = { -brand-name }での読書はまだありません
stats-rules-12-am = 午前0時
stats-rules-12-pm = 午後0時
stats-rules-your-top-author = よく読んだ著者
stats-rules-short-story-year = この1年を短いストーリーで振り返ります。
stats-rules-hour-of-reading = 時間の読書
stats-rules-hours-of-reading = 時間の読書
stats-rules-minutes-of-reading = 分の読書
stats-rules-book-finished = 冊を読了
stats-rules-books-finished-2 = 冊を読了
stats-rules-from-january-to-december = 1月から12月まで
stats-rules-first-book-last = 最初の本と最後の本
stats-rules-your-top-author-2 = よく読んだ著者
stats-rules-your-top-genre = よく読んだジャンル
stats-rules-your-longest-book = 最も長い本
stats-rules-your-fastest-finish = 最速の読了
stats-rules-your-highest-rated = 最も評価の高い本
stats-rules-your-longest-streak = 最長の連続記録
stats-rules-days-in-a-row = 日連続
stats-rules-when-you-read = 読書の時間帯
stats-rules-my-words = 単語帳
stats-rules-word-you-saved = 語を保存
stats-rules-words-you-saved = 語を保存
stats-rules-year-one-card = 1年を1枚のカードに
stats-rules-longest-streak = 最長の連続記録
stats-rules-top-author = よく読んだ著者
stats-rules-top-genre = よく読んだジャンル

### The card of the year in the library (LibraryYearCard.dc.html): crates/ryn-view/src/stats/card.rs.

# The labels of the first and the last book that the user finished in the year, on the card
# "Your first book and your last": "First · finished 3 January".
stats-card-first = 最初
stats-card-last = 最後

### The screen Stats (Stats*.dc.html): crates/ryn-ui/src/stats/screen.rs.

stats-screen-stats = 統計
stats-screen-this-library = このライブラリ
stats-screen-all-libraries = すべてのライブラリ
# The arrow that goes to the range before: the week, the month, or the year before.
stats-screen-previous = 前へ
# The arrow that goes to the range after: the week, the month, or the year after.
stats-screen-next = 次へ
# The button beside the arrows that goes back to the range that holds today. It shows only
# while the range does not hold today (StatsWeekPast.dc.html).
stats-screen-today = 今日
stats-screen-time-from-app-reader = { -brand-name }のリーダーで読んだ時間
stats-screen-books-finished = 読了した本
stats-screen-top-authors-genres-series = よく読んだ著者、ジャンル、シリーズ
stats-screen-by-time-read = 読書時間順
stats-screen-by-books-finished = 読了数順
stats-screen-top-authors = よく読んだ著者
stats-screen-top-genres = よく読んだジャンル
stats-screen-top-series = よく読んだシリーズ
stats-screen-year-in-review = 1年の振り返り
stats-screen-year-books-card-by-card = 1年の読書をカードで振り返る
stats-screen-by-hour-day = 時間帯別
stats-screen-by-day-week = 曜日別
# After the time read of the period: "21 h 46 min read".
stats-screen-read = 読書
# The names of the rows of tabs for a screen reader.
stats-screen-period-tabs = 期間
stats-screen-scope-tabs = ライブラリ
stats-screen-order-tabs = よく読んだリストの順序
# The description of the tabs By time read and By books finished for a screen reader: Orca
# 46 says no name of a row of tabs, and the heading of the top lists is not on the way of
# Tab.
stats-screen-order-tabs-spoken = よく読んだ著者、ジャンル、シリーズの順序
# The names of the arrows for a screen reader: the period that each arrow goes to.
stats-screen-previous-week = 前の週
stats-screen-previous-month = 前の月
stats-screen-previous-year = 前の年
stats-screen-next-week = 次の週
stats-screen-next-month = 次の月
stats-screen-next-year = 次の年

### Year in review (YearReview*.dc.html): crates/ryn-ui/src/stats/story.rs.

stats-story-see-your-year = 1年を振り返る
stats-story-not-now = 今はしない
stats-story-saved-the-image = 画像を保存しました。
stats-story-copied-the-image = 画像をコピーしました。
stats-story-close-esc = 閉じる · Esc
stats-story-copy-image = 画像をコピー
stats-story-save-as-image = 画像として保存…
# The hint at the bottom of year in review. "move" is to go to the next or the previous card.
# "pause" is to pause and play the story.
stats-story-arrows-move-space-pause-esc-close = ← →で移動 · Spaceで一時停止 · Escで閉じる
# The names of the buttons of the story for a screen reader, and the key of Close.
stats-story-close = 閉じる
stats-story-key-esc = Esc
stats-story-previous = 前のカード
stats-story-next = 次のカード
stats-story-pause = 一時停止
stats-story-play = 再生
stats-story-mute = 音楽を消音
stats-story-unmute = 音楽をオンにする
stats-story-key-play = P
stats-story-key-mute = M
stats-story-pause-tip = 一時停止 · P
stats-story-play-tip = 再生 · P
stats-story-mute-tip = 音楽を消音 · M
stats-story-unmute-tip = 音楽をオンにする · M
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
stats-weekday-short-0 = 月
stats-weekday-short-1 = 火
stats-weekday-short-2 = 水
stats-weekday-short-3 = 木
stats-weekday-short-4 = 金
stats-weekday-short-5 = 土
stats-weekday-short-6 = 日
# The caption of the chart of the days. $weekday is 0 for Monday.
stats-most-on = 最も多いのは{ $weekday ->
    [0] 月曜日
    [1] 火曜日
    [2] 水曜日
    [3] 木曜日
    [4] 金曜日
    [5] 土曜日
   *[6] 日曜日
}
# A time: "45 min", "2 h", "1 h 30 min".
stats-time-minutes = { $minutes }分
stats-time-hours = { $hours }時間
stats-time-hours-minutes = { $hours }時間{ $minutes }分
stats-books = { $count ->
   *[other] { $count }冊
}
stats-days = { $count ->
   *[other] { $count }日
}
# A time in words: $shown is the count with a thousands separator.
stats-hours = { $count ->
   *[other] { $shown }時間
}
stats-minutes = { $count ->
   *[other] { $count }分
}
stats-since-month = { $year }年{ $month }から
stats-since-year = { $year }年から
stats-daily-average = 1日平均{ $time }
stats-monthly-average = 月平均{ $time }
# The range before the range of the stats, after "Up from 3": "in October", "in 2025".
stats-in-month = { $month }
stats-in-year = { $year }年
# The lines of the figures. $when is "the week before", stats-in-month, or stats-in-year.
stats-up-from = { $when }の{ $before }冊から増加
stats-down-from = { $when }の{ $before }冊から減少
stats-as-many-as = { $when }と同じ
# $range is week, month, year, or all.
stats-none-this = { $range ->
    [week] この週
    [month] この月
    [year] この年
   *[all] この期間
}はありません
stats-not-enough = { $range ->
    [week] この週
    [month] この月
    [year] この年
   *[all] この期間
}は読書量が足りません
stats-no-finished = { $range ->
    [week] この週
    [month] この月
    [year] この年
   *[all] この期間
}に読了した本はありません。
stats-no-reading = { $range ->
    [week] この週
    [month] この月
    [year] この年
   *[all] この期間
}は{ -brand-name }での読書がありません
# The line under Pages of finished books: "391,000 words", "391,000 words in 3 of 4 books",
# "In 4 books" (the pages come from these books), "In 3 of 4 books". $counted and $paged are
# numbers; $books is a text of stats-books.
stats-words = { $words }語
stats-words-in = { $books }中{ $counted }冊で{ $words }語
stats-in-books = { $books }から
stats-in-some-books = { $books }中{ $paged }冊から
stats-longest-span = 最長{ $days } · { $span }
stats-longest = 最長{ $days }
# The line of Streak when the range has no streak, while a streak goes on today: the figure
# is the streak of today (StatsWeekPast.dc.html). $range is week, month, year, or all.
stats-longest-none = { $range ->
    [week] この週
    [month] この月
    [year] この年
   *[all] この期間
}の最長：なし
stats-rated = { $books }を評価済み
# A large number of words: "1.2 million". It is $words of stats-words and stats-words-in,
# directly before the word "words": "1.2 million words".
stats-million = { $value }百万
stats-finished-on = { $date }に読了
# The button at the head of Books finished: it opens the library on the tab Read, with all
# the finished books of every range (the status Read), not only the books of the range.
stats-all-finished-books = 読了したすべての本
# An hour of the day on a 12-hour clock: $hour is 1 to 11. stats-rules-12-am and
# stats-rules-12-pm are the hours 0 and 12. stats-most-at and stats-busiest-line show it.
stats-hour-am = 午前{ $hour }時
stats-hour-pm = 午後{ $hour }時
stats-most-at = 最も多いのは{ $hour }
stats-undated = 月ごとに集計した{ -brand-name }のリーダーでの時間は{ $dated }、日付のないKoboでの時間は{ $undated }です。グラフは日付のある時間を示します。
# In the place of the empty chart of All time when all the time read comes from the Kobo
# without a date (StatsAllKobo.dc.html).
stats-undated-only = 日付のないKoboでの時間は{ $undated }です。グラフには{ -brand-name }のリーダーでの時間のみが表示されます。
# Under the chart of Week, Month, and Year when the range has no time from the reader and the
# library has time from the Kobo without a date (StatsWeekPast.dc.html).
stats-undated-elsewhere = Koboの時間には日付がないため、全期間でのみ集計されます。
# The card of year in review over the library: "12 books, 40 hours for an average reader,
# and your top author. A short story of your year." The time is the time that an average
# reader takes for the books finished in the year, not the time read.
stats-list-and = { $rest }と{ $last }
stats-card-line = { $list }。この1年を短いストーリーで振り返ります。
# A part of stats-card-line: $time is a text of stats-hours or stats-minutes.
stats-card-time-average = 平均的な読者で{ $time }
stats-year-label = { $year }年の読書
stats-year-title = { $year }年の読書
# The place of a card in the story: "3 of 11".
stats-card-place = { $index }/{ $count }

### The words of Stats for a screen reader: crates/ryn-view/src/stats/mod.rs.

# The period that Stats shows: "October 2026, 1–31 October". $title is the title of the
# period, and $sub the line under it.
stats-period-spoken = { $title }、{ $sub }
# A time read in words, with hours and minutes: "69 hours 23 minutes".
stats-hours-minutes-spoken = { $hours ->
   *[other] { $hours }時間
}{ $minutes ->
   *[other] { $minutes }分
}
# A rating in words. $full is the number of whole stars, and $half is yes or no.
stats-rating-spoken = { $half ->
    [yes] { $full ->
        [0] 星半分
       *[other] 星{ $full }つ半
    }
   *[no] { $full ->
       *[other] 星{ $full }つ
    }
}
# A book of Books finished: "Dune, finished 1 March 2024, 5 stars". $rating is a text of
# stats-rating-spoken.
stats-finished-spoken = { $title }、{ $date }に読了
stats-finished-rated-spoken = { $title }、{ $date }に読了、{ $rating }
# A book of Books finished with its page count: "Walden, finished 30 November 2025, 352
# pages, 5 stars". $pages is a number, and $shown is $pages with a thousands separator.
stats-finished-paged-spoken = { $title }、{ $date }に読了、{ $pages ->
   *[other] { $shown }ページ
}
stats-finished-paged-rated-spoken = { $title }、{ $date }に読了、{ $pages ->
   *[other] { $shown }ページ
}、{ $rating }
# The books finished for a screen reader: the name of the group of their tiles, and the
# description of the first tile, with the keys of the group.
stats-finished-group-spoken = 読了した本、新しい順
stats-finished-keys-spoken = 矢印キーで本から本へ移動します。
# The keys of a tile of the books finished, after stats-finished-keys-spoken.
stats-finished-open-spoken = Returnキーで本のページを開き、メニューキーで操作を開きます。
# The description of the first tile of several: $arrows is stats-finished-keys-spoken, and
# $open is stats-finished-open-spoken.
stats-finished-tile-keys-spoken = { $arrows }{ $open }
# A row of a top list: "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished".
# $time is a time in words, and $books counts the books finished in the period.
stats-top-spoken = { $place }位、{ $name }：{ $time }の読書、{ $books ->
   *[other] { $books }冊を読了
}
# What Stats counted in the period: "21 hours read, 1 book finished, 880 pages of finished
# books". The pages are those of the figure Pages of finished books. $time is a time in
# words, $books and $pages are numbers, and $shown is $pages with a thousands separator.
stats-summary-spoken = { $time }の読書、{ $books ->
   *[other] { $books }冊を読了
}、{ $pages ->
   *[other] 読了した本の{ $shown }ページ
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
stats-card-caption-spoken = { $title }、{ $line }
# The description of year in review for a screen reader: the keys of the story.
stats-story-keys-space-pauses-spoken = ストーリーは自動で再生され、各カードが数秒ずつ表示されます。左右の矢印キーでカードを移動します。SpaceキーまたはPキーで一時停止と再生を切り替え、Mキーで音楽を消音します。Escapeキーで閉じます。
# The description of the first row of a top list for a screen reader: the keys of the list.
stats-top-keys-spoken = 上下の矢印キーでリスト内を移動します。

### The cards of year in review.

stats-review-kicker = { $year }年の読書
# The line of the card of the time, under "214 hours of reading". The time is the time that
# an average reader takes for the books finished in the year, not the time read. $books is
# the number of books finished, and $shown the number with a thousands separator. $count is
# the number of pages, and $pages the number with a thousands separator.
stats-totals-average-pages = { $books ->
   *[other] 平均的な読者が{ $shown }冊の本（{ $count ->
       *[other] { $pages }ページ
    }）を読むのにかかる時間です。
}
stats-totals-average = { $books ->
   *[other] 平均的な読者が{ $shown }冊の本を読むのにかかる時間です。
}
# The pages of the year: $count is the number, and $pages the number with a thousands
# separator.
stats-totals-pages = 合計{ $count ->
   *[other] { $pages }ページ
}です。
# The line under the name of the top author. "their books" are the books of that author
# finished in the year: "22 hours for an average reader, with 4 of their books". $time is
# the time that an average reader takes for them: a text of stats-hours, or of stats-minutes
# under an hour.
stats-author-average = 平均的な読者で{ $time }（この著者の本{ $books }冊）
stats-author-finished = この著者の本を{ $books }冊読了しました
# The line under the top genre: its share of the time that an average reader takes for the
# books finished in the year. $books is a text of stats-books.
stats-genre-average = 平均的な読者で換算した時間の{ $share }%（{ $books }）
# The line under a top genre without a finished book: stats-genre-average without its count.
stats-genre-average-time = 平均的な読者で換算した時間の{ $share }%
stats-genre-finished = 読了した本の{ $share }%
stats-longest-book-pages = ページの「{ $title }」
stats-fastest-on = { $date }
stats-fastest-from-to = { $from }～{ $to }
stats-fastest-headline = { $days ->
   *[other] 日
}で「{ $title }」を読了
stats-fastest-pages = { $pages }ページ、{ $when }
stats-fastest-read = { $when }に読了
# The other books with the highest rating: "★★★★★ · and 2 more books with 5 stars".
stats-rated-others = { $stars } · { $rating }の本はほかに{ $count }{ $count ->
   *[other] 冊
}
# The rating after "with" in stats-rated-others: "4¼ stars", "4½ stars", "4¾ stars",
# "5 stars".
stats-stars-half = 星{ $full }つ半
stats-stars-quarter = 星{ $full }¼
stats-stars-three-quarters = 星{ $full }¾
stats-stars = { $count ->
   *[other] 星{ $count }つ
}
stats-streak-line = { $from }～{ $to }、毎日5分以上
stats-busiest-month = { $month }が最も多く読んだ月でした
# The line under the busiest month: $time is the time read in the reader in that month
# ("31 hours"), not an estimate.
stats-busiest-line-reader = { -brand-name }のリーダーで{ $time }。最も多く読んだ時間帯は{ $hour }でした。
stats-read-most-at = 最も多く読んだ時間帯は{ $hour }
stats-first-word-in = 最初に保存した単語は「{ $title }」の「{ $word }」でした
stats-first-word = 最初に保存した単語は「{ $word }」でした
# The labels of the figures of the summary card, under their values. "214 h for an average
# reader" is the time that an average reader takes for the books finished in the year.
stats-summary-average = 平均的な読者で換算
stats-summary-pages = ページ
# The name of the file of the image of the summary card.
stats-image-name = { -brand-name } { $year }年の読書.png
# The captions of the books on the cards: "First · finished 3 January".
stats-card-finished-label = { $label } · { $date }に読了
stats-card-finished = { $date }に読了
# The error if the image of the summary card does not save.
# $reason is the message of the fault, or shared-choose-another-folder.
stats-story-not-saved = 画像は保存されませんでした。{ $reason }
# The error if the image of the summary card does not go on the clipboard.
stats-story-not-copied = 画像はコピーされませんでした。もう一度お試しください。
# What a screen reader hears after "See your year" of the card of the library: what the story
# holds, where the other years are, and the key that goes there. $year is the year of the
# story: "2026". $back is Shift+Tab on Linux. The sidebar comes last in the Tab order, and
# readers took the status tabs of the library for the sidebar.
stats-story-see-your-year-spoken = { $year }年の読書のストーリーです。サイドバーの「統計」には、各年と読了した本が表示されます。検索から{ $back }でサイドバーをさかのぼると、「統計」に移動します。
# The framing cards of year in review: words without figures, the same for each reader
# (docs/reading/stats.md, "The cards"). Each card shows its lines one after another.
stats-framing-opening = この1年の読書を振り返りましょう。
stats-framing-opening-line = めくったページのすべてが、ここのどこかにあります。
stats-framing-places = 存在しない場所を訪れ、
stats-framing-places-people = 実在しなかった人々に出会いましたね。
stats-framing-rain = 窓を打つ雨。
stats-framing-rain-cup = 冷めていくカップ。
stats-framing-rain-page = あと1ページだけ。
stats-framing-moments = 読んだページのどこかで、思わず声を上げて笑いましたね。
stats-framing-moments-cried = どこかで、少し泣きましたね。それでいいんです。
stats-framing-conversation = 本は、会うことがないかもしれない誰かとの対話です。
stats-framing-conversation-line = 今年は、たくさんの人の声に耳を傾けましたね。
# The line of the card "Conversation" in a year with books of one author.
stats-framing-conversation-one = 今年は、ひとつの声にじっと耳を傾けましたね。
stats-framing-closing = 次のお気に入りの本が、もうどこかで待っています。
stats-framing-closing-line = さあ、次の章へ。
# The card of the shelf: the breather, then the covers of the year from December back to
# January, then its last words. $month is the month of the first book: "January".
stats-shelf-breath = ひと息ついて。
stats-shelf-breath-line = あの頃を思い出して。
stats-shelf-end = あれは{ $month }のことでした。
stats-shelf-end-line = ずいぶん遠くまで来ましたね。
# The name of a month on the shelf, with the books of the month that the shelf does not
# show: "May · and 3 more".
stats-shelf-month-more = { $month } · ほか{ $count }冊
# The card "Words that stayed with you": one highlight, and its book. $title is the title of
# the book, $author its author.
stats-words-stayed-kicker = 心に残った言葉
stats-words-stayed-book = — { $author }「{ $title }」
stats-words-stayed-title = —「{ $title }」
# The card "Authors": the number of the authors of the books read in the year.
stats-authors-kicker = 今年出会った声
stats-authors-headline = 人の著者
stats-authors-one-headline = 人の著者
# The line of a year with books of only one author.
stats-authors-only = { $name }、ただひとり。一途ですね。
stats-authors-two = { $a }と{ $b }
stats-authors-three = { $a }、{ $b }、{ $c }
# The three authors with the most time read, and the others: "Kazuo Ishiguro, Susanna
# Clarke, Ted Chiang, and 20 more".
stats-authors-more = { $names }、ほか{ $count }人
# The pill of the music of the story: the song that plays, and its words for a screen
# reader. The title and the artist are names: keep them.
stats-story-song-title = Bluebonnet
stats-story-song-artist = Kistol
stats-story-song-spoken = 音楽：Kistolの「Bluebonnet」
# The words of the card of the shelf for a screen reader: the months of the shelf.
stats-shelf-spoken = この1年の本を月ごとに：{ $months }。
