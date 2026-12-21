## The merge of books into one book and the split of a book: crates/ryn-view/src/omnibus/,
## crates/ryn-ui/src/omnibus/, and the boards EpubMerge.dc.html and EpubSplit.dc.html of
## design/quire/. "shown" is a count with a group separator.

# A count of books and a count of pages, in the other texts.
omnibus-books = { $count ->
   *[other] { $shown } 本書
}
omnibus-pages = { $count ->
   *[other] { $shown } 頁
}
omnibus-more-actions = 更多動作
omnibus-cancel = 取消

### The merge sheet.

# The item of the "…" menu of the selection bar, and its second line.
omnibus-merge-menu = 合併為一本書⋯
omnibus-merge-line = 以這 { $books }建立一本新書
omnibus-merge-needs-epub = 每本書都需要 EPUB
# The second line of the item while fewer than two books of the selection show.
omnibus-merge-needs-two = 選取兩本以上的書
# The status while the app reads the books.
omnibus-reading-books = 正在讀取書籍
omnibus-merge-title = 合併為一本書
# The heading with more than two authors: "4 books · Ann, Bo and 2 other authors".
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
# The placeholder of the series.
omnibus-series-none = 無
omnibus-number = 系列序號
omnibus-change-cover = 變更封面
omnibus-no-cover = 沒有封面
omnibus-cover-of = 《{ $title }》的封面
omnibus-cover-pages = 每本書都以自己的封面開頭
omnibus-cover-pages-line = 每本書都從自己的封面頁開始。
omnibus-remove-books = 移除已合併的書籍
# The line under the switch. "go" means that the books leave the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-books-on = 開啟：這 { $count } 本書及其螢光標記、進度和閱讀記錄都會從書庫移除。
omnibus-remove-books-off = 關閉：這 { $count } 本書及其螢光標記、進度和閱讀記錄都會保留。
omnibus-summary = 新書會有一個 EPUB，目錄中每本書各有一個項目。
omnibus-summary-pages = 新書會有一個 EPUB，目錄中每本書各有一個項目。大約 { $pages }。
# The button: "Merge 3 books".
omnibus-merge = 合併 { $books }
omnibus-title-needed = 請為新書加上書名。
omnibus-number-invalid = 系列序號不是數字。請輸入數字，例如 2 或 2.5。
# The status while the app merges.
omnibus-merging = 正在合併書籍
omnibus-merged = 已將 { $books }合併為《{ $title }》。

### The split sheet.

# The status while the app reads the contents.
omnibus-reading-contents = 正在讀取目錄
omnibus-no-entry-to-split = 這本書沒有可用於分割的目錄項目。
omnibus-split-title = 分割為多本書
# "Check" means: tick the box of an entry in the contents.
omnibus-split-help = 勾選每個開始一本新書的項目。每本書會延續到下一個勾選的項目。每本新書都沿用這本書的作者，且沒有封面。
# The placeholder of the title of a new book.
omnibus-part-title = 新書的書名
# The count of a checked entry: "Book 2 · ~120 pages".
omnibus-split-count = 第 { $number } 本 · 約 { $pages }
omnibus-before-entry = { $entry } 位於第一個勾選的項目之前：它不屬於任何新書。
omnibus-before-text = 第一個勾選的項目之前的文字不屬於任何新書。
omnibus-before-entries = 第一個勾選的項目之前的項目不屬於任何新書。
omnibus-remove-source = 移除原書
# The line under the switch. "goes" means that the book leaves the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-source-on = 開啟：《{ $title }》及其螢光標記、進度和閱讀記錄都會從書庫移除。
omnibus-remove-source-off = 關閉：《{ $title }》及其螢光標記、進度和閱讀記錄都會保留。
omnibus-new-books = { $count ->
   *[other] { $shown } 本新書。
}
omnibus-note-source-goes = 原書會從書庫移除。
omnibus-note-source-stays = 原書不會變更。
# The button: "Split into 3 books".
omnibus-split = 分割為 { $books }
# The error if no entry is ticked. "Check" means: tick the box of an entry.
omnibus-check-an-entry = 請勾選一個項目以開始一本新書。
omnibus-part-title-needed = 請為「{ $entry }」的書加上書名。
# The status while the app splits.
omnibus-splitting = 正在分割書籍
omnibus-made = 已從《{ $title }》建立 { $books }。
