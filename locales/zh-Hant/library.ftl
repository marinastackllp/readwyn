## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = 書庫
library-add-books = 加入書籍
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with the two ways to add books (LibraryAddMenu.dc.html).
library-add-books-more = 更多加入書籍的方式
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = 選擇檔案⋯
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = 從 calibre 匯入⋯
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = 從 Goodreads 匯入⋯
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = 打開
library-loading = 正在載入⋯
# The button of the 3D library, for a screen reader.
library-enter-3d = 進入 3D 書庫
library-try-again = 重試
library-empty = 沒有符合的書籍。
library-empty-on-device = 此列表中沒有任何書籍在裝置上。

### The toolbar, the sort, and the layout.

library-filter = 篩選
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] 篩選
   *[other] 篩選，已開啟 { $count } 個篩選條件
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = 書架和智慧型書架、類型、標籤、作者、系列、語言和格式
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = 排序：{ $key }
library-sort-by = 排序方式
library-sort-newest = 最新的在前
library-sort-oldest = 最舊的在前
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = 閱讀進度最高的在前
library-sort-least-read = 閱讀進度最低的在前
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = 最高的在前
library-sort-lowest = 最低的在前
library-sort-z-a = Z 到 A
library-sort-a-z = A 到 Z
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = 依加入日期排序，最新的在前
library-group-series = 依系列分組
library-group-series-line = 每個系列顯示為一格
library-layout-grid = 格狀
library-layout-list = 列表
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = 閱讀狀態
library-tab-all = 全部
library-tab-reading = 閱讀中
library-tab-next-up = 接著讀
library-tab-to-read = 想讀
library-tab-read = 已讀
library-tab-did-not-finish = 放棄閱讀
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }，{ $books }
library-status-tab-spoken-filtered = { $label }，符合篩選條件的 { $books }
# The tabs of the library of another device.
library-offline-all = 全部
library-offline-only = 可離線使用
# The columns of the list.
library-column-title = 書名
library-column-author = 作者
library-column-status = 狀態
library-column-progress = 進度
library-column-rating = 評分
library-column-last-read = 上次閱讀
library-column-added = 加入日期
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = 已排序，{ $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = 顯示方式
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = 選擇書籍的順序，以及同一系列的書籍是否顯示為一組

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = 無閱讀狀態
# The language of a book: "in Tamil".
library-book-language = 語言：{ $language }
library-book-comic = 漫畫
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = { $series } 系列的第 { $number } 本
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }，{ $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }，狀態：{ $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = 已選取
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = 第 { $index } 項，共 { $count } 項
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = 此處有 { $books } 本，共 { $size ->
   *[other] { $size } 本
}
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }，已讀 { $read } 本
# A book of another computer that is kept on this computer, in its description.
library-book-kept = 可離線使用
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = 僅在 { $device } 上
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = 正在製作有聲書
library-book-audiobook-ready = 有聲書已就緒
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = 按 Return 鍵會打開書籍頁面
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = 按 Return 鍵會打開系列頁面
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = { $series } 系列
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = 上次閱讀：{ $date }
library-book-not-read = 尚未閱讀
library-book-added = 加入日期：{ $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }，{ $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }，{ $own }

### The search.

library-clear-search = 清除搜尋
library-search-books = 書籍
library-search-authors = 作者
library-search-series = 系列
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] ↑ ↓ 移動 · Return 打開 · Esc 關閉
   *[other] ↑ ↓ 移動 · Enter 打開 · Esc 關閉
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = 在書名、作者和系列中，{ $count ->
    [0] 沒有書籍符合
   *[other] 有 { $shown } 本書符合
}「{ $query }」
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · 只顯示這些書籍
# A search that matches no book, for a screen reader, while a status tab other than All is
# chosen: the line, the tab, and the books that match in All. "No books match “Meditations”
# in titles, authors and series, in the tab Did not finish. 1 book matches in All."
library-search-none-tab = { $line }，在{ $tab }標籤頁中。{ $all ->
    [0] 全部標籤頁中也沒有符合的書籍。
   *[other] 全部標籤頁中有 { $shown } 本書符合。
}
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }，第 { $place } 項結果，共 { $count } 項
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }。上下方向鍵可在結果之間移動，按 Return 鍵會打開書籍頁面
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }。上下方向鍵可在結果之間移動，按 Return 鍵只會顯示這些書籍
library-search-spoken-book = { $title }，書籍
library-search-spoken-book-sub = { $title }，{ $sub }，書籍
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }，{ $kind ->
    [author] 作者
   *[series] 系列
}，{ $books }

