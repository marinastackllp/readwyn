listen-narration = 내레이션
listen-narration-source = 책에 포함됨
listen-narration-line = 내레이션 · 책에 포함됨
listen-narration-spoken = 내레이션, 책에 포함됨
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
listen-voice-automatic = { $voice }(자동)

listen-getting-ready = 준비 중 · { $percent }%
listen-download = 다운로드
listen-try-again = 다시 시도
listen-no-voices = 아직 { $language } 음성이 없습니다.
listen-credit = { $voices }: { $source }, 라이선스:{ " " }
listen-credit-end = .
listen-picker-title = { $language } 음성
listen-picker-note = { $language } 책은 체크 표시된 음성을 사용합니다. 책마다 세부 정보 편집에서 고유한 음성을 지정할 수 있습니다.
listen-picker-note-book = { $language } 책은 체크 표시된 음성을 사용하며, “{ $title }”도 마찬가지입니다. 책마다 세부 정보 편집에서 고유한 음성을 지정할 수 있습니다.
listen-picker-note-own-voice = { $language } 책은 체크 표시된 음성을 사용합니다. “{ $title }”에는 고유한 음성 { $voice }이(가) 있으며, 재생 막대의 음성 메뉴에서 변경할 수 있습니다.
listen-picker-voice-reads = 지금은 { $voice } 음성이 “{ $title }”을(를) 읽습니다.
listen-picker-narration-plays = “{ $title }”은(는) 책에 포함된 내레이션을 재생합니다.
listen-natural-note = { $size } · { $languages }도 추가됨
listen-standard-note = 음성당 { $sizes }
listen-prepares-ahead = { $system ->
    [mac] 이 Mac에서는 느림: 준비하는 동안 일시 정지할 수 있음
   *[other] 이 컴퓨터에서는 느림: 준비하는 동안 일시 정지할 수 있음
}
listen-speak-note = { $system ->
    [mac] 네트워크 연결 없이 이 Mac에서 책을 읽어 줍니다.
   *[other] 네트워크 연결 없이 이 컴퓨터에서 책을 읽어 줍니다.
}
listen-words-note = 찾아본 단어에도 이 음성을 사용합니다. 음성이 없으면 시스템 음성을 사용합니다. 독일어 단어나 짧은 구에는 항상 시스템 음성을 사용합니다.

listen-chapter-left-under-minute = 챕터 1분 미만 남음
listen-chapter-left-hours = 챕터 { $hours }시간 { $minutes }분 남음
listen-chapter-left-minutes = 챕터 { $minutes }분 남음
listen-preparing = 음성 준비 중…
listen-offer-title = { $quality ->
    [natural] 자연스러운 { $language } 음성으로 듣겠습니까?
   *[standard] 표준 { $language } 음성으로 듣겠습니까?
}
listen-offer-note = { $system ->
    [mac] 네트워크 연결 없이 이 Mac에서 읽어 줍니다.
   *[other] 네트워크 연결 없이 이 컴퓨터에서 읽어 줍니다.
}
listen-offer-note-adds = { $system ->
    [mac] 네트워크 연결 없이 이 Mac에서 읽어 주며, { $languages }도 추가됩니다.
   *[other] 네트워크 연결 없이 이 컴퓨터에서 읽어 주며, { $languages }도 추가됩니다.
}
listen-downloading-title = { $quality ->
    [natural] 자연스러운 { $language } 음성 다운로드 중
   *[standard] 표준 { $language } 음성 다운로드 중
}

