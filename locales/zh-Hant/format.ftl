## The words and the numbers that many screens show: crates/ryn-view/src/format.rs.

# The count of pages of a book: "312 pages". An estimated count starts with "~".
format-pages = { $count ->
   *[other] { $count } 頁
}
format-pages-estimated = { $count ->
   *[other] 約 { $count } 頁
}
# An estimated count of pages alone, as the value of the row Pages of the details of a
# book: "~880". $pages is the count with its group separator. The estimate of the line
# under the title is format-pages-estimated ("~880 pages").
format-page-count-estimated = 約 { $pages }

# The name of a language in that language, in the Filter panel. A translation keeps
# these names.
format-language-own-eng = English
format-language-own-tam = தமிழ்
format-language-own-fra = Français
format-language-own-deu = Deutsch
format-language-own-spa = Español
format-language-own-ita = Italiano
format-language-own-por = Português
format-language-own-nld = Nederlands
format-language-own-rus = Русский
format-language-own-jpn = 日本語
format-language-own-zho = 中文
format-language-own-hin = हिन्दी
format-language-own-mal = മലയാളം
format-language-own-tel = తెలుగు
format-language-own-kan = ಕನ್ನಡ
format-language-own-ben = বাংলা
format-language-own-ara = العربية
format-language-own-kor = 한국어
format-language-own-swe = Svenska
format-language-own-pol = Polski
format-language-own-ces = Čeština
format-language-own-fin = Suomi
format-language-own-lat = Latina
format-language-own-ell = Ελληνικά
format-language-own-grc = Αρχαία Ελληνικά

# The time that a person read a book: "2 h 5 min read". The duration is a text of
# format-duration-*.
format-time-read = 已閱讀 { $duration }
# The time left in a book.
format-time-left-hours = 大約還剩 { $hours } 小時
format-time-left-minutes = 大約還剩 { $minutes } 分鐘
format-duration-hours = { $hours } 小時 { $minutes } 分鐘
format-duration-minutes = { $minutes } 分鐘

# The action that opens a book.
format-read = 閱讀
format-continue-reading = 繼續閱讀

# A device without a model name.
format-device = 裝置

# A date in a list.
format-today = 今天
format-yesterday = 昨天
# The short names of the months in a date: "9 Oct", "2 Dec 2025".
format-month-short-1 = 1月
format-month-short-2 = 2月
format-month-short-3 = 3月
format-month-short-4 = 4月
format-month-short-5 = 5月
format-month-short-6 = 6月
format-month-short-7 = 7月
format-month-short-8 = 8月
format-month-short-9 = 9月
format-month-short-10 = 10月
format-month-short-11 = 11月
format-month-short-12 = 12月

# A book without a reading status.
format-no-status = 無狀態

# The count of books of a library, in the switcher of the libraries. "shown" is the count
# with a group separator: "1,204 books".
format-books = { $count ->
   *[other] { $shown } 本書
}
# A library whose books were all removed.
format-no-books = 沒有書籍
# A new library.
format-no-books-yet = 還沒有書籍

# How long ago a thing happened.
format-just-now = 剛剛
format-minutes-ago = { $minutes } 分鐘前
format-hours-ago = { $hours } 小時前
format-days-ago = { $days ->
   *[other] { $days } 天前
}

# The count of the computers that connect to this library.
format-macs-connected = { $count ->
    [0] { $system ->
        [mac] 沒有已連線的 Mac
       *[other] 沒有已連線的電腦
    }
   *[other] { $system ->
        [mac] 已連線 { $count } 台 Mac
       *[other] 已連線 { $count } 台電腦
    }
}

# A rating, for a screen reader. "stars" is a number with at most one decimal: "3.5".
format-no-rating = 無評分
format-rating-stars = { $stars } 顆星，滿分 5 顆星

# The name of a book for a screen reader: "Middlemarch, by George Eliot, Reading, 34 %".
# The parts come one after the other: format-book-spoken-by gives the authors, then
# format-book-spoken-status the status, then format-book-spoken-percent the share read.
format-book-spoken-by = { $title }，{ $authors } 著
# Two authors of a book, or more: "A and B", "A and B and C".
format-book-spoken-authors-and = { $authors } 和 { $author }
format-book-spoken-status = { $book }，{ $status }
format-book-spoken-percent = { $book }，{ $percent }%
