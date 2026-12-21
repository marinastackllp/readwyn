## Smart shelves: crates/ryn-ui/src/smart/, crates/ryn-view/src/smart/, the words of the
## rules of crates/ryn-api/src/smart.rs, and the boards LibrarySmartShelf*.dc.html of
## design/quire/.

### The fields and the conditions of a rule (crates/ryn-api/src/smart.rs).

smart-field-status = 상태
smart-field-pages = 페이지 수
smart-field-language = 언어
smart-field-author = 저자
smart-field-genre = 장르
smart-field-rating = 평점
smart-field-last-read = 최근 읽음
smart-field-date-added = 추가일
smart-field-tag = 태그
smart-field-shelf = 책장
smart-field-series = 시리즈
smart-field-format = 형식
# The conditions follow the field: "Rating is over 3".
smart-condition-is = 같음
smart-condition-is-not = 같지 않음
smart-condition-contains = 포함
smart-condition-is-under = 미만
smart-condition-is-over = 초과
smart-condition-in-last-days = 기간 이내
smart-condition-not-in-last-days = 기간 이내 아님
smart-condition-not-rated = 평점 없음
smart-condition-never = 읽은 적 없음

### The sheet of a smart shelf (crates/ryn-view/src/smart/, crates/ryn-ui/src/smart/).

smart-title-new = 새 스마트 책장
smart-title-edit = 스마트 책장 편집
# The line under the title.
smart-sheet-line = 책이 자동으로 이 책장에 들어오고 나갑니다.
# The title of the sheet of a shelf by hand, which the pencil of the shelf in the Filter
# menu opens (LibraryShelfEdit.dc.html). The sheet has only the name.
smart-title-shelf = 책장 편집
# The line under the title of the sheet of a shelf by hand: the user put each book on it.
smart-sheet-line-hand = 이 책장의 책은 직접 넣은 책입니다.
smart-name = 이름
smart-name-placeholder = 책장 이름 입력
smart-name-taken = 같은 이름의 책장이 있습니다. 다른 이름을 선택하십시오.
# The match line: "Books that match [all] of these rules". The menu of all and any is
# between the two texts.
smart-matching-before = 다음 규칙 중
smart-matching-after = 일치하는 책
# The match line for a screen reader, in the name of its choice: "Books that match all of
# these rules". The choice is "all" or "any".
smart-matching-spoken = { $matching ->
    [all] 다음 규칙에 모두 일치하는 책
    [any] 다음 규칙 중 하나 이상에 일치하는 책
   *[other] 다음 규칙 중 { $matching }에 일치하는 책
}
# The parts of a rule for a screen reader: "Rule 1, field: Status", "Rule 1, condition:
# is", "Rule 1, value: Choose a status". The value is the chosen value or the placeholder.
smart-rule-field-spoken = 규칙 { $number }, 필드: { $value }
smart-rule-condition-spoken = 규칙 { $number }, 조건: { $value }
smart-rule-value-spoken = 규칙 { $number }, 값: { $value }
# What a choice of a rule does, for a screen reader: it read as a plain push button with no
# hint of its other values.
smart-choice-description = 선택 항목 메뉴를 엽니다
# The field of a value that the reader types, for a screen reader: "Rule 2, value".
smart-rule-value-field-spoken = 규칙 { $number }, 값
# The button that removes a rule, for a screen reader: "Remove rule 2".
smart-remove-rule-spoken = 규칙 { $number } 제거
smart-add-rule = 규칙 추가
# A rule that this version cannot read.
smart-rule-unknown = 이 규칙은 더 새로운 버전의 { -brand-name }에서 만들어졌습니다. 여기서는 어떤 책과도 일치하지 않습니다.
# The menu of the values of a rule without a value.
smart-value-none = 아직 없음
# The status "none" in the values of a Status rule.
smart-no-status = 상태 없음
# The placeholders of the value of a rule.
smart-placeholder-days = 숫자
smart-placeholder-pages = 페이지 수
smart-placeholder-status = 상태 선택
smart-placeholder-language = 언어 선택
smart-placeholder-genre = 장르 선택
smart-placeholder-rating = 평점 선택
smart-placeholder-shelf = 책장 선택
smart-placeholder-format = 형식 선택
smart-placeholder-author = 이름
smart-placeholder-tag = 태그
smart-placeholder-series = 시리즈
# A value of the menu of the Rating rule, for whole stars: "1 star", "3 stars". "stars" and
# "count" are the number of stars.
smart-rating-stars = { $count ->
   *[other] 별 { $stars }개
}
# A value of the menu of the Rating rule with a half star: "½ star", "1½ stars", "3½ stars".
# "stars" is the number with "½". "whole" is the number of whole stars (0 for "½"), for the
# plural: French writes "1½ étoile", Polish "4½ gwiazdki".
smart-rating-stars-half = { $whole ->
   *[other] 별 { $stars }개
}
smart-save = 저장
smart-create = 책장 생성
smart-cancel = 취소
smart-delete = 책장 삭제…

