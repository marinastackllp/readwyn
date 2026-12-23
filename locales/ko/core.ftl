## The messages of the core of the app: crates/ryn-core. A toast, a sheet, a report, or the
## state of a download shows each message.

### The downloads of the dictionaries, the voices, the 3D materials, and the accent icons.

# The state of a download that failed: "The download stopped: the connection was lost." The
# row of the download shows "Try again" beside it. $reason is one of the clauses
# core-download-* below, or core-icon-stopped.
core-download-stopped = 다운로드가 중단되었습니다: { $reason }.
core-download-unreachable = { $system ->
    [mac] 이 Mac에서 서버에 접속할 수 없습니다
   *[other] 이 컴퓨터에서 서버에 접속할 수 없습니다
}
core-download-busy = 서버가 현재 혼잡합니다. 1분 후에 다시 시도하십시오
core-download-server-answered = 서버가 파일을 보내지 않았습니다. 나중에 다시 시도하십시오
core-download-not-written = 이 컴퓨터에 파일을 기록할 수 없습니다
core-download-not-read = 다운로드한 파일을 읽을 수 없습니다
core-download-not-kept = 다운로드한 파일을 보관할 수 없습니다
core-download-lost = 연결이 끊어졌습니다
core-download-too-large = { $what ->
    [icon] 서버가 보낸 데이터가 아이콘 크기보다 큽니다
    [materials] 서버가 보낸 데이터가 재질 크기보다 큽니다
    [font] 서버가 보낸 데이터가 서체 크기보다 큽니다
    [voice] 서버가 보낸 데이터가 음성 크기보다 큽니다
   *[dictionary] 서버가 보낸 데이터가 사전 크기보다 큽니다
}
core-download-not-expected = 다운로드한 파일이 예상한 파일이 아닙니다. 다시 시도하여 새로 다운로드하십시오.
core-download-cannot-start = 다운로드를 시작하지 못했습니다. 다른 앱을 종료한 다음 다시 시도하십시오.
core-icon-gone = 서버에 이 아이콘이 더 이상 없습니다. { -brand-name }을 업데이트한 다음 다시 시도하십시오.
core-materials-gone = 서버에 이 재질이 더 이상 없습니다. { -brand-name }을 업데이트한 다음 다시 시도하십시오.
core-script-font-gone = 서버에 이 서체가 더 이상 없습니다. { -brand-name }을 업데이트한 다음 다시 시도하십시오.
core-voice-gone = 서버에 이 음성이 더 이상 없습니다. { -brand-name }을 업데이트한 다음 다시 시도하십시오.
core-dictionary-gone = 서버에 이 사전이 더 이상 없습니다. { -brand-name }을 업데이트한 다음 다시 시도하십시오.

### The accent icons of the Dock.

# The icon helper is the small app that gives the Dock the icon of an accent.
core-icon-helper-not-made = 이 강조 색상의 아이콘을 설정하지 못했습니다. 다시 시도하십시오.
core-icon-no-program = { -brand-name }의 일부가 없어 이 강조 색상의 아이콘을 설정할 수 없습니다. { -brand-name }을 다시 설치하십시오.
# The detail of core-download-stopped when the user stopped the download.
core-icon-stopped = 사용자가 중단했습니다
core-icon-of-the-app = { $accent }에는 다운로드할 아이콘이 없습니다: 앱 아이콘입니다.

### The dictionaries.

core-dictionary-not-found = { $system ->
    [mac] 이 Mac에 “{ $name }” 사전이 없습니다. 다른 사전을 선택하십시오.
   *[other] 이 컴퓨터에 “{ $name }” 사전이 없습니다. 다른 사전을 선택하십시오.
}
core-dictionary-no-download = { $system ->
    [mac] { $name }은(는) 이 Mac에 있으므로 다운로드할 필요가 없습니다.
   *[other] { $name }은(는) 이 컴퓨터에 있으므로 다운로드할 필요가 없습니다.
}
core-dictionary-not-removed = { $name }을(를) 제거하지 못했습니다. 다시 시도하십시오.

### The 3D materials.

# A "tier" is a size of the 3D library (library3d-tier-*). $id is the id of the size, for
# example "nook".
core-materials-no-tier = “{ $id }” 규모가 없습니다.
core-materials-not-removed = 재질을 제거하지 못했습니다. 다시 시도하십시오.
core-script-font-not-removed = 서체를 제거하지 못했습니다. 다시 시도하십시오.

### The voices and Listen.

