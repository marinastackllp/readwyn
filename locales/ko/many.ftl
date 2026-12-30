many-books = { $count ->
   *[other] 책 { $shown }권
}

many-selected = { $books } 선택됨
many-bar-spoken = 선택한 { $books }에 대한 동작
many-merge-hint = { $system ->
    [mac] ⌘-클릭으로 책을 더 선택한 다음 … › 책 한 권으로 병합…
   *[other] Ctrl+클릭으로 책을 더 선택한 다음 … › 책 한 권으로 병합…
}
many-bar-edit = 세부 정보 편집…
many-bar-shelf = 책장에 추가
many-bar-status = 상태
many-bar-remove = 제거…
many-bar-clear = 선택 해제
many-key-esc = Esc
many-selection-cleared = 선택 해제됨
many-status-heading = { $books }의 상태
many-status-set = { $books }의 상태를 { $status }(으)로 지정했습니다
many-no-status = 상태 없음
many-no-status-line = 책이 모든 상태 탭에서 빠집니다. 진행률은 유지됩니다.
many-reread-line = 100%인 책은 0%에서 새로 읽기 시작
many-shelves-heading = { $books }을 책장에 추가
many-shelf-share = 책 { $count }권 중 { $on }권
many-shelf-add = 추가
many-shelves-after = 책장 다음에는 새 책장 이름을 입력하는 필드인 새 책장과 추가 버튼이 있습니다. 마지막 책장에서 아래쪽 화살표 키를 누르면 이 필드로 이동합니다.
many-shelf-first-share = 책 { $count }권 중 { $on }권. 책장 다음에는 새 책장 이름을 입력하는 필드인 새 책장과 추가 버튼이 있습니다. 마지막 책장에서 아래쪽 화살표 키를 누르면 이 필드로 이동합니다.
many-shelf-added = { $books }을 { $shelf }에 추가했습니다
many-cancel = 취소

many-remove-title = { $library }에서 { $books }을 제거하겠습니까?
many-the-library = 서재
many-quoted-title = “{ $title }”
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
many-remove-copies-stay = { $kind }에 있는 사본은 그대로 남습니다.
many-remove-cant-undo = 제거한 후 표시되는 알림에서 몇 초 동안 실행 취소할 수 있습니다. 그 후에는 복원할 수 없습니다. 서재의 공간을 확보하면 책의 데이터가 디스크에서 삭제됩니다.
many-remove-button = { $books } 제거
many-removed = { $count ->
   *[other] 책 { $shown }권
}을 제거했습니다.

many-title = { $books }의 세부 정보 편집
many-more = 외 { $count }권
many-authors-others = { $first }, { $second } 외 { $others ->
   *[other] { $others }명
}
many-reading = 세부 정보 읽는 중
many-authors = 저자
many-genres = 장르
many-tags = 태그
many-series = 시리즈
many-number = 시리즈 번호
many-number-in-order = 순서대로 번호 매기기
many-number-from = 시작 번호
many-publisher = 출판사
many-published = 출판일
many-language = 언어
many-section = 3D 서재 구역
many-mode-replace = 다음으로 바꾸기
many-mode-add = 추가
many-mode-remove = 제거
many-mixed = 여러 값
many-add-author = 저자 추가
many-add-genre = 장르 추가
many-add-tag = 태그 추가
many-not-set = 지정 안 됨
many-automatic = 자동
many-automatic-line = 장르 및 태그 기준
many-was = 이전 값
many-undo = 실행 취소
many-was-add = { $field ->
    [authors] 각 책의 다른 저자는 유지됩니다.
    [genres] 각 책의 다른 장르는 유지됩니다.
   *[tags] 각 책의 다른 태그는 유지됩니다.
}
many-was-remove = 이 값이 있는 각 책에서 제거됩니다.
many-was-number = { $from }~{ $last }, 서재의 순서대로: { $order }
many-changes = { $count ->
    [0] 변경 사항 없음.
   *[other] 변경 사항 { $count }개.
}
many-on-device = { $count ->
   *[other] 이 중 { $count }권은 { $kind }에 있습니다. 다시 보낼 때까지 이전 세부 정보가 유지됩니다.
}
many-save = { $books } 저장
many-saving = 세부 정보 저장 중
many-nothing-changed = 변경된 내용이 없습니다.
many-saved = { $count ->
   *[other] 책 { $shown }권
}을 저장했습니다.

many-discard-title = { $count ->
   *[other] 변경 사항 { $count }개를 폐기하겠습니까?
}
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
many-discard-text = { $fields }이(가) { $number ->
   *[other] 이전 값으로 돌아갑니다.
}
many-keep-editing = 계속 편집
many-discard = 변경 사항 폐기

many-field-mixed-spoken = { $label }, 여러 값
many-from-spoken = 시작 번호(비워 두면 1)
many-undo-spoken = { $field } 변경 실행 취소
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
many-status-not-saved = 책의 상태를 저장하지 못했습니다. { $reason }
many-shelf-on-not-saved = 책을 { $shelf }에 추가하지 못했습니다. { $reason }
many-shelf-off-not-saved = 책을 { $shelf }에서 제거하지 못했습니다. { $reason }
many-details-not-loaded = 책들의 세부 정보를 불러오지 못했습니다. { $reason }
many-not-removed = 책을 제거하지 못했습니다. { $reason }
