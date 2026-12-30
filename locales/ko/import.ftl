import-add-prompt = 추가
import-adding-books = 책 추가 중
import-adding-progress = 책 { $total }권 중 { $current }번째 추가 중
import-converting-progress = 책 { $total }권 중 { $current }번째를 EPUB 3으로 변환 중
import-uploading-progress = 책 { $total }권 중 { $current }번째 업로드 중
import-added = { $count ->
    [0] 추가한 책이 없습니다.
   *[other] 책 { $count }권을 추가했습니다.
}
import-added-to = { $count ->
    [0] 추가한 책이 없습니다.
   *[other] { $library }에 책 { $count }권을 추가했습니다.
}
import-files-skipped = { $count ->
   *[other] 파일 { $count }개를 건너뛰었습니다.
}
import-already = { $count }권은 이미 서재에 있습니다.
import-no-pages = “{ $name }”을(를) 건너뛰었습니다: 페이지 이미지가 없습니다.
import-failed = { $name } 실패: { $reason }
import-more-failed = { $count }개가 더 실패했습니다.
import-not-reviewed = { $count ->
   *[other] 파일 { $count }개가 이미 있는 책과 같아 보여서 추가하지 않았습니다.
}
import-the-library = 서재

import-drop-accepted = { -brand-name }은 EPUB, MOBI, AZW3, PDF 및 OEB 파일과 CBZ, CB7 및 CBT 만화를 추가하고, MOBI, AZW3, PDF 및 OEB를 EPUB 3으로 변환합니다.
import-drop-unsaved = 먼저 변경 사항을 저장하거나 취소하십시오
import-drop-no-library = 책을 추가하려면 서재를 여십시오
import-drop-no-library-note = 먼저 서재를 생성하거나 calibre에서 서재를 가져오십시오.
import-drop-cant-add = { -brand-name }은 이 파일을 추가할 수 없습니다
import-drop-cant-add-books = { $system ->
    [mac] 이 Mac은 책을 추가할 수 없습니다
   *[other] 이 컴퓨터는 책을 추가할 수 없습니다
}
import-drop-needs-admin = 책을 추가하려면 { $name }에서 관리자 권한 수준이 필요합니다.
import-drop-add = { $library }에 { $count ->
   *[other] 책 { $count }권
}을 추가하려면 놓으십시오
import-drop-skipped = { $count ->
   *[other] 파일 { $count }개는 건너뜁니다.
}
import-drop-details = { $files ->
   *[other] { -brand-name }이 파일의 세부 정보를 읽습니다.
}
import-drop-details-converts = { $files ->
   *[other] { -brand-name }이 파일의 세부 정보를 읽고 { $formats }을(를) EPUB 3으로 변환합니다.
}
import-drop-list-and = { $rest } 및 { $last }
import-drop-row-skipped = 건너뜀
import-drop-folder = 폴더
import-drop-file = 파일
import-drop-more = 외 { $count }개

import-title = calibre에서 가져오기
import-subtitle = { -brand-name }은 calibre 서재를 한 번 복사합니다. calibre는 그대로 유지됩니다.
import-field-source = calibre 서재
import-field-into = 가져올 서재
import-field-keeps = 가져오는 항목
import-keeps-spoken = 가져오는 항목: { $items }
import-keeps-and = { $all }, { $item }
import-sheet-spoken = { $keeps }. { $time } { $using }
import-keep-details = 제목, 저자, 시리즈 및 태그
import-keep-files = 책 파일 및 표지
import-keep-ids = 책 ID 및 식별자
import-keep-ratings = 평점 및 리뷰
import-keep-kobo = Kobo 독서 데이터
import-keep-goodreads = Goodreads 책장 및 날짜
import-keep-converted = EPUB 3으로 변환된 MOBI, AZW3 및 PDF
import-choose = 선택…
import-choose-name = 다른 calibre 서재 선택…
import-choose-spoken = 현재 calibre 서재: { $folder }
import-scan-spoken = { $folder }에서 { $line }
import-scan-renamed-spoken = { $found }. 이제 새 서재의 이름은 { $name }입니다.
import-choose-prompt = 선택
import-reading = 서재 읽는 중…
import-new-library = 새 서재
import-into-new-spoken = 새 서재로 가져오기
import-name-placeholder = 서재 이름
import-empty = 비어 있음
import-into-empty-spoken = { $name }, 비어 있음
import-into-library-spoken = { $name }, { $books }
import-into-place-spoken = { $count }개 중 { $index }번째
import-keep-identifiers = 식별자
import-field-books = 책
import-books-comparing = { $library }에 이미 있는 책을 찾는 중…
import-books-new = { $new ->
    [0] { $library }에 이 calibre 서재의 책이 모두 있습니다.
   *[other] 책 { $new }권이 아직 { $library }에 없습니다.
}
import-books-have-note = 사본을 하나 더 가져오려면 목록 끝에 있는 책을 체크하십시오.
import-books-have = 이미 { $library }에 있음 · { $count }
import-time-after-choose = 서재를 선택하면 걸리는 시간이 표시됩니다.
import-keep-using = 가져오는 동안에도 { -brand-name }을 계속 사용할 수 있습니다. 책은 도착하는 대로 표시됩니다.
import-cancel = 취소
import-starting = 가져오기 시작 중
import-window-shows-library = 이제 윈도우에 책을 가져올 서재가 표시됩니다.
import-sandbox-choose = calibre 서재의 폴더를 선택하십시오.
import-sandbox-note = { $system ->
    [mac] { -brand-name }은 직접 선택한 폴더만 열 수 있습니다. Finder는 { $default }에서 열립니다.
   *[other] { -brand-name }은 직접 선택한 폴더만 열 수 있습니다. 폴더를 선택하는 윈도우는 { $default }에서 열립니다.
}
import-sandbox-button = calibre 서재 선택…

