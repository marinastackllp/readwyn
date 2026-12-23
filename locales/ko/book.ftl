## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = 읽고 싶은 책
book-status-next-up = 다음에 읽을 책
book-status-reading = 읽는 중
book-status-read = 읽음
book-status-did-not-finish = 중단함
# The first button of the book page.
book-action-read = 읽기
book-action-continue = 계속 읽기
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = 다시 읽기
book-action-read-privately = 비공개로 읽기
book-action-open = 열기
# The kinds of book in the filter of the library.
book-kind-ebooks = 전자책
book-kind-comics = 만화

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = 접근성
# The line at the top of the tab.
book-accessibility-lead = 이 책 파일의 출판사가 밝힌 접근성 정보입니다.
# The tab while the metadata loads.
book-accessibility-loading = 불러오는 중…
# A group or a statement without metadata.
book-accessibility-no-information = 제공된 정보 없음

## The titles of the groups.

book-accessibility-ways-of-reading = 읽기 방법
book-accessibility-conformance = 적합성
book-accessibility-navigation = 탐색
book-accessibility-rich-content = 리치 콘텐츠
book-accessibility-hazards = 위험 요소
book-accessibility-summary = 접근성 요약
book-accessibility-legal = 법적 고려 사항
book-accessibility-additional = 추가 접근성 정보
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = 세부 적합성 정보

## Ways of reading.

book-accessibility-visual-modifiable = 모양을 변경할 수 있음
book-accessibility-visual-unmodifiable = 모양을 변경할 수 없음
book-accessibility-visual-unknown = 모양 변경 가능 여부에 대한 정보 없음
book-accessibility-nonvisual-readable = 읽어 주기 또는 동적 점자로 읽을 수 있음
book-accessibility-nonvisual-not-fully = 읽어 주기 또는 동적 점자로 모두 읽을 수는 없음
book-accessibility-nonvisual-none = 읽어 주기 또는 동적 점자로 읽을 수 없음
book-accessibility-nonvisual-unknown = 비시각적 읽기에 대한 정보 없음
book-accessibility-alt-text = 대체 텍스트 있음
book-accessibility-audio-synchronized = 텍스트와 동기화된 녹음 오디오
book-accessibility-audio-only = 녹음 오디오만 있음
book-accessibility-audio-clips = 녹음 오디오 클립

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = 이 출판물은 최소 접근성 표준을 충족합니다
book-accessibility-conformance-aa = 이 출판물은 인정된 접근성 표준을 충족합니다
book-accessibility-conformance-aaa = 이 출판물은 인정된 접근성 표준을 넘어섭니다
book-accessibility-conformance-unknown = 이 출판물이 인정된 접근성 표준을 준수하는지 확인할 수 없습니다
book-accessibility-certifier = { $certifier }이(가) 이 출판물을 인증했습니다
book-accessibility-credential = 인증 기관의 자격은 { $credential }입니다
book-accessibility-claim = 이 출판물은 EPUB Accessibility { $epub } WCAG { $wcag } { $level } 수준을 충족한다고 밝힙니다
book-accessibility-certified-on = 이 출판물은 { $date }에 인증되었습니다
# A link that opens the report of the certifier in the browser.
book-accessibility-report = 자세한 내용은 인증 기관의 보고서를 참조하십시오

## Navigation.

book-accessibility-toc = 목차
book-accessibility-index = 색인
book-accessibility-headings = 소제목
book-accessibility-page-navigation = 페이지로 이동

## Rich content.

book-accessibility-math-mathml = MathML 수식
book-accessibility-math-latex = LaTeX 수식
book-accessibility-math-described = 수식의 텍스트 설명 제공
book-accessibility-chemistry-mathml = MathML 화학식
book-accessibility-chemistry-latex = LaTeX 화학식
book-accessibility-extended-descriptions = 정보가 많은 이미지에 확장 설명 제공
book-accessibility-closed-captions = 동영상에 폐쇄 자막 제공
book-accessibility-open-captions = 동영상에 개방 자막 제공
book-accessibility-transcript = 대본 제공

## Hazards.

