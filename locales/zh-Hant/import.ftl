## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = 加入
# The status while the app adds the books.
import-adding-books = 正在加入書籍
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = 正在加入第 { $current } 本書，共 { $total } 本
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = 正在將第 { $current } 本書轉換為 EPUB 3，共 { $total } 本
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = 正在上傳第 { $current } 本書，共 { $total } 本
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
import-added = { $count ->
    [0] 沒有加入書籍。
   *[other] 已加入 { $count } 本書。
}
import-added-to = { $count ->
    [0] 沒有加入書籍。
   *[other] 已將 { $count } 本書加入 { $library }。
}
import-files-skipped = { $count ->
   *[other] 已略過 { $count } 個檔案。
}
import-already = { $count } 本已在書庫中。
# A comic archive without a page image.
import-no-pages = 已略過「{ $name }」：其中沒有頁面影像。
# The reason is a sentence of the importer.
import-failed = { $name } 失敗：{ $reason }
import-more-failed = 另有 { $count } 個失敗。
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = 書庫

### The overlay of a drop.

import-drop-accepted = { -brand-name } 可加入 EPUB、MOBI、AZW3、PDF 和 OEB 檔案，以及 CBZ、CB7 和 CBT 漫畫，並將 MOBI、AZW3、PDF 和 OEB 轉換為 EPUB 3。
import-drop-unsaved = 請先儲存或取消你的變更
import-drop-no-library = 請打開書庫以加入書籍
import-drop-no-library-note = 請先建立書庫，或從 calibre 匯入書庫。
import-drop-cant-add = { -brand-name } 無法加入這些檔案
import-drop-cant-add-books = { $system ->
    [mac] 這台 Mac 無法加入書籍
   *[other] 這台電腦無法加入書籍
}
# The name is the name of the other device.
import-drop-needs-admin = 在 { $name } 上加入書籍需要管理者權限等級。
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = 拖放到這裡以將 { $count ->
   *[other] { $count } 本書加入
} { $library }
# Before import-drop-accepted.
import-drop-skipped = { $count ->
   *[other] 將略過 { $count } 個檔案。
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
   *[other] { -brand-name } 會讀取書籍的詳細資訊。
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
   *[other] { -brand-name } 會讀取書籍的詳細資訊，並將 { $formats } 轉換為 EPUB 3。
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest } 和 { $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = 已略過
import-drop-folder = 資料夾
import-drop-file = 檔案
# The files after the first rows of the list: "and 7 more".
import-drop-more = 以及另外 { $count } 個

### Import from calibre.

import-title = 從 calibre 匯入
import-subtitle = { -brand-name } 會將你的 calibre 書庫複製一次。calibre 完全保持原樣。
# The labels of the fields.
import-field-source = calibre 書庫
import-field-into = 匯入到
import-field-keeps = 匯入的內容
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = 匯入的內容：{ $items }
import-keeps-and = { $all }，{ $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }。{ $time }{ $using }
# What comes over from calibre.
import-keep-details = 書名、作者、系列和標籤
import-keep-files = 書籍檔案和封面
import-keep-ids = 書籍 ID 和識別碼
import-keep-ratings = 評分和書評
import-keep-kobo = Kobo 閱讀資料
import-keep-goodreads = Goodreads 書架和日期
import-keep-converted = 轉換為 EPUB 3 的 MOBI、AZW3 和 PDF
import-choose = 選擇⋯
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = 選擇其他 calibre 書庫⋯
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = 目前的 calibre 書庫：{ $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $line }，位於 { $folder }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }。新書庫現在名為 { $name }。
# The button of the folder dialog.
import-choose-prompt = 選擇
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = 正在讀取書庫⋯
import-new-library = 新書庫
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = 匯入到新書庫
import-name-placeholder = 書庫名稱
# A library without books, in the list of the libraries.
import-empty = 空的
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }，沒有書籍
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }，{ $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = 第 { $index } 項，共 { $count } 項
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = 識別碼
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = 書籍
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = 正在尋找 { $library } 已有的書籍⋯
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] { $library } 已有此 calibre 書庫中的每本書。
   *[other] 有 { $new } 本書尚未在 { $library } 中。
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = 勾選列表末尾的書籍，即可再匯入一個副本。
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = 已在 { $library } 中 · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = 選擇書庫後會顯示所需時間。
import-keep-using = 匯入期間，你可以繼續使用 { -brand-name }。書籍會在匯入後陸續顯示。
import-cancel = 取消
# The status while the app starts the import.
import-starting = 正在開始匯入
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = 視窗現在顯示書籍匯入的書庫。
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = 請選擇你的 calibre 書庫資料夾。
import-sandbox-note = { $system ->
    [mac] { -brand-name } 只能打開你選擇的資料夾。Finder 會在 { $default } 打開。
   *[other] { -brand-name } 只能打開你選擇的資料夾。選擇資料夾的視窗會在 { $default } 打開。
}
import-sandbox-button = 選擇 calibre 書庫⋯

