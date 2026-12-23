format-pages = { $count ->
   *[other] { $count }ページ
}
format-pages-estimated = { $count ->
   *[other] 約{ $count }ページ
}
format-page-count-estimated = 約{ $pages }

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

format-time-read = 読書時間{ $duration }
format-time-left-hours = 残り約{ $hours }時間
format-time-left-minutes = 残り約{ $minutes }分
format-duration-hours = { $hours }時間{ $minutes }分
format-duration-minutes = { $minutes }分

format-read = 読む
format-continue-reading = 続きを読む

format-device = デバイス

format-today = 今日
format-yesterday = 昨日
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

format-no-status = ステータスなし

format-books = { $count ->
   *[other] { $shown }冊
}
format-no-books = 本がありません
format-no-books-yet = まだ本がありません

format-just-now = たった今
format-minutes-ago = { $minutes }分前
format-hours-ago = { $hours }時間前
format-days-ago = { $days ->
   *[other] { $days }日前
}

format-macs-connected = { $count ->
    [0] { $system ->
        [mac] 接続済みのMacはありません
       *[other] 接続済みのコンピューターはありません
    }
   *[other] { $system ->
        [mac] { $count }台のMacが接続済み
       *[other] { $count }台のコンピューターが接続済み
    }
}

format-no-rating = 評価なし
format-rating-stars = 星5つ中{ $stars }

format-book-spoken-by = { $title }、{ $authors }著
format-book-spoken-authors-and = { $authors }と{ $author }
format-book-spoken-status = { $book }、{ $status }
format-book-spoken-percent = { $book }、{ $percent }%