core-voice-not-found = “{ $voice }” 음성이 없습니다. 다른 음성을 선택하십시오.
core-voice-language-needed = 언어가 필요합니다.
core-voice-other-language = { $voice }은(는) 이 언어를 읽어 주지 않습니다.
core-voices-not-removed = 음성을 제거하지 못했습니다. 다시 시도하십시오.
core-voice-did-not-load = 음성을 불러오지 못했습니다. 다른 음성을 선택하십시오.
core-voice-no-sample = { $voice }에는 아직 샘플이 없습니다.
core-voice-none-for-book = 이 컴퓨터에 책의 언어로 된 음성이 없습니다.
core-audiobook-cannot-start = 오디오북 생성을 시작하지 못했습니다. 다른 앱을 종료한 다음 다시 시도하십시오.
core-audiobook-not-removed = 오디오북을 제거하지 못했습니다. 다시 시도하십시오.

### The books and their files.

# The reason of a file that "Add books" skipped.
core-not-a-book-file = EPUB, MOBI, PDF, OEB 또는 만화 파일이 아닙니다
core-file-does-not-read = 파일이 손상되었거나 완전한 책이 아닙니다
# The reason of a book file that "Add books" refused, after its name.
core-file-protected = 파일에 복사 방지가 있어 { -brand-name }에서 열지 않습니다
core-file-changed-while-added = 추가하는 동안 파일이 변경되었습니다. 파일을 다시 추가하십시오
# "The reader" is the part of the app that reads the file, not the reader view of a book.
core-reader-failed = 파일을 읽을 수 없습니다: 파일 읽기 기능이 이 파일을 처리하지 못했습니다
# The book has a file of this format: "The book has a PDF file already."
core-format-already = 이 책에는 이미 { $format } 파일이 있습니다.
core-no-book-file = { $title }에 책 파일이 없습니다
# The toast after "Count words" on a scanned PDF or a book of pictures only.
core-no-text-to-count = 이 책에는 셀 텍스트가 없습니다. 단어 수와 페이지 수는 그대로 유지됩니다.
# A book that another window or another copy of the app removed while this one showed it.
core-book-gone = 이 책은 더 이상 서재에 없습니다. 다른 책을 선택하십시오.
core-page-too-large = 페이지가 너무 커서 표시할 수 없습니다: { $width } x { $height }픽셀. 페이지를 넘겨 계속 읽으십시오.
# The placeholder of a comic page whose bytes are no picture that the reader shows.
core-page-damaged = 페이지가 손상되었거나 이미지가 아닙니다. 페이지를 넘겨 계속 읽으십시오.
# The placeholder of a comic page in SVG whose drawing takes too much work or memory.
core-page-too-complex = 페이지가 너무 복잡하여 표시할 수 없습니다. 페이지를 넘겨 계속 읽으십시오.
# The placeholder of a comic page in SVG that names a picture or another file outside the
# page: the reader does not read files that a page names.
core-page-names-files = 이 페이지는 만화 밖의 파일을 사용하므로 표시하지 않습니다. 페이지를 넘겨 계속 읽으십시오.
core-book-needs-title = 책에는 제목이 필요합니다.
core-cover-not-image = 표지가 JPEG, PNG 또는 GIF 이미지가 아닙니다. 다른 이미지를 선택하십시오.
core-file-has-no-cover = 책 파일에 표지가 없습니다.
core-bookmark-too-long = 책갈피의 텍스트가 너무 깁니다. 더 짧은 텍스트를 사용하십시오.

### Find better covers and Fetch missing details.

core-covers-select-books = 표지를 찾을 책을 선택하십시오.
core-covers-wait = 표지를 찾을 때까지 기다리십시오.
core-no-metadata-source = 메타데이터 출처가 없습니다.
core-details-wait = 세부 정보를 찾을 때까지 기다리십시오.

### The access of the app to a folder.

core-no-access = macOS가 { -brand-name }에 { $folder }에 대한 접근 권한을 주지 않았습니다. 폴더를 다시 선택하십시오.
# The command-line program in the App Sandbox: the folder of a file of a command is not a folder
# that the user allowed (SettingsLibrariesCommandLineFolders.dc.html). $folder is the path of the folder.
core-command-line-no-access = { -brand-name }은 { $folder }에 접근할 수 없습니다. 설정 › 서재 › 명령줄에서 폴더를 허용한 다음 다시 시도하십시오.

### The devices and the sync with a Kobo or a Kindle.

