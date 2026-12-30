omnibus-books = { $count ->
   *[other] { $shown } 本書
}
omnibus-pages = { $count ->
   *[other] { $shown } 頁
}
omnibus-more-actions = 更多動作
omnibus-cancel = 取消

omnibus-merge-menu = 合併為一本書⋯
omnibus-merge-line = 以這 { $books }建立一本新書
omnibus-merge-needs-epub = 每本書都需要 EPUB
omnibus-merge-needs-two = 選取兩本以上的書
omnibus-reading-books = 正在讀取書籍
omnibus-merge-title = 合併為一本書
omnibus-heading-many-authors = { $books } · { $first }、{ $second } 和其他 { $others ->
   *[other] { $others } 位作者
}
omnibus-books-in-order = 書籍順序
omnibus-move-up = 上移
omnibus-move-down = 下移
omnibus-title = 書名
omnibus-authors = 作者
omnibus-add-author = 加入作者
omnibus-series = 系列
omnibus-series-none = 無
omnibus-number = 系列序號
omnibus-change-cover = 變更封面
omnibus-no-cover = 沒有封面
omnibus-cover-of = 《{ $title }》的封面
omnibus-cover-pages = 每本書都以自己的封面開頭
omnibus-cover-pages-line = 每本書都從自己的封面頁開始。
omnibus-remove-books = 移除已合併的書籍
omnibus-remove-books-on = 開啟：這 { $count } 本書及其螢光標記、進度和閱讀記錄都會從書庫移除。
omnibus-remove-books-off = 關閉：這 { $count } 本書及其螢光標記、進度和閱讀記錄都會保留。
omnibus-summary = 新書會有一個 EPUB，目錄中每本書各有一個項目。
omnibus-summary-pages = 新書會有一個 EPUB，目錄中每本書各有一個項目。大約 { $pages }。
omnibus-merge = 合併 { $books }
omnibus-title-needed = 請為新書加上書名。
omnibus-number-invalid = 系列序號不是數字。請輸入數字，例如 2 或 2.5。
omnibus-merging = 正在合併書籍
omnibus-merged = 已將 { $books }合併為《{ $title }》。

omnibus-reading-contents = 正在讀取目錄
omnibus-no-entry-to-split = 這本書沒有可用於分割的目錄項目。
omnibus-split-title = 分割為多本書
omnibus-split-help = 勾選每個開始一本新書的項目。每本書會延續到下一個勾選的項目。每本新書都沿用這本書的作者，且沒有封面。
omnibus-part-title = 新書的書名
omnibus-part-checked-spoken = 已勾選。Tab 可前往新書的書名。
omnibus-split-count = 第 { $number } 本 · 約 { $pages }
omnibus-before-entry = { $entry } 位於第一個勾選的項目之前：它不屬於任何新書。
omnibus-before-text = 第一個勾選的項目之前的文字不屬於任何新書。
omnibus-before-entries = 第一個勾選的項目之前的項目不屬於任何新書。
omnibus-remove-source = 移除原書
omnibus-remove-source-on = 開啟：《{ $title }》及其螢光標記、進度和閱讀記錄都會從書庫移除。
omnibus-remove-source-off = 關閉：《{ $title }》及其螢光標記、進度和閱讀記錄都會保留。
omnibus-new-books = { $count ->
   *[other] { $shown } 本新書。
}
omnibus-note-source-goes = 原書會從書庫移除。
omnibus-note-source-stays = 原書不會變更。
omnibus-split = 分割為 { $books }
omnibus-check-an-entry = 請勾選一個項目以開始一本新書。
omnibus-part-title-needed = 請為「{ $entry }」的書加上書名。
omnibus-splitting = 正在分割書籍
omnibus-made = 已從《{ $title }》建立 { $books }。
omnibus-contents-not-loaded = 無法載入書籍的目錄。{ $reason }
omnibus-not-merged = 書籍未合併。{ $reason }
omnibus-not-split = 書籍未分割。{ $reason }