book-accessibility-hazards-none = 위험 요소 없음
book-accessibility-hazards-unknown = 위험 요소 여부를 알 수 없음
book-accessibility-flashing = 깜박이는 콘텐츠
book-accessibility-motion = 동작 시뮬레이션
book-accessibility-sound = 소리
book-accessibility-flashing-unknown = 깜박임 위험 요소를 알 수 없음
book-accessibility-motion-unknown = 동작 시뮬레이션 위험 요소를 알 수 없음
book-accessibility-sound-unknown = 소리 위험 요소를 알 수 없음
book-accessibility-flashing-none = 깜박임 위험 요소 없음
book-accessibility-motion-none = 동작 시뮬레이션 위험 요소 없음
book-accessibility-sound-none = 소리 위험 요소 없음

## Legal considerations.

book-accessibility-exemption = 일부 관할권에서 접근성 면제를 주장함

## Additional accessibility information.

book-accessibility-page-breaks = 페이지 나누기 포함
book-accessibility-aria = ARIA 역할 포함
book-accessibility-audio-descriptions = 화면 해설
book-accessibility-braille = 점자
book-accessibility-full-ruby = 전체 루비 주석
book-accessibility-high-contrast-audio = 전경 오디오와 배경 오디오 간 높은 대비
book-accessibility-high-contrast-display = 전경 텍스트와 배경 간 높은 대비
book-accessibility-large-print = 큰 활자
book-accessibility-some-ruby = 일부 루비 주석
book-accessibility-sign-language = 수어
book-accessibility-tactile-graphics = 촉각 그래픽 포함
book-accessibility-tactile-objects = 촉각 3D 객체
book-accessibility-tts-hinting = 텍스트 음성 변환 힌트 제공

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest } 및 { $last }
# The status while the app loads.
book-loading = 불러오는 중…
# The back button.
book-back-library = 서재
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = 서재로 돌아가기
book-back-stats-spoken = 통계로 돌아가기
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = 책 페이지: { $book }
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }, 상태 { $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = { $title } 읽기
book-action-continue-spoken = { $title } 계속 읽기
book-action-read-privately-spoken = { $title } 비공개로 읽기
book-action-open-spoken = { $title } 열기
book-action-read-again-spoken = { $title } 다시 읽기
# What an author of the page does, for a screen reader.
book-author-description = 서재에서 이 저자의 책을 표시합니다
book-more-actions = 기타 동작
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = { $title }의 기타 동작
book-edit-details = 세부 정보 편집
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = 제목, 저자, 시리즈, 표지 및 기타 세부 정보와 책을 읽어 주는 음성을 편집합니다.
book-cancel = 취소
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = 서재

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = 알 수 없는 저자
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = 읽음
book-stat-of = { $pages }페이지 중
book-stat-time-read = 읽은 시간
book-stat-left = 남음
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $label } { $value }
book-about-hours = 약 { $hours }시간
book-about-minutes = 약 { $minutes }분
# The place of a comic: "p. 12".
book-comic-page = { $page }페이지
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = { $pages }페이지 중 { $page }
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = 인쇄된 책 기준의 추정 페이지
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = EPUB 3 형식으로 읽음
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format }, { $size }
book-status-button = 상태: { $status }
book-set-status = 상태 지정
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = 상태 지정, 상태 없음
# What a screen reader hears once the book has no status any more.
book-said-no-status = 상태 없음
book-status-heading = 상태
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = 오늘 다 읽음, { $date } · 진행률 100%로
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = 책을 읽음으로 표시합니다. 오늘, { $date }에 다 읽음.
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = 새로 읽기 시작 · 진행률 0%로
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = 언젠가 읽으려는 책입니다.
book-status-next-up-spoken = 다음에 읽을 책입니다.
book-status-reading-spoken = 지금 읽고 있는 책입니다.
book-status-read-spoken = 다 읽은 책입니다.
book-status-did-not-finish-spoken = 읽다가 그만두었고 끝까지 읽을 생각이 없는 책입니다.
book-no-status = 상태 없음
book-no-status-line = 이 책이 모든 상태 탭에서 빠집니다. 진행률은 유지됩니다.
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = { $date }에 다 읽음
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = 새로 읽기 시작합니다. { $date }에 다 읽은 기록은 유지됩니다.
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = { $title }을(를) 새로 읽기 시작했습니다. { $date }에 다 읽은 기록은 독서 기록에 남습니다.
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = { $title }의 평점을 저장하지 못했습니다. { $reason }
book-status-not-saved = { $title }의 상태를 저장하지 못했습니다. { $reason }
book-shelf-on-not-saved = { $title }을(를) { $shelf }에 추가하지 못했습니다. { $reason }
book-shelf-off-not-saved = { $title }을(를) { $shelf }에서 제거하지 못했습니다. { $reason }
book-progress-not-saved = { $title }의 진행률을 저장하지 못했습니다. { $reason }
# The words under the stars.
book-your-rating-small = 내 평점
book-your-rating = 내 평점
# The name of the stars for a screen reader.
book-your-rating-spoken = 내 평점
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = 내 평점: { $rating }
book-well-rating-description = 화살표 키로 평점을 지정할 수 있는 리뷰 탭을 엽니다
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = 진행률을 지정할 수 있는 세부 정보 탭을 엽니다
book-clear-rating = 평점 지우기
book-not-rated = 평점 없음
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = 5점 중 { $stars }½점
book-rating-quarter = 5점 중 { $stars }¼점
book-rating-three-quarters = 5점 중 { $stars }¾점
book-rating-whole = 5점 중 { $stars }점
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = { $date }에 다 읽은 독서의 평점이기도 합니다.
# The same line for a finished read without a date.
book-rating-of-last-read = 마지막 독서의 평점이기도 합니다.
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = 다음에 다 읽는 독서에도 이 평점이 적용됩니다.

