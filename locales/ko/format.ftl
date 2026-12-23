## The words and the numbers that many screens show: crates/ryn-view/src/format.rs.

# The count of pages of a book: "312 pages". An estimated count starts with "~".
format-pages = { $count ->
   *[other] { $count }페이지
}
format-pages-estimated = { $count ->
   *[other] 약 { $count }페이지
}
# An estimated count of pages alone, as the value of the row Pages of the details of a
# book: "~880". $pages is the count with its group separator. The estimate of the line
# under the title is format-pages-estimated ("~880 pages").
format-page-count-estimated = 약 { $pages }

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
format-time-read = { $duration } 읽음
# The time left in a book.
format-time-left-hours = 약 { $hours }시간 남음
format-time-left-minutes = 약 { $minutes }분 남음
format-duration-hours = { $hours }시간 { $minutes }분
format-duration-minutes = { $minutes }분

# The action that opens a book.
format-read = 읽기
format-continue-reading = 계속 읽기

# A device without a model name.
format-device = 기기

# A date in a list.
format-today = 오늘
format-yesterday = 어제
# The short names of the months in a date: "9 Oct", "2 Dec 2025".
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

# A book without a reading status.
format-no-status = 상태 없음

# The count of books of a library, in the switcher of the libraries. "shown" is the count
# with a group separator: "1,204 books".
format-books = { $count ->
   *[other] 책 { $shown }권
}
# A library whose books were all removed.
format-no-books = 책 없음
# A new library.
format-no-books-yet = 아직 책 없음

# How long ago a thing happened.
format-just-now = 방금
format-minutes-ago = { $minutes }분 전
format-hours-ago = { $hours }시간 전
format-days-ago = { $days ->
   *[other] { $days }일 전
}

# The count of the computers that connect to this library.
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

# A rating, for a screen reader. "stars" is a number with at most one decimal: "3.5".
format-no-rating = 평점 없음
format-rating-stars = 별 5개 중 { $stars }개

# The name of a book for a screen reader: "Middlemarch, by George Eliot, Reading, 34 %".
# The parts come one after the other: format-book-spoken-by gives the authors, then
# format-book-spoken-status the status, then format-book-spoken-percent the share read.
format-book-spoken-by = { $title }, { $authors } 지음
# Two authors of a book, or more: "A and B", "A and B and C".
format-book-spoken-authors-and = { $authors } 및 { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent }%
