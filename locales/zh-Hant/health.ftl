## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = 同一個檔案
health-match-same-edition = 同一版本
health-match-same-text = 相同的文字
health-match-other-edition = 同一本書，不同版本
# The groups of the checks.
health-group-details = 詳細資訊
health-group-series = 系列
health-group-names = 名稱
health-group-files = 檔案
# The names of the checks.
health-check-missing-details = 缺少詳細資訊
health-check-small-cover = 封面過小
health-check-invalid-isbn = 無效的 ISBN
health-check-series-gap = 系列有缺號
health-check-series-same-number = 序號重複
health-check-series-order = 系列順序
health-check-series-in-title = 書名含有系列
# The letter case: a text in capitals or in lower case.
health-check-case = 大小寫
health-check-author-spellings = 同一位作者，兩種拼寫
health-check-did-not-convert = 未能轉換
health-check-partly-converted = 部分轉換
health-check-broken-epub = 損壞的 EPUB
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = 這些書籍有計入的欄位沒有值。
health-about-small-cover = 封面的高度不到 870 像素。
health-about-invalid-isbn = ISBN 的長度錯誤，或檢查碼錯誤。
health-about-series-gap = 此系列缺少某個序號，而書庫中有該序號前後的書籍。
health-about-series-same-number = 一個系列中有兩本書的序號相同。
health-about-series-order = 系列序號的順序與出版日期的順序不同。
health-about-series-in-title = 這本書沒有系列，但書名中含有系列資訊。
health-about-case = 書名或作者全為大寫或全為小寫。
health-about-author-spellings = 兩個作者名稱在正規化之後相同。
health-about-did-not-convert = 有檔案未能轉換。之後版本的轉換器會再試一次。
health-about-partly-converted = 檔案只轉換了一部分：轉換器略過了超出限制之後的文字。之後版本的轉換器會再試一次。
health-about-broken-epub = EPUB 的資訊清單與檔案不一致，或目錄中的連結沒有指向任何內容。
health-about-drm = EPUB 含有加密的檔案，且該檔案不是經過混淆處理的字體。
# The fields that "Missing details" counts.
health-field-cover = 封面
health-field-description = 簡介
health-field-isbn = ISBN
health-field-publisher = 出版社
health-field-published = 出版日期
health-field-language = 語言
health-field-genre = 類型
health-field-pages = 頁數
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = 封面
health-missing-description = 簡介
health-missing-isbn = ISBN
health-missing-publisher = 出版社
health-missing-published = 出版日期
health-missing-language = 語言
health-missing-genre = 類型
health-missing-pages = 頁數
# The fields that a fix changes.
health-fix-title = 書名
health-fix-authors = 作者
health-fix-series = 系列

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = 修正大小寫⋯
health-panel-use-one-name = 使用同一個名稱⋯
health-panel-move-to-series = 移到系列⋯
health-panel-from-the-kept-book = 來自保留的書籍
health-panel-from-the-other-book = 來自另一本書
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · 保留的書籍已有此檔案
health-panel-comes-from-another-book = · 來自其中另一本書
health-panel-comes-from-other-book = · 來自另一本書

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = 格式
health-rules-size = 大小
health-rules-added = 加入日期
health-rules-status = 狀態
health-rules-highlights = 螢光標記
health-rules-shelves = 書架
health-rules-no-books-look-like-same = 沒有看似同一本書的書籍。
health-rules-these-books-look-like-same = 這些書籍看似同一本書。請將它們合併為一本，或將它們標示為非重複項目。
health-rules-nothing-to-fix = 沒有需要修正的項目。
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = 目前已讀取的檔案中沒有發現任何問題。
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = 已標示為非重複項目。
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = 隱藏已忽略的項目
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
health-rules-no-taller-cover-open-library = Open Library 或 Google Books 上沒有更高的封面。在這本書的封面變更之前，它不會出現在「封面過小」中。
health-rules-fetch-metadata = 取得詳細資訊
health-rules-fetch-a-cover = 取得封面
health-rules-edit-details = 編輯詳細資訊
health-rules-fix-case = 修正大小寫⋯
health-rules-move-to-series = 移到系列⋯
health-rules-fix-case-2 = 修正大小寫
health-rules-each-title-author-capitals-lower = 每個全為大寫或全為小寫的書名和作者，都會改為標題式大小寫。請勾選要變更的項目。在你儲存之前，不會有任何變更。
health-rules-use-one-name = 使用同一個名稱
health-rules-these-are-two-spellings-one = 這是同一位作者的兩種拼寫。請選擇每本書都要使用的名稱。
health-rules-move-to-series-2 = 移到系列
health-rules-series-information-moves-from-title = 系列資訊會從書名移到系列。請勾選要變更的項目。在你儲存之前，不會有任何變更。
health-rules-save = 儲存
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
health-rules-reads = 閱讀記錄
health-rules-identifiers = 識別碼
health-rules-reading-data = 閱讀資料
health-rules-data-status = 狀態
health-rules-data-progress = 進度
health-rules-data-rating = 評分
health-rules-data-review = 書評
health-rules-data-bookmarks = 書籤
health-rules-data-time-read = 閱讀時間
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = 請選擇如何處理這個檔案。
health-rules-choose-what-do-each-these = 請逐一選擇如何處理這些檔案。
health-rules-done = 完成
health-rules-add-to-that-book = 加入那本書
health-rules-add-as-new-book = 加入為新書籍
health-rules-skip = 略過

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = 取得缺少的詳細資訊⋯
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = 從 Open Library 和 Google Books
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] 「{ $library }」正在尋找更好的封面。一次只能執行一項搜尋：請等它結束。
   *[details] 「{ $library }」正在取得缺少的詳細資訊。一次只能執行一項搜尋：請等它結束。
}
health-fetch-search-details-stopped-error = 詳細資訊搜尋在完成前停止了。請重新開始。
health-fetch-starting-search-covers = 正在開始搜尋封面
health-fetch-starting-search-details = 正在開始搜尋詳細資訊
health-fetch-open-library-asks-one-request = Open Library 要求每秒只送出一個請求，因此需要一些時間。在你檢閱詳細資訊之前，不會有任何變更。
health-fetch-nothing-changes-until-you-review = 在你檢閱之前，不會有任何變更。
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = 書庫中沒有任何變更。
health-fetch-page-count = 頁數
health-fetch-genres = 類型
health-fetch-published-date = 出版日期
health-fetch-no-source-knows-book = 沒有任何來源收錄這本書。
health-fetch-no-source-has-missing-fields = 沒有任何來源提供缺少的欄位。
health-fetch-save-details = 儲存詳細資訊

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

