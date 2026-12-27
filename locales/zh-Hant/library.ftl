library-title = 書庫
library-add-books = 加入書籍
library-add-books-more = 更多加入書籍的方式
library-add-choose-files = 選擇檔案⋯
library-add-import-calibre = 從 calibre 匯入⋯
library-add-import-goodreads = 從 Goodreads 匯入⋯
library-browse-source = 瀏覽 { $source }
library-menu-open = 打開
library-loading = 正在載入⋯
library-enter-3d = 進入 3D 書庫
library-try-again = 重試
library-empty = 沒有符合的書籍。
library-empty-on-device = 此列表中沒有任何書籍在裝置上。

library-filter = 篩選
library-filter-spoken = { $count ->
    [0] 篩選
   *[other] 篩選，已開啟 { $count } 個篩選條件
}
library-filter-description = 書架和智慧型書架、類型、標籤、作者、系列、語言和格式
library-sort-button = 排序：{ $key }
library-sort-by = 排序方式
library-sort-newest = 最新的在前
library-sort-oldest = 最舊的在前
library-sort-most-read = 閱讀進度最高的在前
library-sort-least-read = 閱讀進度最低的在前
library-sort-highest = 最高的在前
library-sort-lowest = 最低的在前
library-sort-z-a = Z 到 A
library-sort-a-z = A 到 Z
library-sorted-default = 依加入日期排序，最新的在前
library-group-series = 依系列分組
library-group-series-line = 每個系列顯示為一格
library-layout-grid = 格狀
library-layout-list = 列表
library-status-tabs = 閱讀狀態
library-tab-all = 全部
library-tab-reading = 閱讀中
library-tab-next-up = 接著讀
library-tab-to-read = 想讀
library-tab-read = 已讀
library-tab-did-not-finish = 放棄閱讀
library-status-tab-spoken = { $label }，{ $books }
library-status-tab-spoken-filtered = { $label }，符合篩選條件的 { $books }
library-offline-all = 全部
library-offline-only = 可離線使用
library-column-title = 書名
library-column-author = 作者
library-column-status = 狀態
library-column-progress = 進度
library-column-rating = 評分
library-column-last-read = 上次閱讀
library-column-added = 加入日期
library-column-sorted = 已排序，{ $order }
library-layout-tabs = 顯示方式
library-sort-description = 選擇書籍的順序，以及同一系列的書籍是否顯示為一組

library-book-no-status = 無閱讀狀態
library-book-language = 語言：{ $language }
library-book-comic = 漫畫
library-book-series = { $series } 系列的第 { $number } 本
library-book-facts-and = { $facts }，{ $fact }
library-book-spoken-status = { $book }，狀態：{ $status }
library-book-selected = 已選取
library-book-place = 第 { $index } 項，共 { $count } 項
library-book-series-group = 此處有 { $books } 本，共 { $size ->
   *[other] { $size } 本
}
library-book-series-group-books = { $books }
library-book-series-group-read = { $group }，已讀 { $read } 本
library-book-kept = 可離線使用
library-book-only-on = 僅在 { $device } 上
library-book-audiobook-making = 正在製作有聲書
library-book-audiobook-ready = 有聲書已就緒
library-book-opens-page = 按 Return 鍵會打開書籍頁面
library-series-opens-page = 按 Return 鍵會打開系列頁面
library-series-item = { $series } 系列
library-book-last-read = 上次閱讀：{ $date }
library-book-not-read = 尚未閱讀
library-book-no-last-read = 上次閱讀：沒有日期
library-book-added = 加入日期：{ $date }
library-filter-option-spoken = { $name }，{ $books }
library-filter-language-spoken = { $name }，{ $own }

