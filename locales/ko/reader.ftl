reader-image-no-description = 설명이 없는 이미지

reader-page-document = 페이지
reader-scroll-document = 스크롤 보기

reader-math-part = { $words } { $role }

reader-track = 책에서의 위치

reader-page-line = { $page }/{ $total }페이지
reader-page-line-counting = { $page }/…페이지
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = { $total }페이지 중 { $page }페이지
reader-spoken-page-counting = { $page }페이지
reader-spoken-pages-of = { $total }페이지 중 { $first }페이지부터 { $last }페이지까지
reader-spoken-pages-counting = { $first }페이지부터 { $last }페이지까지
reader-spoken-place-in-view = { $view }: { $place }
reader-spoken-place-in-view-counting = { $view }: { $place }. 이 보기의 페이지 수를 다시 셉니다.
reader-pages-view = 페이지 보기
reader-spoken-place-caret = { $place }. 이 줄은 { $page }페이지에 있습니다.
reader-page-no-text = 이 페이지에 텍스트 없음
reader-page-images-no-text = { $count ->
   *[other] 이미지 { $count }장, 이 페이지에 텍스트 없음
}

reader-add-target-books = { $count ->
   *[other] 책 { $count }권
}
reader-add-to-library = { $library }에 추가
reader-file-place-not-saved = 읽던 위치가 저장되지 않음
reader-file-place-not-saved-until-add = 이 책을 추가하기 전에는 읽던 위치가 저장되지 않음
reader-file-no-highlights = 하이라이트를 보관하려면 책을 추가하십시오
reader-file-no-bookmark-tip = 책갈피를 보관하려면 책을 서재에 추가하십시오
reader-file-no-bookmarks = 책갈피를 보관하려면 책을 서재에 추가하십시오.
reader-opened-from-own = { $library }에서 열었습니다.
reader-opened-from-named = { $library }에서 열었습니다.
reader-opened-from = { $library } 서재에서 열었습니다.
reader-opened-at-device-place = { $device }의 읽던 위치에서 열었습니다.
reader-other-files = { $count ->
    [1] { -brand-name }은 한 번에 책 한 권만 엽니다. 나머지 파일은 열리지 않았습니다. 이 파일은 따로 여십시오.
   *[other] { -brand-name }은 한 번에 책 한 권만 엽니다. 나머지 파일 { $count }개는 열리지 않았습니다. 파일을 하나씩 따로 여십시오.
}

reader-pages-left-chapter = { $count ->
   *[other] 챕터 { $shown }페이지 남음
}
reader-pages-left-chapter-last = 챕터 마지막 페이지
reader-pages-left-book = { $count ->
   *[other] 책 { $shown }페이지 남음
}
reader-private-nothing-saved = 아무것도 저장되지 않음
reader-private-saved-page = 저장된 위치는 { $page }페이지로 유지됨
reader-private-saved-place = 저장된 위치는 그대로 유지됨
reader-back-to-place = { $place }로 돌아가기

reader-bookmark-page = { $page }페이지
reader-bookmark-page-here = { $page }페이지 · 이 페이지
reader-bookmark-here = 이 페이지
reader-bookmark-tip-private = 비공개 읽기 중에는 책갈피 없음
reader-bookmark-tip-remove = 책갈피 제거 · { $shortcut }
reader-bookmark-tip-add = 책갈피 추가 · { $shortcut }
reader-full-screen = 전체 화면
reader-full-screen-tip = 전체 화면 · { $shortcut }
reader-full-screen-exit = 전체 화면 종료
reader-full-screen-exit-tip = 전체 화면 종료 · { $shortcut }
reader-full-screen-spoken = 전체 화면입니다. 막대가 숨겨졌습니다. { $shortcut } 키를 누르면 전체 화면을 종료합니다.
reader-full-screen-left = 전체 화면을 종료했습니다.
reader-bookmark-marks-page = { $page }페이지에 책갈피를 추가합니다
reader-bookmarks-empty-private = 비공개 읽기는 책갈피를 저장하지 않습니다.
reader-bookmarks-empty-place = 이 위치에 책갈피를 추가하려면 { $shortcut } 키를 누르십시오.
reader-bookmarks-empty-page = 이 페이지에 책갈피를 추가하려면 { $shortcut } 키를 누르십시오.

