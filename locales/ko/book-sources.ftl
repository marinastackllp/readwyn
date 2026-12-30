book-sources-back = 서재로 돌아가기
book-sources-about = Readwyn이 만든 판으로 읽는 고전입니다. { $free }
book-sources-free = 책은 모두 무료입니다.
book-sources-count = { $count ->
   *[other] 책 { $shown }권 · { $size }
}
book-sources-count-owned = { $line } · { $library }에 { $owned }권
book-sources-count-genre = { $count ->
   *[other] 책 { $all }권 중 { $shown }권 · { $size }
}
book-sources-genre = 장르: { $genre }
book-sources-genre-all = 전체
book-sources-genre-menu-spoken = 장르
book-sources-download-all = 모두 다운로드…
book-sources-download-genre = { $count ->
   *[other] 책 { $shown }권 다운로드…
}

book-sources-sentence = { $title }.
book-sources-genre-spoken = { $count ->
   *[other] 책 { $all }권 중 { $shown }권
}
book-sources-books-spoken = { $count ->
   *[other] 책 { $shown }권
}
book-sources-loading = 불러오는 중…
book-sources-cancelled = 다운로드 취소됨

book-sources-download = 다운로드
book-sources-read = 읽기
book-sources-try-again = 다시 시도
book-sources-skip = 다운로드 안 함
book-sources-stop = 중단
book-sources-continue = 계속
book-sources-open = 열기
book-sources-select = 선택
book-sources-deselect = 선택 해제
book-sources-not-downloaded = 다운로드하지 못함
book-sources-in-library = { $library }에 있음
book-sources-download-spoken = { $title } 다운로드
book-sources-download-size-spoken = { $title } 다운로드, { $size }
book-sources-read-spoken = { $title } 읽기
book-sources-try-again-spoken = { $title } 다운로드 다시 시도
book-sources-skip-spoken = { $title } 다운로드 안 함
book-sources-stop-spoken = 다운로드 중단
book-sources-continue-spoken = 다운로드 계속
book-sources-menu-spoken = { $title }의 기타 동작
book-sources-owned-state = { $library }에 있음
book-sources-waits-state = 대기 중
book-sources-downloading-state = 다운로드 중
book-sources-failed-state = 다운로드하지 못함

book-sources-selected = { $count ->
   *[other] 책 { $shown }권 선택됨
}
book-sources-selected-owned = { $count ->
    [1] { $selected }, { $library }에 있음
   *[other] { $selected }, 모두 { $library }에 있음
}
book-sources-selected-nothing = { $selected }, 더 다운로드할 책 없음
book-sources-download-size = 다운로드 · { $size }
book-sources-download-some = { $count ->
   *[other] 책 { $shown }권 다운로드 · { $size }
}

book-sources-ask-title = { $count ->
   *[other] 책 { $shown }권을 다운로드하겠습니까?
}
book-sources-ask-size = { $count ->
   *[other] 다운로드 크기는 { $size }입니다. 책은 도착하는 대로 { $library }에 추가됩니다.
}
book-sources-ask-owned = { $count ->
   *[other] 이미 있는 책 { $shown }권은 그대로 유지됩니다.
}
book-sources-ask-download = { $count ->
   *[other] 책 { $shown }권 다운로드
}
book-sources-ask-cancel = 취소

book-sources-empty = 아직 책 없음
book-sources-empty-line = 첫 책이 곧 나옵니다.
book-sources-offline = 연결 없음
book-sources-offline-line = { $date } 기준 목록입니다. 책을 다운로드하려면 인터넷에 연결하십시오.
book-sources-offline-line-no-date = 마지막으로 받은 목록입니다. 책을 다운로드하려면 인터넷에 연결하십시오.
book-sources-old-list = 새 목록을 불러올 수 없습니다
book-sources-old-list-line = { $date } 기준 목록입니다. 나중에 다시 시도하십시오.
book-sources-old-list-line-no-date = 마지막으로 받은 목록입니다. 나중에 다시 시도하십시오.
book-sources-no-list = 책을 불러올 수 없습니다
book-sources-no-list-offline = 인터넷 연결을 확인하십시오.
book-sources-no-list-line = 서버가 목록을 보내지 않았습니다. 나중에 다시 시도하십시오.
book-sources-list-try-again = 다시 시도

book-sources-translators = { $names } 옮김
book-sources-words = { $count ->
   *[other] { $shown }단어
}
book-sources-year-bc = 기원전 { $year }년
book-sources-genres = 장르
book-sources-more = 더 보기
book-sources-less = 접기

book-sources-running = { $count ->
   *[other] 책 { $shown }권 중 { $place }번째 다운로드 중
}
book-sources-running-to = { $count ->
   *[other] 책 { $shown }권 중 { $place }번째를 { $library }(으)로 다운로드 중
}
book-sources-running-one = { $title } 다운로드 중
book-sources-running-now = · 현재: { $title }
book-sources-bytes = { $size } 중 { $done }
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = 약 { $minutes }분 남음
book-sources-left-hours = 약 { $hours }시간 남음
book-sources-left-alone-minutes = 약 { $minutes }분 남음
book-sources-left-alone-hours = 약 { $hours }시간 남음
book-sources-bytes-failed = { $count ->
   *[other] 다운로드하지 못한 책 { $shown }권 · { $line }
}

