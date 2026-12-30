notebook-format-markdown = Markdown
notebook-format-plain-text = 일반 텍스트
notebook-export-file = { $title } - 하이라이트.{ $extension }
notebook-untitled = 제목 없음
notebook-word-in-book = , { $title }에서

notebook-title = 노트
notebook-tab-highlights = 하이라이트
notebook-tab-words = 내 단어장
notebook-search-highlights = 하이라이트 및 메모 검색
notebook-search-words = 내 단어장 검색
notebook-export = 내보내기
notebook-exported = 내보냈습니다.
notebook-exported-file = “{ $file }”을(를) 내보냈습니다.
notebook-show-in-folder = { $system ->
    [mac] Finder에서 보기
    [windows] 파일 탐색기에서 보기
   *[other] 폴더에서 보기
}
notebook-exported-spoken = “{ $file }”을(를) { $folder }에 저장했습니다.
notebook-export-chooser-opens = { $folder }에서 파일 선택 윈도우를 여는 중…
notebook-could-not-save = 파일을 저장하지 못했습니다. 다른 폴더를 선택한 다음 다시 시도하십시오.
notebook-copy-all-highlights = 모두 복사
notebook-open-book = 책 열기
notebook-opening-book = 책 여는 중
notebook-not-offline = 이 책은 오프라인으로 사용할 수 없습니다. 서재에 다시 접속되면 열립니다.

notebook-book-line = { $highlights ->
   *[other] 하이라이트 { $highlights }개
}
notebook-book-line-with-notes = { $highlights ->
   *[other] 하이라이트 { $highlights }개
} · { $notes ->
   *[other] 메모 { $notes }개
}
notebook-chip-all = 전체 { $count }
notebook-source-this-mac = { $system ->
    [mac] 이 Mac
   *[other] 이 컴퓨터
}
notebook-from-a-kobo = { $maker }
notebook-unplaced = { $system ->
    [mac] 이 하이라이트는 { $from }에서 온 것입니다. 이 Mac에 있는 사본은 다른 판이어서 해당 텍스트가 없으므로 페이지와 앞뒤 문맥이 없습니다. 하이라이트는 노트와 기기에 그대로 남아 있습니다.
   *[other] 이 하이라이트는 { $from }에서 온 것입니다. 이 컴퓨터에 있는 사본은 다른 판이어서 해당 텍스트가 없으므로 페이지와 앞뒤 문맥이 없습니다. 하이라이트는 노트와 기기에 그대로 남아 있습니다.
}
notebook-unplaced-tolino = 이 하이라이트는 Tolino에서 온 것입니다. notes.txt 파일에는 책 속 위치가 없고, 표시된 텍스트도 책에서 한 곳으로 특정되지 않으므로 페이지와 앞뒤 문맥이 없습니다. 하이라이트는 노트에 그대로 남아 있습니다.
notebook-matches = { $count ->
   *[other] 일치 항목 { $count }개
}
notebook-no-hits = “{ $query }”을(를) 포함한 하이라이트 또는 메모가 없습니다.
notebook-no-highlights-yet = 아직 하이라이트가 없습니다. 리더에서 하이라이트하거나 기기를 동기화하십시오.
notebook-loading = 불러오는 중…
notebook-highlights-not-loaded = 하이라이트를 불러오지 못했습니다
notebook-try-again = 다시 시도
notebook-highlight-spoken = { $colour } 하이라이트
notebook-highlight-spoken-page = { $colour } 하이라이트, { $page }
notebook-highlight-spoken-note = { $highlight }. 메모: { $note }
notebook-page-spoken = { $page }페이지
notebook-page-estimated-spoken = 약 { $page }페이지
notebook-percent-spoken = 약 { $percent }% 위치
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = 위쪽 및 아래쪽 화살표 키로 하이라이트 사이를 이동하고, Return 키를 누르면 동작으로 이동합니다.
notebook-highlight-start = { $start }…
notebook-highlight-action = { $action }: “{ $highlight }”
notebook-export-format = { $format }…
notebook-export-count = { $count ->
   *[other] 하이라이트 { $count }개 내보내기
}
notebook-highlight-colour = 색상: { $colour }
notebook-colour-menu = 색상
notebook-book-first-row = { $highlight } Shift+Tab 키를 누르면 노트에서 열기, 내보내기 및 모두 복사로 이동합니다.

notebook-words = { $count ->
   *[other] 단어 { $count }개
}
notebook-all-words = { $count ->
   *[other] 단어 { $count }개
} · 모든 서재
notebook-all-books = 모든 책
notebook-words-loading = 불러오는 중…
notebook-words-not-loaded = 단어를 불러오지 못했습니다
notebook-no-words-yet = 아직 단어가 없습니다
notebook-no-words-help = 리더에서 단어를 길게 눌러 찾아본 다음 내 단어장에 저장하십시오.
notebook-no-words-help-sync = 리더에서 단어를 길게 눌러 찾아본 다음 내 단어장에 저장하십시오. Kobo 또는 Kindle에 저장한 단어는 동기화할 때 들어옵니다. 동기화 페이지에서 기기 → { -brand-name } 방향을 검토하십시오.
notebook-go-to-sync = 동기화로 이동
notebook-no-words-hold = “{ $query }”을(를) 포함한 단어가 없습니다.
notebook-words-order = 최신순 · 단어를 클릭하면 전체 항목을 볼 수 있습니다
notebook-copy-all-words = 모두 복사
notebook-term-in-book = { $title }에서
notebook-no-entry = { $system ->
    [mac] 이 Mac의 사전에 항목이 없습니다.
   *[other] 이 컴퓨터의 사전에 항목이 없습니다.
}
notebook-no-dictionary = 준비된 사전이 없습니다. 설정 › 읽기 › 찾아보기에서 사전을 다운로드하십시오.
notebook-remove-words = { $count ->
    [0] 제거
    [1] 제거
   *[other] 단어 { $count }개 제거
}
notebook-remove-words-name = { $count ->
    [0] { $word } 제거
    [1] { $word } 제거
   *[other] { $word } 단어 { $count }개 제거
}
notebook-word-remove-keys = Tab 키를 누르면 { $remove }로 이동합니다.
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
    [1] 내 단어장에서 { $word }을(를) 제거했습니다.
   *[other] 내 단어장에서 { $word } 단어 { $count }개를 제거했습니다.
}
notebook-not-exported = 하이라이트를 내보내지 못했습니다. { $reason }
notebook-word-not-spoken = 단어를 읽어 주지 못했습니다. { $reason }
notebook-words-not-loaded-reason = 단어를 불러오지 못했습니다. { $reason }