reader-contents-page-here = { $page } · 현재 위치
reader-contents-here = 현재 위치

reader-find-no-matches = 일치 항목 없음
reader-find-position = { $current }/{ $count }
reader-find-matches = { $count ->
   *[other] 일치 항목 { $shown }개
}
reader-find-count = { $count ->
   *[other] 일치 항목 { $shown }개 · 대소문자 구분 없음, 단어 내부도 포함
}
reader-find-place-page = { $page }페이지

reader-lookup-download = { $name } 다운로드
reader-lookup-stop = 중단
reader-lookup-try-again = 다시 시도
reader-lookup-not-ready = 준비된 사전 없음
reader-lookup-downloading = { $name } 다운로드 중
reader-lookup-ready = { $name } 준비됨
reader-lookup-stop-spoken = { $name } 다운로드 중단
reader-lookup-getting-ready-spoken = { $name } 준비 중
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows에는 자체 사전이 없습니다.
   *[other] Linux에는 자체 사전이 없습니다.
}
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows에는 자체 사전이 없습니다. { $offer }
   *[other] Linux에는 자체 사전이 없습니다. { $offer }
}
reader-lookup-offer = { $name }은(는) 오프라인에서 작동합니다.
reader-lookup-offer-language = { $name }은(는) 오프라인에서 작동하는 { $language } 사전입니다.
reader-lookup-offer-size = { $name }은(는) 오프라인에서 작동합니다. 약 { $size }를 한 번만 다운로드합니다.
reader-lookup-offer-language-size = { $name }은(는) 오프라인에서 작동하는 { $language } 사전입니다. 약 { $size }를 한 번만 다운로드합니다.
reader-lookup-speaking-voice = 읽어 주는 중, { $voice }
reader-lookup-speaking = 읽어 주는 중

reader-footnote-title-label = 주석 { $label }
reader-footnote-title = 주석
reader-open-away = { $title }은(는) 오프라인으로 사용할 수 없습니다. 서재에 다시 접속되면 열립니다.
reader-open-away-no-title = 이 책은 오프라인으로 사용할 수 없습니다. 서재에 다시 접속되면 열립니다.
reader-key-selected = { $words }, 선택됨
reader-end-of-book = 책의 끝
reader-start-of-book = 책의 처음
reader-caret-cell = { $row }행, { $column }열
reader-caret-cell-header = { $row }행, { $column }열, { $header }
reader-caret-highlight = { $colour } 하이라이트
reader-caret-cell-highlight = { $cell }. { $highlight }
reader-look-up-label = “{ $text }” 찾아보기
reader-find-label = 책에서 “{ $text }” 찾기

reader-text-size = { $size } pt
reader-spacing-normal = 보통
reader-spacing-custom = 사용자 지정
reader-font-failed = “{ $name }”을(를) 추가할 수 없습니다. { $reason }