### The "More actions" menu.

book-read-privately = 비공개로 읽기
book-available-offline = 오프라인으로 사용 가능
book-offline-kept = { $system ->
    [mac] 이 Mac에 보관됨
   *[other] 이 컴퓨터에 보관됨
}
book-offline-kept-size = { $system ->
    [mac] 이 Mac에 보관됨 · { $size }
   *[other] 이 컴퓨터에 보관됨 · { $size }
}
book-offline-keeps = { $system ->
    [mac] 이 Mac에 사본 보관
   *[other] 이 컴퓨터에 사본 보관
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] 이 Mac에 책 보관 중
   *[other] 이 컴퓨터에 책 보관 중
}
book-edit-details-menu = 세부 정보 편집…
book-fetch-metadata = 세부 정보 받아오기
book-fetch-again = 다시 받아오기
book-fetch-metadata-line = Open Library 및 Google Books에서
# The status while the app fetches.
book-fetching-metadata = 세부 정보 받아오는 중
book-metadata-up-to-date = 세부 정보가 최신 상태입니다({ $sources }).
book-metadata-updated = { $fields }을(를) 업데이트했습니다.
# The name of a changed field in book-metadata-updated.
book-field-title = 제목
book-field-authors = 저자
book-field-series = 시리즈
book-field-publisher = 출판사
book-field-published = 출판일
book-field-language = 언어
book-field-voice = 음성
book-field-section = 구역
book-field-pages = 페이지
book-field-page-count = 페이지 수
book-field-genres = 장르
book-field-tags = 태그
book-field-description = 설명
book-field-cover = 표지
# An identifier of the book: "isbn identifier".
book-field-identifier = { $scheme } 식별자
book-count-words = 단어 수 세기
# The status while the app counts.
book-counting-words = 단어 수 세는 중
book-words-counted-toast = { $words }단어, 약 { $pages }페이지.
book-split = 여러 책으로 분할…
book-split-line = 부분마다 새 책 한 권
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = 다른 책과 병합…
book-send = 기기로 보내기
book-send-again = 기기로 다시 보내기
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }. 책은 Kobo의 형식인 KEPUB으로 보내집니다. 동기화 페이지의 “이 기기의 옵션”에서 변경할 수 있습니다.
book-send-as-epub = { $device }. 책은 EPUB으로 보내집니다. 동기화 페이지의 “이 기기의 옵션”에서 변경할 수 있습니다.
book-send-as-either = { $device }. 책은 동기화 페이지의 “이 기기의 옵션”에서 지정한 대로 KEPUB 또는 EPUB으로 보내집니다.
# The status while the app copies.
book-copying-to-device = 기기로 복사 중
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = 복사하지 못함: { $reason }. 기기는 변경되지 않았습니다.
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = 복사하지 못함: { $reason } 기기는 변경되지 않았습니다.
book-send-already = 이 책은 이미 기기에 있습니다.
book-send-copied = 기기에 복사했습니다. 책이 추가되도록 기기를 추출하십시오.
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = { $service }에 진행률 보내기
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent }% · 마지막 전송 { $last }%({ $date })
book-send-progress-never = { $percent }% · 보낸 적 없음
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = 먼저 { $service }과(와) 상태를 동기화하십시오
# The status while the app sends the progress.
book-sending-progress = 진행률 보내는 중
book-progress-sent = { $service }에 { $percent }%를 보냈습니다.
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] Finder에서 보기
    [windows] 파일 탐색기에서 보기
   *[other] 폴더에서 보기
}
book-open-in = { $app }에서 열기
book-open-in-default = 기본 앱에서 열기
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = { $format } 파일의 기본 앱
book-default-app = 책 파일의 기본 앱
book-remove-menu = 서재에서 제거…
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = 듣기
book-menu-set-progress = 진행률 지정…
book-menu-highlights = 하이라이트
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = 리뷰 공유…
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = 내 평점: { $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = { $percent } 읽음 · 세부 정보 탭
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] 아직 없음 · 하이라이트 탭
   *[other] 하이라이트 { $count }개 · 하이라이트 탭
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · 서재에는 남음
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = 오른쪽 화살표 키를 누르면 선택 항목을 엽니다. 왼쪽 화살표 키 또는 Escape 키를 누르면 돌아갑니다.
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = { $title }의 상태
book-menu-shelves-spoken = { $title }의 책장
book-menu-rating-spoken = { $title }에 대한 내 평점
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = 내 평점
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
   *[other] 별 { $count }개
}
book-menu-clear-rating = 평점 지우기