library-clear-search = 清除搜尋
library-search-books = 書籍
library-search-authors = 作者
library-search-series = 系列
library-search-hint = { $system ->
    [mac] ↑ ↓ 移動 · Return 打開 · Esc 關閉
   *[other] ↑ ↓ 移動 · Enter 打開 · Esc 關閉
}
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library-search-line = 在書名、作者和系列中，{ $count ->
    [0] 沒有書籍符合
   *[other] 有 { $shown } 本書符合
}「{ $query }」
library-search-name-line = { $books } · 只顯示這些書籍
library-search-spoken = { $words }，第 { $place } 項結果，共 { $count } 項
library-search-spoken-keys-book = { $result }。上下方向鍵可在結果之間移動，按 Return 鍵會打開書籍頁面
library-search-spoken-keys-name = { $result }。上下方向鍵可在結果之間移動，按 Return 鍵只會顯示這些書籍
library-search-spoken-book = { $title }，書籍
library-search-spoken-book-sub = { $title }，{ $sub }，書籍
library-search-spoken-name = { $name }，{ $kind ->
    [author] 作者
   *[series] 系列
}，{ $books }

library-filter-title = 篩選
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
library-filter-find-author-cut = { $find }。目前顯示 { $total } 位作者中的 { $shown } 位。輸入文字以尋找其他作者。
library-filter-find-tag-cut = { $find }。目前顯示 { $total } 個標籤中的 { $shown } 個。輸入文字以尋找其他標籤。
library-filter-chip-place = 第 { $index } 項，共 { $count } 項
library-filter-chip-first = 第 1 項，共 { $count } 項，左右方向鍵可移動到其他項目
library-filter-check-first = 第 1 項，共 { $count } 項，上下方向鍵可移動到其他項目
library-filter-checked-first = 已勾選的{ $kind ->
    [shelf] 書架
    [tag] 標籤
   *[author] 作者
}排在最前面
library-filter-smart-shelf = 智慧型書架
library-filter-one-chosen = 已選擇 1 個
library-filter-none-chosen = 未選擇
library-filter-any-series = 任何系列
library-show-all-shelves = 顯示全部 { $count } 個書架
library-edit-smart-shelf = 編輯智慧型書架 { $name }
library-filter-more-tags = { $count ->
   *[other] { $total } 個標籤中的 { $shown } 個 · 輸入文字以尋找更多
}
library-filter-more-authors = { $count ->
   *[other] { $total } 位作者中的 { $shown } 位 · 輸入文字以尋找更多
}
library-all-genres = 全部 { $count } 個
library-only-on-device = 僅限 { $name } 上的書籍
library-on-device = { $name } 上
library-on-the-device = 裝置上
library-send-to = 傳送到 { $maker }
library-send-to-device = 傳送到裝置
library-send-short = 傳送
library-chip-shelf = 書架：{ $value }
library-chip-author = 作者：{ $value }
library-chip-series = 系列：{ $value }
library-chip-language = 語言：{ $value }
library-chip-format = 格式：{ $value }
library-chip-genre = 類型：{ $value }
library-chip-tag = 標籤：{ $value }
library-showing = 正在顯示 { $books }中的 { $shown } 本：
library-showing-spoken = { $line }{ $filters }
library-showing-tab = { $tab }標籤頁
library-filter-chip-description = 移除此篩選條件

library-series-of = { $books } 本，共 { $size } 本
library-with-read = { $count } · 已讀 { $read } 本
library-series-page-of = 此處有 { $books } 本，共 { $size } 本
library-series-page-here = 此處有 { $books }
library-series-start = 開始閱讀 { $title }
library-series-continue = 繼續閱讀 { $title }
library-series-read-again = 重新閱讀 { $title }
library-series-gap-book = 第 { $number } 本
library-series-gap-books = 第 { $from } 至 { $to } 本