reader-private = 비공개 읽기 · 아무것도 저장되지 않음
reader-private-spoken = 비공개 읽기: 아무것도 저장되지 않음
reader-back-library = 서재
reader-back-library-tip = 서재로 돌아가기
reader-back-book-tip = 책으로 돌아가기
reader-back-book-spoken = { $title }(으)로 돌아가기
reader-back-book-spoken-tip = 이 책을 닫고 책을 열었던 곳으로 돌아갑니다
reader-aa = 가가
reader-contents = 목차
reader-find = 찾기
reader-find-tip = 이 책에서 찾기 { $shortcut }
reader-text = 텍스트
reader-text-tip = 텍스트 및 레이아웃
reader-contents-holds = 챕터 및 책갈피
reader-text-holds = 크기, 페이지 색상, 스타일, 서체, 간격 및 레이아웃
reader-keys-spoken = 위쪽 및 아래쪽 화살표 키로 한 줄씩 읽습니다. Page Down 키를 누르면 페이지를 넘깁니다. Tab 키를 누르면 다음 링크 또는 주석으로 이동하고, Return 키를 누르면 그곳으로 이동합니다. Shift 키와 화살표 키로 텍스트를 선택하고, { $word } 키로 단어를 선택합니다. { $start } 키를 누르면 책의 처음으로 이동하고, { $end } 키를 누르면 책의 끝으로 이동합니다. { $page } 키를 누르면 번호로 페이지를 찾아 이동합니다. { $menu } 키를 누르면 텍스트 메뉴를 엽니다. { $toolbar } 키를 누르면 도구 막대로 이동합니다. { $tab ->
    [highlights] { $highlights } 키를 누르면 이 책의 하이라이트를 엽니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
   *[none] F1 키를 누르면 이 키를 다시 알려 줍니다.
}
reader-previous-page = 이전 페이지
reader-next-page = 다음 페이지
reader-loading = 불러오는 중…

reader-contents-close = 닫기
reader-contents-close-spoken = 목차 패널 닫기
reader-contents-tab = 목차
reader-bookmarks-tab = 책갈피
reader-contents-no-match = 이 이름의 챕터 없음
reader-contents-filter-spoken = { $count ->
    [1] 챕터 1개: { $first }. 아래쪽 화살표 키를 누르면 이 챕터로 이동합니다.
   *[other] 챕터 { $count }개, 첫 번째 챕터: { $first }. 아래쪽 화살표 키를 누르면 이 챕터들로 이동합니다.
}
reader-contents-panel = 목차
reader-contents-tabs = 목차 및 책갈피
reader-contents-panel-spoken = 목차 탭과 책갈피 탭은 패널 맨 위에 있습니다.
reader-contents-row-page = { $title }, { $page }페이지
reader-contents-row-page-here = { $title }, { $page }페이지, 현재 위치
reader-contents-row-here = { $title }, 현재 위치
reader-contents-parts = { $title }의 하위 항목
reader-bookmarks-none = 아직 책갈피 없음
reader-bookmark-remove-tip = 책갈피 제거
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
reader-bookmark-row-remove-hint = Tab 키 또는 { $menu } 키를 누르면 제거 버튼으로 이동합니다.
reader-bookmark-row-described = { $passage }. { $hint }
reader-bookmark-row-described-ended = { $passage } { $hint }
reader-bookmark-removed = 책갈피 제거됨
reader-bookmark-remove-spoken = 책갈피 제거: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = 책갈피 제거: { $title }
reader-bookmark-added = 책갈피 추가됨
reader-bookmark-added-page = { $page }페이지에 책갈피 추가됨
reader-bookmark-added-spread = { $page }페이지부터 { $last }페이지까지의 펼침면에서 { $page }페이지 시작 부분에 책갈피 추가됨
reader-bookmarks-none-spoken = 아직 책갈피 없음. { $line }
reader-highlights-tab = 하이라이트
reader-highlights-tab-tip = 하이라이트 { $shortcut }
reader-contents-panel-highlights = 목차, 책갈피 및 하이라이트
reader-contents-tabs-highlights = 목차, 책갈피 및 하이라이트
reader-contents-panel-highlights-spoken = 목차, 책갈피 및 하이라이트 탭은 패널 맨 위에 있습니다.
reader-highlights-list = 이 책의 하이라이트
reader-highlight-row-spoken = { $colour } 하이라이트, { $chapter }, { $page }페이지: { $text }
reader-highlight-row-spoken-about = { $colour } 하이라이트, { $chapter }, 약 { $page }페이지: { $text }
reader-highlight-row-spoken-no-page = { $colour } 하이라이트, { $chapter }: { $text }
reader-highlight-row-spoken-note = { $row }. 메모: { $note }
reader-highlight-row-spoken-note-ended = { $row } 메모: { $note }
reader-highlight-row-keys = 위쪽 및 아래쪽 화살표 키로 하이라이트 사이를 이동합니다. Return 키를 누르면 하이라이트가 있는 페이지에서 색상, 메모, 복사 및 삭제와 함께 하이라이트를 표시합니다.
reader-highlight-row-keys-private = 위쪽 및 아래쪽 화살표 키로 하이라이트 사이를 이동합니다. Return 키를 누르면 하이라이트가 있는 페이지에서 하이라이트를 표시합니다.
reader-highlights-none = 아직 하이라이트 없음
reader-highlights-empty-line = 페이지에서 단어를 선택한 다음 색상을 선택하십시오.
reader-highlights-empty-private = 비공개 읽기는 하이라이트를 만들지 않습니다.
reader-highlights-none-spoken = 아직 하이라이트 없음. { $line }
reader-highlights-not-in-copy = { $count ->
   *[other] 이 사본에는 하이라이트 { $count }개가 없습니다
}
reader-highlights-not-loaded = 하이라이트를 불러오지 못했습니다
reader-highlights-not-loaded-spoken = 하이라이트를 불러오지 못했습니다. { $reason }
reader-highlights-try-again = 다시 시도
reader-highlights-export = 내보내기
reader-highlights-open-in-notebook = 노트에서 열기