listen-audiobook-creating = 오디오북 생성 중 · { $percent }%
listen-audiobook-starting = 시작 중…
listen-audiobook-left-hours = 약 { $hours }시간 남음
listen-audiobook-left-minutes = 약 { $minutes }분 남음
listen-audiobook-stopped = { $percent ->
    [0] 오디오북 생성이 시작 직후 중단됨
   *[other] 오디오북 생성이 { $percent }%에서 중단됨
}
listen-audiobook-stopped-note = 지금까지 만든 오디오는 보관됩니다.
listen-audiobook-continue = 계속
listen-audiobook-ready = 오디오북 준비됨 · { $size }
listen-audiobook-creating-spoken = 오디오북 생성 중
listen-audiobook-ready-spoken = 책 전체의 오디오북이 준비되었습니다: { $size }. 리더의 듣기 버튼을 누르면 재생됩니다.
listen-audiobook-ready-of = “{ $title }”의 오디오북이 준비되었습니다: { $size }. 이 책을 리더에서 열고 듣기 버튼을 누르면 재생됩니다.
listen-audiobook-failed-of = “{ $title }”의 오디오북을 생성하지 못했습니다. { $reason }
listen-audiobook-ready-note = { -brand-name }에서만 재생되며, 다른 앱에서는 재생되지 않습니다.
listen-audiobook-voice-note = 오디오북은 { $voice } 음성으로만 재생됩니다. 다른 음성은 오디오북 없이 읽어 줍니다.
listen-read-by = 읽는 음성: { $voice }
listen-voice-spoken = 음성: { $voice }
listen-voice-automatic-spoken = 음성: { $voice }(자동)
listen-create-audiobook-spoken = { $label }, { $line }
listen-first-download-voice = 먼저 설정에서 음성을 다운로드하십시오
listen-create-audiobook-ask = 오디오북 생성…
listen-create-audiobook = 오디오북 생성
listen-audiobook-remove-title = “{ $title }”의 오디오북을 제거하겠습니까?
listen-audiobook-remove-text = { $system ->
    [mac] 오디오북 { $size }가 이 Mac에서 제거됩니다. 오디오북은 다시 생성할 수 있습니다.
   *[other] 오디오북 { $size }가 이 컴퓨터에서 제거됩니다. 오디오북은 다시 생성할 수 있습니다.
}
listen-audiobook-stop = 중단
listen-audiobook-listen = 리더에서 듣기
listen-audiobook-remove = 제거…
listen-audiobook-alert-remove = 오디오북 제거
listen-audiobook-alert-cancel = 취소
listen-voice-sheet-title = 오디오북 생성
listen-voice-sheet-note = { -brand-name }이 이 음성으로 책 전체를 미리 읽어 두므로, 리더의 “듣기”가 오프라인에서도 바로 재생됩니다. 오디오북은 { -brand-name }에서만 재생됩니다. 이 책은 리더에서도 이 음성을 사용합니다.
listen-voice-sheet-note-kept = { -brand-name }이 이 음성으로 책 전체를 미리 읽어 두므로, 리더의 “듣기”가 오프라인에서도 바로 재생됩니다. 오디오북은 { -brand-name }에서만 재생됩니다. 이 책은 리더에서도 이 음성을 사용합니다. 다른 음성을 선택하면 오디오북을 처음부터 다시 생성하며, { $voice } 음성으로 만든 { $percent }%는 삭제됩니다.
listen-voice-sheet-other = 다른 음성: 설정 › 읽기 › 듣기.
listen-voice-sheet-cancel = 취소
listen-voice-sheet-create = 오디오북 생성
listen-voice-sheet-spoken = { $book }. 오디오북을 읽어 주는 음성입니다. 이 책은 리더에서도 이 음성을 사용합니다. 오디오북에는 책 전체가 담깁니다. 화살표 키로 음성을 선택합니다. 다른 음성: 설정 › 읽기 › 듣기.
listen-voice-sheet-create-spoken = 체크 표시된 음성으로 책 전체의 오디오북을 생성합니다.

listen-picker-stop = 중단
listen-picker-remove-ask = { $size }를 제거하겠습니까?
listen-picker-cancel = 취소
listen-picker-remove = 제거
listen-picker-remove-group = { $quality ->
    [natural] 자연스러운 음성 제거…
   *[standard] 표준 음성 제거…
}
listen-picker-remove-voice = { $voice } 제거…
listen-voices-not-removed = 음성을 제거하지 못했습니다. { $reason }
listen-language-not-added = 언어를 추가하지 못했습니다. { $reason }
listen-audiobook-not-removed = 오디오북을 제거하지 못했습니다. { $reason }
listen-picker-ready = 준비됨
listen-picker-stop-sample = 샘플 중단
listen-picker-play-sample = 샘플 재생
listen-picker-stop-sample-spoken = { $voice } 샘플 중단
listen-picker-play-sample-spoken = { $voice } 샘플 재생
listen-picker-voice-spoken = { $voice }, { $accent }
listen-picker-voice-not-ready = 아직 다운로드되지 않았습니다. Tab 키를 누르면 다운로드 버튼으로 이동합니다.
listen-picker-download-voice-spoken = { $voice } 다운로드, { $size }
listen-picker-try-again-voice-spoken = { $voice } 다운로드 다시 시도
listen-picker-note-spoken = 책에 고유한 음성이 없으면 { $language } 책은 { $voice }, { $accent } 음성을 사용합니다.
listen-picker-note-none-spoken = 아직 준비된 { $language } 음성이 없습니다.
listen-picker-keys-spoken = 위쪽 및 아래쪽 화살표 키로 음성 사이를 이동하고, Space 키로 음성을 선택합니다. 음성 앞의 버튼을 누르면 샘플을 재생합니다.
listen-picker-automatic-spoken = 여기에서 음성을 선택하기 전까지는 다른 철자를 쓰는 책에 그 억양의 음성이 지정됩니다.
listen-picker-natural-spoken = 자연스러운 음성: { $size } 한 번 다운로드, { $languages }도 추가됨
listen-picker-natural-alone-spoken = 자연스러운 음성: { $size } 한 번 다운로드
listen-picker-standard-spoken = 표준 음성: 음성당 { $sizes }
listen-picker-natural-ready-spoken = 자연스러운 음성: 준비됨
listen-picker-done = 완료
listen-audiobook-not-made = 오디오북을 생성하지 못했습니다. { $reason }
listen-audiobook-not-stopped = 오디오북 생성을 중단하지 못했습니다. { $reason }
listen-audiobook-not-loaded = { -brand-name }이 오디오북을 확인하지 못했습니다. { $reason }
listen-sample-not-played = 샘플을 재생하지 못했습니다. { $reason }
listen-sample-not-stopped = 샘플을 중단하지 못했습니다. { $reason }
listen-voices-not-loaded = 음성을 불러오지 못했습니다. { $reason }