# The file .readwyn/device-id on the e-reader holds no ID that this version reads: a newer
# version wrote it, or it is damaged. The app does not write over it, so no sync or send writes
# to the e-reader.
core-device-id-unreadable = { -brand-name }이 .readwyn/device-id 파일에서 이 전자책 리더기의 ID를 읽을 수 없습니다. 더 새로운 버전의 { -brand-name }이 기록했거나 파일이 손상되었을 수 있습니다. { -brand-name }은 파일을 그대로 두고 전자책 리더기에 기록하지 않습니다. { -brand-name }을 업데이트하거나, 파일을 제거하여 전자책 리더기를 새 기기로 만드십시오.
# The state of a book on the device in the preview of a sync, for example "Unread → Reading".
core-sync-state-unread = 읽지 않음
core-sync-state-reading = 읽는 중
core-sync-state-finished = 다 읽음
# A time of reading in the preview of a sync: "45 min", "2 h", "2 h 5 min".
core-sync-minutes = { $minutes }분
core-sync-hours = { $hours }시간
core-sync-hours-minutes = { $hours }시간 { $minutes }분
# A time read with its seconds, when two times of a change are in the same minute:
# "35 h 26 min 40 s".
core-sync-time-and-seconds = { $time } { $seconds }초
# Progress with its last-read date, when two values of a change have the same percent:
# "100% · read 9 Oct 2026".
core-sync-progress-read-on = { $progress } · { $date }에 읽음
# The name of a Kobo that the app does not know: "Kobo (product 387)".
core-sync-kobo-product = Kobo (제품 { $product })
# Why the sync leaves out a highlight: the highlight has no position in the copy of the book
# on the device. "place" is the position of the highlight, not the reading position.
core-sync-no-place = 기기에 있는 사본에서 위치를 찾을 수 없습니다({ $reason }).
core-sync-progress-stays = 진행률은 { -brand-name }에 그대로 남습니다. { $reason }
core-sync-no-epub = 서재에 이 책의 EPUB이 없습니다
core-sync-no-highlights-kindle = 하이라이트는 Kindle로 보내지 않습니다
# A note of the sync: "Middlemarch: highlights cannot go to the device: …".
core-sync-highlights-cannot-go = { $title }: 하이라이트를 기기로 보낼 수 없습니다: { $reason }
core-sync-out-of-date = 이 미리 보기는 최신 상태가 아닙니다. 동기화를 다시 여십시오.
core-sync-other-device = 지금 다른 기기가 연결되어 있습니다. 동기화를 다시 여십시오.
# $files names the first book files that the Kobo has not added yet, and $count counts them
# all (kobo-still-adding-files).
core-sync-kobo-adding-files = { $count ->
   *[other] Kobo가 아직 책 { $count }권({ $files })을 추가하는 중입니다. Kobo를 추출하고 추가가 끝날 때까지 기다린 다음 다시 연결하십시오.
}
# Why the sync leaves out a book of the library: the book is not on the device. "It" is the
# book, and the row of the preview shows its title.
core-sync-send-first = 기기에 없습니다. 먼저 책 페이지에서 기기로 보내십시오.
core-sync-not-in-library = 이 서재에 없습니다.
# A note of the review of a sync: the file of My Words on the device does not read.
core-sync-words-left-out = 기기에 있는 내 단어장의 단어를 읽을 수 없으므로, 이번 동기화에서 제외합니다. 나머지 동기화는 계속됩니다.
# A note of the review of a sync: a table of the device database does not read (a view, a
# table that computes its values or lacks columns).
core-sync-highlights-left-out = 기기의 하이라이트를 읽을 수 없으므로, 이번 동기화에서 제외합니다. 나머지 동기화는 계속됩니다.
core-sync-ratings-left-out = 기기의 평점을 읽을 수 없으므로, 이번 동기화에서 제외합니다. 나머지 동기화는 계속됩니다.
core-sync-collections-left-out = 기기의 컬렉션을 읽을 수 없으므로, 이번 동기화에서 제외합니다. 나머지 동기화는 계속됩니다.
# A note of the review of a sync to the device: a table of the device database reads, but
# a write into it is not safe (it runs code of the database, or it lacks columns).
core-sync-highlights-not-written = 기기의 하이라이트를 안전하게 변경할 수 없으므로, 이번 동기화에서 하이라이트의 변경 사항을 제외합니다. 나머지 동기화는 계속됩니다.
core-sync-ratings-not-written = 기기의 평점을 안전하게 변경할 수 없으므로, 이번 동기화에서 평점의 변경 사항을 제외합니다. 나머지 동기화는 계속됩니다.
core-sync-reading-not-written = 기기의 독서 진행률을 안전하게 변경할 수 없으므로, 이번 동기화에서 진행률의 변경 사항을 제외합니다. 나머지 동기화는 계속됩니다.
core-sync-collections-not-written = 기기의 컬렉션을 안전하게 변경할 수 없으므로, 이번 동기화에서 컬렉션의 변경 사항을 제외합니다. 나머지 동기화는 계속됩니다.
core-sync-words-not-written = 기기에 있는 내 단어장의 단어를 안전하게 변경할 수 없으므로, 이번 동기화에서 단어의 변경 사항을 제외합니다. 나머지 동기화는 계속됩니다.
# A note of the review of a sync: a highlight of the device is over the length that a sync takes.
core-sync-highlight-too-long = 기기의 하이라이트 또는 메모가 너무 길어 동기화할 수 없으므로, 이번 동기화에서 제외합니다. 나머지 동기화는 계속됩니다.
core-device-not-ejected = 기기를 추출하지 못했습니다. 잠시 기다린 다음 다시 시도하십시오.
core-device-in-use = 기기를 추출할 수 없습니다: 다른 프로그램이 기기를 사용하고 있습니다. 해당 프로그램을 닫은 다음 다시 시도하십시오.
# An eject of the system did not end in time, and the app stopped it.
core-device-eject-timed-out = 제한 시간 안에 기기를 추출하지 못했습니다. 다시 시도하십시오.
core-device-unknown = 이 기기를 아는 서재가 없습니다.
# The name of a device that has no name.
core-device-name = 기기
core-device-book-not-there = 이 책은 기기에 없습니다. 기기의 책을 보려면 다시 동기화하십시오.
core-device-not-connected = 기기가 연결되어 있지 않습니다. 기기를 연결한 다음 다시 시도하십시오.
core-device-still-writing = { -brand-name }이 아직 기기에 기록하는 중입니다. 동기화가 끝나면 다시 시도하십시오.
# The restore of a backup of an e-reader (`readwyn-cli device restore`).
core-backup-not-found = 이 이름의 백업이 없습니다. 다른 백업을 선택하십시오.
core-backup-other-kind = 이 백업은 다른 종류의 전자책 리더기의 백업입니다. 이 전자책 리더기의 백업을 선택하십시오.
core-backup-other-device = 이 백업은 다른 전자책 리더기의 백업입니다. 이 전자책 리더기의 백업을 선택하십시오.
core-kindle-converter-failed = 변환기가 이 책을 처리하지 못했습니다
core-kindle-no-comics = Kindle에서는 만화를 읽을 수 없습니다
core-book-no-epub = 이 책에는 EPUB 파일이 없습니다
core-kindle-link-out = 기기에 있는 책의 폴더가 기기 바깥을 가리키는 링크입니다
# The reasons of a send to an Android Tolino that skips a book.
core-tolino-no-comics = Tolino에서는 만화를 읽을 수 없습니다
core-tolino-no-file = Tolino는 EPUB, PDF 및 TXT를 읽지만 이 책에는 EPUB 또는 PDF 파일이 없습니다
# Notes of the review of a sync from an Android Tolino.
core-sync-tolino-no-place = { $count ->
   *[other] 하이라이트 { $count }개의 표시된 텍스트가 책에서 한 곳으로 특정되지 않아, 이 하이라이트는 책 속 위치 없이 들어옵니다.
}
core-sync-tolino-unknown-entries = { $count ->
   *[other] notes.txt의 항목 { $count }개가 { -brand-name }이 모르는 형식이어서 이번 동기화에서 제외됩니다.
}