reader-find-previous-tip = 이전 일치 항목 { $shortcut }
reader-find-next-tip = 다음 일치 항목 { $shortcut }
reader-find-done = 완료
reader-back-tip = 읽던 위치로 돌아가기 { $shortcut }
reader-back-spoken-tip = 읽던 위치로 돌아갑니다
reader-stay-here = 여기에 머무르기
reader-stay-spoken-tip = 다음에 책이 열릴 읽던 위치를 이 페이지로 지정합니다
reader-back-kept = 읽던 위치는 { $place }에 그대로 있습니다. 하단의 { $place }로 돌아가기 버튼과 여기에 머무르기 버튼으로 이동하려면 Escape 키를 누른 다음 Tab 키를 누르십시오.
reader-back-offered = { $place }에 있었습니다. 그 위치로 돌아가려면 { $shortcut } 키를 누르십시오.
reader-stayed = 이제 이 위치가 읽던 위치입니다
reader-find-spoken-match = 일치 항목 { $count }개 중 { $current }번째: { $context }
reader-find-spoken-position = 일치 항목 { $count }개 중 { $current }번째
reader-find-spoken-match-keys = { $total ->
    [1] 일치 항목 { $count }개 중 { $current }번째: { $context }. Return 키를 누르면 페이지에 표시합니다.
   *[other] 일치 항목 { $count }개 중 { $current }번째: { $context }. Return 키를 누르면 페이지에 표시하고, Return 키를 다시 누르거나 { $next } 키를 누르면 다음 일치 항목으로 이동합니다.
}
reader-find-spoken-position-keys = { $total ->
    [1] 일치 항목 { $count }개 중 { $current }번째. Return 키를 누르면 페이지에 표시합니다.
   *[other] 일치 항목 { $count }개 중 { $current }번째. Return 키를 누르면 페이지에 표시하고, Return 키를 다시 누르거나 { $next } 키를 누르면 다음 일치 항목으로 이동합니다.
}
reader-find-spoken-match-keys-ended = { $total ->
    [1] 일치 항목 { $count }개 중 { $current }번째: { $context } Return 키를 누르면 페이지에 표시합니다.
   *[other] 일치 항목 { $count }개 중 { $current }번째: { $context } Return 키를 누르면 페이지에 표시하고, Return 키를 다시 누르거나 { $next } 키를 누르면 다음 일치 항목으로 이동합니다.
}

reader-go-to-page-pages-tip = 페이지로 이동… { $shortcut } · 현재 텍스트 크기 기준 페이지
reader-go-to-page-title = 페이지로 이동
reader-go-to-page-field = 페이지
reader-go-to-page-go = 이동