### The Filter panel.

library-filter-title = 篩選
# The count of the filters that are on: "2 on".
library-filters-on = 已開啟 { $count } 個
library-clear-all = 全部清除
library-new-smart-shelf = 新增智慧型書架
library-filter-shelf = 書架
library-filter-genre = 類型
library-filter-tag = 標籤
library-filter-author = 作者
library-filter-series = 系列
library-filter-language = 語言
library-filter-format = 格式
library-filter-no-tag = 沒有此名稱的標籤。
library-filter-no-author = 沒有此名稱的作者。
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }。目前顯示 { $total } 位作者中的 { $shown } 位。輸入文字以尋找其他作者。
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }。目前顯示 { $total } 個標籤中的 { $shown } 個。輸入文字以尋找其他標籤。
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = 第 { $index } 項，共 { $count } 項
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = 第 1 項，共 { $count } 項，左右方向鍵可移動到其他項目
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = 第 1 項，共 { $count } 項，上下方向鍵可移動到其他項目
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = 已勾選的{ $kind ->
    [shelf] 書架
    [tag] 標籤
   *[author] 作者
}排在最前面
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = 智慧型書架
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = 已選擇 1 個
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = 未選擇
library-filter-any-series = 任何系列
library-show-all-shelves = 顯示全部 { $count } 個書架
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = 編輯智慧型書架 { $name }
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
library-filter-more-tags = { $count ->
   *[other] { $total } 個標籤中的 { $shown } 個 · 輸入文字以尋找更多
}
library-filter-more-authors = { $count ->
   *[other] { $total } 位作者中的 { $shown } 位 · 輸入文字以尋找更多
}
# The button that shows every genre: "All 14".
library-all-genres = 全部 { $count } 個
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = 僅限 { $name } 上的書籍
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = { $name } 上
library-on-the-device = 裝置上
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = 傳送到 { $maker }
library-send-to-device = 傳送到裝置
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = 傳送
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = 書架：{ $value }
library-chip-author = 作者：{ $value }
library-chip-series = 系列：{ $value }
library-chip-language = 語言：{ $value }
library-chip-format = 格式：{ $value }
library-chip-genre = 類型：{ $value }
library-chip-tag = 標籤：{ $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = 正在顯示 { $books }中的 { $shown } 本：
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line }{ $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = { $tab }標籤頁
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = 移除此篩選條件

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $books } 本，共 { $size } 本
library-with-read = { $count } · 已讀 { $read } 本
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = 此處有 { $books } 本，共 { $size } 本
library-series-page-here = 此處有 { $books }
library-series-start = 開始閱讀 { $title }
library-series-continue = 繼續閱讀 { $title }
library-series-read-again = 重新閱讀 { $title }
# The books of a series that the library does not have.
library-series-gap-book = 第 { $number } 本
library-series-gap-books = 第 { $from } 至 { $to } 本

### The welcome screen.

library-welcome = 歡迎使用 { -brand-name }
library-welcome-lead = 你的書籍、螢光標記和電子書閱讀器，都在同一個地方。從你已有的書籍開始。
library-welcome-add = 加入書籍
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
library-welcome-add-line = EPUB、MOBI、AZW3、PDF 和 OEB 檔案，以及 CBZ、CB7 和 CBT 漫畫。較舊的格式會產生一個 EPUB 3 副本供閱讀。
library-welcome-choose = 選擇檔案⋯
library-welcome-import = 從 calibre 匯入
library-welcome-import-line = 保留封面、系列、標籤、評分、書評、Goodreads 書架，以及你的 Kobo 資料。只需匯入一次，calibre 會保持原樣。
library-welcome-remote = 使用其他裝置上的書庫
library-welcome-remote-line = { $system ->
    [mac] 你的書籍存放在其他裝置上；你也可以在這台 Mac 上閱讀。
   *[other] 你的書籍存放在其他裝置上；你也可以在這台電腦上閱讀。
}
library-welcome-drop = 或將書籍檔案拖放到此視窗中的任何位置。
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }，{ $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }。{ $line }

