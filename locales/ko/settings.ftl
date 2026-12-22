## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = 텍스트
settings-accessibility-seeing = 시각
settings-accessibility-motion = 동작
settings-accessibility-sound = 사운드
settings-larger-text = 더 큰 텍스트
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] 앱과 책의 텍스트가 커집니다. 보기 메뉴에도 있습니다.
   *[other] 앱과 책의 텍스트가 커집니다. { $larger } 및 { $smaller } 키로도 바꿀 수 있습니다.
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = 끔
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent }%
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = { $count }개 중 { $index }번째
settings-easy-books = 읽기 쉬운 책
settings-easy-books-explanation = 책이 리더 스타일 “읽기 쉬움”으로 열립니다. 선명한 서체와 더 넓은 간격을 사용합니다. 다른 서체, 간격 또는 여백을 고르면 꺼집니다.
settings-stronger-contrast = 더 강한 대비
settings-stronger-contrast-explanation = 테두리와 선이 더 진해지고, 리더에서 고대비 페이지를 사용합니다.
settings-shapes = 색상과 함께 모양 표시
settings-shapes-explanation = 독서 상태와 오류에 모양 또는 단어가 함께 표시됩니다.
settings-less-motion = 동작 줄임
settings-less-motion-explanation = 페이지 말아 넘기기와 슬라이드 효과가 없습니다. 3D 서재는 미끄러지듯 이동하는 대신 페이드됩니다.
settings-sound-cues = 3D 서재의 소리 신호
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = 선반의 가장자리, 열의 끝, 문의 소리가 각각 그 위치의 방향에서 들립니다.
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] 처음에는 이 Mac의 “대비 증가” 설정을 따릅니다.
    [windows] 처음에는 이 컴퓨터의 “대비 테마” 설정을 따릅니다.
   *[other] 처음에는 이 컴퓨터의 “고대비” 설정을 따릅니다.
}
settings-motion-system = { $system ->
    [mac] 처음에는 이 Mac의 “동작 줄이기” 설정을 따릅니다.
    [windows] 처음에는 이 컴퓨터의 “애니메이션 효과” 설정을 따릅니다.
   *[other] 처음에는 데스크톱의 애니메이션 설정을 따릅니다.
}
# macOS only: the other systems have no such setting.
settings-shapes-system = 처음에는 이 Mac의 “색상 없이 구별” 설정을 따릅니다.
# The line at the foot of the tab.
settings-accessibility-foot = 변경 사항이 즉시 적용됩니다.

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = 자연스러움
settings-voice-standard = 표준

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = 이름
settings-mod-save = 저장
settings-mod-cancel = 취소
settings-mod-settings = 설정
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = 선택 항목 메뉴를 엽니다.
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = 저장되었습니다. 설정의 변경 사항은 즉시 적용됩니다.

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = 테마
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = 윈도우의 색상입니다. 책을 열고 “텍스트”에서 다른 페이지 색상을 선택하지 않으면 책에도 같은 색상이 적용됩니다.
settings-appearance-accent-colour = 강조 색상
settings-appearance-show-progress-under-covers = 표지 아래에 진행률 보기
settings-appearance-bar-under-each-book-you = 읽는 중인 책마다 아래에 막대가 표시됩니다.
settings-appearance-show-counts-sidebar = 사이드바에 개수 보기
settings-appearance-show-covers-larger = 표지 크게 보기
settings-appearance-fewer-books-row-more-each = 한 줄에 책이 더 적게, 각 표지가 더 크게 표시됩니다.
settings-appearance-library = 서재
settings-appearance-changes-apply-right-away = 변경 사항이 즉시 적용됩니다.
settings-appearance-about-app = { -brand-name }에 관하여
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = 키보드 단축키
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = { -brand-name } 도움말
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = { -brand-name } 소개
# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = 현재 열림

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = 열기
settings-libraries-rename = 이름 변경…
settings-libraries-stop = 중단
settings-libraries-compact = 공간 확보
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = 삭제…
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] Finder에서 보기
    [windows] 파일 탐색기에서 보기
   *[other] 폴더에서 보기
}
settings-libraries-create = 생성
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = 새 서재 이름
settings-libraries-new-name-hint-spoken = 이름을 입력한 다음 Return 키를 눌러 서재를 생성하십시오.
settings-libraries-cancel = 취소
settings-libraries-create-library = 서재 생성…
settings-libraries-import-from-calibre = calibre에서 가져오기…
settings-libraries-libraries = 서재
settings-libraries-storage = 저장 공간
settings-libraries-app-keeps-every-change-log = { -brand-name }은 모든 변경 사항을 로그에 보관하므로 다른 기기도 최신 상태를 따라잡을 수 있습니다. 제거한 책은 서재의 공간을 확보할 때까지 파일과 함께 로그에 남습니다.
settings-libraries-compact-deletes-removed-books = 위의 서재 행에서 “공간 확보”를 클릭하십시오. 제거한 책이 완전히 삭제됩니다. 다른 책, 하이라이트 및 메모는 그대로 남습니다.

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = 독서 서비스
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = 독서 서비스와의 동기화는 동기화 화면의 “독서 서비스”에서 실행합니다.
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = 명령줄
settings-command-line-intro = readwyn-cli로 터미널에서 서재를 사용하거나 AI 에이전트가 서재를 사용하게 할 수 있습니다.
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = 설치…
# The spoken name of the button "Install…".
settings-command-line-install-spoken = readwyn-cli 설치…
# The button while the password dialog of macOS is open.
settings-command-line-installing = 설치 중…
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = 설치하면 readwyn-cli가 { $folder }에 놓이므로 터미널에서 이름만으로 찾을 수 있습니다. macOS에서 암호를 묻습니다.
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link }은(는) 다른 프로그램입니다. 설치하면 대체됩니다.
# The line of the group when the link leads to this app.
settings-command-line-installed = 설치되었습니다. 명령을 보려면 터미널에서 readwyn-cli help를 입력하십시오.
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = 명령 복사
settings-command-line-copied = 복사됨
settings-command-line-copy-note = 이 명령을 터미널에서 실행하면 터미널에서 이름만으로 readwyn-cli를 찾을 수 있습니다.
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = readwyn-cli는 다운로드 폴더의 책을 읽을 수 있습니다. 폴더를 추가하면 그 폴더의 파일을 읽고 쓸 수 있게 됩니다.
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = 폴더 추가…
settings-command-line-allow-folder = 허용
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = 제거
settings-command-line-remove-folder-spoken = { $folder } 제거
settings-libraries-disconnect = 연결 해제…
settings-libraries-allow-access-browser-then-click = 브라우저에서 접근 권한을 허용한 다음 “연결 마치기”를 클릭하십시오.
settings-libraries-finish-connecting = 연결 마치기
settings-libraries-not-connected = 연결 안 됨
settings-libraries-connect = 연결…
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = 개발자 키 필요
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = 키 추가…
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = 개발자 키…

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = { $service } 개발자 키
settings-service-key-intro = { $service }은(는) 더 이상 새 개발자 키를 발급하지 않습니다. 키와 시크릿이 있으면 { -brand-name }이 이를 사용해 { $service } 계정을 동기화합니다.
# The label of the field of the key.
settings-service-key-key = 키
# The label of the field of the secret of the key.
settings-service-key-secret = 시크릿
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] { -brand-name }은 { $service }에서 키를 확인한 후 이 Mac의 키체인에 보관합니다.
   *[other] { -brand-name }은 { $service }에서 키를 확인한 후 이 컴퓨터의 비밀 저장소에 보관합니다.
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = { -brand-name }은 { $service }에서 키를 확인한 후 { $name }에 보관합니다.
# The note of a connected account.
settings-service-key-disconnects = { $service } 계정이 현재 사용 중인 키로 연결되어 있습니다. 다른 키를 사용하면 연결이 해제되므로, 저장한 후 다시 연결하십시오.
settings-service-key-remove = 키 제거
settings-service-key-cancel = 취소
settings-service-key-save = 저장
# The button Save while the app checks the key with the service.
settings-service-key-checking = 확인 중…

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = 공간
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = 각 서재의 3D 공간
settings-library3d-look-speed = 시점 회전 속도
settings-library3d-slower = 느리게
settings-library3d-faster = 빠르게
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = 이동
settings-library3d-materials = 재질
settings-library3d-changes-apply-right-away = 변경 사항이 즉시 적용됩니다.
settings-library3d-remove = 제거…
settings-library3d-stop = 중단
settings-library3d-automatic-chooses-space-from-number = 자동을 선택하면 책 수에 따라 공간이 정해집니다. 더 큰 공간은 선택할 수 있지만 더 작은 공간은 선택할 수 없습니다: 모든 책에는 항상 자리가 있습니다.

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = …세상에 선이 자라나는 것은 어느 정도 역사에 남지 않는 행위에 달려 있으며, 그대와 나의 처지가 그럴 수도 있었던 것만큼 나쁘지 않은 것도 절반은 숨은 삶을 충실히 살다가 아무도 찾지 않는 무덤에 잠든 많은 이들 덕분이다.
settings-reading-text = 텍스트
settings-reading-two-pages-when-window-wide = 윈도우가 넓으면 두 페이지
settings-reading-side-by-side-from-1000 = 1000 px부터 펼친 책처럼 나란히 표시됩니다.
settings-reading-always-one-page = 항상 한 페이지
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = 페이지
settings-reading-turning-pages = 페이지 넘기기
settings-reading-animation = 페이지 넘기기
settings-reading-slide-cover-fade-curl-flip = 슬라이드, 덮기, 페이드, 말아 넘기기, 뒤집기 또는 없음
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = “동작 줄임”이 켜져 있어 페이지가 페이드됩니다.
settings-reading-turn-page-click-its-left = 페이지의 왼쪽 또는 오른쪽을 클릭하여 페이지 넘기기
settings-reading-look-up = 찾아보기
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = 단어가 있는 첫 번째 사전
settings-reading-speak = 듣기
settings-reading-one-voice-each-language = 언어마다 음성 하나
settings-reading-font = 서체
settings-reading-size = 크기
settings-reading-line-spacing = 줄 간격
settings-reading-margins = 여백
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = 포인트 단위 텍스트 크기
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }, { $count }개 중 { $stop }번째
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = 페이지 색상
settings-reading-look-speed = 시점 회전 속도
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = { $count }단계 중 { $stop }단계, 느리게에서 빠르게
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }. 준비됨
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = 위쪽 및 아래쪽 화살표 키로 목록에서 사전을 이동합니다
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = 준비됨
settings-reading-remove = 제거…
settings-reading-stop = 중단

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = 변경…
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = 음성…
settings-speak-another-language = 다른 언어…
settings-speak-open-spoken-content-settings = 음성 콘텐츠 설정 열기
settings-speak-stop = 중단
settings-speak-remove = 제거…
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = 자연스러운 음성

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = 아직 동기화한 전자책 리더기가 없습니다. 동기화하려면 Kobo 또는 Kindle을 USB 케이블로 연결하십시오.
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = { $name }이(가) 연결되었습니다. 처음 동기화하거나 책을 보내면 여기에 표시됩니다.
settings-ereaders-connected = ● 연결됨
settings-ereaders-rename = 이름 변경…
settings-ereaders-forget = 지우기…
settings-ereaders-your-e-readers = 전자책 리더기
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = 변경 사항 수와 함께 동기화 화면 보기
settings-ereaders-stay-where-i-am = 현재 화면 유지
settings-ereaders-sidebar-still-shows-device-its = 사이드바에는 계속 기기와 변경 사항이 표시됩니다.
settings-ereaders-when-e-reader-connects = 전자책 리더기가 연결되면
settings-ereaders-sending-books = 책 보내기
settings-ereaders-convert-epub-kepub-kobo-e = 보낼 때 EPUB을 KEPUB으로 변환
settings-ereaders-same-text-kobos-page-numbers = 텍스트는 같으며, Kobo의 페이지 번호와 독서 통계가 추가됩니다.
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = Kindle 책 보내기 형식
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = 도서
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = Kindle의 도서 목록에 표시됩니다.
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = Kindle이 책 파일의 표지를 표시합니다.
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = 개인 문서
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = Kindle의 문서 목록에 표시됩니다.
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = Kindle이 책 파일의 표지를 표시합니다.
settings-ereaders-syncing = 동기화
settings-ereaders-defaults-each-review-can-change = 기본값이며, 검토할 때마다 변경할 수 있습니다
settings-ereaders-merge-highlights-notes-words-instead = 하이라이트, 메모 및 단어 병합
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = 끄면 하이라이트, 메모 및 단어를 바꾸므로, 대상의 각 책이 원본과 똑같아집니다.
settings-ereaders-keep-finished-books = 다 읽은 상태 유지
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = 기기 → { -brand-name } 방향은 { -brand-name }에서 100% 읽은 책의 상태, 진행률 또는 읽은 시간을 바꾸지 않습니다.
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = 끄면 하이라이트, 메모 및 단어를 바꾸므로, 대상의 각 책이 원본과 똑같아집니다.
settings-ereaders-backups = 백업
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] 동기화가 전자책 리더기에 기록하거나 책 보내기가 Kobo의 데이터베이스를 변경하기 전에, { -brand-name }은 기록으로 변경되는 각 파일의 사본을 이 Mac에 저장합니다.
   *[other] 동기화가 전자책 리더기에 기록하거나 책 보내기가 Kobo의 데이터베이스를 변경하기 전에, { -brand-name }은 기록으로 변경되는 각 파일의 사본을 이 컴퓨터에 저장합니다.
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] Finder에서 백업 보기
    [windows] 파일 탐색기에서 백업 보기
   *[other] 백업 폴더 보기
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = 연결되어 있지 않습니다. 백업을 복원하려면 연결하십시오.
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = 기타 { $maker } 백업
# What a backup of a Kobo holds.
settings-ereaders-backup-kobo-database = Kobo 데이터베이스
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
   *[other] 파일 { $count }개: { $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names } 외 { $more }개
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = 백업 { $count }개 모두 보기
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = 복원…
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = { $device }에 { $time } 백업 복원…
# The button while its restore runs.
settings-ereaders-restoring = 복원 중…
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = 이 백업을 복원하려면 { $device }을(를) 연결하십시오.
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = 이 백업을 복원하려면 백업한 { $maker }을(를) 연결하십시오.
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = 이 백업을 복원하려면 { $maker }을(를) 한 대만 연결하십시오.
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = { $device }이(가) 연결되어 있지만 지금은 { -brand-name }에서 읽을 수 없습니다. 이유를 보려면 동기화를 여십시오.
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = { $device }에 { $time } 백업을 복원하겠습니까?
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
settings-ereaders-restore-kobo-text = 백업의 데이터베이스가 { $device }의 데이터베이스를 대체합니다. Kobo에서 백업 이후에 생긴 진행률, 하이라이트, 메모가 사라집니다. { -brand-name }은 먼저 Kobo의 데이터베이스를 새 백업으로 이 목록 맨 위에 저장합니다. 복원을 되돌리려면 그 백업을 복원하십시오.
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = 백업의 파일을 { $device }에 되돌립니다: { $files }. { $maker }에서 이 파일들에 백업 이후에 생긴 진행률, 하이라이트, 메모가 사라집니다. { -brand-name }은 복원으로 대체되는 파일을 먼저 새 백업으로 이 목록 맨 위에 저장합니다. 복원을 되돌리려면 그 백업을 복원하십시오.
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = { -brand-name }에 독서 기록을 유지하려면 먼저 기기 → { -brand-name } 방향으로 동기화하십시오.
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = 먼저 동기화한 후 복원
settings-ereaders-restore-now = 동기화하지 않고 복원
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = 복원
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = { $device }에 { $time } 백업을 복원했습니다. 복원으로 대체된 내용은 { $new } 백업에 있습니다. 복원을 되돌리려면 그 백업을 복원하십시오.
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = { $device }에 이미 { $time } 백업의 파일이 있었습니다. 변경된 내용이 없습니다.

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = { -brand-name } 서버
settings-devices-show-libraries-from = 표시할 서재가 있는 기기
settings-devices-your-access = 내 접근 권한
settings-devices-offline-books = 오프라인 책
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] 이 Mac이 다른 기기의 서재를 표시하는 동안에는 꺼져 있습니다.
   *[other] 이 컴퓨터가 다른 기기의 서재를 표시하는 동안에는 꺼져 있습니다.
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] 서버는 이 Mac의 서재를 공유합니다. 서버를 켜고 기기를 페어링하려면 위에서 “이 Mac”을 선택하십시오.
   *[other] 서버는 이 컴퓨터의 서재를 공유합니다. 서버를 켜고 기기를 페어링하려면 위에서 “이 컴퓨터”를 선택하십시오.
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] 켬. 다른 기기는 계속 이 Mac의 서재를 열 수 있습니다.
   *[other] 켬. 다른 기기는 계속 이 컴퓨터의 서재를 열 수 있습니다.
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] 서버는 이 Mac의 서재를 공유합니다. 서버를 끄거나 기기를 페어링하려면 위에서 “이 Mac”을 선택하십시오.
   *[other] 서버는 이 컴퓨터의 서재를 공유합니다. 서버를 끄거나 기기를 페어링하려면 위에서 “이 컴퓨터”를 선택하십시오.
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = 네트워크
settings-devices-paired-devices = 페어링된 기기
settings-devices-reader-apps = 리더 앱
settings-devices-while-server-shows-who-connected = 서버가 켜져 있는 동안 표시됩니다. 연결된 기기를 표시하고 기기를 페어링할 수 있습니다.
settings-devices-loading = 불러오는 중…
settings-devices-on = 켬
settings-devices-off = 끔
settings-devices-no-other-device-can-open = { $system ->
    [mac] 다른 기기는 이 Mac의 서재를 열 수 없습니다. 서버를 켜면 페어링한 기기와 서재를 공유합니다.
   *[other] 다른 기기는 이 컴퓨터의 서재를 열 수 없습니다. 서버를 켜면 페어링한 기기와 서재를 공유합니다.
}
settings-devices-this-mac = { $system ->
    [mac] 이 Mac
   *[other] 이 컴퓨터
}
settings-devices-another-device = 다른 기기
settings-devices-address = 주소
settings-devices-connect = 연결
settings-devices-pair = 페어링
settings-devices-choose-allow-there-notification-settings = 상대 기기의 알림 또는 설정 › 다른 기기에서 “허용”을 선택하십시오.
settings-devices-pairing-number = 페어링 번호
settings-devices-cancel = 취소
settings-devices-try-again = 다시 시도
settings-devices-disconnect = 연결 해제…
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = 모두 제거…
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = 기기용 포트
settings-devices-turn-app-server-let-other = 다른 기기가 연결할 수 있도록 { -brand-name } 서버를 켜십시오.
settings-devices-devices-below-connect-again-when = 서버가 켜지면 아래 기기가 다시 연결됩니다.
settings-devices-turn-on = 켜기
settings-devices-deny = 거부
settings-devices-allow = 허용
settings-devices-no-device-paired-yet = 아직 페어링된 기기가 없습니다.
settings-devices-pair-a-device = 기기 페어링…
settings-devices-remove = 제거…
settings-devices-copy = 복사
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] 이 Mac은 자신에게서 오는 연결만 수신 대기합니다. 먼저 “네트워크”에서 네트워크를 선택하십시오.
   *[other] 이 컴퓨터는 자신에게서 오는 연결만 수신 대기합니다. 먼저 “네트워크”에서 네트워크를 선택하십시오.
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = 앞으로 10분 동안 한 번만 사용할 수 있으며, “완료”를 클릭한 후에도 사용할 수 있습니다.
settings-devices-new-code = 새 코드
settings-devices-pair-a-device-2 = 기기 페어링
settings-devices-other-device-connect-then-code = 상대 기기에서 { -brand-name } › 설정 › 다른 기기를 열고 “다른 기기”를 선택한 다음, 주소를 입력하고 “연결”을 클릭하십시오. 그런 다음 코드를 입력하십시오.
settings-devices-code = 코드
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = 접근 권한
settings-devices-done = 완료

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = 불러오는 중…
settings-reader-apps-share-reader-apps-opds = 리더 앱과 공유(OPDS)
settings-reader-apps-address = 주소
settings-reader-apps-copy = 복사
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = 카탈로그 포트
settings-reader-apps-other-names = 다른 이름
settings-reader-apps-other-names-example = 예: nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] 라우터에서 받은 이름 같은 다른 이름으로 이 Mac에 접속하는 리더 앱을 위한 설정입니다. 이름은 쉼표로 구분하십시오. 이 Mac의 주소와 .local 이름은 항상 작동합니다.
   *[other] 라우터에서 받은 이름 같은 다른 이름으로 이 컴퓨터에 접속하는 리더 앱을 위한 설정입니다. 이름은 쉼표로 구분하십시오. 이 컴퓨터의 주소와 .local 이름은 항상 작동합니다.
}
settings-reader-apps-no-reader-apps-yet-add = 아직 리더 앱이 없습니다. 리더 앱을 추가하면 사용자 이름과 암호를 받을 수 있습니다.
settings-reader-apps-add-a-reader-app = 리더 앱 추가…
settings-reader-apps-currently-reading = 지금 읽는 중
settings-reader-apps-remove = 제거…
settings-reader-apps-name = 이름
settings-reader-apps-name-helps-you-tell-reader = 이름으로 리더 앱을 서로 구별할 수 있습니다.
settings-reader-apps-show-currently-reading = “지금 읽는 중” 보기
settings-reader-apps-reader-app-also-lists-books = 리더 앱에 지금 읽고 있는 책도 표시됩니다. 진행률, 평점 또는 리뷰는 리더 앱에 전달되지 않습니다.
settings-reader-apps-add = 추가
settings-reader-apps-cancel = 취소
settings-reader-apps-add-a-reader-app-2 = 리더 앱 추가
settings-reader-apps-app-makes-user-name-password = { -brand-name }이 리더 앱 하나에 사용할 사용자 이름과 암호를 만듭니다. 즉시 중단하려면 여기에서 앱을 제거하십시오.
settings-reader-apps-catalogue-off-turn-share-reader = 카탈로그가 꺼져 있습니다. 먼저 “리더 앱과 공유”를 켜십시오.
settings-reader-apps-user-name = 사용자 이름
settings-reader-apps-password = 암호
settings-reader-apps-shows-only-now-if-you = 지금만 표시됩니다. 잊어버리면 리더 앱을 제거하고 다시 추가하십시오.
settings-reader-apps-done = 완료
settings-reader-apps-reader-app-add-opds-catalogue = 리더 앱에서 OPDS 카탈로그를 추가하고 다음을 입력하십시오:

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = 모양
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = 앱의 언어 및 책의 언어별 서체.
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = 테마, 강조 색상 및 서재: 표지 아래 진행률, 사이드바의 개수 및 더 큰 표지.
settings-state-reading = 읽기
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = 텍스트, 페이지, 페이지 넘기기, 찾아보기 및 책을 읽어 주는 음성이 있는 듣기. 다른 페이지 색상을 사용하려면 책을 열고 “텍스트”에서 선택하십시오.
settings-state-accessibility = 손쉬운 사용
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = 더 큰 텍스트, 읽기 쉬운 책, 더 강한 대비, 모양, 동작 줄임 및 3D 서재의 소리 신호.
settings-state-libraries = 서재
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = 서재의 이름 변경 및 열기, 디스크 공간 확보, 서재 생성 및 삭제, 폴더 보기, calibre에서 가져오기.
settings-state-3d-library = 3D 서재
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = 각 서재의 공간, 시점 회전 속도, 이동 및 재질. 소리 신호는 “손쉬운 사용”에 있습니다.
settings-state-e-readers = 전자책 리더기
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = 전자책 리더기 이름 변경 또는 지우기, 전자책 리더기가 연결될 때의 동작, 책 보내기, 동기화 기본값 및 백업.
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = 독서 서비스
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = Goodreads 연결 또는 연결 해제와 개발자 키. 동기화는 동기화 화면에서 실행합니다.
settings-state-other-devices = 다른 기기
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = 다른 컴퓨터의 서재, 페어링, 이 컴퓨터의 { -brand-name } 서버 및 리더 앱.
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] 메뉴 막대
    [windows] 알림 영역
   *[other] 시스템 트레이
}
settings-state-tray-option = { $system ->
    [mac] 메뉴 막대에 { -brand-name } 아이콘 보기
    [windows] 알림 영역에 { -brand-name } 아이콘 보기
   *[other] 시스템 트레이에 { -brand-name } 아이콘 보기
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] 메뉴 막대 아이콘이 숨겨져 있습니다. 다시 보려면 “메뉴 막대에 { -brand-name } 아이콘 보기”를 켜십시오.
    [windows] 알림 영역 아이콘이 숨겨져 있습니다. 다시 보려면 “알림 영역에 { -brand-name } 아이콘 보기”를 켜십시오.
   *[other] 시스템 트레이 아이콘이 숨겨져 있습니다. 다시 보려면 “시스템 트레이에 { -brand-name } 아이콘 보기”를 켜십시오.
}
settings-state-colours-main-button-current-place = 주 버튼, 현재 위치 및 진행률에 색상이 적용됩니다.
settings-state-colours-main-button-current-place-progress-app-icon-dock = 주 버튼, 현재 위치, 진행률 및 Dock의 앱 아이콘에 색상이 적용됩니다.
settings-state-how-far-view-turns-when = 포인터가 잠겨 있을 때 마우스를 움직이거나 터치패드에서 손가락 하나를 움직이면 시점이 회전하는 정도입니다.
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = 포인터가 잠겨 있을 때 마우스를 움직이거나 트랙패드에서 손가락 하나를 움직이면 시점이 회전하는 정도입니다.
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] 시스템 설정 › 손쉬운 사용 › 디스플레이에서 동작 줄이기가 켜져 있으면 책으로 미끄러지듯 이동하는 대신 짧게 페이드됩니다.
    [windows] 설정에서 애니메이션 효과가 꺼져 있으면 책으로 미끄러지듯 이동하는 대신 짧게 페이드됩니다.
   *[other] 데스크톱 설정에서 애니메이션이 꺼져 있으면 책으로 미끄러지듯 이동하는 대신 짧게 페이드됩니다.
}
settings-state-nothing-to-free = 확보할 공간 없음
settings-state-never-compacted = 공간 확보한 적 없음
settings-state-on-this-mac-2 = { $system ->
    [mac] 이 Mac에 있음
   *[other] 이 컴퓨터에 있음
}
settings-state-not-on-this-mac = { $system ->
    [mac] 이 Mac에 없음
   *[other] 이 컴퓨터에 없음
}
settings-state-off = 끔
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] 다른 기기가 이 Mac의 서재를 열 수 있습니다. 서버는 { -brand-name }을 종료해도 계속 실행되며, 로그인할 때 시작됩니다.
   *[other] 다른 기기가 이 컴퓨터의 서재를 열 수 있습니다. 서버는 { -brand-name }을 종료해도 계속 실행되며, 로그인할 때 시작됩니다.
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] { -brand-name }이 열려 있는 동안 다른 기기가 이 Mac의 서재를 열 수 있습니다. 종료한 후에도 계속 실행하려면 { -brand-name } 서버를 껐다가 다시 켜십시오.
   *[other] { -brand-name }이 열려 있는 동안 다른 기기가 이 컴퓨터의 서재를 열 수 있습니다. 종료한 후에도 계속 실행하려면 { -brand-name } 서버를 껐다가 다시 켜십시오.
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] 지금은 이 Mac만 서버에 접속할 수 있습니다. 다른 기기와 서재를 공유하려면 “네트워크”에서 이 Mac의 네트워크를 선택하십시오.
   *[other] 지금은 이 컴퓨터만 서버에 접속할 수 있습니다. 다른 기기와 서재를 공유하려면 “네트워크”에서 이 컴퓨터의 네트워크를 선택하십시오.
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] 공유가 일시 정지되었습니다: 이 Mac이 공유하도록 설정하지 않은 네트워크에 있습니다. 이 네트워크의 다른 기기는 이 Mac에 접속할 수 없습니다.
   *[other] 공유가 일시 정지되었습니다: 이 컴퓨터가 공유하도록 설정하지 않은 네트워크에 있습니다. 이 네트워크의 다른 기기는 이 컴퓨터에 접속할 수 없습니다.
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = 이 네트워크에서 공유
settings-state-connected = 연결됨
settings-state-never-connected = 연결한 적 없음
settings-state-1-week-ago = 1주 전
settings-state-just-now = 방금
settings-state-no-code-is-open = 사용 가능한 코드가 없습니다.
settings-state-waiting-other-device = 상대 기기 기다리는 중…
settings-state-no-libraries-yet = 아직 서재 없음
settings-state-shelves-ratings-reviews-progress-dates = 책장, 평점, 리뷰 및 읽은 날짜
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = 해당 기기는 다시 페어링할 때까지 이 서재를 열 수 없습니다. 해당 기기가 저장한 내용은 여기에 남습니다.
settings-state-remove-device = 기기 제거
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = 더 이상 카탈로그를 열 수 없습니다. 리더 앱이 다운로드한 책은 기기에 남습니다.
settings-state-remove-reader-app = 리더 앱 제거
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = 동기화 기록과 옵션이 사라집니다. 책, 하이라이트 및 독서 데이터는 서재에 남습니다. 다음에 동기화하면 다시 추가됩니다.
settings-state-forget-e-reader = 전자책 리더기 지우기
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] 사전이 이 Mac에서 제거됩니다. 다시 다운로드할 수 있습니다.
   *[other] 사전이 이 컴퓨터에서 제거됩니다. 다시 다운로드할 수 있습니다.
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = 제거
settings-state-disconnect = 연결 해제
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] 이 Mac이 다시 자체 서재를 표시합니다. 다시 연결하려면 기기 주소를 입력하십시오.
   *[other] 이 컴퓨터가 다시 자체 서재를 표시합니다. 다시 연결하려면 기기 주소를 입력하십시오.
}
settings-state-forget = 지우기
settings-state-remove-all-offline-books = 오프라인 책을 모두 제거하겠습니까?
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = 모두 제거
settings-state-remove-materials-3d-library = 3D 서재의 재질을 제거하겠습니까?
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = 서재 삭제
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = 책이 없습니다. 이 작업은 실행 취소할 수 없습니다.
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = 하나뿐인 서재는 삭제할 수 없습니다. 먼저 다른 서재를 생성하십시오.
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = 이 서재의 작업이 끝날 때까지 기다리십시오.
settings-state-this-mac = { $system ->
    [mac] 이 Mac
   *[other] 이 컴퓨터
}
settings-state-wood-plaster-furniture-3d-libraries = 3D 서재의 목재, 석고 및 가구입니다. 더 큰 서재는 추가되는 부분만 다운로드합니다.
settings-state-not-downloaded-3d-library-asks = 다운로드되지 않았습니다. 3D 서재를 열 때 묻습니다.

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] 이 Mac만
   *[other] 이 컴퓨터만
}
settings-devices-all-networks = 모든 네트워크
settings-devices-port-number-from-1-65535 = 포트는 1~65535 사이의 숫자입니다.
settings-devices-read-from-device-that-keeps = 서재를 보관하는 기기에서 읽습니다. 여기 있는 서재는 그대로 남습니다.
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = 서재를 보관하는 기기에서 읽습니다. { -brand-name } 서버를 켜지 않아도 됩니다.
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = 시작 중…
settings-devices-stopping = 중단 중…

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] KOReader, Thorium 또는 Moon+ Reader 같은 리더 앱이 이 Mac의 서재를 둘러보고 책을 다운로드할 수 있습니다. 리더 앱은 아무것도 변경하지 않습니다.
   *[other] KOReader, Thorium 또는 Moon+ Reader 같은 리더 앱이 이 컴퓨터의 서재를 둘러보고 책을 다운로드할 수 있습니다. 리더 앱은 아무것도 변경하지 않습니다.
}
settings-reader-apps-turn-app-server-share-reader = 리더 앱과 공유하려면 { -brand-name } 서버를 켜십시오.

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = 다운로드
settings-reading-try-again = 다시 시도

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = { $name } 이동

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = 서체: { $font }
settings-reading-page-turn-spoken = 페이지 넘기기 애니메이션: { $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = 페이지 넘기기 애니메이션 및 페이지 한쪽을 클릭하여 넘기기.
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = 모든 전자책 리더기의 기본값입니다. 전자책 리더기의 동기화 페이지에 있는 “이 기기의 옵션”에서 해당 전자책 리더기의 설정을 변경할 수 있습니다.
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first } { $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = { $count }개 중 { $index }번째
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = { $count }개 중 { $index }번째. { $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = 스크롤되는 단일 열을 사용하려면 책을 열고 텍스트, 사용자 지정, 레이아웃에서 “스크롤”을 선택하십시오.
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = 펼친 책처럼 나란히 표시됩니다.
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = 언어마다 음성 하나를 사용합니다.
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = { -brand-name }은 목록에서 단어가 있는 첫 번째 사전에서 단어를 찾아봅니다.
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }. { $compact }.
settings-state-library-lines-open-spoken = 현재 열림. { $size }. { $compact }.
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }.
settings-state-library-lines-open-short-spoken = 현재 열림. { $size }.
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }. { $line }.
settings-state-ereader-row-connected-spoken = { $name }, 연결됨. { $line }.
settings-reading-remove-spoken = { $name } 제거…
settings-reading-stop-spoken = { $name } 다운로드 중단
settings-reading-download-spoken = { $name } 다운로드
settings-reading-try-again-spoken = { $name } 다운로드 다시 시도
settings-speak-change-spoken = { $language } 음성 변경…
settings-speak-play-sample = { $language } 음성 샘플 재생
settings-speak-stop-sample = { $language } 음성 샘플 중단
# What a screen reader hears of a language of Speak, as a sentence: the language and its
# line, for example "English: Natural, 330 MB.".
settings-speak-row-spoken = { $language }: { $line }.
# The same for a line that names its language already: "No voices for Tamil yet."
settings-speak-line-spoken = { $line }.
# What a screen reader hears of a language of Speak with its chosen voice: the language,
# the voice, its accent as the voice picker names it, and its quality. "English: George,
# British, Natural."
settings-speak-voice-spoken = { $language }: { $voice }, { $accent }, { $quality }.
# The name of "Open" for a screen reader: "Open Fiction archive".
settings-libraries-open-spoken = { $name } 열기
settings-libraries-rename-spoken = { $name } 이름 변경…
settings-libraries-compact-spoken = { $name } 공간 확보
settings-libraries-delete-spoken = { $name } 삭제…
settings-libraries-stop-spoken = { $name } 공간 확보 중단
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] Finder에서 { $name } 보기
   *[other] { $name } 폴더 보기
}
settings-libraries-disconnect-spoken = { $name } 연결 해제…
settings-libraries-connect-spoken = { $name } 연결…
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = { $name }의 3D 공간: { $tier }
settings-ereaders-rename-spoken = { $name } 이름 변경…
settings-ereaders-forget-spoken = { $name } 지우기…
settings-devices-listen-on-spoken = 네트워크: { $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = { $name }의 접근 권한: { $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = { $name }의 접근 권한
settings-devices-deny-spoken = { $name } 거부
settings-devices-allow-spoken = { $name } 허용
settings-devices-remove-spoken = { $name } 제거…
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = { $name }과(와)의 연결 해제…
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = 페어링 코드
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = 숫자 6자리. 6번째 숫자를 입력하면 페어링이 시작됩니다.
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = 비어 있음. 예: { $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = 상대 기기가 요청하면 다음 단계에서 페어링 코드를 입력합니다.
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = 연결됨
settings-devices-unreachable-spoken = 접속할 수 없음

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] 이 Mac:{ " " }
   *[other] 이 컴퓨터:{ " " }
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = { " " }연결 요청

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
   *[other] 서재 { $shown }개
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · “{ $volume }”에 있음
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = { $size } 확보 가능
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = { $date } 마지막으로 공간을 확보함
settings-state-compacting = 공간 확보 중 · { $percent }%
# A day in a line, in lower case.
settings-state-today = 오늘
settings-state-yesterday = 어제
settings-state-days-ago = { $days }일 전
settings-state-weeks-ago = { $weeks }주 전
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = { $when } 마지막으로 연결됨
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · { $date } 마지막으로 동기화됨
settings-state-ereader-since = { $books } · { $date }부터 동기화 중
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] 이 Mac에 { $size }
   *[other] 이 컴퓨터에 { $size }
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = { $date } 업데이트됨
settings-state-kept = { $size }을(를) 보관했습니다. 다운로드는 그 지점부터 계속됩니다.
settings-state-offline-size = 오프라인 사용 시 약 { $size }
settings-state-getting-ready = 준비 중 · { $percent }%
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = 다시 시도 중…
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason } 지금까지 받은 { $size }은(는) 보관됩니다.
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $total } 중 { $done }
# The state of the server: "Running · 2 devices connected".
settings-state-running = 실행 중 · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = 실행 중. { $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = { $name }에 있음
settings-state-connected-scope = 연결됨 · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = “{ $name }”을(를) 제거하겠습니까?
settings-state-forget-quoted-title = “{ $name }”을(를) 지우겠습니까?
settings-state-remove-title = { $name }을(를) 제거하겠습니까?
settings-state-dictionary-leaves = { $system ->
    [mac] 사전의 { $size }가 이 Mac에서 제거됩니다. 다시 다운로드할 수 있습니다.
   *[other] 사전의 { $size }가 이 컴퓨터에서 제거됩니다. 다시 다운로드할 수 있습니다.
}
settings-state-voices-leave = { $system ->
    [mac] 음성의 { $size }가 이 Mac에서 제거됩니다. 다시 다운로드할 수 있습니다.
   *[other] 음성의 { $size }가 이 컴퓨터에서 제거됩니다. 다시 다운로드할 수 있습니다.
}
settings-state-disconnect-service-title = { $name } 연결을 해제하겠습니까?
settings-state-disconnect-service = { -brand-name }이 { $name }과(와)의 동기화를 중단합니다. 책과 해당 독서 데이터는 그대로 남습니다.
settings-state-disconnect-title = “{ $name }”과(와)의 연결을 해제하겠습니까?
settings-state-forget-server = { $system ->
    [mac] 이 Mac이 { $name }의 키를 지웁니다. 서재를 사용하려면 다시 페어링하십시오. 재설치한 후처럼 { $name }에 새 키가 생긴 경우에만 이 작업을 하십시오.
   *[other] 이 컴퓨터가 { $name }의 키를 지웁니다. 서재를 사용하려면 다시 페어링하십시오. 재설치한 후처럼 { $name }에 새 키가 생긴 경우에만 이 작업을 하십시오.
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }. 오프라인 상태에서 한 변경 사항은 { $name }에 다시 연결되면 그대로 전송됩니다.
settings-state-materials-leave = { $system ->
    [mac] 재질의 { $size }가 이 Mac에서 제거됩니다. 3D 서재가 필요할 때 다시 묻습니다.
   *[other] 재질의 { $size }가 이 컴퓨터에서 제거됩니다. 3D 서재가 필요할 때 다시 묻습니다.
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server under the line "Network" (SettingsMacsDamaged.dc.html,
# SettingsMacsKeyDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = 재설정…
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = 재설정
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = { -brand-name } 서버 설정을 재설정하겠습니까?
settings-state-reset-server-settings = { -brand-name } 서버가 기본 설정으로 돌아갑니다. 서버가 꺼지며, 서버를 다시 켤 때까지 다른 기기가 연결할 수 없습니다. 페어링된 기기와 리더 앱은 그대로 남습니다. { -brand-name }은 이전 파일을 같은 폴더에 새 이름으로 보관합니다.
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = 이 서버의 키를 재설정하겠습니까?
settings-state-reset-server-key = { $system ->
    [mac] { -brand-name }이 이 Mac의 새 키를 만듭니다. 그러면 페어링된 각 기기가 이 Mac을 거부합니다. 각 기기에서 “지우기”를 선택한 다음 다시 페어링하십시오. 리더 앱은 그대로 남습니다. { -brand-name }은 이전 키를 새 이름으로 보관합니다.
   *[other] { -brand-name }이 이 컴퓨터의 새 키를 만듭니다. 그러면 페어링된 각 기기가 이 컴퓨터를 거부합니다. 각 기기에서 “지우기”를 선택한 다음 다시 페어링하십시오. 리더 앱은 그대로 남습니다. { -brand-name }은 이전 키를 새 이름으로 보관합니다.
}
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = 폴더 접근 권한을 재설정하겠습니까?
settings-state-reset-folder-access = 허용한 폴더, calibre 서재, 전자책 리더기의 접근 권한을 { -brand-name }이 모두 지웁니다. { -brand-name }이 요청하면 각 항목을 다시 선택하십시오. { -brand-name }은 이전 파일을 같은 폴더에 새 이름으로 보관합니다.
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = “{ $name }”을(를) 삭제하겠습니까?
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
   *[other] { $books }이 하이라이트, 메모 및 진행률과 함께 모든 기기에서 완전히 삭제됩니다. { $size }의 공간이 확보됩니다. 이 작업은 실행 취소할 수 없습니다.
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = { $name } 이동

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = { $name }에서 지정됨
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] { $name }을(를) 찾았습니다. 상대 기기가 먼저 이 Mac을 알아야 합니다.
   *[other] { $name }을(를) 찾았습니다. 상대 기기가 먼저 이 컴퓨터를 알아야 합니다.
}
settings-devices-forget-device = { $name } 지우기…
settings-devices-ask-to-pair = { $system ->
    [mac] 대신 { $name }에 이 Mac 허용 요청
   *[other] 대신 { $name }에 이 컴퓨터 허용 요청
}
settings-devices-waiting-for = { $name } 기다리는 중
settings-devices-unreachable-at = 접속할 수 없음 · { $address }
settings-devices-connected-at = 연결됨 · { $address }
settings-devices-asked = { $name }에 { $access }을(를) 요청했습니다. 응답은 해당 기기에서 합니다.
settings-devices-offline-note = 책의 … 메뉴에서 “오프라인으로 사용 가능”을 켜십시오. 오프라인 상태에서 남긴 진행률, 하이라이트 및 메모는 { $name }에 다시 연결되면 전송됩니다.
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { " " }{ $access } 요청
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = 현재 { $level } · { $when }
settings-devices-paired = { $name }이(가) 페어링되었습니다.
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = { $name }이(가) 연결을 요청합니다. { $when }.
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = 페어링 번호 { $number }. { $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = { $name }이(가) { $access }을(를) 요청합니다. { $when }. 현재 권한: { $level }.
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync a Kobo." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = 내 접근 권한: { $level }. { $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = { $name }이(가) { $access }(으)로 페어링되었습니다.
settings-devices-answer-not-paired-spoken = { $name }이(가) 페어링되지 않았습니다.
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = 이제 { $name }에 { $access }이(가) 있습니다.
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = { $name }의 { $access }이(가) 유지됩니다.
