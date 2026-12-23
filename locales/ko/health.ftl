## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = 같은 파일
health-match-same-edition = 같은 판
health-match-same-text = 같은 텍스트
health-match-other-edition = 같은 책, 다른 판
# The groups of the checks.
health-group-details = 세부 정보
health-group-series = 시리즈
health-group-names = 이름
health-group-files = 파일
# The names of the checks.
health-check-missing-details = 누락된 세부 정보
health-check-small-cover = 작은 표지
health-check-invalid-isbn = 잘못된 ISBN
health-check-series-gap = 시리즈의 빠진 번호
health-check-series-same-number = 같은 번호 중복
health-check-series-order = 시리즈 순서
health-check-series-in-title = 제목 속 시리즈
# The letter case: a text in capitals or in lower case.
health-check-case = 대소문자
health-check-author-spellings = 한 저자, 두 가지 철자
health-check-did-not-convert = 변환되지 않음
health-check-partly-converted = 일부만 변환됨
health-check-broken-epub = 손상된 EPUB
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = 다음 책은 점검할 필드에 값이 없습니다.
health-about-small-cover = 표지의 높이가 870픽셀 미만입니다.
health-about-invalid-isbn = ISBN의 길이가 잘못되었거나 체크기호가 틀립니다.
health-about-series-gap = 서재에 시리즈의 빠진 번호 앞뒤의 책이 있습니다.
health-about-series-same-number = 시리즈의 두 책에 같은 번호가 있습니다.
health-about-series-order = 시리즈 번호의 순서가 출판일의 순서와 다릅니다.
health-about-series-in-title = 책에 시리즈가 없고, 제목에 시리즈 정보가 있습니다.
health-about-case = 제목 또는 저자가 모두 대문자이거나 모두 소문자입니다.
health-about-author-spellings = 두 저자 이름이 정규화 후에 같습니다.
health-about-did-not-convert = 파일이 변환되지 않았습니다. 이후 버전의 변환기가 다시 시도합니다.
health-about-partly-converted = 일부만 변환된 파일입니다: 변환기가 한도 이후의 텍스트를 제외했습니다. 이후 버전의 변환기가 다시 시도합니다.
health-about-broken-epub = EPUB의 매니페스트와 파일이 일치하지 않거나, 목차의 링크가 가리키는 대상이 없습니다.
health-about-drm = EPUB에 난독화된 서체가 아닌 암호화된 파일이 있습니다.
# The fields that "Missing details" counts.
health-field-cover = 표지
health-field-description = 설명
health-field-isbn = ISBN
health-field-publisher = 출판사
health-field-published = 출판일
health-field-language = 언어
health-field-genre = 장르
health-field-pages = 페이지 수
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = 표지
health-missing-description = 설명
health-missing-isbn = ISBN
health-missing-publisher = 출판사
health-missing-published = 출판일
health-missing-language = 언어
health-missing-genre = 장르
health-missing-pages = 페이지 수
# The fields that a fix changes.
health-fix-title = 제목
health-fix-authors = 저자
health-fix-series = 시리즈

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = 대소문자 수정…
health-panel-use-one-name = 이름 하나로 통일…
health-panel-move-to-series = 시리즈로 이동…
health-panel-from-the-kept-book = 유지할 책에서
health-panel-from-the-other-book = 다른 책에서
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · 유지할 책에 있음
health-panel-comes-from-another-book = · 다른 책 중 하나에서 옮겨 옴
health-panel-comes-from-other-book = · 다른 책에서 옮겨 옴

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = 형식
health-rules-size = 크기
health-rules-added = 추가일
health-rules-status = 상태
health-rules-highlights = 하이라이트
health-rules-shelves = 책장
health-rules-no-books-look-like-same = 같은 책으로 보이는 책이 없습니다.
health-rules-these-books-look-like-same = 다음 책은 같은 책으로 보입니다. 한 권으로 합치거나, 중복이 아닌 것으로 표시하십시오.
health-rules-nothing-to-fix = 수정할 항목이 없습니다.
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = 지금까지 읽은 파일에서는 발견된 항목이 없습니다.
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = 중복이 아닌 것으로 표시했습니다.
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = 무시한 항목 가리기
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
health-rules-no-taller-cover-open-library = Open Library 또는 Google Books에 더 큰 표지가 없습니다. 이 책은 표지가 바뀔 때까지 작은 표지 목록에서 빠집니다.
health-rules-fetch-metadata = 세부 정보 받아오기
health-rules-fetch-a-cover = 표지 받아오기
health-rules-edit-details = 세부 정보 편집
health-rules-fix-case = 대소문자 수정…
health-rules-move-to-series = 시리즈로 이동…
health-rules-fix-case-2 = 대소문자 수정
health-rules-each-title-author-capitals-lower = 모두 대문자이거나 모두 소문자인 제목과 저자에 제목의 대소문자 규칙을 적용합니다. 변경할 항목을 체크하십시오. 저장할 때까지 아무것도 변경되지 않습니다.
health-rules-use-one-name = 이름 하나로 통일
health-rules-these-are-two-spellings-one = 한 저자의 두 가지 철자입니다. 모든 책에 지정할 이름을 선택하십시오.
health-rules-move-to-series-2 = 시리즈로 이동
health-rules-series-information-moves-from-title = 시리즈 정보가 제목에서 시리즈로 이동합니다. 변경할 항목을 체크하십시오. 저장할 때까지 아무것도 변경되지 않습니다.
health-rules-save = 저장
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
health-rules-reads = 독서 기록
health-rules-identifiers = 식별자
health-rules-reading-data = 독서 데이터
health-rules-data-status = 상태
health-rules-data-progress = 진행률
health-rules-data-rating = 평점
health-rules-data-review = 리뷰
health-rules-data-bookmarks = 책갈피
health-rules-data-time-read = 읽은 시간
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = 이 파일을 어떻게 처리할지 선택하십시오.
health-rules-choose-what-do-each-these = 다음 파일을 각각 어떻게 처리할지 선택하십시오.
health-rules-done = 완료
health-rules-add-to-that-book = 해당 책에 추가
health-rules-add-as-new-book = 새 책으로 추가
health-rules-skip = 건너뛰기

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = 누락된 세부 정보 받아오기…
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = Open Library 및 Google Books에서
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] “{ $library }”에서 더 나은 표지를 찾는 중입니다. 검색은 한 번에 하나만 실행됩니다. 끝날 때까지 기다리십시오.
   *[details] “{ $library }”에서 누락된 세부 정보를 받아오는 중입니다. 검색은 한 번에 하나만 실행됩니다. 끝날 때까지 기다리십시오.
}
health-fetch-search-details-stopped-error = 세부 정보 검색이 끝나기 전에 중단되었습니다. 다시 시작하십시오.
health-fetch-starting-search-covers = 표지 검색 시작 중
health-fetch-starting-search-details = 세부 정보 검색 시작 중
health-fetch-open-library-asks-one-request = Open Library는 1초에 요청을 1개만 허용하므로 시간이 걸립니다. 세부 정보를 검토할 때까지 아무것도 변경되지 않습니다.
health-fetch-nothing-changes-until-you-review = 검토할 때까지 아무것도 변경되지 않습니다.
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = 서재에서 아무것도 변경되지 않았습니다.
health-fetch-page-count = 페이지 수
health-fetch-genres = 장르
health-fetch-published-date = 출판일
health-fetch-no-source-knows-book = 이 책을 아는 출처가 없습니다.
health-fetch-no-source-has-missing-fields = 누락된 필드의 값이 있는 출처가 없습니다.
health-fetch-save-details = 세부 정보 저장

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