book-sources-stopped = 다운로드가 중단되었습니다
book-sources-stopped-disk-full = 다운로드가 중단되었습니다: 디스크가 꽉 찼습니다.
book-sources-stopped-disk-error = 다운로드가 중단되었습니다: Readwyn이 디스크에 기록할 수 없습니다.
book-sources-stopped-library = 다운로드가 중단되었습니다: { $computer }에 접속할 수 없습니다.
book-sources-stopped-library-here = 다운로드가 중단되었습니다: { $library }을(를) 열 수 없습니다.
book-sources-stopped-network = 다운로드가 중단되었습니다: 연결이 끊어졌습니다.
book-sources-stopped-library-full = 다운로드가 중단되었습니다: { $computer }에 공간이 거의 없습니다.
book-sources-stopped-access = 다운로드가 중단되었습니다: 책을 추가하려면 { $computer }에 대한 관리자 접근 권한이 필요합니다.
book-sources-stopped-gone = 다운로드가 중단되었습니다: { $library }이(가) 더 이상 존재하지 않습니다.
book-sources-reason-disk-full = 디스크가 꽉 찼습니다.
book-sources-reason-disk-error = Readwyn이 디스크에 기록할 수 없습니다.
book-sources-reason-library = { $computer }에 접속할 수 없습니다.
book-sources-reason-library-here = { $library }을(를) 열 수 없습니다.
book-sources-reason-network = 연결이 끊어졌습니다.
book-sources-reason-library-full = { $computer }에 공간이 거의 없습니다.
book-sources-reason-access = 책을 추가하려면 { $computer }에 대한 관리자 접근 권한이 필요합니다.
book-sources-reason-gone = { $library }이(가) 더 이상 존재하지 않습니다.
book-sources-step-space = 디스크에 공간을 확보하십시오.
book-sources-step-space-there = 그 컴퓨터에 공간을 확보하십시오.
book-sources-arrived = { $count ->
   *[other] 책 { $shown }권 중 { $added }권이 { $library }에 있습니다.
}
book-sources-arrived-somewhere = { $count ->
   *[other] 책 { $shown }권 중 { $added }권을 다운로드했습니다.
}
book-sources-arrived-one = { $title }은(는) 아직 { $library }에 없습니다.
book-sources-wait = { $count ->
   *[other] 책 { $shown }권이 대기 중입니다.
}
book-sources-wait-for = { $count ->
   *[other] { $library }에 추가할 책 { $shown }권이 대기 중입니다.
}
book-sources-lost = { $count ->
   *[other] 책 { $shown }권이 다운로드되지 않았습니다.
}
book-sources-cancel = 다운로드 취소

book-sources-failed = { $count ->
   *[other] 책 { $shown }권 중 { $failed }권을 다운로드하지 못했습니다
}
book-sources-failed-all = { $count ->
   *[other] 책 { $shown }권 중 한 권도 다운로드하지 못했습니다
}
book-sources-failed-one = { $title }을(를) 다운로드하지 못했습니다
book-sources-fault-damaged = { $title }: 받은 파일이 손상되었습니다.
book-sources-fault-missing = { $title }: 서버에 파일이 없습니다.
book-sources-fault-refused = { $title }: { $library }에서 파일을 받아들이지 않았습니다.
book-sources-fault-gone = { $title }: { $library }이(가) 더 이상 존재하지 않습니다.
book-sources-fault-access = { $title }: 책을 추가하려면 { $computer }에 대한 관리자 접근 권한이 필요합니다.
book-sources-fault-alone-damaged = 받은 파일이 손상되었습니다.
book-sources-fault-alone-missing = 서버에 파일이 없습니다.
book-sources-fault-alone-refused = { $library }에서 파일을 받아들이지 않았습니다.
book-sources-fault-alone-gone = { $library }이(가) 더 이상 존재하지 않습니다.
book-sources-fault-alone-access = 책을 추가하려면 { $computer }에 대한 관리자 접근 권한이 필요합니다.
book-sources-others = { $count ->
   *[other] 나머지 책 { $shown }권은 { $library }에 있습니다.
}
book-sources-others-somewhere = { $count ->
   *[other] 나머지 책 { $shown }권은 다운로드했습니다.
}
book-sources-try-again-many-spoken = { $count ->
   *[other] 책 { $shown }권 다운로드 다시 시도
}

book-sources-card = 책 다운로드 중
book-sources-card-one = 책 한 권 다운로드 중
book-sources-card-place = { $count }권 중 { $place }번째
book-sources-card-place-to = { $count }권 중 { $place }번째를 { $library }(으)로
book-sources-card-opens = { $source }을(를) 엽니다.
book-sources-show = 보기
book-sources-show-spoken = { $source }에서 다운로드 보기
book-sources-rail-spoken = 다운로드가 중단되었습니다

book-sources-added = { $count ->
   *[other] { $library }에 책 { $shown }권을 추가했습니다.
}
book-sources-added-failed = { $count ->
   *[other] 책 { $shown }권을 다운로드하지 못했습니다.
}
book-sources-added-none = { $count ->
   *[other] 책 { $shown }권 중 한 권도 다운로드하지 못했습니다.
}
book-sources-added-one-failed = { $title }을(를) 다운로드하지 못했습니다.

book-sources-waits-for = { $count ->
   *[other] 다른 책 { $shown }권을 기다리는 중
}
book-sources-not-loaded = 페이지를 불러오지 못했습니다. { $reason }
book-sources-queue-not-changed = 다운로드를 변경하지 못했습니다. { $reason }
book-sources-queue-not-loaded = { -brand-name }이 다운로드를 확인하지 못했습니다. { $reason }
