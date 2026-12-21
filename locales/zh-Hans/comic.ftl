## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = 书库
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = 返回书库
comic-back-to-book = 返回图书页面
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = 返回 { $title }
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = 恢复适合大小 · { $shortcut }
comic-fit-page = 适合页面
comic-fit-width = 适合宽度
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = 从右到左
comic-right-to-left-spoken = 这本漫画从右到左阅读
# The pill of private reading, and its text for a screen reader.
comic-private = 私密阅读 · 没有保存任何内容
comic-private-spoken = 私密阅读：没有保存任何内容

### The pages.

comic-page-cant-be-shown = 无法显示此页
# The buttons at the sides of the page, for a screen reader.
comic-next-page = 下一页
comic-previous-page = 上一页
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = 第 { $page } 页，共 { $total } 页
comic-pages = 第 { $first }–{ $last } 页，共 { $total } 页
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = 第 { $page } 页
comic-page-spread-spoken = 第 { $page } 页，双页跨页
comic-place-spread-spoken = { $place }，双页跨页
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }。此页是一张图像。
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = 右方向键、Page Down 或空格键可翻到下一页，左方向键或 Page Up 可翻回上一页。上方向键和下方向键可移动放大的页面。按 { $bookmark } 可标记此页。按 { $toolbar } 可转到工具栏，在工具栏中按 Esc 键可返回页面。按 F1 可再次听到这些按键。
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = 这本漫画从右到左阅读。左方向键、Page Down 或空格键可翻到下一页，右方向键或 Page Up 可翻回上一页。上方向键和下方向键可移动放大的页面。按 { $bookmark } 可标记此页。按 { $toolbar } 可转到工具栏，在工具栏中按 Esc 键可返回页面。按 F1 可再次听到这些按键。
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = 已到书末
comic-start-of-book = 已到书的开头
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = 还剩 { $time }
comic-time-minutes = { $minutes } 分钟
comic-time-hours = { $hours } 小时
comic-time-hours-minutes = { $hours } 小时 { $minutes } 分钟

### The bookmarks.

# The button of the top bar.
comic-bookmarks = 书签
# The head of the panel.
comic-bookmarks-title = 书签
# The tooltip of the close button of the panel.
comic-bookmarks-close = 关闭
# A row of the list: "Page 12".
comic-bookmark-page = 第 { $page } 页
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = 本页
# The tooltip of the remove button of a row.
comic-bookmark-remove = 移除书签
# The line of the empty list.
comic-bookmarks-private = 私密阅读不保存书签。
comic-bookmarks-press = 按 { $shortcut } 标记此页。

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = 漫画中的位置
