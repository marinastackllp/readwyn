## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = 서재
library-add-books = 책 추가
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with the two ways to add books (LibraryAddMenu.dc.html).
library-add-books-more = 책을 추가하는 다른 방법
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = 파일 선택…
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = calibre에서 가져오기…
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = Goodreads에서 가져오기…
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = 열기
library-loading = 불러오는 중…
# The button of the 3D library, for a screen reader.
library-enter-3d = 3D 서재에 들어가기
library-try-again = 다시 시도
library-empty = 일치하는 책이 없습니다.
library-empty-on-device = 이 목록의 책 중 기기에 있는 책이 없습니다.

### The toolbar, the sort, and the layout.

library-filter = 필터
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] 필터
   *[other] 필터, { $count }개 적용됨
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = 책장과 스마트 책장, 장르, 태그, 저자, 시리즈, 언어 및 형식
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = 정렬: { $key }
library-sort-by = 정렬 기준
library-sort-newest = 최신순
library-sort-oldest = 오래된순
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = 읽은 비율 높은 순
library-sort-least-read = 읽은 비율 낮은 순
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = 높은 순
library-sort-lowest = 낮은 순
library-sort-z-a = 가나다 역순
library-sort-a-z = 가나다순
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = 추가한 날짜 최신순으로 정렬됨
library-group-series = 시리즈 묶기
library-group-series-line = 시리즈마다 타일 하나
library-layout-grid = 격자
library-layout-list = 목록
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = 독서 상태
library-tab-all = 전체
library-tab-reading = 읽는 중
library-tab-next-up = 다음에 읽을 책
library-tab-to-read = 읽고 싶은 책
library-tab-read = 읽음
library-tab-did-not-finish = 중단함
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, 필터에 일치하는 { $books }
# The tabs of the library of another device.
library-offline-all = 전체
library-offline-only = 오프라인으로 사용 가능
# The columns of the list.
library-column-title = 제목
library-column-author = 저자
library-column-status = 상태
library-column-progress = 진행률
library-column-rating = 평점
library-column-last-read = 최근 읽음
library-column-added = 추가일
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = 정렬됨, { $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = 보기
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = 책의 순서와 시리즈의 책을 한 묶음으로 표시할지를 선택합니다

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = 독서 상태 없음
# The language of a book: "in Tamil".
library-book-language = { $language } 책
library-book-comic = 만화
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = { $series } 시리즈 { $number }번
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }, { $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }, 상태 { $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = 선택됨
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = 위치: { $count }개 중 { $index }번째
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = { $size ->
   *[other] { $size }권
} 중 { $books }권 있음
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }, { $read }권 읽음
# A book of another computer that is kept on this computer, in its description.
library-book-kept = 오프라인으로 사용 가능
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = { $device }에만 있음
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = 오디오북 생성 중
library-book-audiobook-ready = 오디오북 준비됨
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = Return 키를 누르면 책 페이지가 열립니다
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = Return 키를 누르면 시리즈 페이지가 열립니다
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = { $series } 시리즈
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = 최근 읽음 { $date }
library-book-not-read = 아직 읽지 않음
library-book-added = 추가일 { $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }, { $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }, { $own }

### The search.

library-clear-search = 검색 지우기
library-search-books = 책
library-search-authors = 저자
library-search-series = 시리즈
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] ↑ ↓ 이동 · Return 열기 · Esc 닫기
   *[other] ↑ ↓ 이동 · Enter 열기 · Esc 닫기
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = { $count ->
    [0] 제목, 저자 및 시리즈에서 “{ $query }”에 일치하는 책이 없습니다
   *[other] 제목, 저자 및 시리즈에서 “{ $query }”에 일치하는 책 { $shown }권
}
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · 해당 책만 보기
# A search that matches no book, for a screen reader, while a status tab other than All is
# chosen: the line, the tab, and the books that match in All. "No books match “Meditations”
# in titles, authors and series, in the tab Did not finish. 1 book matches in All."
library-search-none-tab = { $line }. 현재 탭: { $tab }. { $all ->
    [0] 전체 탭에서도 일치하는 책이 없습니다.
   *[other] 전체 탭에서는 책 { $shown }권이 일치합니다.
}
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }, 결과 { $count }개 중 { $place }번째
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }. 아래쪽 및 위쪽 화살표 키로 결과 사이를 이동하고, Return 키를 누르면 책 페이지가 열립니다
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }. 아래쪽 및 위쪽 화살표 키로 결과 사이를 이동하고, Return 키를 누르면 해당 책만 표시됩니다
library-search-spoken-book = { $title }, 책
library-search-spoken-book-sub = { $title }, { $sub }, 책
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }, { $kind ->
    [author] 저자
   *[series] 시리즈
}, { $books }

### The Filter panel.