health-screen-saving = 正在儲存
health-screen-merging = 正在合併
health-screen-fetching-a-cover = 正在取得封面
health-screen-adding-books = 正在加入書籍
health-screen-duplicates = 重複項目
health-screen-checks = 檢查項目
health-screen-library-health = 整理
health-screen-loading = 正在載入⋯
health-screen-fields-that-count = 計入的欄位
health-screen-ignore-for-this-book = 對這本書忽略
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = 再次顯示
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = 還原
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · 兩本書都有此格式的檔案。請選擇要保留的檔案。
health-screen-files = 檔案
health-screen-the-kept-book-gets = 保留的書籍會取得
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = 其他書籍沒有閱讀資料：只會取得它們的檔案。
health-screen-status-progress-rating-review-kept = 保留書籍的狀態、進度、評分和書評維持不變。
health-screen-compaction-frees-files-removed-book = 在設定 › 書庫中按一下「釋放空間」後，已移除書籍的檔案會從磁碟上移除。
health-screen-cancel = 取消
health-screen-merge = 合併
health-screen-nothing-to-change = 沒有需要變更的項目。
health-screen-skip-all = 全部略過
health-screen-not-duplicates = 非重複項目
health-screen-merge-2 = 合併副本⋯
health-screen-keep-this-book = 保留這本書

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = 正在儲存詳細資訊
health-fetch-review-details = 檢閱詳細資訊
health-fetch-stop = 停止
health-fetch-review-the-missing-details = 檢閱缺少的詳細資訊

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = 已合併《{ $title }》的副本。
health-rules-saved-changes = { $count ->
   *[other] 已儲存 { $count } 項變更。
}
# The toast after the review of "Add books".
health-rules-added-books = { $books ->
   *[other] 已加入 { $books } 本書。
}
health-rules-added-files = { $files ->
   *[other] 已將 { $files } 個檔案加入其書籍。
}
health-rules-added-books-and-files = 已加入 { $books ->
   *[other] { $books } 本書
}，並將 { $files ->
   *[other] { $files } 個檔案加入其書籍
}。
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = 閱讀中 · { $percent }%
health-rules-duplicates-first = 這些書籍看似同一本書。請將它們合併為一本，或將它們標示為非重複項目。目前顯示前 { $shown } 組，共 { $total } 組。
# The line of the findings of a check. The sentences after the first follow a space.
health-rules-books-no-value = { $count ->
   *[other] { $shown } 本書有計入的欄位沒有值。
}
health-rules-findings = { $count ->
   *[other] { $shown } 項檢查結果。
}
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = 已忽略 { $shown } 項。
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = 顯示已忽略的 { $shown } 項
health-rules-no-taller-covers = { $count ->
   *[other] { $shown } 本書沒有更高的封面。
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = 目前顯示前 { $shown } 項。
health-rules-save-changes = { $count ->
   *[other] 儲存 { $count } 項變更
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = 合併 { $count } 個副本
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }。請選擇要保留的書籍。它會取得{ $others ->
    [1] 另一本書的檔案和閱讀資料，另一本書會被移除
   *[other] 其他書籍的檔案和閱讀資料，其他書籍會被移除
}。
# The number of reads of the book (a noun): "1 read", "3 reads".
health-rules-reads-count = { $count ->
   *[other] { $count } 次閱讀
}
health-rules-highlights-count = { $count ->
   *[other] { $count } 項螢光標記或筆記
}
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · { $date } 加入
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
   *[other] { $count } 本書看似你已有的書籍
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
   *[other] 另外 { $count } 本書已加入書庫。{ $each }
}
health-rules-review-summary = 加入 { $adds } 個 · 略過 { $skips } 個
health-rules-add-files = { $count ->
   *[other] 加入 { $count } 個檔案
}
health-rules-match-format = · { $format } · 看似你已有的書籍：
health-rules-match-authors = { $authors } 著
health-rules-match-line = { $formats } · { $date } 加入
health-rules-add-note = 那本書已有 { $format }，因此無法將這個檔案加入其中。

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = 正在取得缺少的詳細資訊 · 第 { $done } 本，共 { $count ->
   *[other] { $total } 本書
}
# The headline after the run: "Found 18 missing details for 7 of 12 books".
health-fetch-found = 已為 { $looked ->
   *[other] { $looked_shown } 本書
}中的 { $books } 本找到 { $fields ->
   *[other] { $fields_shown } 項缺少的詳細資訊
}
health-fetch-kept-not-found = 有 { $count ->
   *[other] { $shown } 本書
}沒有任何來源收錄。
health-fetch-kept-no-values = 有 { $count ->
   *[other] { $shown } 本書
}缺少的欄位沒有任何來源提供。
health-fetch-kept-failed = 查詢 { $count ->
   *[other] { $shown } 本書
}時，來源沒有回應。
health-fetch-none = { $count ->
   *[other] 沒有任何來源提供這 { $shown } 本書缺少的詳細資訊。
}
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
health-fetch-none-failed = { $count ->
   *[other] 這 { $shown } 本書的來源都沒有回應。
}
health-fetch-review-subtitle = 為 { $books ->
   *[other] { $books_shown } 本書
}找到 { $fields ->
   *[other] { $fields_shown } 項缺少的詳細資訊
} · 僅限書籍沒有值的欄位。在你儲存之前，不會有任何變更。
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
health-fetch-small-cover = 低於 { $height } 像素：「整理」會將它列在「封面過小」之下。
health-fetch-ticked = 已勾選 { $ticked } 項，共 { $count ->
   *[other] { $all } 項詳細資訊
}
health-fetch-save-count = { $count ->
   *[other] 儲存 { $shown } 項詳細資訊
}
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
   *[other] 已儲存 { $shown } 項詳細資訊。
}
# The toast if fields got a value since the fetch: $saved is health-fetch-saved.
health-fetch-saved-kept = { $count ->
   *[other] { $saved }另有 { $shown } 個欄位在取得後已有值，因此保留原值。
}
# The note while the panel reads the files of the library.
health-panel-reading-files = 正在讀取書庫的檔案：還剩 { $left } 個。
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
   *[other] 有 { $shown } 個檔案尚未讀取。在 { $name } 上打開這個面板之前，檢查不會包含它們。
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in.
health-panel-files-not-read-headless = { $count ->
   *[other] 有 { $shown } 個檔案尚未讀取。檢查不會包含它們。
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
   *[other] { $count } 本書
}
# The source of a file in the sheet that merges duplicates, in a group of three or more.
health-panel-from-book = 來自《{ $title }》