### What an Android Tolino lacks: the reasons of "Not available on this Tolino"
### (SyncAndroidTolino.dc.html).

core-tolino-lacks-model = Tolino의 저장 공간에는 모델명이 없습니다.
core-tolino-lacks-firmware = 이 Tolino는 펌웨어 버전을 저장 공간에 기록하지 않습니다.
core-tolino-lacks-progress = Tolino는 진행률을 기기 내부의 데이터베이스에 보관하므로 컴퓨터에서 접근할 수 없습니다.
core-tolino-lacks-status = Tolino는 독서 상태를 기기 내부에 보관하므로 컴퓨터에서 접근할 수 없습니다.
core-tolino-lacks-rating = Tolino는 컴퓨터에서 접근할 수 있는 평점을 보관하지 않습니다.
core-tolino-lacks-time = Tolino는 컴퓨터에서 접근할 수 있는 읽은 시간을 보관하지 않습니다.
core-tolino-lacks-colours = Tolino의 notes.txt 파일에는 색상이 없습니다. 하이라이트는 노란색으로 들어오며, { -brand-name }에서 설정한 색상은 그대로 유지됩니다.
core-tolino-lacks-deletions = notes.txt 파일은 늘어나기만 합니다: Tolino에서 삭제한 하이라이트도 파일에 남으므로 { -brand-name }에도 남습니다.
core-tolino-lacks-highlights-to-device = Tolino는 하이라이트를 기기 내부에 보관합니다. 컴퓨터는 notes.txt에 있는 사본만 읽을 수 있습니다.
core-tolino-lacks-words = Tolino는 컴퓨터에서 접근할 수 있는 저장한 단어 목록을 보관하지 않습니다.
core-tolino-lacks-collections = Tolino는 컬렉션을 기기 내부에 보관합니다. 책장의 책을 보내면 그 책장의 폴더에 들어가고, Tolino가 그 폴더로 컬렉션을 만듭니다.
core-tolino-lacks-collections-old = Tolino는 컬렉션을 기기 내부에 보관하며, 이 펌웨어는 폴더로 컬렉션을 만들지 않습니다. 보낸 책은 Books 폴더에 들어갑니다.
core-tolino-lacks-collections-unknown = Tolino는 컬렉션을 기기 내부에 보관합니다. 이 Tolino는 펌웨어 버전을 알려 주지 않으므로, 보낸 책은 모든 펌웨어가 찾을 수 있는 Books 폴더에 들어갑니다.

### My Words on a device.