health-screen-saving = 저장 중
health-screen-merging = 합치는 중
health-screen-fetching-a-cover = 표지 받아오는 중
health-screen-adding-books = 책 추가 중
health-screen-duplicates = 중복
health-screen-checks = 점검 항목
health-screen-library-health = 정리
health-screen-loading = 불러오는 중…
health-screen-fields-that-count = 점검할 필드
health-screen-ignore-for-this-book = 이 책에서 무시
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = 다시 보기
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = 실행 취소
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · 두 책 모두에 있습니다. 유지할 파일을 선택하십시오.
health-screen-files = 파일
health-screen-the-kept-book-gets = 유지할 책이 받는 항목
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = 다른 책에 독서 데이터가 없으므로 파일만 받습니다.
health-screen-status-progress-rating-review-kept = 유지할 책의 독서 상태, 진행률, 평점 및 리뷰는 그대로 유지됩니다.
health-screen-compaction-frees-files-removed-book = 제거한 책의 파일은 설정 › 서재에서 “공간 확보”를 클릭하면 디스크에서 삭제됩니다.
health-screen-cancel = 취소
health-screen-merge = 합치기
health-screen-nothing-to-change = 변경할 항목이 없습니다.
health-screen-skip-all = 모두 건너뛰기
health-screen-not-duplicates = 중복 아님
health-screen-merge-2 = 사본 합치기…
health-screen-keep-this-book = 이 책 유지

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = 세부 정보 저장 중
health-fetch-review-details = 세부 정보 검토
health-fetch-stop = 중단
health-fetch-review-the-missing-details = 누락된 세부 정보 검토

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = “{ $title }”의 사본을 합쳤습니다.
health-rules-saved-changes = { $count ->
   *[other] 변경 사항 { $count }개를 저장했습니다.
}
# The toast after the review of "Add books".
health-rules-added-books = { $books ->
   *[other] 책 { $books }권을 추가했습니다.
}
health-rules-added-files = { $files ->
   *[other] 파일 { $files }개를 해당 책에 추가했습니다.
}
health-rules-added-books-and-files = { $books ->
   *[other] 책 { $books }권을
} 추가하고, { $files ->
   *[other] 파일 { $files }개를 해당 책에
} 추가했습니다.
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = 읽는 중 · { $percent }%
health-rules-duplicates-first = 다음 책은 같은 책으로 보입니다. 한 권으로 합치거나, 중복이 아닌 것으로 표시하십시오. 그룹 { $total }개 중 처음 { $shown }개가 표시됩니다.
# The line of the findings of a check. The sentences after the first follow a space.
health-rules-books-no-value = { $count ->
   *[other] 책 { $shown }권은 점검할 필드에 값이 없습니다.
}
health-rules-findings = { $count ->
   *[other] 발견 사항 { $shown }개.
}
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = { $shown }개 무시됨.
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = 무시한 항목 { $shown }개 보기
health-rules-no-taller-covers = { $count ->
   *[other] 책 { $shown }권은 더 큰 표지가 없습니다.
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = 처음 { $shown }개가 표시됩니다.
health-rules-save-changes = { $count ->
   *[other] 변경 사항 { $count }개 저장
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = 사본 { $count }권 합치기
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }. 유지할 책을 선택하십시오. 이 책이 { $others ->
   *[other] 다른 책의 파일과 독서 데이터를 받고, 다른 책은 제거됩니다
}.
# The number of reads of the book (a noun): "1 read", "3 reads".
health-rules-reads-count = { $count ->
   *[other] { $count }번 읽음
}
health-rules-highlights-count = { $count ->
   *[other] 하이라이트 및 메모 { $count }개
}
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · 추가일 { $date }
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
   *[other] 책 { $count }권이 이미 있는 책과 같아 보입니다
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
   *[other] 다른 책 { $count }권은 추가되었습니다. { $each }
}
health-rules-review-summary = 추가 { $adds }개 · 건너뛰기 { $skips }개
health-rules-add-files = { $count ->
   *[other] 파일 { $count }개 추가
}
health-rules-match-format = · { $format } · 이미 있는 책과 같아 보임:
health-rules-match-authors = { $authors } 지음
health-rules-match-line = { $formats } · 추가일 { $date }
health-rules-add-note = 해당 책에 이미 { $format } 파일이 있으므로 이 파일을 추가할 수 없습니다.

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = 누락된 세부 정보 받아오는 중 · { $count ->
   *[other] 책 { $total }권
} 중 { $done }권
# The headline after the run: "Found 18 missing details for 7 of 12 books".
health-fetch-found = { $looked ->
   *[other] 책 { $looked_shown }권
} 중 { $books }권에서 누락된 세부 정보 { $fields ->
   *[other] { $fields_shown }개
}를 찾았습니다
health-fetch-kept-not-found = { $count ->
   *[other] 책 { $shown }권
}을 아는 출처가 없습니다.
health-fetch-kept-no-values = { $count ->
   *[other] 책 { $shown }권
}의 누락된 필드 값이 있는 출처가 없습니다.
health-fetch-kept-failed = { $count ->
   *[other] 책 { $shown }권
}에 대해 출처가 응답하지 않았습니다.
health-fetch-none = { $count ->
   *[other] 이 책 { $shown }권의 누락된 세부 정보가 있는 출처가 없습니다.
}
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
health-fetch-none-failed = { $count ->
   *[other] 이 책 { $shown }권에 대해 출처가 응답하지 않았습니다.
}
health-fetch-review-subtitle = { $books ->
   *[other] 책 { $books_shown }권
}의 누락된 세부 정보 { $fields ->
   *[other] { $fields_shown }개
} · 책에 값이 없는 필드만 해당합니다. 저장할 때까지 아무것도 변경되지 않습니다.
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
health-fetch-small-cover = { $height }픽셀 미만: “정리”의 “작은 표지”에 표시됩니다.
health-fetch-ticked = { $count ->
   *[other] 세부 정보 { $all }개
} 중 { $ticked }개 체크됨
health-fetch-save-count = { $count ->
   *[other] 세부 정보 { $shown }개 저장
}
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
   *[other] 세부 정보 { $shown }개를 저장했습니다.
}
# The toast if fields got a value since the fetch: $saved is health-fetch-saved.
health-fetch-saved-kept = { $count ->
   *[other] { $saved } 받아온 뒤에 값이 생긴 필드 { $shown }개는 그 값을 유지합니다.
}
# The note while the panel reads the files of the library.
health-panel-reading-files = 서재의 파일을 읽는 중: { $left }개 남음.
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
   *[other] 아직 읽지 않은 파일이 { $shown }개 있습니다. { $name }에서 이 패널을 열 때까지 점검에서 제외됩니다.
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in.
health-panel-files-not-read-headless = { $count ->
   *[other] 아직 읽지 않은 파일이 { $shown }개 있습니다. 점검에서 제외됩니다.
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
   *[other] 책 { $count }권
}
# The source of a file in the sheet that merges duplicates, in a group of three or more.
health-panel-from-book = “{ $title }”에서