### The import from calibre and the jobs.

library-scan-none = 找不到書籍
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
library-scan = 找到 { $books }，{ $size }
library-estimate-short = 此書庫只需不到一分鐘。
library-estimate-minutes = { $minutes ->
   *[other] 此書庫大約需要 { $minutes } 分鐘。
}
library-estimate-hours = { $hours ->
   *[other] 此書庫大約需要 { $hours } 小時。
}
library-estimate-hours-minutes = 此書庫大約需要 { $hours ->
   *[other] { $hours } 小時
} { $minutes ->
   *[other] { $minutes } 分鐘
}。
# The button that starts the import from calibre, without a count. A verb.
library-import = 匯入
# The same button with the count: "Import 1,204 books".
library-import-books = 匯入 { $books }
# The progress of a job: "12 of 1,204".
library-done-of-total = { $done } / { $total }
library-import-headline = 正在匯入第 { $done } 本，共 { $total } { $count ->
   *[other] 本書
}
# The book that the import copies now.
library-import-now = 目前：{ $title }
library-import-now-copying = 目前：{ $title }，正在複製
library-import-now-converting = 目前：{ $title }，正在將 { $format } 轉換為 EPUB 3
library-import-note = 書籍匯入後會陸續顯示在下方。匯入期間，你可以閱讀和同步。
library-stop-import = 停止匯入
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = 剩不到一分鐘
library-left-about = 大約還剩 { $time }
library-time-minutes = { $minutes } 分鐘
library-time-hours = { $hours } 小時
library-time-hours-minutes = { $hours } 小時 { $minutes } 分鐘
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · 還剩 { $time }
library-stack-left-short = { $progress } · 剩不到一分鐘
# The line of the switcher of the libraries during an import.
library-importing = 正在匯入 · { $progress }
# The toast of a step of the background that failed: the step, then $reason, the message of
# the error ("The disk is full. Make space on the disk, then try again.") or
# core-job-stopped-unexpectedly.
library-job-failed = { $kind ->
    [import] 已停止從 calibre 匯入。
    [compact] 已停止釋放空間。
    [covers] 已停止搜尋封面。
   *[details] 已停止搜尋詳細資訊。
}{ $reason }
library-import-stopped = 已停止匯入。{ $books }中已有 { $done } 本在 { $library } 中。
library-imported = 已將 { $books }匯入 { $library }。
library-import-problems = { $count ->
   *[other] 有 { $count } 本書發生問題。
}
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-problems = { $count ->
   *[other] 另有 { $count } 本書發生問題。
}
library-compact-stopped = 已停止釋放空間。沒有任何變更。
library-compacted = 已釋放 { $library } 的空間。
library-covers-stopped = 已停止搜尋封面。
library-covers-ended = 封面搜尋已結束。
library-details-stopped = 已停止搜尋詳細資訊。
library-details-ended = 詳細資訊搜尋已結束。

### The library of another device and the status card.

library-unreachable = 無法連線到 { $name }。
library-unreachable-text = 可離線使用的書籍仍可打開。{ $name } 恢復連線後，你的進度和螢光標記會傳送到該裝置。{ -brand-name } 每 30 秒會重試一次。
# The Sync button while the other device cannot be reached.
library-sync-needs = 同步需要 { $name }
library-sending-to = 正在傳送到 { $name }
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = 離線時的 { $count ->
   *[other] { $shown } 項變更
}已傳送 { $sent } 項
# The levels are names of server-level-*.
library-access-request = 要求{ $level }存取權。目前擁有{ $current }存取權。
library-pair-request = 要求打開你的書庫。它將取得{ $level }存取權；你可以在設定中變更。
library-libraries-on = { $name } 上的書庫
library-connection-to = 與 { $name } 的連線⋯
library-libraries = { $count ->
    [0] 還沒有書庫
   *[other] { $shown } 個書庫
}
# The books of a library that are available offline: "12 offline".
library-offline-count = { $count } 本可離線使用