core-word-not-in-library = 이 단어가 나온 책 “{ $title }”이(가) 이 서재에 없습니다.
core-word-book-not-on-device = 이 단어가 나온 책이 기기에 없습니다.
core-word-other-library = 이 단어가 나온 책은 다른 서재에 있습니다.
core-word-title-not-on-device = 이 단어가 나온 책 “{ $title }”이(가) 기기에 없습니다.
core-word-no-book = { -brand-name }에 이 단어가 나온 책이 없습니다.

### Clean up: the findings of the checks. The panel of a check shows them (the boards
### Health*.dc.html of design/quire/).

# The missing details of a book: "No cover, ISBN".
core-health-missing = { $fields } 없음
core-health-small-cover = 표지 높이가 { $height }픽셀입니다
core-health-isbn = { $why ->
    [digit] ISBN { $isbn }의 체크기호가 잘못되었습니다
   *[length] ISBN { $isbn }의 길이가 잘못되었습니다
}
core-health-series-in-title = 제목에 “{ $part }” 포함
core-health-title-case = { $case ->
    [upper] 대문자로 된 제목
   *[lower] 소문자로 된 제목
}
core-health-author-case = { $case ->
    [upper] 대문자로 된 저자: { $author }
   *[lower] 소문자로 된 저자: { $author }
}
# The first problem of a broken EPUB and the count of the others.
core-health-more-problems = { $more ->
   *[other] { $first } 이 외에 문제가 { $more }개 더 있습니다.
}
core-health-drm = EPUB에 서체가 아닌 암호화된 파일이 있습니다
# The toast after "Fetch missing details…" of the selection bar if no selected book misses a
# field that "Fields that count" of Missing details names: nothing starts.
core-selection-nothing-missing = 선택한 책에는 “정리”에서 확인하는 세부 정보가 모두 있습니다.
core-health-series-gap-one = { $series }: { $number }번 책 없음
core-health-series-gap = { $series }: { $first }~{ $last }번 책 없음
# Another book has the same number in the series: "Book 3 of The Expanse, as “Caliban’s War”"
# means that “Caliban’s War” is book 3 too.
core-health-series-same = { $series }의 { $number }번 책, “{ $title }”과(와) 같음
core-health-series-order = { $number }번 책은 { $before }번 책({ $before_year }년)보다 이른 { $year }년에 출간됨
core-health-spelling = “{ $name }”, 다른 철자: “{ $main }”
core-health-epub-not-open = EPUB이 열리지 않습니다: 파일이 손상되었습니다.
# A file of the library folder that is a link, a pipe, or a device under the name of a
# book file, for example from a folder that another device synced.
core-blob-not-a-file = 책 파일이 파일이 아니라 링크, 파이프 또는 장치입니다. { -brand-name }은 이 파일을 읽지 않습니다. 원본 파일에서 책을 다시 추가하십시오.
# The reason of a pair of duplicates.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Open Library 판 { $id }
core-health-same-text = 책의 텍스트가 일치함
# The reason of a pair of duplicate comics: the same series, the same issue number, and the
# same volume (the fields Series, Number, and Volume of ComicInfo).
core-health-same-volume = 같은 시리즈, 번호 및 권
core-health-same-work = Open Library 작품 { $id }
core-health-same-title = 같은 제목과 저자
core-health-same-file = 같은 파일
# The series of a book in the preview of a fix: "The Expanse, book 3".
core-health-series-book = { $series }, { $number }번 책
core-health-changed-since-preview = 미리 보기 이후 “{ $title }”이(가) 변경되었습니다. 점검을 다시 여십시오.
core-health-title-needed = 책에는 제목이 필요합니다

### The libraries and the jobs.

