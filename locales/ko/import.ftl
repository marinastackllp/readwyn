## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = 추가
# The status while the app adds the books.
import-adding-books = 책 추가 중
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = 책 { $total }권 중 { $current }번째 추가 중
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = 책 { $total }권 중 { $current }번째를 EPUB 3으로 변환 중
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = 책 { $total }권 중 { $current }번째 업로드 중
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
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
# A comic archive without a page image.
import-no-pages = “{ $name }”을(를) 건너뛰었습니다: 페이지 이미지가 없습니다.
# The reason is a sentence of the importer.
import-failed = { $name } 실패: { $reason }
import-more-failed = { $count }개가 더 실패했습니다.
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = 서재

### The overlay of a drop.

import-drop-accepted = { -brand-name }은 EPUB, MOBI, AZW3, PDF 및 OEB 파일과 CBZ, CB7 및 CBT 만화를 추가하고, MOBI, AZW3, PDF 및 OEB를 EPUB 3으로 변환합니다.
import-drop-unsaved = 먼저 변경 사항을 저장하거나 취소하십시오
import-drop-no-library = 책을 추가하려면 서재를 여십시오
import-drop-no-library-note = 먼저 서재를 생성하거나 calibre에서 서재를 가져오십시오.
import-drop-cant-add = { -brand-name }은 이 파일을 추가할 수 없습니다
import-drop-cant-add-books = { $system ->
    [mac] 이 Mac은 책을 추가할 수 없습니다
   *[other] 이 컴퓨터는 책을 추가할 수 없습니다
}
# The name is the name of the other device.
import-drop-needs-admin = 책을 추가하려면 { $name }에서 관리자 권한 수준이 필요합니다.
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = { $library }에 { $count ->
   *[other] 책 { $count }권
}을 추가하려면 놓으십시오
# Before import-drop-accepted.
import-drop-skipped = { $count ->
   *[other] 파일 { $count }개는 건너뜁니다.
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
   *[other] { -brand-name }이 파일의 세부 정보를 읽습니다.
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
   *[other] { -brand-name }이 파일의 세부 정보를 읽고 { $formats }을(를) EPUB 3으로 변환합니다.
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest } 및 { $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = 건너뜀
import-drop-folder = 폴더
import-drop-file = 파일
# The files after the first rows of the list: "and 7 more".
import-drop-more = 외 { $count }개

### Import from calibre.

import-title = calibre에서 가져오기
import-subtitle = { -brand-name }은 calibre 서재를 한 번 복사합니다. calibre는 그대로 유지됩니다.
# The labels of the fields.
import-field-source = calibre 서재
import-field-into = 가져올 서재
import-field-keeps = 가져오는 항목
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = 가져오는 항목: { $items }
import-keeps-and = { $all }, { $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }. { $time } { $using }
# What comes over from calibre.
import-keep-details = 제목, 저자, 시리즈 및 태그
import-keep-files = 책 파일 및 표지
import-keep-ids = 책 ID 및 식별자
import-keep-ratings = 평점 및 리뷰
import-keep-kobo = Kobo 독서 데이터
import-keep-goodreads = Goodreads 책장 및 날짜
import-keep-converted = EPUB 3으로 변환된 MOBI, AZW3 및 PDF
import-choose = 선택…
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = 다른 calibre 서재 선택…
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = 현재 calibre 서재: { $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $folder }에서 { $line }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }. 이제 새 서재의 이름은 { $name }입니다.
# The button of the folder dialog.
import-choose-prompt = 선택
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = 서재 읽는 중…
import-new-library = 새 서재
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = 새 서재로 가져오기
import-name-placeholder = 서재 이름
# A library without books, in the list of the libraries.
import-empty = 비어 있음
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }, 비어 있음
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }, { $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = { $count }개 중 { $index }번째
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = 식별자
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = 책
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = { $library }에 이미 있는 책을 찾는 중…
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] { $library }에 이 calibre 서재의 책이 모두 있습니다.
   *[other] 책 { $new }권이 아직 { $library }에 없습니다.
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = 사본을 하나 더 가져오려면 목록 끝에 있는 책을 체크하십시오.
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = 이미 { $library }에 있음 · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = 서재를 선택하면 걸리는 시간이 표시됩니다.
import-keep-using = 가져오는 동안에도 { -brand-name }을 계속 사용할 수 있습니다. 책은 도착하는 대로 표시됩니다.
import-cancel = 취소
# The status while the app starts the import.
import-starting = 가져오기 시작 중
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = 이제 윈도우에 책을 가져올 서재가 표시됩니다.
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = calibre 서재의 폴더를 선택하십시오.
import-sandbox-note = { $system ->
    [mac] { -brand-name }은 직접 선택한 폴더만 열 수 있습니다. Finder는 { $default }에서 열립니다.
   *[other] { -brand-name }은 직접 선택한 폴더만 열 수 있습니다. 폴더를 선택하는 윈도우는 { $default }에서 열립니다.
}
import-sandbox-button = calibre 서재 선택…