### The alert of "Remove from library…".

book-remove-title = { $library }에서 “{ $title }”을(를) 제거하겠습니까?
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = 파일
book-remove-highlights = { $count ->
   *[other] 하이라이트 { $count }개
}
book-remove-review = 리뷰
book-remove-go-too = { $items }도 함께 제거됩니다.
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = { $kind }에 있는 사본은 그대로 남습니다.
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = 제거한 후 표시되는 알림에서 몇 초 동안 실행 취소할 수 있습니다. 그 후에는 복원할 수 없습니다. 서재의 공간을 확보하면 책의 데이터가 디스크에서 삭제됩니다.
book-remove-button = 책 제거
# The held toast after "Remove book", with Undo and Dismiss. The alert already said what
# goes and that Undo is in the toast: this text says only which book went.
book-removed-title = “{ $title }”을(를) 제거했습니다.

### The alerts of "Remove from device" (BookRemoveFromDevice.dc.html) and "Send to device
### again" (BookSendAgain.dc.html). Each alert tells what the device loses. Its default button
### runs the sync Device → Readwyn of the book first, then the action. The tag
### sync-notice-experimental shows over that button: the sync with an e-reader is
### experimental. The last button of each alert is book-cancel.

# "title" is the title of the book, "device" the name of the device: "Remove “Middlemarch”
# from Kobo Clara 2E?"
book-remove-device-title = { $device }에서 “{ $title }”을(를) 제거하겠습니까?
book-remove-device-text = { -brand-name }에 아직 없는 이 책의 하이라이트, 메모 및 독서 진행률이 { $device }에서 사라집니다. 이를 유지하려면 먼저 기기 → { -brand-name } 방향으로 동기화하십시오. 책은 서재에 그대로 남습니다.
book-remove-device-sync-first = 먼저 동기화한 후 제거
book-remove-device-now = 동기화하지 않고 제거
book-send-again-title = “{ $title }”을(를) { $device }에 다시 보내겠습니까?
book-send-again-text = 새 사본이 { $device }의 책을 대체합니다. { -brand-name }에 아직 없는 이 책의 하이라이트, 메모 및 독서 진행률이 기기에서 사라질 수 있습니다. 이를 유지하려면 먼저 기기 → { -brand-name } 방향으로 동기화하십시오.
book-send-again-sync-first = 먼저 동기화한 후 보내기
book-send-again-now = 동기화하지 않고 보내기
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = 기기에서 동기화하는 중
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = 기기 → { -brand-name } 동기화가 완료되지 않아 { $device }은(는) 변경되지 않았습니다. { $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-unread = 기기의 일부 하이라이트 또는 메모를 읽을 수 없거나, 너무 길어 동기화할 수 없습니다. 이를 제외하고 계속하려면 동기화하지 않고 다시 시도하십시오.

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = { $service }에 진행률을 보내겠습니까?
book-send-progress-text = { -brand-name }은 “{ $title }”의 진행률 { $percent }%를 보냅니다. 마지막으로 보낸 진행률은 { $date }의 { $last }%입니다. { $service }은(는) 이 진행률을 피드에 게시합니다.
book-send-progress-text-first = { -brand-name }은 “{ $title }”의 진행률 { $percent }%를 보냅니다. { $service }은(는) 이 진행률을 피드에 게시합니다.
book-send-progress-button = { $percent }% 보내기

### The Overview tab.

book-shelves = 책장
book-shelves-menu = 책장
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = 이 책의 책장
book-add-to-shelf = 책장에 추가
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = 서재에서 이 책장의 책을 표시합니다
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = 더 보기
book-description-less = 접기
book-shelf-add = 추가
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = 책장 다음에는 새 책장 이름을 입력하는 필드인 새 책장과 추가 버튼이 있습니다. 마지막 책장에서 아래쪽 화살표 키를 누르면 이 필드로 이동합니다.
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = { $shelf }에 추가됨
book-said-shelf-off = { $shelf }에서 제거됨
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = 진행률: { $percent }%
book-reading-history = 독서 기록
book-read-since = { $date }부터
book-read-in-progress = 지금 읽는 중
book-read-finished = 다 읽음
book-read-abandoned = 중단함
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = 새로 읽기
book-words = { $count ->
   *[other] { $shown }단어
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = 책의 섹션
book-tab-overview = 개요
book-tab-highlights = 하이라이트
book-tab-review = 리뷰
book-tab-details = 세부 정보

### The Highlights tab.

book-highlights-loading = 불러오는 중…
book-no-highlights = 아직 하이라이트가 없습니다. 리더에서 하이라이트하거나 기기를 동기화하십시오.
book-copy-all = 모두 복사
book-open-in-notebook = 노트에서 열기
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }. Return 키를 누르면 동작으로 이동합니다.
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = 이 사본에서 찾을 수 없음
# The label of such a highlight: "From Kobo".
book-unplaced-from = { $source }에서
book-editing-note = 메모 편집 중
# The label above a highlight while the text around it shows.
book-in-context = 앞뒤 문맥
book-copy = 복사
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = 복사했습니다.
book-hide-context = 앞뒤 문맥 가리기
book-show-context = 앞뒤 문맥 보기
book-show-in-book = 책에서 보기
book-edit-note = 메모 편집
book-add-note = 메모 추가
book-note-placeholder = 메모 입력
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save } 저장 · { $new_line } 새 줄 · 빈 메모는 제거됨
book-save-note = 메모 저장
# The status while the app saves the note.
book-saving-note = 메모 저장 중
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = 메모를 저장했습니다.
book-note-removed = 메모를 제거했습니다.
book-delete-highlight = 하이라이트 삭제
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = 하이라이트 및 메모 삭제
# The status while the app deletes the highlight.
book-deleting-highlight = 하이라이트 삭제 중
book-highlight-deleted = 하이라이트를 삭제했습니다.
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = 하이라이트와 메모를 삭제했습니다.
book-undo = 실행 취소
# The status while the app restores the highlight.
book-restoring-highlight = 하이라이트 복원 중

