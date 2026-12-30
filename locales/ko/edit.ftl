edit-title = 세부 정보 편집
edit-fetch-metadata = 세부 정보 받아오기
edit-fetching-metadata = 세부 정보 받아오는 중
edit-cancel = 취소
edit-saving = 세부 정보 저장 중

edit-label-title = 제목
edit-authors = 저자
edit-genres = 장르
edit-tags = 태그
edit-label-series = 시리즈
edit-label-number = 시리즈 번호
edit-label-publisher = 출판사
edit-label-published = 출판일
edit-label-language = 언어
edit-label-pages = 페이지
edit-label-voice = 음성
edit-label-section = 3D 서재 구역
edit-label-description = 설명
edit-identifiers = 식별자
edit-identifiers-none = 식별자 없음
edit-add-identifier = 식별자 추가
edit-placeholder-title = 제목
edit-placeholder-none = 지정 안 됨
edit-placeholder-count-words = 먼저 단어 수 세기
edit-placeholder-description = 설명 없음
edit-placeholder-author = 저자 추가
edit-placeholder-genre = 장르 추가
edit-placeholder-tag = 태그 추가
edit-add-name-hint = Return 키를 누르면 이름이 추가됩니다. Tab 키를 눌러도 추가되고, 다음 항목으로 이동합니다.
edit-remove-name = { $name } 제거
edit-not-set = 지정 안 됨
edit-automatic = 자동
edit-section-automatic = 자동({ $section })
edit-automatic-line = 장르 및 태그 기준
edit-pages-from-word-count = 단어 수 기준 { $pages }
edit-note-word-count = 단어 수 기준

edit-more-details = 추가 세부 정보
edit-more-details-changes = 추가 세부 정보 · { $count ->
   *[other] 변경 사항 { $count }개
}
edit-more-details-changes-spoken = 추가 세부 정보, { $count ->
   *[other] 변경 사항 { $count }개
}

edit-was = 이전 값
edit-added = { $names } 추가됨
edit-undo = 실행 취소

edit-voice-note = 책을 읽어 주고 찾아본 단어를 읽어 줍니다.
edit-system-voice = 시스템 음성
edit-voice-name = { $language }({ $region })
edit-region-au = 오스트레일리아
edit-region-gb = 영국
edit-region-us = 미국
edit-region-ca = 캐나다
edit-region-in = 인도
edit-region-ie = 아일랜드
edit-region-nz = 뉴질랜드
edit-region-za = 남아프리카 공화국
edit-region-fr = 프랑스
edit-region-be = 벨기에
edit-region-ch = 스위스
edit-region-es = 스페인
edit-region-mx = 멕시코
edit-region-br = 브라질
edit-voice-automatic-from = 자동 · { $source }
edit-voice-from-setting = 작품 배경 기준
edit-voice-from-spelling = 철자 기준
edit-voice-from-isbn = ISBN 기준
edit-voice-from-publisher = 출판사 기준
edit-voice-from-language-tag = 언어 태그 기준
edit-voice-from-settings = 자동 · 설정 기준
edit-voice-automatic-none = { $system ->
    [mac] 자동 · 아직 이 Mac에 { $language } 음성 없음
   *[other] 자동 · 아직 이 컴퓨터에 { $language } 음성 없음
}
edit-voice-chosen = 직접 선택함
edit-voice-chosen-lookup = 직접 선택함 · 찾아본 단어에만 사용
edit-voice-automatic = 자동 · { $voice }
edit-voice-line-settings = 설정의 { $language } 음성
edit-voice-line-accent = 책과 가장 가까운 억양
edit-voice-line-none = { $system ->
    [mac] 아직 이 Mac에 { $language } 음성 없음
   *[other] 아직 이 컴퓨터에 { $language } 음성 없음
}
edit-voice-system-line = 찾아본 단어에만 사용 · { $accent }

edit-change-cover = 표지 변경
edit-choose-image = 이미지 선택…
edit-choose-prompt = 선택
edit-paste-image = 이미지 붙여넣기
edit-clipboard-no-image = 클립보드에 이미지가 없습니다.
edit-cover-from-file = 책 파일의 표지 사용
edit-fetch-cover = 표지 받아오기
edit-cover-from-open-library = Open Library에서
edit-cover-from-google = Google Books에서
edit-fetching-cover = 표지 받아오는 중
edit-remove-cover = 표지 제거
edit-no-cover = 표지 없음
edit-new-cover = 새 표지
edit-new-cover-from = 새 표지 · { $source }
edit-spine = 책등
edit-change-spine = 책등 변경
edit-spine-from-file = 책 파일의 책등 사용
edit-remove-spine = 책등 제거
edit-no-spine = 책등 이미지 없음
edit-new-spine = 새 책등
edit-spine-chosen = 선택한 이미지
edit-spine-book-file = 책 파일에서
edit-spine-from-cover = 표지로 만듦

