## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
   *[other] 책 { $shown }권
}

### The selection bar.

many-selected = { $books } 선택됨
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = 선택한 { $books }에 대한 동작
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] ⌘-클릭으로 책을 더 선택한 다음 … › 책 한 권으로 병합…
   *[other] Ctrl+클릭으로 책을 더 선택한 다음 … › 책 한 권으로 병합…
}
many-bar-edit = 세부 정보 편집…
many-bar-shelf = 책장에 추가
many-bar-status = 상태
many-bar-remove = 제거…
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = 선택 해제
# The key cap after "Clear".
many-key-esc = Esc
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = 선택 해제됨
many-status-heading = { $books }의 상태
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = { $books }의 상태를 { $status }(으)로 지정했습니다
many-no-status = 상태 없음
many-no-status-line = 책이 모든 상태 탭에서 빠집니다. 진행률은 유지됩니다.
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = 100%인 책은 0%에서 새로 읽기 시작
many-shelves-heading = { $books }을 책장에 추가
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = 책 { $count }권 중 { $on }권
many-shelf-add = 추가
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = 책장 다음에는 새 책장 이름을 입력하는 필드인 새 책장과 추가 버튼이 있습니다. 마지막 책장에서 아래쪽 화살표 키를 누르면 이 필드로 이동합니다.
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = 책 { $count }권 중 { $on }권. 책장 다음에는 새 책장 이름을 입력하는 필드인 새 책장과 추가 버튼이 있습니다. 마지막 책장에서 아래쪽 화살표 키를 누르면 이 필드로 이동합니다.
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = { $books }을 { $shelf }에 추가했습니다
many-cancel = 취소

### The alert of "Remove…".

many-remove-title = { $library }에서 { $books }을 제거하겠습니까?
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = 서재
# A title of a book in the text of the alert.
many-quoted-title = “{ $title }”
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
many-remove-others = { $named } 외 { $others ->
   *[other] { $others }권
}
many-remove-go = { $subject }이(가) 파일과 함께 제거됩니다.
many-remove-go-highlights = { $subject }이(가) 파일 및 하이라이트 { $highlights ->
   *[other] { $highlights }개
}와 함께 제거됩니다.
many-remove-go-reviews = { $subject }이(가) 파일 및 { $reviews ->
   *[other] 리뷰
}와 함께 제거됩니다.
many-remove-go-highlights-reviews = { $subject }이(가) 파일, 하이라이트 { $highlights ->
   *[other] { $highlights }개
} 및 { $reviews ->
   *[other] 리뷰
}와 함께 제거됩니다.
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = { $kind }에 있는 사본은 그대로 남습니다.
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = 제거한 후 표시되는 알림에서 몇 초 동안 실행 취소할 수 있습니다. 그 후에는 복원할 수 없습니다. 서재의 공간을 확보하면 책의 데이터가 디스크에서 삭제됩니다.
many-remove-button = { $books } 제거
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = { $count ->
   *[other] 책 { $shown }권
}을 제거했습니다.

### The sheet "Edit details of many books".

many-title = { $books }의 세부 정보 편집
# The books after the first covers: "and 7 more".
many-more = 외 { $count }권
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }, { $second } 외 { $others ->
   *[other] { $others }명
}
# The status while the app reads the details.
many-reading = 세부 정보 읽는 중
many-authors = 저자
many-genres = 장르
many-tags = 태그
many-series = 시리즈
many-number = 시리즈 번호
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = 순서대로 번호 매기기
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = 시작 번호
many-publisher = 출판사
many-published = 출판일
many-language = 언어
many-section = 3D 서재 구역
# The modes of a list field.
many-mode-replace = 다음으로 바꾸기
many-mode-add = 추가
many-mode-remove = 제거
# The placeholders of the fields.
many-mixed = 여러 값
many-add-author = 저자 추가
many-add-genre = 장르 추가
many-add-tag = 태그 추가
many-not-set = 지정 안 됨
many-automatic = 자동
# The second line of Automatic in the section menu.
many-automatic-line = 장르 및 태그 기준
# The line under a changed field: "Was Mixed values · Undo".
many-was = 이전 값
many-undo = 실행 취소
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] 각 책의 다른 저자는 유지됩니다.
    [genres] 각 책의 다른 장르는 유지됩니다.
   *[tags] 각 책의 다른 태그는 유지됩니다.
}
many-was-remove = 이 값이 있는 각 책에서 제거됩니다.
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = { $from }~{ $last }, 서재의 순서대로: { $order }
many-changes = { $count ->
    [0] 변경 사항 없음.
   *[other] 변경 사항 { $count }개.
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
   *[other] 이 중 { $count }권은 { $kind }에 있습니다. 다시 보낼 때까지 이전 세부 정보가 유지됩니다.
}
many-save = { $books } 저장
# The status while the app saves.
many-saving = 세부 정보 저장 중
many-nothing-changed = 변경된 내용이 없습니다.
many-saved = { $count ->
   *[other] 책 { $shown }권
}을 저장했습니다.

### The alert of Cancel with changes.

many-discard-title = { $count ->
   *[other] 변경 사항 { $count }개를 폐기하겠습니까?
}
# The fields in the text of the alert.
many-field-authors = 저자
many-field-series = 시리즈
many-field-number = 시리즈 번호
many-field-publisher = 출판사
many-field-published = 출판일
many-field-language = 언어
many-field-genres = 장르
many-field-tags = 태그
many-field-section = 3D 서재 구역
many-fields-others = { $first }, { $second } 외 { $others ->
   *[other] 필드 { $others }개
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields }이(가) { $number ->
   *[other] 이전 값으로 돌아갑니다.
}
many-keep-editing = 계속 편집
many-discard = 변경 사항 폐기

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }, 여러 값
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = 시작 번호(비워 두면 1)
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = { $field } 변경 실행 취소
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