import-device-title = { $device }에서 가져오기
import-device-menu = { $device }에서 가져오기…
import-device-welcome-line = 책을 이 서재로 복사합니다. 전자책 리더기는 그대로 유지됩니다.
import-device-subtitle = { -brand-name }이 책을 복사합니다. 전자책 리더기는 그대로 유지됩니다.
import-device-books = 책
import-device-reading = 전자책 리더기 읽는 중…
import-device-new = { $count ->
   *[other] 전자책 리더기의 책 { $count }권이 { $library }에 없습니다.
}
import-device-have = { $count ->
   *[other] 다른 { $count }권은 이미 있습니다.
}
import-device-all = 모든 책
import-device-chosen = { $total }권 중 { $chosen }권 선택
import-device-cannot = 가져올 수 없는 책 · { $count }
import-device-protected = 복사 방지가 있음
import-device-needs-password = 암호가 필요함
import-device-cloud = 클라우드에만 있고 전자책 리더기에는 없음
import-device-format = { -brand-name }은 { $format } 파일을 읽지 못함
import-device-gone = 파일이 전자책 리더기에 없음
import-device-damaged = 파일이 손상됨
import-device-read = { $percent } 읽음
import-device-finished = 다 읽음
import-device-not-opened = 열지 않음
import-device-row-spoken = { $author } 지음. { $facts }
import-device-sync = 진행률, 하이라이트 및 메모는 동기화로 가져옵니다.
import-device-sync-offer = 책을 가져온 다음 { -brand-name }이 동기화를 제안합니다.
import-device-none = { $device }의 모든 책이 이미 { $library }에 있습니다.
import-device-no-books = { $device }에 책이 없습니다.
import-device-cancel = 취소
import-device-done = 완료
import-device-running = { $device }에서 가져오는 중
import-device-note = { $device }의 연결을 유지하십시오. 가져오는 동안 책을 읽을 수 있습니다.
import-device-imported = { $device }에서 { $books }을 { $library }(으)로 가져왔습니다.
import-device-imported-none = { $device }에서 가져온 새 책이 없습니다.
import-device-left-out = { $count ->
   *[other] 책 { $count }권을 가져오지 못했습니다.
}
import-device-why-protected = { $title }: 복사 방지가 있음
import-device-why-needs-password = { $title }: 암호가 필요함
import-device-why-cloud = { $title }: 클라우드에만 있고 전자책 리더기에는 없음
import-device-why-format = { $title }: { -brand-name }은 { $format } 파일을 읽지 못함
import-device-why-gone = { $title }: 파일이 전자책 리더기에 없음
import-device-why-damaged = { $title }: 파일이 손상됨
import-device-more = { $count ->
   *[other] 그 밖에 책 { $count }권을 가져오지 못했습니다.
}
import-device-show = 새 책 보기
import-device-bring = 진행률과 하이라이트 가져오기…
import-device-unplugged = 가져오기가 중단되었습니다. 전자책 리더기의 연결이 끊어졌습니다.
import-device-stopped = 가져오기가 중단되었습니다.
import-device-connect-again = { $books } 중 { $done }권이 { $library }에 있습니다. 나머지를 가져오려면 전자책 리더기를 연결하고 다시 가져오십시오.
import-device-again = { $books } 중 { $done }권이 { $library }에 있습니다. 나머지를 가져오려면 다시 가져오십시오.

