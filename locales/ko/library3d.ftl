library3d-family-fiction = 픽션
library3d-family-speculative = SF·판타지·호러
library3d-family-young-readers = 어린이·청소년
library3d-family-poetry-drama-comics = 시·희곡·만화
library3d-family-nonfiction = 논픽션
library3d-family-other = 기타
library3d-genre-literary-fiction = 순문학
library3d-genre-historical-fiction = 역사 소설
library3d-genre-mystery-thriller = 미스터리·스릴러
library3d-genre-romance = 로맨스
library3d-genre-myth-legend = 신화·전설
library3d-genre-science-fiction = SF
library3d-genre-fantasy = 판타지
library3d-genre-horror = 호러
library3d-genre-young-adult = 청소년
library3d-genre-childrens = 어린이
library3d-genre-poetry = 시
library3d-genre-drama = 희곡
library3d-genre-comics = 만화·그래픽 노블
library3d-genre-manga = 망가
library3d-genre-biography-memoir = 전기·회고록
library3d-genre-history = 역사
library3d-genre-science-technology = 과학·기술
library3d-genre-mind-health = 심리·건강
library3d-genre-philosophy-religion = 철학·종교
library3d-genre-society-politics = 사회·정치
library3d-genre-business-money = 경제·경영
library3d-genre-arts-culture = 예술·문화
library3d-genre-travel-places = 여행·지리
library3d-genre-home-food-hobbies = 가정·요리·취미
library3d-genre-reference-learning = 참고서·학습
library3d-genre-other = 기타
library3d-genre-path = { $family } › { $genre }

library3d-short-mystery-thriller = 미스터리
library3d-short-myth-legend = 신화
library3d-short-comics = 만화
library3d-short-biography-memoir = 전기
library3d-short-science-technology = 과학
library3d-short-philosophy-religion = 철학
library3d-short-society-politics = 사회
library3d-short-business-money = 경제
library3d-short-arts-culture = 예술
library3d-short-travel-places = 여행
library3d-short-home-food-hobbies = 가정·취미
library3d-short-reference-learning = 참고서
library3d-sign-reading-room = 열람실
library3d-directory = 안내도
library3d-floor = { $floor ->
    [0] 1층
    [1] 2층
    [2] 3층
    [3] 4층
    [4] 5층
    [5] 6층
    [6] 7층
    [7] 8층
    [8] 9층
    [9] 10층
    [10] 11층
   *[other] { $floor }번째 위층
}
library3d-directory-books = { $count ->
   *[other] 책 { $shown }권
}
library3d-directory-books-floors = { $books } · { $floors ->
   *[other] { $floors }개 층
}
library3d-room = { $number }번 방
library3d-rooms = { $span }번 방
library3d-floor-reading-room = { $span }번 열람실
library3d-floor-reading-rooms = { $span }번 열람실
library3d-floor-rooms-reading-room = { $rooms } · { $span }번 열람실
library3d-floor-rooms-reading-rooms = { $rooms } · { $span }번 열람실
library3d-directory-reading-room = 열람실
library3d-directory-reading-rooms = 열람실

library3d-tier-nook = 독서 코너
library3d-tier-home = 가정 서재
library3d-tier-gallery = 갤러리 서재
library3d-tier-hall = 그랜드 홀
library3d-tier-grew = 서재가 { $from ->
    [nook] 독서 코너
    [home] 가정 서재
    [gallery] 갤러리 서재
   *[hall] 그랜드 홀
}보다 커졌습니다. { $to ->
    [nook] 독서 코너
    [home] 가정 서재
    [gallery] 갤러리 서재
   *[hall] 그랜드 홀
}에 오신 것을 환영합니다.
library3d-tier-shrank = 이제 서재가 더 작은 공간에 들어갑니다. { $to ->
    [nook] 독서 코너
    [home] 가정 서재
    [gallery] 갤러리 서재
   *[hall] 그랜드 홀
}에 오신 것을 환영합니다.

library3d-enter = 3D 서재에 들어가기
library3d-enter-tip = 3D 서재에 들어가기: 책장 사이 거닐기 · { $shortcut }
library3d-empty-tip = 책을 추가하여 서재를 채우십시오
library3d-enter-description = 3D 서재를 엽니다. 선반에 꽂힌 책 사이를 걸어 다닐 수 있습니다.
library3d-books = { $count ->
   *[other] 책 { $shown }권
}
library3d-opening = 서재 여는 중…
library3d-failed-title = 3D 서재를 열 수 없습니다
library3d-failed-renderer = 이 컴퓨터의 그래픽으로는 그릴 수 없었습니다. 책은 모두 서재에 있습니다.
library3d-failed-load = 이 서재의 책을 불러올 수 없었습니다. 책은 모두 서재에 있습니다.
library3d-screen = 3D 서재
library3d-back = 서재로 돌아가기
library3d-back-label = 서재
library3d-entered = 3D 서재, { $tier }, { $books }. 화살표 키로 책과 책 사이, 선반과 선반 사이를 이동합니다. L 키를 누르면 현재 위치를 알려 줍니다. Escape 키를 누르면 서재로 돌아갑니다.
library3d-entered-card = 3D 서재, { $tier }, { $books }. 서재 위에 카드가 표시됩니다. Return 키 또는 Escape 키를 누르면 카드가 닫힙니다. 그런 다음 화살표 키로 책과 책 사이, 선반과 선반 사이를 이동하고, Escape 키를 누르면 서재로 돌아갑니다.
library3d-entered-question = 3D 서재, { $tier }, { $books }. 서재 위에 질문이 표시됩니다. { $question } Tab 키를 누르면 답변으로 이동합니다. Escape 키를 누르면 { $answer } 답변이 선택됩니다.
library3d-card-closed = 카드가 닫혔습니다. Escape 키를 누르면 서재로 돌아갑니다.
library3d-card-closed-next = 카드가 닫혔습니다. 다른 카드가 표시됩니다. Escape 키를 누르면 그 카드가 닫힙니다.
library3d-card-closed-book = 카드가 닫혔습니다. Escape 키를 누르면 책을 다시 꽂습니다.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