library-filter-title = 필터
# The count of the filters that are on: "2 on".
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
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }. 저자 { $total }명 중 { $shown }명이 표시됩니다. 나머지를 찾으려면 입력하십시오.
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }. 태그 { $total }개 중 { $shown }개가 표시됩니다. 나머지를 찾으려면 입력하십시오.
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = { $count }개 중 { $index }번째
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = { $count }개 중 1번째, 왼쪽 및 오른쪽 화살표 키로 다른 항목으로 이동
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = { $count }개 중 1번째, 위쪽 및 아래쪽 화살표 키로 다른 항목으로 이동
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = 체크된 { $kind ->
    [shelf] 책장이
    [tag] 태그가
   *[author] 저자가
} 먼저 표시됨
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = 스마트 책장
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = 1개 선택됨
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = 선택 안 됨
library-filter-any-series = 모든 시리즈
library-show-all-shelves = 책장 { $count }개 모두 보기
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = 스마트 책장 { $name } 편집
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
library-filter-more-tags = { $count ->
   *[other] 태그 { $total }개 중 { $shown }개 · 입력하여 더 찾기
}
library-filter-more-authors = { $count ->
   *[other] 저자 { $total }명 중 { $shown }명 · 입력하여 더 찾기
}
# The button that shows every genre: "All 14".
library-all-genres = 전체 { $count }개
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = { $name }에 있는 책만
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = { $name }에 있음
library-on-the-device = 기기에 있음
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = { $maker }에 보내기
library-send-to-device = 기기로 보내기
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = 보내기
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = 책장: { $value }
library-chip-author = 저자: { $value }
library-chip-series = 시리즈: { $value }
library-chip-language = 언어: { $value }
library-chip-format = 형식: { $value }
library-chip-genre = 장르: { $value }
library-chip-tag = 태그: { $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = { $books } 중 { $shown }권 표시:
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line } { $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = { $tab } 탭
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = 이 필터를 제거합니다

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $size }권 중 { $books }권
library-with-read = { $count } · { $read }권 읽음
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = { $size }권 중 { $books }권 있음
library-series-page-here = { $books } 있음
library-series-start = { $title } 읽기 시작
library-series-continue = { $title } 계속 읽기
library-series-read-again = { $title } 다시 읽기
# The books of a series that the library does not have.
library-series-gap-book = { $number }번 책
library-series-gap-books = { $from }~{ $to }번 책

### The welcome screen.

library-welcome = { -brand-name }에 오신 것을 환영합니다
library-welcome-lead = 책, 하이라이트 및 전자책 리더기를 한곳에서 관리합니다. 이미 가지고 있는 책으로 시작하십시오.
library-welcome-add = 책 추가
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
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
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }, { $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }. { $line }

### The import from calibre and the jobs.

library-scan-none = 찾은 책 없음
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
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
# The button that starts the import from calibre, without a count. A verb.
library-import = 가져오기
# The same button with the count: "Import 1,204 books".
library-import-books = { $books } 가져오기
# The progress of a job: "12 of 1,204".
library-done-of-total = { $total }권 중 { $done }권
library-import-headline = { $count ->
   *[other] 책 { $total }권 중 { $done }권 가져오는 중
}
# The book that the import copies now.
library-import-now = 현재: { $title }
library-import-now-copying = 현재: { $title }, 복사 중
library-import-now-converting = 현재: { $title }, { $format }을(를) EPUB 3으로 변환 중
library-import-note = 책이 도착하는 대로 아래에 표시됩니다. 가져오는 동안에도 책을 읽고 동기화할 수 있습니다.
library-stop-import = 가져오기 중단
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = 1분 미만 남음
library-left-about = 약 { $time } 남음
library-time-minutes = { $minutes }분
library-time-hours = { $hours }시간
library-time-hours-minutes = { $hours }시간 { $minutes }분
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · { $time } 남음
library-stack-left-short = { $progress } · 1분 미만 남음
# The line of the switcher of the libraries during an import.
library-importing = 가져오는 중 · { $progress }
# The toast of a step of the background that failed: the step, then $reason, the message of
# the error ("The disk is full. Make space on the disk, then try again.") or
# core-job-stopped-unexpectedly.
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
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-problems = { $count ->
   *[other] 그 밖에 책 { $count }권에 문제가 있었습니다.
}
library-compact-stopped = 공간 확보를 중단했습니다. 변경된 내용이 없습니다.
library-compacted = { $library }의 공간을 확보했습니다.
library-covers-stopped = 표지 검색을 중단했습니다.
library-covers-ended = 표지 검색이 끝났습니다.
library-details-stopped = 세부 정보 검색을 중단했습니다.
library-details-ended = 세부 정보 검색이 끝났습니다.

### The library of another device and the status card.

library-unreachable = { $name }에 접속할 수 없습니다.
library-unreachable-text = 오프라인으로 사용 가능한 책은 계속 열 수 있습니다. 진행률과 하이라이트는 다시 접속되는 대로 { $name }에 전송됩니다. { -brand-name }은 30초마다 다시 시도합니다.
# The Sync button while the other device cannot be reached.
library-sync-needs = 동기화에 { $name } 필요
library-sending-to = { $name }(으)로 보내는 중
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = 오프라인 변경 사항 { $count ->
   *[other] { $shown }개
} 중 { $sent }개
# The levels are names of server-level-*.
library-access-request = { $level } 접근 권한을 요청합니다. 현재 { $current } 수준입니다.
library-pair-request = 서재 열기를 요청합니다. { $level } 권한 수준이 부여되며, 설정에서 변경할 수 있습니다.
library-libraries-on = { $name }의 서재
library-connection-to = { $name } 연결…
library-libraries = { $count ->
    [0] 아직 서재 없음
   *[other] 서재 { $shown }개
}
# The books of a library that are available offline: "12 offline".
library-offline-count = 오프라인 { $count }권
