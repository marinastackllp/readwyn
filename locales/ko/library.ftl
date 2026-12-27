library-title = 서재
library-add-books = 책 추가
library-add-books-more = 책을 추가하는 다른 방법
library-add-choose-files = 파일 선택…
library-add-import-calibre = calibre에서 가져오기…
library-add-import-goodreads = Goodreads에서 가져오기…
library-browse-source = { $source } 둘러보기
library-menu-open = 열기
library-loading = 불러오는 중…
library-enter-3d = 3D 서재에 들어가기
library-try-again = 다시 시도
library-empty = 일치하는 책이 없습니다.
library-empty-on-device = 이 목록의 책 중 기기에 있는 책이 없습니다.

library-filter = 필터
library-filter-spoken = { $count ->
    [0] 필터
   *[other] 필터, { $count }개 적용됨
}
library-filter-description = 책장과 스마트 책장, 장르, 태그, 저자, 시리즈, 언어 및 형식
library-sort-button = 정렬: { $key }
library-sort-by = 정렬 기준
library-sort-newest = 최신순
library-sort-oldest = 오래된순
library-sort-most-read = 읽은 비율 높은 순
library-sort-least-read = 읽은 비율 낮은 순
library-sort-highest = 높은 순
library-sort-lowest = 낮은 순
library-sort-z-a = 가나다 역순
library-sort-a-z = 가나다순
library-sorted-default = 추가한 날짜 최신순으로 정렬됨
library-group-series = 시리즈 묶기
library-group-series-line = 시리즈마다 타일 하나
library-layout-grid = 격자
library-layout-list = 목록
library-status-tabs = 독서 상태
library-tab-all = 전체
library-tab-reading = 읽는 중
library-tab-next-up = 다음에 읽을 책
library-tab-to-read = 읽고 싶은 책
library-tab-read = 읽음
library-tab-did-not-finish = 중단함
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, 필터에 일치하는 { $books }
library-offline-all = 전체
library-offline-only = 오프라인으로 사용 가능
library-column-title = 제목
library-column-author = 저자
library-column-status = 상태
library-column-progress = 진행률
library-column-rating = 평점
library-column-last-read = 최근 읽음
library-column-added = 추가일
library-column-sorted = 정렬됨, { $order }
library-layout-tabs = 보기
library-sort-description = 책의 순서와 시리즈의 책을 한 묶음으로 표시할지를 선택합니다

library-book-no-status = 독서 상태 없음
library-book-language = { $language } 책
library-book-comic = 만화
library-book-series = { $series } 시리즈 { $number }번
library-book-facts-and = { $facts }, { $fact }
library-book-spoken-status = { $book }, 상태 { $status }
library-book-selected = 선택됨
library-book-place = 위치: { $count }개 중 { $index }번째
library-book-series-group = { $size ->
   *[other] { $size }권
} 중 { $books }권 있음
library-book-series-group-books = { $books }
library-book-series-group-read = { $group }, { $read }권 읽음
library-book-kept = 오프라인으로 사용 가능
library-book-only-on = { $device }에만 있음
library-book-audiobook-making = 오디오북 생성 중
library-book-audiobook-ready = 오디오북 준비됨
library-book-opens-page = Return 키를 누르면 책 페이지가 열립니다
library-series-opens-page = Return 키를 누르면 시리즈 페이지가 열립니다
library-series-item = { $series } 시리즈
library-book-last-read = 최근 읽음 { $date }
library-book-not-read = 아직 읽지 않음
library-book-no-last-read = 최근 읽음 날짜 없음
library-book-added = 추가일 { $date }
library-filter-option-spoken = { $name }, { $books }
library-filter-language-spoken = { $name }, { $own }

library-clear-search = 검색 지우기
library-search-books = 책
library-search-authors = 저자
library-search-series = 시리즈
library-search-hint = { $system ->
    [mac] ↑ ↓ 이동 · Return 열기 · Esc 닫기
   *[other] ↑ ↓ 이동 · Enter 열기 · Esc 닫기
}
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library-search-line = { $count ->
    [0] 제목, 저자 및 시리즈에서 “{ $query }”에 일치하는 책이 없습니다
   *[other] 제목, 저자 및 시리즈에서 “{ $query }”에 일치하는 책 { $shown }권
}
library-search-name-line = { $books } · 해당 책만 보기
library-search-spoken = { $words }, 결과 { $count }개 중 { $place }번째
library-search-spoken-keys-book = { $result }. 아래쪽 및 위쪽 화살표 키로 결과 사이를 이동하고, Return 키를 누르면 책 페이지가 열립니다
library-search-spoken-keys-name = { $result }. 아래쪽 및 위쪽 화살표 키로 결과 사이를 이동하고, Return 키를 누르면 해당 책만 표시됩니다
library-search-spoken-book = { $title }, 책
library-search-spoken-book-sub = { $title }, { $sub }, 책
library-search-spoken-name = { $name }, { $kind ->
    [author] 저자
   *[series] 시리즈
}, { $books }

