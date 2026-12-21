## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = 내레이션
# The note beside "Narration" in the voice menu.
listen-narration-source = 책에 포함됨
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = 내레이션 · 책에 포함됨
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = 내레이션, 책에 포함됨
# What a screen reader hears of a voice: its name, its accent, and its quality ("Emma,
# British, Natural"). The chip of the player bar shows "Emma · Natural", and the voice menu
# shows the name and the accent: the spoken name is the same everywhere.
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
# What a screen reader hears of the voice chip of the player bar and of its item in the
# voice menu if the book has no voice of its own: the voice that Automatic picked ("Heart,
# American, Natural"). The chip shows only the voice.
listen-voice-automatic = { $voice }(자동)

## Settings › Reading › Listen, the voice picker, and the credits (design/quire/SettingsSpeak.dc.html,
## design/quire/SettingsSpeakPicker.dc.html).

# The line of a download that the app makes ready after its bytes arrived. The code puts
# the quality of the voice and its separator before it ("Natural · ").
listen-getting-ready = 준비 중 · { $percent }%
# The button of a download that has not started, and of a download that failed.
listen-download = 다운로드
listen-try-again = 다시 시도
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = 아직 { $language } 음성이 없습니다.
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices }: { $source }, 라이선스:{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = .
# The title of the voice picker of a language.
listen-picker-title = { $language } 음성
listen-picker-note = { $language } 책은 체크 표시된 음성을 사용합니다. 책마다 세부 정보 편집에서 고유한 음성을 지정할 수 있습니다.
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too (design/quire/ReaderVoicePicker.dc.html).
listen-picker-note-book = { $language } 책은 체크 표시된 음성을 사용하며, “{ $title }”도 마찬가지입니다. 책마다 세부 정보 편집에서 고유한 음성을 지정할 수 있습니다.
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = { $language } 책은 체크 표시된 음성을 사용합니다. “{ $title }”에는 고유한 음성 { $voice }이(가) 있으며, 재생 막대의 음성 메뉴에서 변경할 수 있습니다.
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · { $languages }도 추가됨
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = 음성당 { $sizes }
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] 이 Mac에서는 느림: 준비하는 동안 일시 정지할 수 있음
   *[other] 이 컴퓨터에서는 느림: 준비하는 동안 일시 정지할 수 있음
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] 네트워크 연결 없이 이 Mac에서 책을 읽어 줍니다.
   *[other] 네트워크 연결 없이 이 컴퓨터에서 책을 읽어 줍니다.
}
# The note on looked-up words under the list.
listen-words-note = 찾아본 단어에도 이 음성을 사용합니다. 음성이 없으면 시스템 음성을 사용합니다.

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = 챕터 1분 미만 남음
listen-chapter-left-hours = 챕터 { $hours }시간 { $minutes }분 남음
listen-chapter-left-minutes = 챕터 { $minutes }분 남음
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = 음성 준비 중…
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] 자연스러운 { $language } 음성으로 듣겠습니까?
   *[standard] 표준 { $language } 음성으로 듣겠습니까?
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] 네트워크 연결 없이 이 Mac에서 읽어 줍니다.
   *[other] 네트워크 연결 없이 이 컴퓨터에서 읽어 줍니다.
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] 네트워크 연결 없이 이 Mac에서 읽어 주며, { $languages }도 추가됩니다.
   *[other] 네트워크 연결 없이 이 컴퓨터에서 읽어 주며, { $languages }도 추가됩니다.
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] 자연스러운 { $language } 음성 다운로드 중
   *[standard] 표준 { $language } 음성 다운로드 중
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = 오디오북 생성 중 · { $percent }%
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = 시작 중…
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = 약 { $hours }시간 남음
listen-audiobook-left-minutes = 약 { $minutes }분 남음
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] 오디오북 생성이 시작 직후 중단됨
   *[other] 오디오북 생성이 { $percent }%에서 중단됨
}
# The muted line under it.
listen-audiobook-stopped-note = 지금까지 만든 오디오는 보관됩니다.
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = 계속
listen-audiobook-ready = 오디오북 준비됨 · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = 오디오북 생성 중
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = 책 전체의 오디오북이 준비되었습니다: { $size }. 리더의 듣기 버튼을 누르면 재생됩니다.
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = “{ $title }”의 오디오북이 준비되었습니다: { $size }. 이 책을 리더에서 열고 듣기 버튼을 누르면 재생됩니다.
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = “{ $title }”의 오디오북을 생성하지 못했습니다. { $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = { -brand-name }에서만 재생되며, 다른 앱에서는 재생되지 않습니다.
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = 오디오북은 { $voice } 음성으로만 재생됩니다. 다른 음성은 오디오북 없이 읽어 줍니다.
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = 읽는 음성: { $voice }
# What a screen reader hears of that line: the voice, named as a voice ("Read by Heart"
# sounded like "by heart") with its spoken name ("Heart, American, Natural"), and if the
# book has no voice of its own, "(Automatic)" after the voice that Automatic picked, as
# Edit details says. The menu shows "Read by".
listen-voice-spoken = 음성: { $voice }
listen-voice-automatic-spoken = 음성: { $voice }(자동)
# The name of the item "Create audiobook" for a screen reader: its label (`$label`) and its
# second line (`$line`) in one name, as the other items of the menu say theirs.
listen-create-audiobook-spoken = { $label }, { $line }
# The line under "Create audiobook" if no voice of the language of the book is ready.
listen-first-download-voice = 먼저 설정에서 음성을 다운로드하십시오
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = 오디오북 생성…
listen-create-audiobook = 오디오북 생성
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = “{ $title }”의 오디오북을 제거하겠습니까?
listen-audiobook-remove-text = { $system ->
    [mac] 오디오북 { $size }가 이 Mac에서 제거됩니다. 오디오북은 다시 생성할 수 있습니다.
   *[other] 오디오북 { $size }가 이 컴퓨터에서 제거됩니다. 오디오북은 다시 생성할 수 있습니다.
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = 중단
listen-audiobook-listen = 리더에서 듣기
listen-audiobook-remove = 제거…
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = 오디오북 제거
listen-audiobook-alert-cancel = 취소
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = 오디오북 생성
listen-voice-sheet-note = { -brand-name }이 이 음성으로 책 전체를 미리 읽어 두므로, 리더의 “듣기”가 오프라인에서도 바로 재생됩니다. 오디오북은 { -brand-name }에서만 재생됩니다. 이 책은 리더에서도 이 음성을 사용합니다.
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = { -brand-name }이 이 음성으로 책 전체를 미리 읽어 두므로, 리더의 “듣기”가 오프라인에서도 바로 재생됩니다. 오디오북은 { -brand-name }에서만 재생됩니다. 이 책은 리더에서도 이 음성을 사용합니다. 다른 음성을 선택하면 오디오북을 처음부터 다시 생성하며, { $voice } 음성으로 만든 { $percent }%는 삭제됩니다.
listen-voice-sheet-other = 다른 음성: 설정 › 읽기 › 듣기.
listen-voice-sheet-cancel = 취소
listen-voice-sheet-create = 오디오북 생성
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }. 오디오북을 읽어 주는 음성입니다. 이 책은 리더에서도 이 음성을 사용합니다. 오디오북에는 책 전체가 담깁니다. 화살표 키로 음성을 선택합니다. 다른 음성: 설정 › 읽기 › 듣기.
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = 체크 표시된 음성으로 책 전체의 오디오북을 생성합니다.

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = 중단
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = { $size }를 제거하겠습니까?
listen-picker-cancel = 취소
listen-picker-remove = 제거
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] 자연스러운 음성 제거…
   *[standard] 표준 음성 제거…
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = { $voice } 제거…
# The mark of a group whose download is ready.
listen-picker-ready = 준비됨
# The tooltip of the play button of a voice.
listen-picker-stop-sample = 샘플 중단
listen-picker-play-sample = 샘플 재생
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = { $voice } 샘플 중단
listen-picker-play-sample-spoken = { $voice } 샘플 재생
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }, { $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = 아직 다운로드되지 않았습니다. Tab 키를 누르면 다운로드 버튼으로 이동합니다.
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = { $voice } 다운로드, { $size }
listen-picker-try-again-voice-spoken = { $voice } 다운로드 다시 시도
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = 책에 고유한 음성이 없으면 { $language } 책은 { $voice }, { $accent } 음성을 사용합니다.
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = 아직 준비된 { $language } 음성이 없습니다.
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = 위쪽 및 아래쪽 화살표 키로 음성 사이를 이동하고, Space 키로 음성을 선택합니다. 음성 앞의 버튼을 누르면 샘플을 재생합니다.
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = 여기에서 음성을 선택하기 전까지는 다른 철자를 쓰는 책에 그 억양의 음성이 지정됩니다.
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = 자연스러운 음성: { $size } 한 번 다운로드, { $languages }도 추가됨
listen-picker-natural-alone-spoken = 자연스러운 음성: { $size } 한 번 다운로드
listen-picker-standard-spoken = 표준 음성: 음성당 { $sizes }
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = 자연스러운 음성: 준비됨
listen-picker-done = 완료
