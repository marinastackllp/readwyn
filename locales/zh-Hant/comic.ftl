## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = 書庫
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = 返回書庫
comic-back-to-book = 返回書籍頁面
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = 返回 { $title }
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = 返回符合大小 · { $shortcut }
comic-fit-page = 符合頁面
comic-fit-width = 符合寬度
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = 由右至左
comic-right-to-left-spoken = 這本漫畫由右至左閱讀
# The pill of private reading, and its text for a screen reader.
comic-private = 私密閱讀 · 不會儲存任何內容
comic-private-spoken = 私密閱讀：不會儲存任何內容

### The pages.

comic-page-cant-be-shown = 無法顯示此頁
# The buttons at the sides of the page, for a screen reader.
comic-next-page = 下一頁
comic-previous-page = 上一頁
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = 第 { $page } 頁，共 { $total } 頁
comic-pages = 第 { $first }–{ $last } 頁，共 { $total } 頁
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = 第 { $page } 頁
comic-page-spread-spoken = 第 { $page } 頁，跨頁
comic-place-spread-spoken = { $place }，跨頁
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }。此頁是一張影像。
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = 右方向鍵、Page Down 或空白鍵可翻到下一頁，左方向鍵或 Page Up 可翻回上一頁。上下方向鍵可移動放大後的頁面。{ $bookmark } 可為此頁加上書籤。{ $toolbar } 可前往工具列，在那裡按 Escape 可返回頁面。按 F1 可再次聽到這些按鍵。
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = 這本漫畫由右至左閱讀。左方向鍵、Page Down 或空白鍵可翻到下一頁，右方向鍵或 Page Up 可翻回上一頁。上下方向鍵可移動放大後的頁面。{ $bookmark } 可為此頁加上書籤。{ $toolbar } 可前往工具列，在那裡按 Escape 可返回頁面。按 F1 可再次聽到這些按鍵。
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = 已到書的結尾
comic-start-of-book = 已到書的開頭
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = 還剩 { $time }
comic-time-minutes = { $minutes } 分鐘
comic-time-hours = { $hours } 小時
comic-time-hours-minutes = { $hours } 小時 { $minutes } 分鐘

### The bookmarks.

# The button of the top bar.
comic-bookmarks = 書籤
# The head of the panel.
comic-bookmarks-title = 書籤
# The tooltip of the close button of the panel.
comic-bookmarks-close = 關閉
# A row of the list: "Page 12".
comic-bookmark-page = 第 { $page } 頁
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = 此頁
# The tooltip of the remove button of a row.
comic-bookmark-remove = 移除書籤
# The line of the empty list.
comic-bookmarks-private = 私密閱讀不會儲存書籤。
comic-bookmarks-press = 按 { $shortcut } 為此頁加上書籤。

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = 漫畫中的閱讀位置