### Import from an e-reader: crates/ryn-view/src/import/device.rs, and the boards
### ImportDevice*.dc.html and WelcomeDevice.dc.html. "device" is the name of the e-reader:
### "Kobo Clara 2E".

# The title of the sheet, and the way on the welcome page.
import-device-title = 從 { $device } 匯入
# The item of the menu of "Add books".
import-device-menu = 從 { $device } 匯入⋯
# The line under import-device-title on the welcome page.
import-device-welcome-line = 將其中的書籍複製到這個書庫。電子書閱讀器保持原樣。
import-device-subtitle = { -brand-name } 會複製書籍。電子書閱讀器保持原樣。
# The label of the list.
import-device-books = 書籍
# While the app reads the list of the books from the e-reader.
import-device-reading = 正在讀取電子書閱讀器⋯
# Under the label "Books": the count of the books that the library does not have.
import-device-new = { $count ->
   *[other] 電子書閱讀器上有 { $count } 本書不在 { $library } 中。
}
# After import-device-new, if the library has some of the books.
import-device-have = { $count ->
   *[other] 另有 { $count } 本已在其中。
}
# The check box that ticks every book, or none.
import-device-all = 所有書籍
# At the right of import-device-all: "3 of 4 chosen".
import-device-chosen = 已選擇 { $chosen } 本，共 { $total } 本
# The heading over the books that cannot come in, with their count.
import-device-cannot = 這些書籍無法匯入 · { $count }
# Why a book cannot come in, at the right of its row.
import-device-protected = 有防拷保護
import-device-cloud = 只在雲端，不在電子書閱讀器上
# "format" is the extension of the file: "TXT".
import-device-format = { -brand-name } 無法讀取 { $format } 檔案
import-device-gone = 它的檔案已不在電子書閱讀器上
import-device-damaged = 它的檔案已損壞
# How far the user read a book on the e-reader, after its size: "1.1 MB · 62% read".
import-device-read = 已讀 { $percent }
import-device-finished = 已讀完
import-device-not-opened = 尚未打開
# A row for a screen reader, after its title: "by Jane Austen. 1.1 MB, 62% read". "facts"
# also holds a reason: "by Andy Weir. Has copy protection".
import-device-row-spoken = { $author } 著。{ $facts }
# The notice under the list, and under it, when the sheet offers books.
import-device-sync = 你的進度、螢光標記和備註會隨同步一起匯入。
import-device-sync-offer = 書籍匯入後，{ -brand-name } 會提供同步。
# The sheet when the library has every book of the e-reader.
import-device-none = { $device } 上的每本書都已在 { $library } 中。
# The sheet when the e-reader has no book.
import-device-no-books = { $device } 上沒有書籍。
import-device-cancel = 取消
import-device-done = 完成
# The title of the import in the sidebar while it runs.
import-device-running = 正在從 { $device } 匯入
# The notice in the library while the import runs, under its bar.
import-device-note = 請讓 { $device } 保持連接。匯入期間你可以閱讀。
# The notice after the import. "books" is a count: "10 books".
import-device-imported = 已從 { $device } 將 { $books }匯入 { $library }。
import-device-imported-none = 沒有從 { $device } 匯入新書籍。
import-device-left-out = { $count ->
   *[other] 有 { $count } 本書未能匯入。
}
# A book that did not come in, and why, under import-device-left-out.
import-device-why-protected = { $title }：有防拷保護
import-device-why-cloud = { $title }：只在雲端，不在電子書閱讀器上
import-device-why-format = { $title }：{ -brand-name } 無法讀取 { $format } 檔案
import-device-why-gone = { $title }：它的檔案已不在電子書閱讀器上
import-device-why-damaged = { $title }：檔案已損壞
import-device-more = { $count ->
   *[other] 另有 { $count } 本書未能匯入。
}
# The buttons of the notice.
import-device-show = 顯示新書籍
import-device-bring = 匯入進度和螢光標記⋯
# The notice after a fault. The message of the fault follows import-device-stopped, for
# example "The disk is full. Make space on the disk, then try again."
import-device-unplugged = 匯入已停止：電子書閱讀器已中斷連線。
import-device-stopped = 匯入已停止。
import-device-connect-again = { $books }中已有 { $done } 本在 { $library } 中。請連接電子書閱讀器並重新匯入，以匯入其餘書籍。
import-device-again = { $books }中已有 { $done } 本在 { $library } 中。請重新匯入，以匯入其餘書籍。

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = 從 Goodreads 匯入
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = 從 Goodreads 匯出檔取得你的書架、評分、書評和閱讀日期。
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = 在 goodreads.com 上打開 { $books }，然後打開 { $export }。
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = 按一下 { $button }。匯出檔準備好後，將它下載。
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = 在這裡選擇該檔案。檔名為 { $file }。
# The notice under the steps: the import adds no book.
import-goodreads-notice = 只有 { $library } 已有的書籍會變更。
import-goodreads-notice-note = 你會先看到每項變更。書評會完整匯入，長篇書評也一樣。
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = 選擇檔案⋯
import-goodreads-prompt = 選擇
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = { -brand-name } 無法讀取這個檔案。請選擇「Export Library」提供的檔案。
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = 這個檔案太大，無法匯入：{ -brand-name } 最多可讀取 { $size } MB。沒有匯入任何內容。請分割檔案，然後分別匯入每個部分。
# The chosen file is not text.
import-goodreads-not-text = 這個檔案不是 Goodreads 書庫匯出檔：它不是文字檔。請選擇 Export Library 產生的檔案。
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = 正在讀取匯出檔⋯
import-goodreads-reading-note = { -brand-name } 會在 { $library } 中尋找匯出檔的每本書。
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · 勾選要匯入的變更。匯入之前不會變更任何內容。
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = 依 Goodreads ID 找到
import-goodreads-found-by-isbn = 依 ISBN 找到
import-goodreads-found-by-title = 依書名和作者找到
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
import-goodreads-whole-review = 完整書評共 { $length } 個字元。{ $library } 只有前 { $start } 個：與 Goodreads 同步只會提供這些。
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = 這些會一起匯入。
# The button of the review.
import-goodreads-import-changes = { $count ->
   *[other] 匯入 { $count } 項變更
}
# The button of the review while the app reads the export.
import-goodreads-import = 匯入
# The button of the review while the import runs.
import-goodreads-importing = 正在匯入⋯
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = 未匯入
import-goodreads-not-imported-tail = { " " }· { $count ->
   *[other] 匯出檔中的 { $count } 本書
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = 不在 { $library } 中
import-goodreads-several-books = 符合 { $library } 中的 { $count } 本書
import-goodreads-another-edition = 匯出檔中的另一個版本已對應到這本書
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
   *[other] 匯出檔中另有 { $count } 本書與 { $library } 中的相同。
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = 沒有要匯入的內容
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
   *[other] 匯出檔中的其他 { $count } 本書與 { $library } 中的相同。
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
   *[other] 匯出檔中的 { $count } 本書與 { $library } 中的相同。
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = 匯出檔中沒有任何書籍在 { $library } 中。
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = 已從 Goodreads 匯入
import-goodreads-done-changed = { $count ->
   *[other] 已變更 { $library } 中的 { $count } 本書
}
import-goodreads-done-nothing = { $library } 中沒有任何變更。
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· 這些項目未匯入
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = 未勾選。
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
   *[other] 已從 Goodreads 匯入 { $count } 本書的變更。
}