### The Review tab.

book-your-review = 내 리뷰
book-spoilers = 스포일러 포함
book-review-saving = 저장 중…
book-review-saved = 입력하는 대로 저장됨

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = 리뷰 공유…
# The head of the sheet.
book-share-title = 내 리뷰 공유
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = 이미지 모양
book-share-portrait = 세로
book-share-wide = 가로
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = { $title }에 대한 내 리뷰 이미지
book-share-copy = 이미지 복사
book-share-save = 이미지로 저장…
book-share-close = 닫기
# The toasts after "Copy image" and "Save as image…".
book-share-copied = 이미지를 복사했습니다.
book-share-saved = 이미지를 저장했습니다.
book-share-not-copied = 이미지를 복사하지 못했습니다. 다시 시도하십시오.
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = 이미지를 저장하지 못했습니다. { $reason }
# The kicker of the card, above the title.
book-share-kicker = 리뷰
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = 스포일러 포함
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = { $date }에 다 읽음
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – 리뷰.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = 책 리뷰.png
book-sync-now = 지금 동기화
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = 다음 { -brand-name } ⇄ { $name } 동기화 때 { $name }에 반영됩니다.
book-review-sync-shows = 동기화는 변경하기 전에 두 리뷰를 모두 표시합니다.
book-review-updated = { $name } 리뷰는 { $date }에 마지막으로 업데이트되었습니다. 동기화는 변경하기 전에 두 리뷰를 모두 표시합니다.