reader-listen = 듣기
reader-listen-tip = 듣기 · 단어를 선택하면 거기부터 시작
reader-listen-stop-tip = 듣기 중단
reader-listen-back-to-voice = 음성 위치로 돌아가기
reader-listen-back-to-voice-tip = 읽고 있는 문장 보기
reader-listen-here = 여기부터 듣기
reader-listen-here-tip = 이 페이지 맨 위부터 듣기
reader-listen-no-voices = 아직 { $language } 음성이 없습니다.
reader-listen-close = 닫기
reader-listen-offer-stop = 중단
reader-listen-offer-voices = 음성…
reader-listen-offer-later = 지금 안 함
reader-listen-offer-try-again = 다시 시도
reader-listen-offer-download = 다운로드
reader-listen-pause-tip = 일시 정지 · Space
reader-listen-play-tip = 재생 · Space
reader-listen-ended = 책의 끝
reader-listen-started = { $voice }(으)로 듣는 중입니다. 재생 막대는 페이지 아래에 있으며, Tab 키를 누르면 페이지 번호 다음에 재생 막대로 이동합니다.
reader-listen-started-no-voice = 듣는 중입니다. 재생 막대는 페이지 아래에 있으며, Tab 키를 누르면 페이지 번호 다음에 재생 막대로 이동합니다.
reader-listen-chapter = 챕터: { $title }
reader-listen-previous = 이전 문장
reader-listen-next = 다음 문장
reader-listen-speed = 속도
reader-listen-voices = 음성…
reader-listen-player = 듣는 중
reader-listen-player-chapter-left = 듣는 중, { $chapter }, { $left }
reader-listen-player-chapter = 듣는 중, { $chapter }
reader-listen-player-left = 듣는 중, { $left }
reader-listen-speed-spoken = 속도, { $speed }
reader-listen-voice-spoken = 음성, { $voice }
reader-listen-voice-menu = 음성
reader-listen-voice-menu-book = 여기에서 선택한 음성이 이 책의 음성이 됩니다.
reader-listen-voice-automatic-tip = 이 책에는 고유한 음성이 없어 자동으로 { $voice }을(를) 선택했습니다. Return 키를 누르면 { $voice }이(가) 이 책의 음성이 됩니다.
reader-listen-spoken-tip = 녹음된 내레이션이 있으면 내레이션으로, 없으면 음성으로 책을 읽어 줍니다.