import-goodreads-title = Goodreads에서 가져오기
import-goodreads-subtitle = Goodreads 내보내기 파일에서 책장, 평점, 리뷰 및 읽은 날짜를 가져옵니다.
import-goodreads-step-open = goodreads.com에서 { $books }, { $export } 순서로 여십시오.
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = { $button } 버튼을 클릭하십시오. 내보내기 파일이 준비되면 다운로드하십시오.
import-goodreads-export-library = Export Library
import-goodreads-step-choose = 여기에서 파일을 선택하십시오. 파일 이름은 { $file }입니다.
import-goodreads-notice = { $library }에 이미 있는 책만 변경됩니다.
import-goodreads-notice-note = 모든 변경 사항을 먼저 보여 줍니다. 리뷰는 긴 리뷰도 전체를 가져옵니다.
import-goodreads-choose = 파일 선택…
import-goodreads-prompt = 선택
import-goodreads-not-read = { -brand-name }이 이 파일을 읽지 못했습니다. Export Library에서 받은 파일을 선택하십시오.
import-goodreads-too-large = 이 파일은 가져오기에 너무 큽니다: { -brand-name }은 최대 { $size } MB까지 읽습니다. 아무것도 가져오지 않았습니다. 파일을 나눈 다음 각 부분을 가져오십시오.
import-goodreads-not-text = 이 파일은 Goodreads 서재 내보내기 파일이 아닙니다: 텍스트 파일이 아닙니다. Export Library로 받은 파일을 선택하십시오.
import-goodreads-reading = 내보내기 파일 읽는 중…
import-goodreads-reading-note = { -brand-name }이 내보내기 파일의 각 책을 { $library }에서 찾습니다.
import-goodreads-review-subtitle = { $file } · 가져올 변경 사항을 체크하십시오. 가져오기 전에는 아무것도 바뀌지 않습니다.
import-goodreads-found-by-id = Goodreads ID로 찾음
import-goodreads-found-by-isbn = ISBN으로 찾음
import-goodreads-found-by-title = 제목과 저자로 찾음
import-goodreads-whole-review = 전체 리뷰({ $length }자)입니다. { $library }에는 처음 { $start }자만 있습니다: Goodreads 동기화로는 그 이상 받을 수 없습니다.
import-goodreads-linked = 이 변경 사항은 함께 가져옵니다.
import-goodreads-import-changes = { $count ->
   *[other] 변경 사항 { $count }개 가져오기
}
import-goodreads-import = 가져오기
import-goodreads-importing = 가져오는 중…
import-goodreads-not-imported = 가져오지 않음
import-goodreads-not-imported-tail = { " " }· { $count ->
   *[other] 내보내기 파일의 책 { $count }권
}
import-goodreads-not-in-library = { $library }에 없음
import-goodreads-several-books = { $library }의 책 { $count }권과 일치
import-goodreads-another-edition = 내보내기 파일의 다른 판이 이 책과 일치함
import-goodreads-same = { $count ->
   *[other] 내보내기 파일의 다른 책 { $count }권은 { $library }에서도 동일합니다.
}
import-goodreads-nothing = 가져올 항목 없음
import-goodreads-nothing-other-same = { $count ->
   *[other] 내보내기 파일의 나머지 책 { $count }권은 { $library }에서도 동일합니다.
}
import-goodreads-nothing-all-same = { $count ->
   *[other] 내보내기 파일의 책 { $count }권은 { $library }에서도 동일합니다.
}
import-goodreads-nothing-none = 내보내기 파일의 책 중 { $library }에 있는 책이 없습니다.
import-goodreads-nothing-reasons = 내보내기 파일의 책 중 { $library }에 가져올 수 있는 책이 없습니다. 이유는 목록에 있습니다.
import-goodreads-done-title = Goodreads에서 가져옴
import-goodreads-done-changed = { $count ->
   *[other] { $library }의 책 { $count }권 변경됨
}
import-goodreads-done-nothing = { $library }에서 변경된 항목이 없습니다.
import-goodreads-done-didnt-come = { " " }· 가져오지 않음
import-goodreads-left-unticked = 체크하지 않았습니다.
import-goodreads-state-imported = { $count ->
   *[other] Goodreads에서 책 { $count }권의 변경 사항을 가져왔습니다.
}
import-device-not-loaded = 기기의 책을 불러오지 못했습니다. { $reason }
import-goodreads-not-complete = Goodreads에서 가져오기를 완료하지 못했습니다. { $reason }
import-library-not-read = calibre 서재를 읽지 못했습니다. { $reason }
import-not-compared = 책을 서재와 비교하지 못했습니다. { $reason }
import-not-started = 가져오기를 시작하지 못했습니다. { $reason }
import-not-stopped = 가져오기를 중단하지 못했습니다. { $reason }