### The Details tab.

book-your-reading = 내 독서
book-row-progress = 진행률
# The name of the progress field for a screen reader.
book-progress-spoken = 진행률, 퍼센트 단위
# The button that sets the progress.
book-set-progress = 지정
book-progress-note = 책을 열지 않고 읽던 위치를 옮깁니다. 리더는 해당 페이지의 처음에서 열립니다.
book-progress-note-comic = 만화를 열지 않고 읽던 위치를 옮깁니다. 리더는 해당 페이지에서 열립니다.
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = 다음 { -brand-name } → 기기 동기화 때 { $device }에 반영됩니다.
book-files = 파일
book-file-for-reading = 읽기용
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = 원본
book-file = 파일
book-file-converted = 변환됨
book-file-converted-from = { $format }에서 변환됨
book-file-on-device = 기기에 있음
book-file-sent = · { $date }에 보냄
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = { $devices }에 있음
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] Finder에서 보기
    [windows] 파일 탐색기에서 보기
   *[other] 폴더에서 보기
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = { -brand-name }은 각 파일의 사본을 따로 보관합니다. 원래 파일은 있던 위치에 그대로 남습니다.
book-remove-from-device = 기기에서 제거
# The name of the button of a file for a screen reader. "show" is a text of
# book-file-show-in-finder, "file" a label of the row (book-file-original,
# book-file-for-reading): "Show in folder: Original, EPUB".
book-file-show-spoken = { $show }: { $file }, { $format }
# The name of the button of a file when another file has the same label and format (two
# converted copies). "name" is the name of the line (book-file-converted-from or the name of
# the file): "Show in folder: File, EPUB 3, Converted from the PDF".
book-file-show-spoken-named = { $show }: { $file }, { $format }, { $name }
# The name of "Remove from device" for a screen reader: "Remove Meditations from Kobo
# Libra Colour (KEPUB)". "title" is the title of the book, "format" the format of the copy.
book-remove-copy-from-device-spoken = { $device }에서 { $title }({ $format }) 제거
# The status while the app removes the book from the device.
book-removing-from-device = 기기에서 책 제거 중
book-removed-from-device = { $device }에서 책을 제거했습니다.
book-about-edition = 이 판 정보
book-row-publisher = 출판사
book-row-published = 출판일
book-row-series = 시리즈
book-row-language = 언어
book-row-pages = 페이지
# The row of the reading direction of a comic.
book-row-reading = 읽기 방향
book-row-words = 단어 수
book-row-genres = 장르
book-row-tags = 태그
book-row-section = 3D 서재 구역
book-row-details-from = 세부 정보 출처
book-row-in-library = 서재에 있음
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = 지정 안 됨
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = 태그 기준: { $genre }
book-count-again = 다시 세기
book-section-change = 변경…
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = 3D 서재 구역 변경…
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label }: { $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label }: { $value }, { $note }
book-left-to-right = 왼쪽에서 오른쪽으로
book-right-to-left = 오른쪽에서 왼쪽으로
book-from-comicinfo = ComicInfo.xml 기준
# The notes of the values.
book-voice = 음성: { $voice }
book-voice-chosen = 음성: { $voice }, 직접 선택함
# "source" is a text of edit-voice-from-*.
book-voice-from = 음성: { $voice }, { $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = 아카이브 기준
book-pages-from-word-count = 단어 수 기준
book-words-counted = { $date }에 계산함
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = 자동
book-identifiers = 식별자 및 출처
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = { $site }에서 열기
book-identifier-copy = 복사
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = { $label } 복사
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = { $date }에 받아옴
book-metadata-sources = 메타데이터 출처
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = 아직 받아오지 않음
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = { $date }부터
book-origin-added = 추가함
book-origin-calibre = calibre에서 가져옴, { $book }번 책