reader-lookup-phrases = 관용구
reader-lookup-derivatives = 파생어
reader-lookup-origin = 어원
reader-lookup-spoken-part = { $name }:
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }: { $text }
reader-lookup-spoken-sense-plain-label = { $label }: { $text }
reader-lookup-spoken-example = 예: { $example }
reader-lookup-spoken-parent = { $headword } 항목에서:
reader-lookup-spoken-phrase = { $term }: { $text }
reader-lookup-spoken-section = { $heading }: { $text }
reader-lookup-saved = 내 단어장에 있음
reader-lookup-save = 내 단어장에 저장
reader-lookup-unsave-tip = 내 단어장에서 제거
reader-lookup-looked-up = 찾아본 단어{ " " }
reader-lookup-no-entry = { $system ->
    [mac] 이 Mac의 사전에 항목이 없습니다.
   *[other] 이 컴퓨터의 사전에 항목이 없습니다.
}
reader-lookup-turn-on-more = 사전 › 설정에서 더 많은 사전을 켜십시오.
reader-lookup-settings-path = 설정 › 읽기 › 찾아보기
reader-lookup-listen-tip = 여기부터 듣기
reader-menu-highlight = 하이라이트
reader-menu-add-note = 메모 추가
reader-menu-edit-note = 메모 편집
reader-menu-copy = 복사
reader-menu-delete-highlight = 하이라이트 삭제
reader-menu-spoken = { $target }: “{ $text }”
reader-menu-spoken-long = { $target }, “{ $start }”부터 “{ $end }”까지
reader-menu-spoken-note = { $menu }, 메모 “{ $note }”
reader-menu-spoken-no-note-first = { $target }, 메모 없음: “{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, 메모 없음, “{ $start }”부터 “{ $end }”까지
reader-menu-target-selection = 선택 영역
reader-menu-target-highlight = 하이라이트
reader-menu-target-highlight-colour = { $colour } 하이라이트
reader-menu-add-note-colour-spoken = 메모 추가 또는 색상 변경
reader-menu-edit-note-colour-spoken = 메모 편집 또는 색상 변경
reader-menu-look-up-spoken = “{ $word }” 단어 찾아보기
reader-menu-no-text = 여기에 텍스트가 없습니다. Shift 키와 화살표 키로 텍스트를 선택한 다음 메뉴 키를 누르십시오.
reader-note-placeholder = 메모 입력
reader-find-placeholder = 책에서 검색
reader-contents-placeholder = 챕터 찾기

reader-highlight-colour = 색상
reader-highlight-popover = 하이라이트
reader-highlight-popover-spoken = Escape 키를 누르면 페이지로 돌아갑니다. 하이라이트는 유지됩니다.
reader-highlight-delete = 하이라이트 삭제
reader-highlight-copy = 복사
reader-highlight-add-note = 메모 추가
reader-highlight-edit-note = 메모 편집
reader-highlight-edit-note-tip = 메모 편집
reader-note-new-line = { $shortcut } 키로 줄 바꾸기
reader-note-editor-spoken = { $shortcut } 키로 줄을 바꿉니다. 하이라이트 색상은 메모 앞에 있습니다. { $back } 키를 두 번 누르십시오.
reader-note-cancel = 취소
reader-note-save = 메모 저장
reader-note-cancel-spoken-tip = 메모를 이전 상태로 둡니다. 새 색상은 이미 저장되었습니다.
reader-note-save-spoken-tip = 메모를 저장합니다. 새 색상은 이미 저장되었습니다.
reader-note-saved = 메모 저장됨
reader-highlight-saved-no-note = 메모 없이 하이라이트 저장됨
reader-highlight-colour-saved = 하이라이트가 이제 { $colour }입니다
reader-highlight-made = { $colour } 하이라이트 생성됨: “{ $text }”
reader-highlight-made-no-text = { $colour } 하이라이트 생성됨
reader-highlight-not-saved = 하이라이트를 저장하지 못했습니다. { $reason }
reader-highlight-colour-not-saved = 하이라이트 색상을 저장하지 못했습니다. { $reason }
reader-highlight-not-deleted = 하이라이트를 삭제하지 못했습니다. { $reason }
reader-highlight-not-restored = 하이라이트를 복원하지 못했습니다. { $reason }
reader-note-not-saved = 메모를 저장하지 못했습니다. { $reason }
reader-setting-not-saved = 설정을 저장하지 못했습니다. { $reason }
reader-font-not-removed = 서체를 제거하지 못했습니다. { $reason }
reader-bookmark-not-saved = 책갈피를 저장하지 못했습니다. { $reason }
reader-bookmark-not-removed = 책갈피를 제거하지 못했습니다. { $reason }
reader-word-not-saved = 단어를 저장하지 못했습니다. { $reason }
reader-word-not-removed = 단어를 제거하지 못했습니다. { $reason }
reader-place-not-saved = 읽던 위치를 저장하지 못했습니다. { $reason }
reader-chapter-not-loaded = 챕터를 불러오지 못했습니다. { $reason }
reader-word-not-looked-up = 단어를 사전에서 찾지 못했습니다. { $reason }
reader-search-stopped = 검색이 중단되었습니다. { $reason }
reader-listen-not-started = 듣기를 시작하지 못했습니다. { $reason }
reader-listen-not-stopped = 듣기를 중단하지 못했습니다. { $reason }
reader-listen-not-moved = 듣기 위치를 옮기지 못했습니다. { $reason }
reader-listen-voice-not-changed = 음성을 변경하지 못했습니다. { $reason }
reader-listen-not-followed = 페이지가 음성을 따라가지 못했습니다. { $reason }
reader-selection-add-note = 메모 추가
reader-selection-private = 비공개 읽기 중에는 하이라이트 없음
reader-selection-copy-tip = 복사 { $shortcut }
reader-selection-find = 책에서 찾기
reader-selection-look-up = 찾아보기 · 또는 단어 길게 누르기
reader-selection-listen = 여기부터 듣기
reader-footnote-go-to-note = 주석으로 이동
reader-picture-title = 이미지
reader-picture-opens = 이미지를 윈도우 전체에 표시합니다
reader-picture-back = 페이지로 돌아가기
reader-picture-back-tip = 페이지로 돌아가기 · Esc
reader-picture-fit = 다시 맞추기 · { $shortcut }
reader-picture-keys = Escape 키를 누르면 페이지로 돌아갑니다. { $larger } 키를 누르면 이미지를 확대하고, 화살표 키로 이미지를 움직입니다.
reader-notes-heading = 주석
reader-text-font = 서체
reader-text-spacing = 간격
reader-text-layout = 레이아웃
reader-text-add-font-prompt = 추가
reader-text-remove-font = 서체 제거
reader-text-add-font = 서체 추가…
reader-text-font-missing = 이 컴퓨터에 없음
reader-text-smaller = 텍스트 작게
reader-text-larger = 텍스트 크게
reader-text-page-colour = 페이지 색상
reader-text-choice-place-spoken = { $count }개 중 { $index }번째
reader-text-page-app-tip = 앱의 라이트 또는 다크 모양을 따름
reader-text-customize-row = 사용자 지정
reader-text-customize-title = 사용자 지정
reader-text-customize-spoken = 사용자 지정, 서체 { $font }, 보기 { $view }
reader-text-customize-tip = 서체, 간격 및 레이아웃을 엽니다.
reader-text-page = 페이지
reader-text-style = 스타일
reader-text-fonts-note = Atkinson은 저시력 사용자를 위해 만들어졌습니다. Lexend는 더 쉽게 읽을 수 있도록 만들어졌습니다.
reader-text-font-low-vision-spoken = 저시력 사용자를 위해 만들어짐, { $count }개 중 { $index }번째
reader-text-font-easier-reading-spoken = 더 쉽게 읽을 수 있도록 만들어짐, { $count }개 중 { $index }번째
reader-text-page-app-spoken = 앱의 라이트 또는 다크 테마를 따름, { $count }개 중 { $index }번째
reader-text-line = 줄
reader-text-letters = 문자
reader-text-words = 단어
reader-text-line-spoken = 줄 간격
reader-text-letters-spoken = 문자 간격
reader-text-words-spoken = 단어 간격
reader-text-view = 보기
reader-text-margins = 여백
reader-text-page-turn = 페이지 넘기기
reader-text-turn-spoken = 페이지 넘기기, { $turn }
reader-text-row-spoken = { $row }, { $summary }
reader-text-less-motion-fades = “동작 줄임”이 켜져 있어 페이지가 페이드됩니다.
reader-text-back = 텍스트
reader-text-back-spoken = 텍스트 및 레이아웃으로 돌아가기
reader-text-reset-to-style = { $style } 스타일로 재설정
reader-text-applies = { $system ->
    [mac] 이 Mac의 모든 책에 적용됩니다.
   *[other] 이 컴퓨터의 모든 책에 적용됩니다.
}
reader-text-customize-dialog-spoken = { $system ->
    [mac] 사용자 지정: 서체, 간격 및 레이아웃. 이 Mac의 모든 책에 적용됩니다.
   *[other] 사용자 지정: 서체, 간격 및 레이아웃. 이 컴퓨터의 모든 책에 적용됩니다.
}
reader-opening = 책 여는 중
reader-file-not-in-library = 서재에 없음
reader-file-not-in-library-tip = 책을 서재에 추가하기 전에는 아무것도 저장되지 않음
reader-add-menu-heading = 추가할 서재
reader-notice-dismiss = 닫기

reader-toc-section = 섹션 { $number }