library-welcome = 歡迎使用 { -brand-name }
library-welcome-lead = 你的書籍、螢光標記和電子書閱讀器，都在同一個地方。從你已有的書籍開始。
library-welcome-add = 加入書籍
library-welcome-add-line = EPUB、MOBI、AZW3、PDF 和 OEB 檔案，以及 CBZ、CB7 和 CBT 漫畫。較舊的格式會產生一個 EPUB 3 副本供閱讀。
library-welcome-choose = 選擇檔案⋯
library-welcome-import = 從 calibre 匯入
library-welcome-import-line = 保留封面、系列、標籤、評分、書評、Goodreads 書架，以及你的 Kobo 資料。只需匯入一次，calibre 會保持原樣。
library-welcome-remote = 使用其他電腦上的書庫
library-welcome-remote-line = { $system ->
    [mac] 你的書籍存放在其他電腦上；你也可以在這台 Mac 上閱讀。
   *[other] 你的書籍存放在其他電腦上；你也可以在這台電腦上閱讀。
}
library-welcome-drop = 或將書籍檔案拖放到此視窗中的任何位置。
library-welcome-spoken = { $name }，{ $line }
library-welcome-add-spoken = { $place }。{ $line }

library-scan-none = 找不到書籍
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
library-import = 匯入
library-import-books = 匯入 { $books }
library-done-of-total = { $done } / { $total }
library-import-headline = 正在匯入第 { $done } 本，共 { $total } { $count ->
   *[other] 本書
}
library-import-now = 目前：{ $title }
library-import-now-copying = 目前：{ $title }，正在複製
library-import-now-converting = 目前：{ $title }，正在將 { $format } 轉換為 EPUB 3
library-import-note = 書籍匯入後會陸續顯示在下方。匯入期間，你可以閱讀和同步。
library-stop-import = 停止匯入
library-left-short = 剩不到一分鐘
library-left-about = 大約還剩 { $time }
library-time-minutes = { $minutes } 分鐘
library-time-hours = { $hours } 小時
library-time-hours-minutes = { $hours } 小時 { $minutes } 分鐘
library-stack-left = { $progress } · 還剩 { $time }
library-stack-left-short = { $progress } · 剩不到一分鐘
library-importing = 正在匯入 · { $progress }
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
library-import-more-warnings = { $count ->
   *[other] 另有 { $count } 個問題。
}
library-compact-stopped = 已停止釋放空間。沒有任何變更。
library-compacted = 已釋放 { $library } 的空間。
library-covers-stopped = 已停止搜尋封面。
library-covers-ended = 封面搜尋已結束。
library-details-stopped = 已停止搜尋詳細資訊。
library-details-ended = 詳細資訊搜尋已結束。

library-unreachable = 無法連線到 { $name }。
library-unreachable-text = 可離線使用的書籍仍可打開。{ $name } 恢復連線後，你的進度和螢光標記會傳送到該裝置。{ -brand-name } 每 30 秒會重試一次。
library-connection-unread = { -brand-name } 無法打開你的書庫
library-connection-unread-text = { $system ->
    [mac] { -brand-name } 在此之前不會更改任何內容。你也可以使用這台 Mac 上的書庫。
   *[other] { -brand-name } 在此之前不會更改任何內容。你也可以使用這台電腦上的書庫。
}
library-connection-unread-here = { $system ->
    [mac] 使用這台 Mac 上的書庫
   *[other] 使用這台電腦上的書庫
}
library-sync-needs = 同步需要 { $name }
library-sending-to = 正在傳送到 { $name }
library-sending = 離線時的 { $count ->
   *[other] { $shown } 項變更
}已傳送 { $sent } 項
library-access-request = 要求{ $level }存取權。目前擁有{ $current }存取權。
library-pair-request = 要求打開你的書庫。它將取得{ $level }存取權；你可以在設定中變更。
library-libraries-on = { $name } 上的書庫
library-connection-to = 與 { $name } 的連線⋯
library-libraries = { $count ->
    [0] 還沒有書庫
   *[other] { $shown } 個書庫
}
library-offline-count = { $count } 本可離線使用
