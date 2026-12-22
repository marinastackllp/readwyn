## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = 상태
sync-field-progress = 진행률
sync-field-rating = 평점
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = 읽은 시간
# What a row of the preview does.
sync-action-add = 추가
sync-action-update = 업데이트
sync-action-delete = 삭제
sync-action-keep = 유지
sync-action-set = 지정
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = 추가
sync-change-update = 업데이트
sync-change-delete = 삭제
sync-change-keep = 유지
# The thing that a change changes: "Add · Note".
sync-item-note = 메모
sync-item-highlight = 하이라이트
sync-item-colour = 색상
sync-item-date = 날짜
sync-item-word = 단어
sync-item-shelf = 책장

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = 모델
sync-feature-firmware = 펌웨어 버전
sync-feature-progress = 진행률
sync-feature-status = 독서 상태
sync-feature-rating = 평점
sync-feature-time-read = 읽은 시간
sync-feature-progress-to-device = 기기로 진행률 보내기
sync-feature-reading-to-device = 기기로 독서 상태, 평점 및 읽은 시간 보내기
sync-feature-highlight-colours = 하이라이트 색상
sync-feature-highlight-deletions = 하이라이트 삭제
sync-feature-highlights-to-device = 기기로 하이라이트 및 메모 보내기
sync-feature-my-words = 내 단어장
sync-feature-my-words-to-device = 기기로 내 단어장 보내기
sync-feature-collections = 책장을 컬렉션으로
sync-feature-collections-to-device = 기기로 책장 보내기
# The title of a sync in the history.
sync-record-from-device = 기기 → { -brand-name }
sync-record-to-device = { -brand-name } → 기기
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = 파일
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = 진행률
sync-carries-highlights = 하이라이트
sync-carries-notes = 메모
sync-carries-status = 독서 상태
sync-carries-rating = 평점
# How long the reader read the book.
sync-carries-time-read = 읽은 시간
sync-carries-shelves = 책장
sync-carries-my-words = 내 단어장

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = 기기 → { -brand-name }
sync-rules-app-device = { -brand-name } → 기기
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = 다시 검토
sync-rules-review = 검토
sync-rules-counted-again-after-last-sync = 마지막 동기화 후 다시 계산했습니다.
sync-rules-connected = 연결됨
sync-rules-app-can-see-model-books = 접근 권한을 부여하면 { -brand-name }이 기기의 모델과 책을 확인할 수 있습니다.
sync-rules-not-yet-added-by-device = 기기가 아직 추가하지 않음
sync-rules-not-opened = 열지 않음
sync-rules-on-the-sd-card = SD 카드에 있음
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = 책장, 평점, 리뷰 및 읽은 날짜
sync-rules-convert-epub-kepub-when-sending = 보낼 때 EPUB을 KEPUB으로 변환
sync-rules-kobos-own-format-better-page = Kobo 전용 형식: 페이지 번호와 독서 통계가 더 정확합니다. 텍스트는 그대로입니다.
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = 책을 개인 문서로 보내기
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = Kindle의 도서 목록이 아닌 문서 목록에 표시됩니다.
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = 다 읽은 상태 유지
sync-rules-device-app-leaves-out-status = 기기 → { -brand-name } 방향은 { -brand-name }에서 100% 읽은 책의 상태, 진행률 또는 읽은 시간을 바꾸지 않습니다.
sync-rules-merge-highlights-notes-words = 하이라이트, 메모 및 단어 병합
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = 끄면 하이라이트, 메모 및 단어를 바꾸므로, 대상의 각 책이 원본과 똑같아집니다.
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = 브라우저에서 접근 권한을 허용한 다음 연결을 마치십시오.
sync-rules-not-connected = 연결 안 됨
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = 개발자 키 필요 · 설정 › 독서 서비스
sync-rules-connected-needs-access = 연결됨 · 접근 권한 필요
sync-rules-connected-up-to-date = 연결됨 · 최신 상태
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html).
sync-rules-connected-busy = 연결됨 · 작업 중
sync-rules-connected-in-use = 연결됨 · 사용 중
sync-rules-connected-no-permission = 연결됨 · 권한 없음
sync-rules-connect-kobo-kindle-usb-cable = USB 케이블로 Kobo 또는 Kindle 연결
sync-rules-in-app = { -brand-name }에서
sync-rules-on-the-device = 기기에서
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = 없음
sync-rules-no-note = 메모 없음
sync-rules-a-shelf-in-app = { -brand-name } 책장
sync-rules-not-device-replacing-deletes-here = 기기에 없습니다. 바꾸면 여기에서 삭제됩니다.
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = 체크 안 됨

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = 연결했습니다.
sync-state-allow-access-browser-then-click = 브라우저에서 접근 권한을 허용한 다음 “연결 마치기”를 클릭하십시오.
sync-state-disconnected = 연결을 해제했습니다.
sync-state-apply = 적용

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = 동기화
sync-screen-eject-device = 기기 추출
sync-screen-no-device-connected = 연결된 기기 없음
sync-screen-connect-kobo-kindle-sync-reads = USB 케이블로 Kobo 또는 Kindle을 연결하십시오. Kobo에서는 화면의 Connect를 탭하십시오. 동기화는 검토하기 전까지 기기를 읽기만 합니다.
sync-screen-options = 옵션
sync-screen-your-devices = 전자책 리더기
sync-screen-finder-window-opens-at-device = Finder 윈도우에 기기가 열립니다. “허용”을 클릭하십시오.
sync-screen-choose-what-to-sync = 동기화할 항목 선택
sync-screen-run-either-direction-first-only = 어느 방향을 먼저 실행해도 되고, 한 방향만 실행해도 됩니다. 기록하기 전에 모든 변경 사항을 확인할 수 있습니다.
sync-screen-where-two-differ-target-takes = 두 값이 다르면 대상이 원본의 값을 따릅니다.
sync-screen-so-order-matters-after-you = 따라서 순서가 중요합니다: 한 방향을 적용하면 다른 방향은 변경 사항을 다시 계산합니다.
sync-screen-up-to-date = 최신 상태
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = 아직 양쪽에 모두 있는 책이 없습니다
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = 먼저 { $maker }에 책을 보내십시오
sync-screen-how-to-send = 동기화는 책을 복사하지 않습니다. 서재에서 표지 위에 포인터를 놓고 ‘{ $button }’을(를) 클릭하십시오.
# The button of the notice: it shows the library.
sync-screen-open-library = 서재 열기
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = 변경 사항 없음
sync-screen-counting-changes = 변경 사항 계산 중…
sync-screen-hide = 가리기
sync-screen-show = 보기
# Send to device and Remove from device write to the device: only a sync never adds or
# removes books there.
sync-screen-sync-never-adds-or-removes = { $count ->
   *[other] 동기화에서 제외됩니다. 동기화는 기기에 책을 추가하거나 기기에서 책을 제거하지 않습니다. 책을 보내거나 제거하려면 그 책의 페이지에서 하십시오.
}
sync-screen-keep-one-app-add-its = 책을 { -brand-name }에 보관하려면 “책 추가”로 그 파일을 추가하십시오. 그러면 다음 동기화에 포함됩니다.
sync-screen-app-leaves-these-out-every = { -brand-name }은 이 기기와의 모든 동기화에서 이 항목을 제외합니다.
sync-screen-options-for-this-device = 이 기기의 옵션
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = 이 기기를 처음 동기화하거나 이 기기로 처음 보내기 전까지, 이 스위치는 자체 옵션이 없는 모든 전자책 리더기에 적용되는 설정 › 전자책 리더기의 기본값을 변경합니다.
sync-screen-reading-services = 독서 서비스
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = 연결 해제…
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = 취소
sync-screen-recent-syncs = 최근 동기화
sync-screen-wait = 기다리기
sync-screen-stop-and-eject = 중단 후 추출
sync-screen-wait-sync-finish-before-you = 기기를 분리하기 전에 동기화가 끝날 때까지 기다리십시오. 그렇지 않으면 기기의 하이라이트가 손실될 수 있습니다.
sync-screen-ejecting-the-device = 기기 추출 중
sync-screen-allow = 허용
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = 이름 변경…
sync-screen-rename-spoken = { $device } 이름 변경…
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = 기기 이름
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = 저장

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = 하이라이트, 메모 및 단어 병합
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = 다 읽은 상태 유지
sync-review-review-the-sync = 동기화 검토
sync-review-nothing-change-device-app-agree = 변경 사항 없음: 기기와 { -brand-name }이 일치합니다.
sync-review-left-out = 제외됨

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = 실험적 기능

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = 기기 읽는 중
sync-ui-actions-syncing = 동기화 중
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = 연결 중

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = 기기
sync-not-available = 이 { $maker }에서 사용할 수 없음
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = 이 기기에서 사용할 수 없음
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = { $maker } 기기가 작업 중입니다
sync-blocked-held = 다른 프로그램이 { $maker } 기기를 사용하고 있습니다
sync-blocked-no-permission = { -brand-name }이 { $maker } 기기를 열 수 없습니다
sync-try-again = 다시 시도
sync-changes = { $count ->
   *[other] 변경 사항 { $count }개
}
sync-in-books = { $count ->
   *[other] (책 { $count }권)
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $changes } { $books }
sync-review-changes = { $changes } 검토
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = 마지막 동기화 후 다시 계산했습니다: { $books }은(는) 더 이상 되돌아가지 않습니다.
sync-counted-again-many = 마지막 동기화 후 다시 계산했습니다: { $books }은(는) 더 이상 되돌아가지 않습니다.
sync-nothing-goes = 서재에서 이 { $maker }로 보내는 항목이 없습니다. 아래 목록에 그 이유가 있습니다.
# The same text for a device without a model name.
sync-nothing-goes-device = 서재에서 이 기기로 보내는 항목이 없습니다. 아래 목록에 그 이유가 있습니다.
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = 책 페이지에서 책을 보내고 제거하십시오: EPUB, PDF 및 TXT는 Books 폴더에 들어가고, 책장의 책은 그 책장의 폴더에 들어갑니다. 이 Tolino에는 그 밖의 항목이 보내지지 않습니다. 아래 목록에 그 이유가 있습니다.
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest } 및 { $last }
# $library is the name of the open library.
sync-bring = { $maker }의 { $list }을(를) { $library }에 반영합니다.
sync-send = { $library }의 { $list }을(를) { $maker }에 보냅니다.
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = 보낸 책은 { $maker }을(를) 추출할 때 추가됩니다. 이 변경 사항을 보내려면 기기를 추출하고 추가가 끝날 때까지 기다린 다음 다시 연결하십시오.
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = { $when } { $changes }를 적용했습니다.
sync-applied-unticked = { $applied } { $count }개는 체크하지 않았습니다.
# The facts of the device box.
sync-books-on-device = { $count ->
   *[other] 기기에 있는 책 { $count }권
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
   *[other] { $count }권 보냄, 추출하면 추가됨
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
   *[other] 추출하면 책 { $count }권이 추가됩니다
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
   *[other] 전자책 리더기가 { $count }대 더 연결되어 있습니다
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }. { $hint }
sync-free = { $size } 사용 가능
sync-firmware = 펌웨어 { $version }
sync-since = { $date }부터 동기화
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
   *[other] 책 { $count }권 동기화됨
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = 동기화할 항목 선택 · { $changes }
sync-menu-sync-up-to-date = 동기화할 항목 선택 · 최신 상태
sync-connected-over = { $connection }로 연결됨
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB(MTP)
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
   *[other] 책 { $count }권
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = 이 서재
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
   *[other] { $books }이 { $device }에는 있지만 { $library }에는 없음
}
sync-read-on-device = 기기에서 { $percent } 읽음
# A time of a sync: "Today, 14:02".
sync-today-at = 오늘 { $time }
sync-yesterday-at = 어제 { $time }
# A time of a sync in the middle of a line: "last synced today, 14:02".
sync-today-at-in-line = 오늘 { $time }
sync-yesterday-at-in-line = 어제 { $time }
# A time on a day before yesterday: "3 Dec, 20:19". "date" is the short date of the day,
# with the year if it is not this year.
sync-date-at = { $date } { $time }
sync-today = 오늘
sync-yesterday = 어제
sync-last-synced = 마지막 동기화: { $when }
sync-service-line = { $what } · 마지막 동기화: { $when }
# The button of a row of a reading service while the user connects its account, and before.
# $name is the service, for example Goodreads.
sync-finish-connecting = { $name } 연결 마치기
sync-connect = { $name } 연결
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = 키 추가…
# The result of a sync in the list of recent syncs.
sync-applied = { $changes } 적용됨
sync-applied-left-out = { $changes } 적용됨 · { $left_out }개 제외됨
sync-books-changed = { $count ->
   *[other] 책 { $count }권 변경됨
}
sync-connected-changes = 연결됨 · 검토할 { $changes }
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = 연결됨 · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
   *[other] { $maker }에서 온 변경 사항 { $count }개
}
sync-changes-to-maker = { $count ->
   *[other] { $maker }에 보낼 변경 사항 { $count }개
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }, { $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
   *[other] 연결됨 · 이 서재에 없는 책 { $count }권
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = 마지막: { $name }, { $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = “{ $word }”은(는) { $place } 유지됩니다. 병합해도 아무것도 삭제되지 않습니다.
sync-on-maker = { $maker }에서
sync-shelf-stays = 책은 { $place } “{ $shelf }”에 그대로 있습니다. 병합해도 아무것도 삭제되지 않습니다.
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = 이 { $place }에서 책이 제거됨
sync-collection-on = { $maker } 컬렉션
sync-moves-back = { $maker }이(가) 더 앞서 있습니다. 이 변경으로 { $to }(으)로 되돌아갑니다. { $keep }을(를) 유지하려면 먼저 기기 → { -brand-name } 방향을 실행하십시오.
sync-here = 여기에서
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · 나중에 { $side } 변경됨
sync-changed-later-on = · 나중에 { $side } 변경됨({ $date })
sync-not-in-app = { -brand-name }에 없습니다. 바꾸면 { $maker }에서 삭제됩니다.
sync-highlight-stays = { $place } 유지됩니다. 병합해도 아무것도 삭제되지 않습니다.
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = { $on }개 체크됨
sync-kept = 병합으로 { $kept }개 유지됨
sync-ticked-of = { $all ->
   *[other] 변경 사항 { $all }개
} 중 { $on }개 체크됨
sync-left-out-word = 단어 · “{ $word }”
sync-left-out-highlight = 하이라이트 · { $title }
sync-left-out-shelf = 책장 · “{ $shelf }”
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = { $device }에서 { $changes }를 적용했습니다.
sync-applied-to = { $device }에 { $changes }를 적용했습니다.
sync-backed-up-kobo = 기기 데이터베이스를 백업했습니다.
sync-backed-up-kindle = Kindle의 파일을 백업했습니다.
sync-review-subtitle = { $device } · 변경할 항목을 체크하십시오. 적용하기 전에는 아무것도 기록되지 않습니다.
sync-quote-note = 메모: “{ $note }”
sync-still-writing = { -brand-name }이 아직 { $maker }에 기록하는 중
sync-state-sent-received = 책 { $sent }권을 보내고 책 { $received }권을 받았습니다.
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [1] 책 1권이 동기화되지 않았습니다. { $first }
   *[other] 책 { $count }권이 동기화되지 않았습니다. 첫 번째 책: { $first }
}
sync-state-ejected = { $name }을(를) 추출했습니다. 이제 분리할 수 있습니다.
sync-state-apply-changes = { $count ->
   *[other] 변경 사항 { $count }개 적용
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = { $name } 자체를 선택하십시오.
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { " " }· 동기화되지 않음
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = { -brand-name }에 { $name } 접근 권한 부여
sync-screen-pick-once = macOS에서 기기를 한 번 선택하라고 요청합니다. { -brand-name }이 기기를 기억하므로 이 { $maker }에 대해서는 이 요청이 다시 표시되지 않습니다.
# The same text for a device without a model name.
sync-screen-pick-once-device = macOS에서 기기를 한 번 선택하라고 요청합니다. { -brand-name }이 기기를 기억하므로 이 기기에 대해서는 이 요청이 다시 표시되지 않습니다.
sync-screen-select = { $name } 선택…
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }, { $connection }.
sync-device-spoken-facts = { $name }, { $connection }. { $facts }.
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = 최신 상태. { $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = 아직 양쪽에 모두 있는 책이 없습니다. { $text }
sync-direction-spoken-count = { $changes } { $books }. { $text }
sync-direction-spoken-counting = 변경 사항 계산 중. { $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = 변경 사항 없음. { $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }, { $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
   *[other] { $device }에 있는 책 { $count }권이 이 서재에 없습니다
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = 변경 사항
sync-review-book-spoken = { $title }, { $summary }
sync-review-change-spoken = { $label }: { $content }
sync-review-change-spoken-hint = { $label }: { $content }. { $hint }
sync-review-values-spoken = 이전 값 { $old }, 새 값 { $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }, 새 항목
sync-review-change-changed-spoken = { $field }, 변경됨
sync-review-change-deleted-spoken = { $field }, 삭제 예정
sync-review-change-kept-spoken = { $field }, 유지됨
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = 약 { $page }페이지
sync-review-page-spoken = { $page }페이지
sync-review-quote-spoken = { $text }. { $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text } { $note }
sync-review-shelf-spoken = { $name }, { $tail }
sync-review-stars-spoken = { $count ->
   *[other] 별 { $count }개
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = { $date }에 { -brand-name }과 처음 동기화함
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = 켜면 받는 쪽에만 있는 하이라이트, 메모 및 단어를 유지합니다. 끄면 이 항목을 바꾸므로, 각 책이 서재와 { $maker }에서 똑같아집니다.
sync-merge-spoken-from-device = 켜면 서재에만 있는 하이라이트, 메모 및 단어를 유지합니다. 끄면 이 항목을 바꾸므로, 서재의 각 책이 { $maker }에 있는 책과 똑같아집니다.
sync-merge-spoken-to-device = 켜면 { $maker }에만 있는 하이라이트, 메모 및 단어를 유지합니다. 끄면 이 항목을 바꾸므로, { $maker }의 각 책이 서재에 있는 책과 똑같아집니다.
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = 켜면 서재에서 100% 읽은 책을 다 읽은 상태로 유지합니다. { $maker }에서 동기화할 때 이 책의 상태, 진행률 및 읽은 시간은 제외됩니다. 끄면 다 읽은 책도 이 값을 { $maker }에서 반영합니다.
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = 이 서재에 없는 책
sync-device-book-spoken = { $title }, { $author } 지음. { $facts }
sync-device-book-spoken-no-author = { $title }. { $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }, { $summary }: { $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
    [1] 상태
   *[other] 상태 변경 { $count }개
}
sync-review-kind-progress = { $count ->
    [1] 진행률
   *[other] 진행률 변경 { $count }개
}
sync-review-kind-rating = { $count ->
    [1] 평점
   *[other] 평점 변경 { $count }개
}
sync-review-kind-time-read = { $count ->
    [1] 읽은 시간
   *[other] 읽은 시간 변경 { $count }개
}
sync-review-kind-highlight = { $count ->
   *[other] 하이라이트 { $count }개
}
sync-review-kind-note = { $count ->
   *[other] 메모 { $count }개
}
sync-review-kind-colour = { $count ->
   *[other] 색상 { $count }개
}
sync-review-kind-date = { $count ->
   *[other] 날짜 { $count }개
}
sync-review-kind-word = { $count ->
   *[other] 단어 { $count }개
}
sync-review-kind-shelf = { $count ->
   *[other] 책장 { $count }개
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, and SyncServiceReviewNoneLeftOut.dc.html). $service is the
# name of the service, for example "Goodreads".
sync-service-review-subtitle-changes = { $service } · 동기화할 변경 사항을 체크하십시오. 동기화하기 전에는 아무것도 보내지 않습니다.
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = 아직 { $service }에 없음
sync-service-review-removed-on-service = { $service }에서 제거됨
# $date is a short date: "20 Nov".
sync-service-review-changed-on = { $service }에서 변경됨({ $date })
sync-service-review-ticked-changes = { $all ->
   *[other] 변경 사항 { $all }개
} 중 { $on }개 체크됨
sync-service-review-sync-changes = { $count ->
   *[other] 변경 사항 { $count }개 동기화
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service }에서는 이 변경 사항이 함께 바뀝니다.
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = 진행률
sync-service-review-progress-tail = { "\u00A0" }· 동기화 대상 아님
sync-service-review-progress-note = 동기화는 진행률을 보내지 않습니다. 책의 진행률을 보내려면 책 메뉴에서 “{ $service }에 진행률 보내기”를 사용하십시오.
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent }% · 마지막 전송 { $last }%({ $date })
sync-service-review-progress-never = { $percent }% · 보낸 적 없음
sync-service-review-review-date = { $service }은(는) 새 리뷰 또는 변경된 리뷰에 리뷰를 받은 날의 날짜를 붙입니다.
sync-service-review-fetching = { $service } 책장을 읽는 중…
sync-service-review-fetching-note = { $service }은(는) 1초에 요청을 1개만 허용하므로, 서재가 크면 시간이 걸립니다.
sync-service-review-nothing = 동기화할 항목 없음
sync-service-review-nothing-note = 책장, 평점, 리뷰 및 읽은 날짜가 { -brand-name }과 { $service }에서 동일합니다.
sync-service-review-nothing-left-out-note = 다른 책은 { -brand-name }과 { $service }에서 동일합니다.
sync-service-review-done = 완료
# The fields of a change in the review: "Update · Rating".
sync-service-field-status = 상태
sync-service-field-shelf = 책장
sync-service-field-rating = 평점
sync-service-field-review = 리뷰
sync-service-field-spoilers = 스포일러
sync-service-field-date-read = 읽은 날짜
sync-service-spoilers-yes = 스포일러 포함
sync-service-spoilers-no = 스포일러 없음
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
   *[other] 책 { $count }권이 검토 후에 변경되어 제외되었습니다: 확인하려면 다시 동기화하십시오.
}
sync-service-review-sync-plain = 동기화
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = { $service }과(와) 동기화 중…
sync-service-syncing-changes = { $count ->
   *[other] 변경 사항 { $count }개 체크됨
} · 다른 항목은 변경되지 않습니다.
sync-service-syncing-send-take = { $sent ->
   *[other] 책 { $sent }권
} 보내고 { $taken ->
   *[other] 책 { $taken }권
} 받는 중
sync-service-syncing-send = { $sent ->
   *[other] 책 { $sent }권
} 보내는 중
sync-service-syncing-take = { $taken ->
   *[other] 책 { $taken }권
} 받는 중
sync-service-syncing-note = { $service }은(는) 1초에 요청을 1개만 허용하므로, 책마다 몇 초가 걸립니다. 동기화가 끝날 때까지 앱을 열어 두십시오.
sync-service-syncing-button = 동기화 중…
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = { $service }과(와) 동기화됨
sync-service-done-counts = { $sent ->
   *[other] 책 { $sent }권
} 보냄, { $received ->
   *[other] 책 { $received }권
} 받음
sync-service-done-sent-books = { $sent ->
   *[other] 책 { $sent }권
} 보냄
sync-service-done-received-books = { $received ->
   *[other] 책 { $received }권
} 받음
sync-service-done-nothing = 보내거나 받은 항목이 없습니다.
sync-service-done-sent = { $service }에 보냄
sync-service-done-received = { $service }에서 받음
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
   *[other] 책 { $count }권
}
sync-service-done-didnt-sync = { " " }· 동기화되지 않음
sync-service-done-added = { $service }에 추가됨
sync-service-left-unticked = 체크하지 않았습니다. 다음 검토에 다시 표시됩니다.
sync-service-left-changed = 검토 후에 변경되었습니다. 변경 사항을 보려면 다시 동기화하십시오.
sync-service-left-while-syncing = 동기화 중에 변경되었습니다. 다음 동기화 때 변경 사항을 보냅니다.