### The panel of the books that match.

smart-panel-no-rules = 아직 규칙 없음
smart-panel-no-rules-line = 일치하는 책을 보려면 규칙을 추가하십시오.
smart-panel-none-complete = 아직 완성된 규칙 없음
smart-panel-none-complete-line = 일치하는 책을 보려면 규칙을 완성하십시오.
smart-panel-counting = 계산 중…
smart-panel-failed = 지금은 책을 셀 수 없습니다.
smart-panel-failed-line = 잠시 후 다시 시도하십시오.
smart-panel-no-match = 일치하는 책 없음
smart-panel-match = { $count ->
   *[other] 일치하는 책 { $shown }권
}
smart-panel-not-complete = { $count ->
   *[other] 규칙 { $count }개가 완성되지 않았습니다. 아직 계산에 포함되지 않습니다.
}
# The line under "23 books match": a Status rule of this shelf leaves out the books with
# the status Read, so a book that the reader finishes reading leaves this shelf. "Finish
# one" means "finish reading one of these books".
smart-panel-finishing-leaves = 다 읽은 책은 이 책장에서 빠집니다.
# Why no book matches.
smart-no-match = 책이 규칙에 일치하면 바로 이 책장에 들어옵니다.
smart-no-match-unknown = { $system ->
    [mac] 이 책장은 모든 규칙을 충족해야 하는데, 이 Mac에서 읽을 수 없는 규칙이 있습니다. { -brand-name }을 업데이트하거나 규칙을 변경하십시오.
   *[other] 이 책장은 모든 규칙을 충족해야 하는데, 이 컴퓨터에서 읽을 수 없는 규칙이 있습니다. { -brand-name }을 업데이트하거나 규칙을 변경하십시오.
}

### The alert of "Delete shelf…".

smart-delete-title = “{ $name }”을(를) 삭제하겠습니까?
smart-delete-message = { $count ->
    [0] 책은 서재에 그대로 남습니다.
   *[other] 책 { $shown }권은 서재에 그대로 남습니다.
} { $system ->
    [mac] 모든 Mac에서 이 책장만 삭제됩니다.
   *[other] 모든 컴퓨터에서 이 책장만 삭제됩니다.
} 이 작업은 실행 취소할 수 없습니다.
# The alert of "Delete shelf…" of a shelf by hand (LibraryShelfDelete.dc.html): every book
# goes off the shelf, and the shelf goes with the last one. $count is the number of books
# on the shelf, and $shown is that number as the app shows it ("1,200").
smart-delete-hand-message = { $system ->
    [mac] 모든 Mac에서
   *[other] 모든 컴퓨터에서
} { $count ->
    [0] 책이 이 책장에서 빠지지만 서재에는 그대로 남습니다
   *[other] 책 { $shown }권이 이 책장에서 빠지지만 서재에는 그대로 남습니다
}. 이 작업은 실행 취소할 수 없습니다.
smart-delete-confirm = 책장 삭제