library-filter-title = 필터
library-filters-on = { $count }개 적용됨
library-clear-all = 모두 지우기
library-new-smart-shelf = 새 스마트 책장
library-filter-shelf = 책장
library-filter-genre = 장르
library-filter-tag = 태그
library-filter-author = 저자
library-filter-series = 시리즈
library-filter-language = 언어
library-filter-format = 형식
library-filter-no-tag = 이 이름의 태그가 없습니다.
library-filter-no-author = 이 이름의 저자가 없습니다.
library-filter-find-author-cut = { $find }. 저자 { $total }명 중 { $shown }명이 표시됩니다. 나머지를 찾으려면 입력하십시오.
library-filter-find-tag-cut = { $find }. 태그 { $total }개 중 { $shown }개가 표시됩니다. 나머지를 찾으려면 입력하십시오.
library-filter-chip-place = { $count }개 중 { $index }번째
library-filter-chip-first = { $count }개 중 1번째, 왼쪽 및 오른쪽 화살표 키로 다른 항목으로 이동
library-filter-check-first = { $count }개 중 1번째, 위쪽 및 아래쪽 화살표 키로 다른 항목으로 이동
library-filter-checked-first = 체크된 { $kind ->
    [shelf] 책장이
    [tag] 태그가
   *[author] 저자가
} 먼저 표시됨
library-filter-smart-shelf = 스마트 책장
library-filter-one-chosen = 1개 선택됨
library-filter-none-chosen = 선택 안 됨
library-filter-any-series = 모든 시리즈
library-show-all-shelves = 책장 { $count }개 모두 보기
library-edit-smart-shelf = 스마트 책장 { $name } 편집
library-filter-more-tags = { $count ->
   *[other] 태그 { $total }개 중 { $shown }개 · 입력하여 더 찾기
}
library-filter-more-authors = { $count ->
   *[other] 저자 { $total }명 중 { $shown }명 · 입력하여 더 찾기
}
library-all-genres = 전체 { $count }개
library-only-on-device = { $name }에 있는 책만
library-on-device = { $name }에 있음
library-on-the-device = 기기에 있음
library-send-to = { $maker }에 보내기
library-send-to-device = 기기로 보내기
library-send-short = 보내기
library-chip-shelf = 책장: { $value }
library-chip-author = 저자: { $value }
library-chip-series = 시리즈: { $value }
library-chip-language = 언어: { $value }
library-chip-format = 형식: { $value }
library-chip-genre = 장르: { $value }
library-chip-tag = 태그: { $value }
library-showing = { $books } 중 { $shown }권 표시:
library-showing-spoken = { $line } { $filters }
library-showing-tab = { $tab } 탭
library-filter-chip-description = 이 필터를 제거합니다

library-series-of = { $size }권 중 { $books }권
library-with-read = { $count } · { $read }권 읽음
library-series-page-of = { $size }권 중 { $books }권 있음
library-series-page-here = { $books } 있음
library-series-start = { $title } 읽기 시작
library-series-continue = { $title } 계속 읽기
library-series-read-again = { $title } 다시 읽기
library-series-gap-book = { $number }번 책
library-series-gap-books = { $from }~{ $to }번 책

library-welcome = { -brand-name }에 오신 것을 환영합니다
library-welcome-lead = 책, 하이라이트 및 전자책 리더기를 한곳에서 관리합니다. 이미 가지고 있는 책으로 시작하십시오.
library-welcome-add = 책 추가
library-welcome-add-line = EPUB, MOBI, AZW3, PDF 및 OEB 파일과 CBZ, CB7 및 CBT 만화. 이전 형식의 파일에는 읽기용 EPUB 3 사본이 만들어집니다.
library-welcome-choose = 파일 선택…
library-welcome-import = calibre에서 가져오기
library-welcome-import-line = 표지, 시리즈, 태그, 평점, 리뷰, Goodreads 책장 및 Kobo 데이터를 그대로 가져옵니다. 가져오기는 한 번만 하며, calibre는 그대로 남습니다.
library-welcome-remote = 다른 컴퓨터의 서재 사용
library-welcome-remote-line = { $system ->
    [mac] 책이 다른 컴퓨터에 있다면 이 Mac에서도 읽을 수 있습니다.
   *[other] 책이 다른 컴퓨터에 있다면 이 컴퓨터에서도 읽을 수 있습니다.
}
library-welcome-drop = 또는 이 윈도우의 아무 곳에나 책 파일을 놓으십시오.
library-welcome-spoken = { $name }, { $line }
library-welcome-add-spoken = { $place }. { $line }

