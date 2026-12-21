## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = 세부 정보 편집
edit-fetch-metadata = 세부 정보 받아오기
# The status while the app fetches.
edit-fetching-metadata = 세부 정보 받아오는 중
edit-cancel = 취소
# The status while the app saves.
edit-saving = 세부 정보 저장 중

### The labels and the placeholders of the fields.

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
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = 지정 안 됨
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = 먼저 단어 수 세기
edit-placeholder-description = 설명 없음
edit-placeholder-author = 저자 추가
edit-placeholder-genre = 장르 추가
edit-placeholder-tag = 태그 추가
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = Return 키를 누르면 이름이 추가됩니다. Tab 키를 눌러도 추가되고, 다음 항목으로 이동합니다.
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = { $name } 제거
edit-not-set = 지정 안 됨
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = 자동
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = 자동({ $section })
# The second line of Automatic in the section menu.
edit-automatic-line = 장르 및 태그 기준
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = 단어 수 기준 { $pages }
# The note under the page count.
edit-note-word-count = 단어 수 기준

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = 추가 세부 정보
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = 추가 세부 정보 · { $count ->
   *[other] 변경 사항 { $count }개
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = 추가 세부 정보, { $count ->
   *[other] 변경 사항 { $count }개
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = 이전 값
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = { $names } 추가됨
edit-undo = 실행 취소

### The voice.

edit-voice-note = 책을 읽어 주고 찾아본 단어를 읽어 줍니다.
edit-system-voice = 시스템 음성
# A voice with its region: "English (Australia)".
edit-voice-name = { $language }({ $region })
# The regions of the voices.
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
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = 자동 · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = 작품 배경 기준
# The spelling of the text, for example "colour" or "color".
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
# The items of the Voice menu.
edit-voice-automatic = 자동 · { $voice }
edit-voice-line-settings = 설정의 { $language } 음성
edit-voice-line-accent = 책과 가장 가까운 억양
edit-voice-line-none = { $system ->
    [mac] 아직 이 Mac에 { $language } 음성 없음
   *[other] 아직 이 컴퓨터에 { $language } 음성 없음
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = 찾아본 단어에만 사용 · { $accent }

### The cover and the spine.

edit-change-cover = 표지 변경
edit-choose-image = 이미지 선택…
# The button of the file dialog.
edit-choose-prompt = 선택
edit-paste-image = 이미지 붙여넣기
edit-clipboard-no-image = 클립보드에 이미지가 없습니다.
edit-cover-from-file = 책 파일의 표지 사용
edit-fetch-cover = 표지 받아오기
edit-cover-from-open-library = Open Library에서
edit-cover-from-google = Google Books에서
# The status while the app fetches a cover.
edit-fetching-cover = 표지 받아오는 중
edit-remove-cover = 표지 제거
edit-no-cover = 표지 없음
edit-new-cover = 새 표지
# The source has no-break spaces: "New cover · Open Library".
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

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = { $sources }에서 받아온 새 정보가 없습니다.
edit-fetch-nothing-new-line = 필드의 값은 그대로 유지됩니다.
edit-fetched = { $sources }에서 받아왔습니다. { $count ->
   *[other] 필드 { $count }개를 변경했습니다
}.
edit-fetched-line = 변경 사항을 확인하고 원하지 않는 변경은 실행 취소한 다음 저장하십시오. 받아오기로 태그가 변경되지는 않습니다.

### The foot of the sheet.

edit-summary = { $count ->
    [0] 변경 사항 없음
   *[other] 변경 사항 { $count }개
}
# The kind is the kind of the device: "Kobo".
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

### The alert of Cancel with changes.

edit-discard-title = { $count ->
   *[other] 변경 사항 { $count }개를 폐기하겠습니까?
}
# The fields in the text of the alert.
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
# Another identifier: "the Goodreads ID".
edit-field-identifier = { $scheme } ID
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = 식별자, { $scheme }
edit-fields-others = { $first }, { $second } 외 { $others ->
   *[other] 필드 { $others }개
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields }{ $number ->
   *[other] 이(가) 이전 값으로 돌아갑니다.
}
edit-keep-editing = 계속 편집
edit-discard = 변경 사항 폐기

### What a screen reader hears in the sheet. The sheet shows these texts in other words,
### or not at all.

# The name of a field with the note under it: "Pages (From the word count)".
edit-label-with-note = { $label }({ $note })
# A field that opens a menu says its label and its value: "Language: English".
edit-choice-spoken = { $label }: { $value }
# The value of the Voice field with where the voice comes from: "Heart, Automatic · from
# the spelling".
edit-voice-spoken = { $voice }, { $note }
# The name of an Undo. "field" is a text of edit-field-*: "Undo the change of the title".
edit-undo-spoken = { $field } 변경 실행 취소
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = 이전 값 { $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = { $names } 추가됨
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = { $field }에 { $name }을(를) 추가했습니다
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = { $field }에서 { $name }을(를) 제거했습니다
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title } { $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] 저자 { $count }명 중 { $index }번째
    [genres] 장르 { $count }개 중 { $index }번째
   *[tags] 태그 { $count }개 중 { $index }번째
}
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = 비워 두면 1
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved } 시리즈 번호는 { $number }입니다.
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = 세부 정보 편집: { $title }, { $authors } 지음
edit-dialog-spoken-no-author = 세부 정보 편집: { $title }
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = 리더가 닫혔습니다. 책 페이지 위에 세부 정보 편집이 열립니다.
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = 필드에서 Return 키를 누르면 저장됩니다. 설명 다음의 “추가 세부 정보”는 다른 필드를 보여 줍니다. “저장” 다음에 Tab 키를 누르면 세부 정보 받아오기, 표지 순으로 이동합니다.