library3d-search = 검색
library3d-show-controls = 조작법 보기
library3d-got-it = 확인
library3d-controls-title = 서재 둘러보기
library3d-controls-walk = 걷기
library3d-controls-look = 마우스를 움직여 둘러보기
library3d-controls-take = 책을 클릭하여 꺼내기
library3d-controls-search = 검색
library3d-controls-note = 화살표 키로 책과 책 사이, 선반과 선반 사이를 이동하고, Page Up 및 Page Down 키로 방과 방 사이를 이동합니다. L 키를 누르면 현재 위치를 알려 줍니다. Shift 키를 누르면 더 빨리 걷고, Space 키를 누르면 점프하고, C 키를 누르면 몸을 낮추고, V 키를 누르면 발끝으로 서고, Esc 키를 누르면 포인터 잠금이 해제됩니다.
library3d-controls-again-before = 이 안내를 다시 보려면
library3d-controls-again-after = 키를 누르십시오
library3d-settings-moving = W A S D 키로 걷고, Shift 키를 누르면 더 빨리 걷고, Space 키를 누르면 점프합니다. 화살표 키로 책과 책 사이, 선반과 선반 사이를 이동하고, Page Up 및 Page Down 키로 방과 방 사이를 이동합니다. C 키를 누르면 몸을 낮춰 아래 선반을 보고, V 키를 누르면 발끝으로 서서 위 선반을 봅니다. 이 자세는 걷기 시작할 때까지 유지됩니다.

library3d-search-placeholder = 제목, 저자 또는 시리즈 찾기
library3d-search-hint = { $system ->
    [mac] 제목, 저자 및 시리즈 · ↑ ↓ 이동 · Return 책으로 이동 · Esc 닫기
   *[other] 제목, 저자 및 시리즈 · ↑ ↓ 이동 · Enter 책으로 이동 · Esc 닫기
}
library3d-put-back-hint = Esc 또는 이동 키
library3d-details = 세부 정보
library3d-put-back = 다시 꽂기
library3d-panel-name = { $title }, { $authors } 지음
library3d-row-series = 시리즈
library3d-row-year = 연도
library3d-row-pages = 페이지
library3d-row-status = 상태

library3d-walk-book = 책
library3d-walk-shelf = 선반
library3d-walk-take-out = 꺼내기
library3d-walk-where = 현재 위치
library3d-walk-library = 서재
library3d-place-run = { $number }번 열
library3d-place-room = { $number }번 방
library3d-place-upper-bay = 위쪽 서가 { $letter }
library3d-place-bay = 서가 { $letter }
library3d-place-shelf = { $number }번 선반
library3d-place-book = { $of }권 중 { $number }번째 책
library3d-by = , { $authors } 지음
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, { $authors } 지음
library3d-edge-top = 맨 위 선반입니다.
library3d-edge-bottom = 맨 아래 선반입니다.
library3d-edge-shelf-end = 선반의 끝입니다.
library3d-edge-run-end = 열의 끝입니다.
library3d-edge-room-end = 방의 끝입니다.
library3d-edge-first-run = 첫 번째 열입니다.
library3d-edge-first-room = 첫 번째 방입니다.
library3d-edge-last-run = 마지막 열입니다.
library3d-edge-last-room = 마지막 방입니다.
library3d-edge-one-room = 이 서재에는 방이 하나뿐입니다.
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: 열람실

library3d-tier-automatic = 자동 · { $tier }
library3d-tier-line = { $books } · 자동 선택 시 { $tier ->
    [nook] 독서 코너
    [home] 가정 서재
    [gallery] 갤러리 서재
   *[hall] 그랜드 홀
}
library3d-materials-ask = 서재의 목재, 석고 및 가구 재질을 다운로드하겠습니까? 다운로드하기 전에는 단순한 표면으로 표시됩니다.
library3d-materials-downloading = 재질 다운로드 중 · { $bytes }
library3d-materials-downloading-left = 재질 다운로드 중 · { $bytes } · { $left }
library3d-materials-not-now = 지금 안 함
library3d-materials-download = 다운로드
library3d-materials-retry = 다시 시도
library3d-materials-stop = 중단