library-scan-none = 찾은 책 없음
library-scan = { $books }, { $size } 찾음
library-estimate-short = 이 서재는 1분이 채 걸리지 않습니다.
library-estimate-minutes = { $minutes ->
   *[other] 이 서재는 약 { $minutes }분이 걸립니다.
}
library-estimate-hours = { $hours ->
   *[other] 이 서재는 약 { $hours }시간이 걸립니다.
}
library-estimate-hours-minutes = 이 서재는 약 { $hours ->
   *[other] { $hours }시간
} { $minutes ->
   *[other] { $minutes }분
}이 걸립니다.
library-import = 가져오기
library-import-books = { $books } 가져오기
library-done-of-total = { $total }권 중 { $done }권
library-import-headline = { $count ->
   *[other] 책 { $total }권 중 { $done }권 가져오는 중
}
library-import-now = 현재: { $title }
library-import-now-copying = 현재: { $title }, 복사 중
library-import-now-converting = 현재: { $title }, { $format }을(를) EPUB 3으로 변환 중
library-import-note = 책이 도착하는 대로 아래에 표시됩니다. 가져오는 동안에도 책을 읽고 동기화할 수 있습니다.
library-stop-import = 가져오기 중단
library-left-short = 1분 미만 남음
library-left-about = 약 { $time } 남음
library-time-minutes = { $minutes }분
library-time-hours = { $hours }시간
library-time-hours-minutes = { $hours }시간 { $minutes }분
library-stack-left = { $progress } · { $time } 남음
library-stack-left-short = { $progress } · 1분 미만 남음
library-importing = 가져오는 중 · { $progress }
library-job-failed = { $kind ->
    [import] calibre에서 가져오기가 중단되었습니다.
    [compact] 공간 확보가 중단되었습니다.
    [covers] 표지 검색이 중단되었습니다.
   *[details] 세부 정보 검색이 중단되었습니다.
} { $reason }
library-import-stopped = 가져오기를 중단했습니다. { $books } 중 { $done }권이 { $library }에 있습니다.
library-imported = { $books }을 { $library }(으)로 가져왔습니다.
library-import-problems = { $count ->
   *[other] 책 { $count }권에 문제가 있었습니다.
}
library-import-more-warnings = { $count ->
   *[other] 그 밖에 문제 { $count }개가 더 있습니다.
}
library-compact-stopped = 공간 확보를 중단했습니다. 변경된 내용이 없습니다.
library-compacted = { $library }의 공간을 확보했습니다.
library-covers-stopped = 표지 검색을 중단했습니다.
library-covers-ended = 표지 검색이 끝났습니다.
library-details-stopped = 세부 정보 검색을 중단했습니다.
library-details-ended = 세부 정보 검색이 끝났습니다.

library-unreachable = { $name }에 접속할 수 없습니다.
library-unreachable-text = 오프라인으로 사용 가능한 책은 계속 열 수 있습니다. 진행률과 하이라이트는 다시 접속되는 대로 { $name }에 전송됩니다. { -brand-name }은 30초마다 다시 시도합니다.
library-connection-unread = { -brand-name }이 서재를 열 수 없습니다
library-connection-unread-text = { $system ->
    [mac] { -brand-name }은 그때까지 아무것도 변경하지 않습니다. 이 Mac의 서재를 사용할 수도 있습니다.
   *[other] { -brand-name }은 그때까지 아무것도 변경하지 않습니다. 이 컴퓨터의 서재를 사용할 수도 있습니다.
}
library-connection-unread-here = { $system ->
    [mac] 이 Mac의 서재 사용
   *[other] 이 컴퓨터의 서재 사용
}
library-sync-needs = 동기화에 { $name } 필요
library-sending-to = { $name }(으)로 보내는 중
library-sending = 오프라인 변경 사항 { $count ->
   *[other] { $shown }개
} 중 { $sent }개
library-access-request = { $level } 접근 권한을 요청합니다. 현재 { $current } 수준입니다.
library-pair-request = 서재 열기를 요청합니다. { $level } 권한 수준이 부여되며, 설정에서 변경할 수 있습니다.
library-libraries-on = { $name }의 서재
library-connection-to = { $name } 연결…
library-libraries = { $count ->
    [0] 아직 서재 없음
   *[other] 서재 { $shown }개
}
library-offline-count = 오프라인 { $count }권