# The name of the first library of the app.
core-first-library = 내 서재
core-library-exists = 이름이 “{ $name }”인 서재가 이미 있습니다.
# A library whose library.json has a higher format than this version knows: a newer
# version of the app made it. The library does not open.
core-library-newer = 더 새로운 버전의 { -brand-name }이 이 서재를 만들었습니다. 열려면 { -brand-name }을 업데이트하십시오.
# A file of the app that does not parse: a newer version wrote it, or it is damaged. The app
# does not write over the file. $what says what the file holds (`app_file` of
# crates/ryn-host/src/config.rs): the message names no path of the app folder.
core-file-unreadable = { -brand-name }이 { $what ->
    [server] { -brand-name } 서버의 설정을
    [access] readwyn-cli가 사용할 수 있는 폴더 목록을
    [tasks] { -brand-name }이 이어서 하는 작업 목록을
    [connection] 상대 기기와의 연결 파일을
   *[other] 설정 파일을
} 읽을 수 없습니다. 더 새로운 버전의 { -brand-name }이 기록했거나 손상되었을 수 있습니다. { -brand-name }은 이 파일을 그대로 둡니다.
# The error of "Reset" of a file that the app can read again (another process changed it, or
# it is not there): the reset changes nothing. $what is the key of core-file-unreadable.
core-reset-file-reads = { -brand-name }이 이제 { $what ->
    [server] { -brand-name } 서버의 설정을
    [access] readwyn-cli가 사용할 수 있는 폴더 목록을
    [tasks] { -brand-name }이 이어서 하는 작업 목록을
    [connection] 상대 기기와의 연결 파일을
   *[other] 이 파일을
} 읽을 수 있으므로 재설정하지 않습니다.
# The error of "Delete library" for the only library of the server. Settings › Libraries
# dims "Delete…" for it, so the user sees the error only after a change on another device.
core-library-last = 하나뿐인 서재는 삭제할 수 없습니다. 먼저 다른 서재를 생성하십시오.
# The error of "Delete library" when a folder of the deleted library could not be
# deleted: $folder is its path. The reason of the system goes to the log.
core-library-folder-stays = 서재를 삭제했지만 서재 폴더는 남아 있습니다: { $folder }. 폴더를 직접 삭제하십시오.
core-jobs-busy = 서재에서 가져오기, 공간 확보, 표지 검색 또는 세부 정보 검색이 진행 중입니다. 끝날 때까지 기다리십시오.
# The reason of a step of the background that stopped on a fault of the app (library-job-failed).
core-job-stopped-unexpectedly = { -brand-name }에 예기치 않은 문제가 발생했습니다. 다시 시작하십시오.
# A warning of an import: "book 12: the original stays without a converted EPUB 3: …".
# $book is the id number of the book in the library, not its place in the import.
core-job-no-converted-epub = { $book }번 책: 변환된 EPUB 3 없이 원본만 유지됩니다: { $reason }
# The last warning of a job with more warnings than the report shows.
core-job-more-warnings = { $count ->
   *[other] 경고 { $count }개가 더 있으나 표시하지 않습니다
}
core-calibre-choose-folder = calibre 서재 폴더를 선택하십시오.
core-calibre-not-a-library = { $folder }은(는) calibre 서재가 아닙니다: metadata.db 파일이 없습니다. calibre 서재의 폴더를 선택하십시오.
# The name of a new library of an import from calibre: the name field of the import sheet
# starts with it, and the import gives it if the folder has no name.
core-calibre-library-name = calibre 서재
core-import-stopped = 가져오기가 끝나기 전에 중단되었습니다. 다시 시작하십시오.
# A call that a process refused before it ran, because it gives the libraries to another
# process.
core-call-not-run = 호출이 실행되기 전에 서재가 다른 프로세스로 옮겨졌습니다. 잠시 후 다시 시도하십시오.
# A call that reaches the libraries while the switch "Readwyn server" moves them between
# the app and the background server.
core-libraries-moving = 서재가 앱과 { -brand-name } 서버 사이에서 이동하는 중입니다. 잠시 후 다시 시도하십시오.
# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-image-not-image = { $what ->
    [spine] 책등이 JPEG, PNG 또는 GIF 이미지가 아닙니다. 다른 이미지를 선택하십시오.
   *[cover] 표지가 JPEG, PNG 또는 GIF 이미지가 아닙니다. 다른 이미지를 선택하십시오.
}
core-image-too-large = { $what ->
    [spine] 책등 이미지가 { $size } MB보다 큽니다. 더 작은 이미지를 선택하십시오.
   *[cover] 표지 이미지가 { $size } MB보다 큽니다. 더 작은 이미지를 선택하십시오.
}
core-no-device = 연결된 기기가 없습니다.
core-no-source-cover = 이 책의 표지가 있는 출처가 없습니다.
core-source-no-cover = { $source }에 이 책의 표지가 없습니다.
# A fetch of the metadata sources that failed (Fetch details, Fetch a cover, Fetch missing
# details, Find better covers): one sentence for each source, by its name.
# The source answered that it gets too many requests (HTTP 429).
core-source-busy = { $source }이(가) 현재 혼잡합니다. 몇 분 후에 다시 시도하십시오.
# The request did not reach the source.
core-source-unreachable = { -brand-name }이 { $source }에 접속할 수 없습니다. 인터넷 연결을 확인하십시오.
# The source answered with an error of its own.
core-source-failed = { $source }이(가) 지금 응답할 수 없습니다. 나중에 다시 시도하십시오.
# The source answered with a text that is not what it gives.
core-source-unreadable = { $source }이(가) { -brand-name }이 읽을 수 없는 응답을 보냈습니다. 나중에 다시 시도하십시오.
# The source gave a cover that is not an image, or a placeholder.
core-source-cover-unreadable = { $source }의 표지는 { -brand-name }이 사용할 수 있는 이미지가 아닙니다. 다른 출처의 표지를 선택하십시오.
# No source had the book, and this source answered that it does not know it.
core-source-not-found = { $source }은(는) 이 책을 알지 못합니다. 제목과 저자를 확인하거나 다른 출처를 사용해 보십시오.
core-connect-account-first = 먼저 { $service } 계정을 연결하십시오.
# The request did not reach the service.
core-service-unreachable = { -brand-name }이 { $service }에 접속할 수 없습니다. 인터넷 연결을 확인하십시오.
# The service answered that it gets too many requests (HTTP 429).
core-service-busy = { $service }이(가) 현재 혼잡합니다. 몇 분 후에 다시 시도하십시오.
# The service answered with an error of its own.
core-service-failed = { $service }이(가) 지금 응답할 수 없습니다. 나중에 다시 시도하십시오.
# The service answered with a text that is not what it gives.
core-service-unreadable = { $service }이(가) { -brand-name }이 읽을 수 없는 응답을 보냈습니다. 나중에 다시 시도하십시오.
core-service-another-book = 이 서재의 다른 책이 이미 { $service }의 이 책과 동기화되고 있습니다.
# A reading service refused the access (an answer 401 or 403). The message takes no text of
# the answer: `$service` is the name that the app gives the service, for example "Goodreads".
core-service-access-refused = { $service }이(가) 접근을 거부했습니다. { $service } 계정을 다시 연결하십시오.
# The service needs a developer key, and the app has none: Connect asks for one
# (`SettingsLibrariesServiceKey.dc.html`).
core-service-needs-key = 먼저 설정 › 독서 서비스에서 { $service }의 개발자 키를 추가하십시오.
# The sheet "Goodreads developer key": the key or the secret is empty.
core-service-key-blank = 키와 시크릿을 입력하십시오.
# The sheet "Goodreads developer key": a key or a secret longer than the app takes.
core-service-key-too-long = 이 키 또는 시크릿은 { $service }에 너무 깁니다. 둘 다 확인한 다음 다시 저장하십시오.
# The sheet "Goodreads developer key": the service refused the key (an answer 401 or 403)
# (`SettingsServiceKeyRefused.dc.html`).
core-service-key-refused = { $service }이(가) 이 키와 시크릿을 받아들이지 않았습니다. 둘 다 확인한 다음 다시 저장하십시오.
# The sheet "Import from Goodreads": the chosen file has no column that a library export of
# Goodreads has (`ImportGoodreadsNotExport.dc.html`). $column is the name of the column.
core-goodreads-export-no-column = 이 파일은 Goodreads 서재 내보내기 파일이 아닙니다: “{ $column }” 열이 없습니다. Export Library로 받은 파일을 선택하십시오.
# The sheet "Import from Goodreads": the chosen file is not a CSV file (a quote that does not
# close, text after a quote).
core-goodreads-export-not-csv = 이 파일은 Goodreads 서재 내보내기 파일이 아닙니다: CSV 파일이 아닙니다. Export Library로 받은 파일을 선택하십시오.
# The sheet "Import from Goodreads": the file is larger than the app reads, or has more books.
# $size is the limit in MB.
core-goodreads-export-too-large = 이 파일은 가져오기에 너무 큽니다: { -brand-name }은 최대 { $size } MB, 책 100,000권까지 읽습니다. 아무것도 가져오지 않았습니다. 파일을 나눈 다음 각 부분을 가져오십시오.
# "Send progress to Goodreads": the book was not on currently-reading on the service at the
# last sync, or has no id there.
core-service-progress-not-reading = 마지막 동기화 때 이 책은 { $service }의 “currently-reading” 책장에 없었습니다. 먼저 { $service }과(와) 이 책의 상태를 동기화하십시오.
# A key or a sign-in of a reading service: the secret store of the system did not read or
# save it (a locked Keychain of macOS, no Secret Service on Linux).
core-secret-store-failed = { $system ->
    [mac] { -brand-name }이 이 Mac의 키체인을 사용할 수 없습니다. 키체인의 잠금을 해제한 다음 다시 시도하십시오.
   *[other] { -brand-name }이 이 컴퓨터의 비밀 저장소를 사용할 수 없습니다. 비밀 저장소의 잠금을 해제한 다음 다시 시도하십시오.
}
# The name of this device in the switcher of the libraries.
core-this-mac = { $system ->
    [mac] 이 Mac
   *[other] 이 컴퓨터
}

