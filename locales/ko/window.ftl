## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = 서재
window-place-notebook = 노트
window-place-stats = 통계
window-place-health = 정리
window-place-sync = 동기화
window-place-settings = 설정
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
window-place-library-spoken = { $count ->
   *[other] 서재, 책 { $shown }권
}
window-place-notebook-spoken = { $count ->
   *[other] 노트, 하이라이트 { $shown }개
}
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }, { $count ->
   *[other] 단어 { $shown }개
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = 내 단어장 및 책에 대한 메모
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = 한 해를 카드 한 장씩 보여 주는 짧은 이야기입니다. 모든 연도는 통계에 있습니다.
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
   *[other] 다 읽은 책 { $count }권. 한 해를 카드 한 장씩 보여 주는 짧은 이야기입니다. 모든 연도는 통계에 있습니다.
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
   *[other] 책 { $count }권 · 한 해 보기
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = 한 해 보기
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device }: 기기 추출, 이 기기의 옵션 및 변경 사항 검토.
window-place-health-spoken = { $count ->
   *[other] 정리, 발견 사항 { $shown }개
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = 사이드바 보기
window-sidebar = 사이드바
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = 제목, 저자, 시리즈 검색
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = 제목, 저자, 시리즈 검색
window-shelf-name-placeholder = 새 책장
window-find-author-placeholder = 저자 찾기
window-find-tag-placeholder = 태그 찾기
window-review-placeholder = 이 책에 대한 감상
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = F1 키를 누르면 윈도우의 키를 알려 줍니다.

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = 서재 없음
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }, { $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }, { $device }의 서재, 접근 권한: { $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = 다른 것으로 전환하거나 새로 만듭니다
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync a Kobo." The name said only "access: Read", which sounded
# like read-only.
window-switcher-description-remote = 서재 선택. 내 접근 권한: { $access }
window-libraries-here = { $system ->
    [mac] 이 Mac의 서재
   *[other] 이 컴퓨터의 서재
}
window-create-library = 서재 생성…
window-import-calibre = calibre에서 가져오기…
window-use-libraries-here = { $system ->
    [mac] 이 Mac의 서재 사용
   *[other] 이 컴퓨터의 서재 사용
}
window-use-libraries-other = 다른 컴퓨터의 서재 사용…
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = 서재 관리…
# The title of the device card without a device.
window-no-device = 기기 없음
# The buttons of a request to pair.
window-pair-deny = 거부
window-pair-allow = 허용
window-device-access = 접근 권한 부여…
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = 동기화 열기
window-device-review = 변경 사항 검토
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = 이 기기에 대한 기타 동작
window-device-more-spoken = { $device }에 대한 기타 동작
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = 동기화
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = { $name } 추출
window-importing-calibre = calibre에서 가져오는 중
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = calibre에서 가져오기를 중단하고 종료하겠습니까?
# The same question for an import from an e-reader.
window-quit-importing-device-title = { $device }에서 가져오기를 중단하고 종료하겠습니까?
window-quit-importing-text = { $count ->
   *[other] 현재 책을 마친 후 가져오기가 중단됩니다. 도착한 책 { $count }권은 “{ $library }”에 그대로 남습니다.
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = 모든 가져오기를 중단하고 종료하겠습니까?
window-quit-imports-text = 각 가져오기는 현재 책을 마친 후 중단됩니다. 도착한 책은 각 라이브러리에 그대로 남습니다.
window-quit-importing-keep = 계속 가져오기
window-quit-importing-quit = 중단 후 종료
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = 가져오기를 중단하는 중…
window-waiting-to-send = 보내기 대기 중

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = 비공개 읽기
# The badge of the card. It shows in capitals.
window-guest-badge = 게스트
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = 연결됨: { $name }
window-guest-unreachable-line = 접속할 수 없음: { $name }
window-guest-open = 모든 책을 열고 읽을 수 있음
window-guest-nothing-saved = 아무것도 저장되지 않음: 진행률, 하이라이트 및 평점 없음

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = 오류
window-toast-dismiss = 닫기
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = 실행 취소
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text } 알림에 실행 취소가 있습니다.
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = 파일 선택 윈도우를 여는 중…
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }, { $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }, { $name }의 서재
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = 서재 선택. 읽기 수준에서는 책의 독서 상태를 지정하고, 읽던 위치를 보관하고, 하이라이트하고, 책을 오프라인으로 보관하고, Kobo를 동기화할 수 있습니다.
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = 설정의 다른 기기를 엽니다: 연결, 접근 권한 및 연결 해제.
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }, { $line }. { $action } 버튼은 사이드바에 있습니다. 검색에서 { $back } 키를 세 번 누르십시오.
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = { $name }이(가) 연결을 요청합니다. 페어링 번호는 { $number }입니다. 허용 및 거부 버튼은 사이드바에 있으며, 검색에서 { $back } 키를 누르면 이동합니다. 설정의 다른 기기에서도 접근 권한을 선택할 수 있습니다.
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = { $name }의 서재를 표시하는 중입니다.
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = 이제 윈도우에 { $place }이(가) 표시됩니다.
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Tab 키를 누르면 사이드바에서 검색과 책으로 이동하고, { $back } 키를 누르면 뒤로 이동합니다. 사이드바에는 서재, 하이라이트와 내 단어장이 있는 노트, 통계 및 전자책 리더기의 검토와 기기 추출이 있는 동기화가 있습니다. 화살표 키로 책 사이를 이동하고, Return 키를 누르면 책 페이지를 엽니다. { $menu } 키를 누르면 책의 메뉴를 엽니다. { $search } 키를 누르면 검색으로 이동합니다. { $add } 키를 누르면 책을 추가합니다. { $settings } 키를 누르면 음성, 전자책 리더기 및 다른 기기가 있는 설정을 엽니다. Escape 키를 누르면 서재로 돌아갑니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = 탭에서 왼쪽 및 오른쪽 화살표 키를 누르면 하이라이트 또는 내 단어장이 표시됩니다. Tab 키를 누르면 검색, 책 및 목록으로 이동합니다. 목록에서는 위쪽 및 아래쪽 화살표 키로 항목 사이를 이동합니다. 하이라이트에서 Return 키를 누르면 하이라이트의 동작으로 이동합니다. 단어에서 Return 키를 누르면 전체 항목이 표시되고, Tab 키를 누르면 제거 버튼으로 이동합니다. Escape 키를 누르면 서재로 돌아갑니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Tab 키를 누르면 책의 동작을 거쳐 탭으로 이동하고, { $back } 키를 누르면 뒤로 이동합니다. 탭에서 왼쪽 및 오른쪽 화살표 키를 누르면 개요, 하이라이트, 리뷰 및 세부 정보가 표시됩니다. 개요에는 책이 속한 책장이 있습니다. Escape 키를 누르면 서재로 돌아갑니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Tab 키를 누르면 다음 체크 상자 또는 섹션으로 이동하고, { $back } 키를 누르면 뒤로 이동합니다. Space 키를 누르면 체크 상자를 체크하거나 칩을 선택합니다. 칩 섹션에서는 왼쪽 및 오른쪽 화살표 키로 칩 사이를 이동합니다. Escape 키를 누르면 필터를 닫습니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
# What a screen reader hears after F1 on Stats, Clean up, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Tab 키를 누르면 이 페이지를 거쳐 사이드바로 이동하고, { $back } 키를 누르면 뒤로 이동합니다. Escape 키를 누르면 서재로 돌아갑니다. { $search } 키를 누르면 검색으로 이동합니다. { $settings } 키를 누르면 설정을 엽니다. F1 키를 누르면 이 키를 다시 알려 줍니다.
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = { -brand-name }을 시작할 수 없습니다
window-start-failed-text = { $reason } { -brand-name }을 종료한 다음 다시 여십시오.
window-start-failed-quit = 종료
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = 시스템이 { -brand-name }의 윈도우를 열지 않았습니다.
