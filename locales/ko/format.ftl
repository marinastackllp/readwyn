format-pages = { $count ->
   *[other] { $count }페이지
}
format-pages-estimated = { $count ->
   *[other] 약 { $count }페이지
}
format-page-count-estimated = 약 { $pages }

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

format-time-read = { $duration } 읽음
format-time-left-hours = 약 { $hours }시간 남음
format-time-left-minutes = 약 { $minutes }분 남음
format-duration-hours = { $hours }시간 { $minutes }분
format-duration-minutes = { $minutes }분

format-read = 읽기
format-continue-reading = 계속 읽기

format-device = 기기

format-today = 오늘
format-yesterday = 어제
format-month-short-1 = 1월
format-month-short-2 = 2월
format-month-short-3 = 3월
format-month-short-4 = 4월
format-month-short-5 = 5월
format-month-short-6 = 6월
format-month-short-7 = 7월
format-month-short-8 = 8월
format-month-short-9 = 9월
format-month-short-10 = 10월
format-month-short-11 = 11월
format-month-short-12 = 12월

format-no-status = 상태 없음

format-books = { $count ->
   *[other] 책 { $shown }권
}
format-no-books = 책 없음
format-no-books-yet = 아직 책 없음

format-just-now = 방금
format-minutes-ago = { $minutes }분 전
format-hours-ago = { $hours }시간 전
format-days-ago = { $days ->
   *[other] { $days }일 전
}

format-macs-connected = { $count ->
    [0] { $system ->
        [mac] 연결된 Mac 없음
       *[other] 연결된 컴퓨터 없음
    }
   *[other] { $system ->
        [mac] Mac { $count }대 연결됨
       *[other] 컴퓨터 { $count }대 연결됨
    }
}

format-no-rating = 평점 없음
format-rating-stars = 별 5개 중 { $stars }개

format-book-spoken-by = { $title }, { $authors } 지음
format-book-spoken-authors-and = { $authors } 및 { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent }%