### Import from an e-reader: crates/ryn-view/src/import/device.rs, and the boards
### ImportDevice*.dc.html and WelcomeDevice.dc.html. "device" is the name of the e-reader:
### "Kobo Clara 2E".

# The title of the sheet, and the way on the welcome page.
import-device-title = { $device }에서 가져오기
# The item of the menu of "Add books".
import-device-menu = { $device }에서 가져오기…
# The line under import-device-title on the welcome page.
import-device-welcome-line = 책을 이 서재로 복사합니다. 전자책 리더기는 그대로 유지됩니다.
import-device-subtitle = { -brand-name }이 책을 복사합니다. 전자책 리더기는 그대로 유지됩니다.
# The label of the list.
import-device-books = 책
# While the app reads the list of the books from the e-reader.
import-device-reading = 전자책 리더기 읽는 중…
# Under the label "Books": the count of the books that the library does not have.
import-device-new = { $count ->
   *[other] 전자책 리더기의 책 { $count }권이 { $library }에 없습니다.
}
# After import-device-new, if the library has some of the books.
import-device-have = { $count ->
   *[other] 다른 { $count }권은 이미 있습니다.
}
# The check box that ticks every book, or none.
import-device-all = 모든 책
# At the right of import-device-all: "3 of 4 chosen".
import-device-chosen = { $total }권 중 { $chosen }권 선택
# The heading over the books that cannot come in, with their count.
import-device-cannot = 가져올 수 없는 책 · { $count }
# Why a book cannot come in, at the right of its row.
import-device-protected = 복사 방지가 있음
import-device-cloud = 클라우드에만 있고 전자책 리더기에는 없음
# "format" is the extension of the file: "TXT".
import-device-format = { -brand-name }은 { $format } 파일을 읽지 못함
import-device-gone = 파일이 전자책 리더기에 없음
import-device-damaged = 파일이 손상됨
# How far the user read a book on the e-reader, after its size: "1.1 MB · 62% read".
import-device-read = { $percent } 읽음
import-device-finished = 다 읽음
import-device-not-opened = 열지 않음
# A row for a screen reader, after its title: "by Jane Austen. 1.1 MB, 62% read". "facts"
# also holds a reason: "by Andy Weir. Has copy protection".
import-device-row-spoken = { $author } 지음. { $facts }
# The notice under the list, and under it, when the sheet offers books.
import-device-sync = 진행률, 하이라이트 및 메모는 동기화로 가져옵니다.
import-device-sync-offer = 책을 가져온 다음 { -brand-name }이 동기화를 제안합니다.
# The sheet when the library has every book of the e-reader.
import-device-none = { $device }의 모든 책이 이미 { $library }에 있습니다.
# The sheet when the e-reader has no book.
import-device-no-books = { $device }에 책이 없습니다.
import-device-cancel = 취소
import-device-done = 완료
# The title of the import in the sidebar while it runs.
import-device-running = { $device }에서 가져오는 중
# The notice in the library while the import runs, under its bar.
import-device-note = { $device }의 연결을 유지하십시오. 가져오는 동안 책을 읽을 수 있습니다.
# The notice after the import. "books" is a count: "10 books".
import-device-imported = { $device }에서 { $books }을 { $library }(으)로 가져왔습니다.
import-device-imported-none = { $device }에서 가져온 새 책이 없습니다.
import-device-left-out = { $count ->
   *[other] 책 { $count }권을 가져오지 못했습니다.
}
# A book that did not come in, and why, under import-device-left-out.
import-device-why-protected = { $title }: 복사 방지가 있음
import-device-why-cloud = { $title }: 클라우드에만 있고 전자책 리더기에는 없음
import-device-why-format = { $title }: { -brand-name }은 { $format } 파일을 읽지 못함
import-device-why-gone = { $title }: 파일이 전자책 리더기에 없음
import-device-why-damaged = { $title }: 파일이 손상됨
import-device-more = { $count ->
   *[other] 그 밖에 책 { $count }권을 가져오지 못했습니다.
}
# The buttons of the notice.
import-device-show = 새 책 보기
import-device-bring = 진행률과 하이라이트 가져오기…
# The notice after a fault. The message of the fault follows import-device-stopped, for
# example "The disk is full. Make space on the disk, then try again."
import-device-unplugged = 가져오기가 중단되었습니다. 전자책 리더기의 연결이 끊어졌습니다.
import-device-stopped = 가져오기가 중단되었습니다.
import-device-connect-again = { $books } 중 { $done }권이 { $library }에 있습니다. 나머지를 가져오려면 전자책 리더기를 연결하고 다시 가져오십시오.
import-device-again = { $books } 중 { $done }권이 { $library }에 있습니다. 나머지를 가져오려면 다시 가져오십시오.

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = Goodreads에서 가져오기
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = Goodreads 내보내기 파일에서 책장, 평점, 리뷰 및 읽은 날짜를 가져옵니다.
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = goodreads.com에서 { $books }, { $export } 순서로 여십시오.
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = { $button } 버튼을 클릭하십시오. 내보내기 파일이 준비되면 다운로드하십시오.
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = 여기에서 파일을 선택하십시오. 파일 이름은 { $file }입니다.
# The notice under the steps: the import adds no book.
import-goodreads-notice = { $library }에 이미 있는 책만 변경됩니다.
import-goodreads-notice-note = 모든 변경 사항을 먼저 보여 줍니다. 리뷰는 긴 리뷰도 전체를 가져옵니다.
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = 파일 선택…
import-goodreads-prompt = 선택
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = { -brand-name }이 이 파일을 읽지 못했습니다. Export Library에서 받은 파일을 선택하십시오.
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = 이 파일은 가져오기에 너무 큽니다: { -brand-name }은 최대 { $size } MB까지 읽습니다. 아무것도 가져오지 않았습니다. 파일을 나눈 다음 각 부분을 가져오십시오.
# The chosen file is not text.
import-goodreads-not-text = 이 파일은 Goodreads 서재 내보내기 파일이 아닙니다: 텍스트 파일이 아닙니다. Export Library로 받은 파일을 선택하십시오.
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = 내보내기 파일 읽는 중…
import-goodreads-reading-note = { -brand-name }이 내보내기 파일의 각 책을 { $library }에서 찾습니다.
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · 가져올 변경 사항을 체크하십시오. 가져오기 전에는 아무것도 바뀌지 않습니다.
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = Goodreads ID로 찾음
import-goodreads-found-by-isbn = ISBN으로 찾음
import-goodreads-found-by-title = 제목과 저자로 찾음
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
import-goodreads-whole-review = 전체 리뷰({ $length }자)입니다. { $library }에는 처음 { $start }자만 있습니다: Goodreads 동기화로는 그 이상 받을 수 없습니다.
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = 이 변경 사항은 함께 가져옵니다.
# The button of the review.
import-goodreads-import-changes = { $count ->
   *[other] 변경 사항 { $count }개 가져오기
}
# The button of the review while the app reads the export.
import-goodreads-import = 가져오기
# The button of the review while the import runs.
import-goodreads-importing = 가져오는 중…
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = 가져오지 않음
import-goodreads-not-imported-tail = { " " }· { $count ->
   *[other] 내보내기 파일의 책 { $count }권
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = { $library }에 없음
import-goodreads-several-books = { $library }의 책 { $count }권과 일치
import-goodreads-another-edition = 내보내기 파일의 다른 판이 이 책과 일치함
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
   *[other] 내보내기 파일의 다른 책 { $count }권은 { $library }에서도 동일합니다.
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = 가져올 항목 없음
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
   *[other] 내보내기 파일의 나머지 책 { $count }권은 { $library }에서도 동일합니다.
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
   *[other] 내보내기 파일의 책 { $count }권은 { $library }에서도 동일합니다.
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = 내보내기 파일의 책 중 { $library }에 있는 책이 없습니다.
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = Goodreads에서 가져옴
import-goodreads-done-changed = { $count ->
   *[other] { $library }의 책 { $count }권 변경됨
}
import-goodreads-done-nothing = { $library }에서 변경된 항목이 없습니다.
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· 가져오지 않음
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = 체크하지 않았습니다.
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
   *[other] Goodreads에서 책 { $count }권의 변경 사항을 가져왔습니다.
}