### A file that the app opens from the desktop, the reader, and the narration.

core-open-unreadable = { -brand-name }에서 “{ $name }”을(를) 열 수 없습니다. 파일이 손상되었거나 책이 아닙니다. 이 책의 다른 사본을 여십시오.
core-open-gone = “{ $name }”이(가) 더 이상 없습니다. 파일을 찾은 다음 다시 여십시오.
core-open-no-access = { -brand-name }에 “{ $name }”에 대한 접근 권한이 없습니다. { -brand-name }에 접근 권한을 주려면 파일을 다시 선택하십시오.
core-open-cannot-read = { -brand-name }에서 “{ $name }”을(를) 읽을 수 없습니다. 파일을 다시 복사한 다음 사본을 여십시오.
core-open-folder = “{ $name }”은(는) 책 파일이 아니라 폴더입니다. 책 파일을 선택하십시오.
core-open-not-a-book = “{ $name }”은(는) 책 파일이 아닙니다. 책 파일을 선택하십시오.
core-open-too-large = “{ $name }”은(는) 너무 커서 열 수 없습니다: 최대 크기는 { $size } GB입니다.
core-reader-no-epub = { $title }에 EPUB 파일이 없습니다
core-narration-no-part = 내레이션의 이 부분은 책에 없습니다. 다른 위치에서 들으십시오.
# The narration of the book (EPUB media overlays) does not read.
core-narration-audio = 이 책의 오디오가 손상되어 재생되지 않습니다.

