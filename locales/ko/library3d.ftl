## The 3D library: crates/ryn-ui/src/library3d/, crates/ryn-view/src/library3d/, the crate
## ryn-library3d, the genres of crates/ryn-api/src/library3d.rs, and the boards
## Library3d*.dc.html and LinuxLibrary3d.dc.html of design/quire/.

### The families and the genres of the shelves (crates/ryn-api/src/library3d.rs).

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
# The family and the genre, as the Details tab shows them: "Speculative › Science fiction".
library3d-genre-path = { $family } › { $genre }

### The signs and the directories of the rooms (crates/ryn-library3d/src/signs.rs and
### layout/hall.rs, the boards Library3dDirectory.dc.html and Library3dWalk.dc.html).

# The short names of the genres on a sign that is too small for the full names.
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
# The sign of a reading room.
library3d-sign-reading-room = 열람실
# The title of the directory at the entrance of the grand hall.
library3d-directory = 안내도
# The names of the floors.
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
# The subtitle of the directory: "60,214 books · two floors". $shown is the count with a
# thousands separator.
library3d-directory-books = { $count ->
   *[other] 책 { $shown }권
}
library3d-directory-books-floors = { $books } · { $floors ->
   *[other] { $floors }개 층
}
# The rooms of a floor: "Room 3", "Rooms 1–4".
library3d-room = { $number }번 방
library3d-rooms = { $span }번 방
# The subtitle of the directory of a floor with its reading rooms.
library3d-floor-reading-room = { $span }번 열람실
library3d-floor-reading-rooms = { $span }번 열람실
library3d-floor-rooms-reading-room = { $rooms } · { $span }번 열람실
library3d-floor-rooms-reading-rooms = { $rooms } · { $span }번 열람실
# The line of the reading rooms in the directory at the entrance.
library3d-directory-reading-room = 열람실
library3d-directory-reading-rooms = 열람실

### The sizes of the 3D library (crates/ryn-library3d/src/tier.rs, the board
### Library3dTier.dc.html).

library3d-tier-nook = 독서 코너
library3d-tier-home = 가정 서재
library3d-tier-gallery = 갤러리 서재
library3d-tier-hall = 그랜드 홀
# The message after the library changes its size. $from and $to are the ids of the sizes:
# nook, home, gallery, or hall.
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

### The window of the 3D library: crates/ryn-view/src/library3d/ and
### crates/ryn-ui/src/library3d/.

# The entry button of the library: its name for a screen reader, and its tooltips.
library3d-enter = 3D 서재에 들어가기
# "shortcut" is the keys of this system: "⇧⌘L" on macOS, "Ctrl+Shift+L" on Linux.
library3d-enter-tip = 3D 서재에 들어가기: 책장 사이 거닐기 · { $shortcut }
library3d-empty-tip = 책을 추가하여 서재를 채우십시오
# The description of the entry button for a screen reader.
library3d-enter-description = 3D 서재를 엽니다. 선반에 꽂힌 책 사이를 걸어 다닐 수 있습니다.
# The count of the books of the library. "shown" is the count with a group separator.
library3d-books = { $count ->
   *[other] 책 { $shown }권
}
# The text over the first frame.
library3d-opening = 서재 여는 중…
# The state "failed": the 3D library could not open (Library3dFailed.dc.html). The
# button is library3d-back.
library3d-failed-title = 3D 서재를 열 수 없습니다
# The renderer could not draw the scene.
library3d-failed-renderer = 이 컴퓨터의 그래픽으로는 그릴 수 없었습니다. 책은 모두 서재에 있습니다.
# The books of the visit did not load.
library3d-failed-load = 이 서재의 책을 불러올 수 없었습니다. 책은 모두 서재에 있습니다.
# The names of the view and of "‹ Library" for a screen reader.
library3d-screen = 3D 서재
library3d-back = 서재로 돌아가기
# The label of "‹ Library".
library3d-back-label = 서재
# What a screen reader says when the 3D library opens. "tier" is a name of
# library3d-tier-*, and "books" is a text of library3d-books.
library3d-entered = 3D 서재, { $tier }, { $books }. 화살표 키로 책과 책 사이, 선반과 선반 사이를 이동합니다. L 키를 누르면 현재 위치를 알려 줍니다. Escape 키를 누르면 서재로 돌아갑니다.
# The same when a card shows over the 3D library as it opens.
library3d-entered-card = 3D 서재, { $tier }, { $books }. 서재 위에 카드가 표시됩니다. Return 키 또는 Escape 키를 누르면 카드가 닫힙니다. 그런 다음 화살표 키로 책과 책 사이, 선반과 선반 사이를 이동하고, Escape 키를 누르면 서재로 돌아갑니다.
# What a screen reader says when a card of the 3D library closes.
library3d-card-closed = 카드가 닫혔습니다. Escape 키를 누르면 서재로 돌아갑니다.
# The names of the keys on the key caps and for a screen reader. The key that takes out a
# book is "Return" on a Mac and has the name of ui-key-enter on Windows and Linux.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

