format-pages = { $count ->
   *[other] { $count } 页
}
format-pages-estimated = { $count ->
   *[other] 约 { $count } 页
}
format-page-count-estimated = 约 { $pages }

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

format-time-read = 已阅读 { $duration }
format-time-left-hours = 大约还剩 { $hours } 小时
format-time-left-minutes = 大约还剩 { $minutes } 分钟
format-duration-hours = { $hours } 小时 { $minutes } 分钟
format-duration-minutes = { $minutes } 分钟

format-read = 阅读
format-continue-reading = 继续阅读

format-device = 设备

format-today = 今天
format-yesterday = 昨天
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

format-no-status = 无状态

format-books = { $count ->
   *[other] { $shown } 本书
}
format-no-books = 没有图书
format-no-books-yet = 还没有图书

format-just-now = 刚刚
format-minutes-ago = { $minutes } 分钟前
format-hours-ago = { $hours } 小时前
format-days-ago = { $days ->
   *[other] { $days } 天前
}

format-macs-connected = { $count ->
    [0] { $system ->
        [mac] 没有已连接的 Mac
       *[other] 没有已连接的电脑
    }
   *[other] { $system ->
        [mac] 已连接 { $count } 台 Mac
       *[other] 已连接 { $count } 台电脑
    }
}

format-no-rating = 无评分
format-rating-stars = { $stars } 星，满分 5 星

format-book-spoken-by = { $title }，{ $authors } 著
format-book-spoken-authors-and = { $authors } 和 { $author }
format-book-spoken-status = { $book }，{ $status }
format-book-spoken-percent = { $book }，{ $percent }%