edit-fetch-nothing-new = { $sources }에서 받아온 새 정보가 없습니다.
edit-fetch-nothing-new-line = 필드의 값은 그대로 유지됩니다.
edit-fetched = { $sources }에서 받아왔습니다. { $count ->
   *[other] 필드 { $count }개를 변경했습니다
}.
edit-fetched-line = 변경 사항을 확인하고 원하지 않는 변경은 실행 취소한 다음 저장하십시오. 받아오기로 태그가 변경되지는 않습니다.

edit-summary = { $count ->
    [0] 변경 사항 없음
   *[other] 변경 사항 { $count }개
}
edit-summary-device = { $count ->
   *[other] 변경 사항 { $count }개
} · { $kind }은(는) 책을 다시 보낼 때까지 이전 세부 정보를 보관합니다
edit-save = { $count ->
    [0] 저장
   *[other] 변경 사항 { $count }개 저장
}
edit-changes = { $count ->
    [0] 변경 사항 없음.
   *[other] 변경 사항 { $count }개.
}
edit-device-keeps = { $kind }은(는) 책을 다시 보낼 때까지 이전 세부 정보를 보관합니다.
edit-saved = { $count ->
    [0] 변경된 내용이 없습니다.
   *[other] 변경 사항 { $count }개를 저장했습니다.
}

edit-discard-title = { $count ->
   *[other] 변경 사항 { $count }개를 폐기하겠습니까?
}
edit-field-title = 제목
edit-field-authors = 저자
edit-field-series = 시리즈
edit-field-number = 시리즈 번호
edit-field-publisher = 출판사
edit-field-published = 출판일
edit-field-language = 언어
edit-field-pages = 페이지 수
edit-field-voice = 음성
edit-field-genres = 장르
edit-field-tags = 태그
edit-field-section = 3D 서재 구역
edit-field-description = 설명
edit-field-cover = 표지
edit-field-spine = 책등
edit-field-isbn = ISBN
edit-field-identifier = { $scheme } ID
edit-identifier-spoken = 식별자, { $scheme }
edit-fields-others = { $first }, { $second } 외 { $others ->
   *[other] 필드 { $others }개
}
edit-discard-text = { $fields }{ $number ->
   *[other] 이(가) 이전 값으로 돌아갑니다.
}
edit-keep-editing = 계속 편집
edit-discard = 변경 사항 폐기

edit-label-with-note = { $label }({ $note })
edit-choice-spoken = { $label }: { $value }
edit-voice-spoken = { $voice }, { $note }
edit-undo-spoken = { $field } 변경 실행 취소
edit-was-spoken = 이전 값 { $old }
edit-added-spoken = { $names } 추가됨
edit-name-added-spoken = { $field }에 { $name }을(를) 추가했습니다
edit-name-removed-spoken = { $field }에서 { $name }을(를) 제거했습니다
edit-fetched-spoken = { $title } { $line }
edit-name-place-spoken = { $kind ->
    [authors] 저자 { $count }명 중 { $index }번째
    [genres] 장르 { $count }개 중 { $index }번째
   *[tags] 태그 { $count }개 중 { $index }번째
}
edit-note-number-default = 비워 두면 1
edit-saved-with-number = { $saved } 시리즈 번호는 { $number }입니다.
edit-dialog-spoken = 세부 정보 편집: { $title }, { $authors } 지음
edit-dialog-spoken-no-author = 세부 정보 편집: { $title }
edit-reader-closed-spoken = 리더가 닫혔습니다. 책 페이지 위에 세부 정보 편집이 열립니다.
edit-dialog-keys = 필드에서 Return 키를 누르면 저장됩니다. 설명 다음의 “추가 세부 정보”는 다른 필드를 보여 줍니다. “저장” 다음에 Tab 키를 누르면 세부 정보 받아오기, 표지 순으로 이동합니다.
edit-not-saved = 세부 정보를 저장하지 못했습니다. { $reason }
edit-cover-not-loaded = 표지를 불러오지 못했습니다. { $reason }
edit-spine-not-loaded = 책등을 불러오지 못했습니다. { $reason }