### The top bar and the cards.

# The button of the top bar that opens the search.
library3d-search = 검색
library3d-show-controls = 조작법 보기
library3d-got-it = 확인
library3d-controls-title = 서재 둘러보기
# After the keys W A S D.
library3d-controls-walk = 걷기
library3d-controls-look = 마우스를 움직여 둘러보기
library3d-controls-take = 책을 클릭하여 꺼내기
# After the key of the search.
library3d-controls-search = 검색
library3d-controls-note = 화살표 키로 책과 책 사이, 선반과 선반 사이를 이동하고, Page Up 및 Page Down 키로 방과 방 사이를 이동합니다. L 키를 누르면 현재 위치를 알려 줍니다. Shift 키를 누르면 더 빨리 걷고, Space 키를 누르면 점프하고, C 키를 누르면 몸을 낮추고, V 키를 누르면 발끝으로 서고, Esc 키를 누르면 포인터 잠금이 해제됩니다.
# The words before and after the key that shows the card again: "Press ? to see this again".
library3d-controls-again-before = 이 안내를 다시 보려면
library3d-controls-again-after = 키를 누르십시오
# The row "Moving" of Settings › 3D library.
library3d-settings-moving = W A S D 키로 걷고, Shift 키를 누르면 더 빨리 걷고, Space 키를 누르면 점프합니다. 화살표 키로 책과 책 사이, 선반과 선반 사이를 이동하고, Page Up 및 Page Down 키로 방과 방 사이를 이동합니다. C 키를 누르면 몸을 낮춰 아래 선반을 보고, V 키를 누르면 발끝으로 서서 위 선반을 봅니다. 이 자세는 걷기 시작할 때까지 유지됩니다.

### The search and the panel of a book.

library3d-search-placeholder = 제목, 저자 또는 시리즈 찾기
# The foot of the search. The key that goes to the chosen book is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library3d-search-hint = { $system ->
    [mac] 제목, 저자 및 시리즈 · ↑ ↓ 이동 · Return 책으로 이동 · Esc 닫기
   *[other] 제목, 저자 및 시리즈 · ↑ ↓ 이동 · Enter 책으로 이동 · Esc 닫기
}
library3d-put-back-hint = Esc 또는 이동 키
# The button of the panel of a book that opens the book page of that book.
library3d-details = 세부 정보
library3d-put-back = 다시 꽂기
# The name of the panel for a screen reader: "Middlemarch, by George Eliot".
library3d-panel-name = { $title }, { $authors } 지음
# The rows of the panel.
library3d-row-series = 시리즈
library3d-row-year = 연도
library3d-row-pages = 페이지
library3d-row-status = 상태

### The caption of the shelf navigation (the board Library3dKeyboard.dc.html).

# What the keys of the caption do.
library3d-walk-book = 책
library3d-walk-shelf = 선반
library3d-walk-take-out = 꺼내기
library3d-walk-where = 현재 위치
library3d-walk-library = 서재
# The parts of a place: "Room 3 · Fiction · bay C · shelf 3 · book 12 of 40".
library3d-place-run = { $number }번 열
library3d-place-room = { $number }번 방
library3d-place-upper-bay = 위쪽 서가 { $letter }
library3d-place-bay = 서가 { $letter }
library3d-place-shelf = { $number }번 선반
library3d-place-book = { $of }권 중 { $number }번째 책
# After the title in the caption: ", by Ulrich Kestrel".
library3d-by = , { $authors } 지음
# What a screen reader says for a book: the place with commas, then the title and the
# authors.
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, { $authors } 지음
# The note of an edge that a move met.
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
# What a screen reader says at the end of a glide to a place: "Room 3: Science fiction,
# Fantasy". "place" is a text of library3d-place-run or library3d-place-room.
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: 열람실

### The size and the materials (Settings › 3D library and the boards
### Library3dDownload*.dc.html).

# The size that Automatic chooses: "Automatic · Home library".
library3d-tier-automatic = 자동 · { $tier }
# A chosen size that is larger: "1,204 books · Automatic gives the home library". "tier"
# is the id of the size that Automatic chooses: nook, home, gallery, or hall.
library3d-tier-line = { $books } · 자동 선택 시 { $tier ->
    [nook] 독서 코너
    [home] 가정 서재
    [gallery] 갤러리 서재
   *[hall] 그랜드 홀
}
library3d-materials-ask = 서재의 목재, 석고 및 가구 재질을 다운로드하겠습니까? 다운로드하기 전에는 단순한 표면으로 표시됩니다.
# The progress: "Downloading the materials · 12 of 40 MB · about 2 min left".
library3d-materials-downloading = 재질 다운로드 중 · { $bytes }
library3d-materials-downloading-left = 재질 다운로드 중 · { $bytes } · { $left }
library3d-materials-not-now = 지금 안 함
library3d-materials-download = 다운로드
library3d-materials-retry = 다시 시도
library3d-materials-stop = 중단