### Merge and split of books.

core-omnibus-comic = “{ $title }”은(는) 만화입니다. 만화는 병합하거나 분할할 수 없습니다.
core-omnibus-no-epub = “{ $title }”에 EPUB이 없습니다.
core-omnibus-two-books = 병합하려면 책이 2권 이상 필요합니다.
core-omnibus-check-entry = 새 책을 시작할 항목을 체크하십시오.

### The fonts of the reader.

core-font-unreadable = { -brand-name }이 이 파일을 읽지 못했습니다. 서체 파일을 다시 선택하십시오.
core-font-damaged = 이 서체 파일이 손상되었습니다. 다른 서체 파일을 선택하십시오.
core-font-exists = { -brand-name }에 이미 이름이 “{ $family }”인 서체가 있습니다.
core-font-too-many = { -brand-name }에 서체를 더 보관할 수 없습니다. 먼저 서체를 제거하십시오.
core-font-not-kept = { -brand-name }이 서체를 보관하지 못했습니다. 다시 시도하십시오.
core-font-not-removed = { -brand-name }이 서체를 제거하지 못했습니다. 다시 시도하십시오.

### Smart shelves.

core-smart-shelf-exists = 이 이름의 책장이 이미 있습니다.
core-smart-needs-name = 스마트 책장에는 이름이 필요합니다.
core-smart-name-too-long = 책장 이름이 너무 깁니다. 더 짧은 이름을 사용하십시오.
core-smart-rules-too-long = 규칙이 너무 깁니다. 일부 규칙을 제거하십시오.
core-smart-needs-rule = 스마트 책장에는 규칙이 하나 이상 필요하며, 각 규칙을 빠짐없이 채워야 합니다.
core-smart-gone = 이 스마트 책장이 더 이상 없습니다. 새 스마트 책장을 만드십시오.
core-smart-too-many = 이 서재에 스마트 책장이 너무 많습니다. 먼저 스마트 책장을 제거하십시오.
core-smart-name-taken = 이 이름의 스마트 책장이 이미 있습니다.

### Spines, My Words, the notebook, and the sync with reading services.

# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-spine-none = 책 파일에 책등 이미지가 없습니다.
core-spine-not-image = 책등이 JPEG, PNG, GIF, TIFF, WebP 또는 BMP 이미지가 아닙니다. 다른 이미지를 선택하십시오.
core-word-none = 저장할 단어가 없습니다.
core-notebook-search-too-long = 검색어가 너무 깁니다: 최대 { $max }자까지 입력할 수 있습니다.
# An error of the sync of a book with a reading service: "book 12: …". $book is the id
# number of the book in the library.
# A book that a sync with a reading service left out, in the summary of the sync. $reason is
# the message of the error of the service, for example core-service-failed.
core-service-book-error = { $title }: { $reason }

### The accents of the voices of Listen.

core-accent-american = 미국식
core-accent-brazilian = 브라질식
core-accent-british = 영국식
core-accent-british-scottish = 영국식 · 스코틀랜드식
core-accent-chinese = 중국식
core-accent-czech = 체코식
core-accent-dutch = 네덜란드식
core-accent-finnish = 핀란드식
core-accent-flemish = 플랑드르식
core-accent-french = 프랑스식
core-accent-german = 독일식
core-accent-italian = 이탈리아식
core-accent-polish = 폴란드식
core-accent-russian = 러시아식
core-accent-spanish = 스페인식

# Settings › Libraries › Command line. "Install…" did not
# make the link /usr/local/bin/readwyn-cli: macOS refused it, or the program ran into an error.
core-command-line-install-failed = { -brand-name }이 readwyn-cli를 설치하지 못했습니다. 다시 시도하거나, 명령을 복사하여 터미널에서 실행하십시오.
# "Install…" of a copy of the app that is not an app bundle, for example a build for developers.
core-command-line-not-in-app = readwyn-cli는 { -brand-name }.app의 일부입니다. 앱에서 설치하십시오.
# "Install…" in the Mac App Store build: the App Sandbox does not let the app ask for the password.
core-command-line-sandboxed = { -brand-name }은 readwyn-cli를 직접 설치할 수 없습니다. 명령을 복사하여 터미널에서 실행하십시오.
