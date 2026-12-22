## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = 书库
library-add-books = 添加图书
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with the two ways to add books (LibraryAddMenu.dc.html).
library-add-books-more = 更多添加图书的方式
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = 选择文件…
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = 从 calibre 导入…
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = 从 Goodreads 导入…
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = 打开
library-loading = 正在加载…
# The button of the 3D library, for a screen reader.
library-enter-3d = 进入 3D 书库
library-try-again = 重试
library-empty = 没有匹配的图书。
library-empty-on-device = 此列表中没有图书在设备上。

### The toolbar, the sort, and the layout.

library-filter = 筛选
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] 筛选
   *[other] 筛选，已开启 { $count } 个筛选条件
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = 书架和智能书架、类型、标签、作者、系列、语言和格式
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = 排序：{ $key }
library-sort-by = 排序方式
library-sort-newest = 最新的在前
library-sort-oldest = 最旧的在前
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = 进度最高的在前
library-sort-least-read = 进度最低的在前
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = 最高的在前
library-sort-lowest = 最低的在前
library-sort-z-a = Z 到 A
library-sort-a-z = A 到 Z
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = 按添加日期排序，最新的在前
library-group-series = 按系列分组
library-group-series-line = 每个系列显示为一项
library-layout-grid = 网格
library-layout-list = 列表
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = 阅读状态
library-tab-all = 全部
library-tab-reading = 在读
library-tab-next-up = 接下来读
library-tab-to-read = 想读
library-tab-read = 已读
library-tab-did-not-finish = 弃读
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }，{ $books }
library-status-tab-spoken-filtered = { $label }，符合筛选条件的 { $books }
# The tabs of the library of another device.
library-offline-all = 全部
library-offline-only = 可离线使用
# The columns of the list.
library-column-title = 书名
library-column-author = 作者
library-column-status = 状态
library-column-progress = 进度
library-column-rating = 评分
library-column-last-read = 上次阅读
library-column-added = 添加日期
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = 已排序，{ $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = 视图
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = 选择图书的顺序，以及系列中的图书是否显示为一组

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = 无阅读状态
# The language of a book: "in Tamil".
library-book-language = 语言为{ $language }
library-book-comic = 漫画
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = { $series } 系列序号 { $number }
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }，{ $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }，状态：{ $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = 已选择
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = 第 { $index } 项，共 { $count } 项
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = 此处有 { $books } 本，共 { $size ->
   *[other] { $size } 本
}
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }，已读 { $read } 本
# A book of another computer that is kept on this computer, in its description.
library-book-kept = 可离线使用
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = 仅在 { $device } 上
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = 正在制作有声书
library-book-audiobook-ready = 有声书已就绪
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = 按 Return 键打开图书页面
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = 按 Return 键打开系列页面
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = { $series } 系列
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = 上次阅读：{ $date }
library-book-not-read = 尚未阅读
library-book-added = 添加日期：{ $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }，{ $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }，{ $own }

### The search.

library-clear-search = 清除搜索
library-search-books = 图书
library-search-authors = 作者
library-search-series = 系列
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] ↑ ↓ 移动 · Return 打开 · Esc 关闭
   *[other] ↑ ↓ 移动 · Enter 打开 · Esc 关闭
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = 在书名、作者和系列中，{ $count ->
    [0] 没有图书匹配
   *[other] 有 { $shown } 本书匹配
}“{ $query }”
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · 仅显示这些
# A search that matches no book, for a screen reader, while a status tab other than All is
# chosen: the line, the tab, and the books that match in All. "No books match “Meditations”
# in titles, authors and series, in the tab Did not finish. 1 book matches in All."
library-search-none-tab = { $line }，在{ $tab }标签页中。{ $all ->
    [0] 在“全部”标签页中也没有匹配的图书。
   *[other] 在“全部”标签页中有 { $shown } 本书匹配。
}
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }，第 { $place } 个结果，共 { $count } 个
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }。下方向键和上方向键可在结果之间移动，按 Return 键打开图书页面
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }。下方向键和上方向键可在结果之间移动，按 Return 键仅显示这些图书
library-search-spoken-book = { $title }，图书
library-search-spoken-book-sub = { $title }，{ $sub }，图书
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }，{ $kind ->
    [author] 作者
   *[series] 系列
}，{ $books }

### The Filter panel.

library-filter-title = 筛选
# The count of the filters that are on: "2 on".
library-filters-on = 已开启 { $count } 个
library-clear-all = 全部清除
library-new-smart-shelf = 新建智能书架
library-filter-shelf = 书架
library-filter-genre = 类型
library-filter-tag = 标签
library-filter-author = 作者
library-filter-series = 系列
library-filter-language = 语言
library-filter-format = 格式
library-filter-no-tag = 没有此名称的标签。
library-filter-no-author = 没有此名称的作者。
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }。显示了 { $total } 位作者中的 { $shown } 位。输入文字以查找其他作者。
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }。显示了 { $total } 个标签中的 { $shown } 个。输入文字以查找其他标签。
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = 第 { $index } 个，共 { $count } 个
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = 第 1 个，共 { $count } 个，左方向键和右方向键可移到其他项
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = 第 1 个，共 { $count } 个，上方向键和下方向键可移到其他项
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = 已勾选的{ $kind ->
    [shelf] 书架
    [tag] 标签
   *[author] 作者
}排在前面
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = 智能书架
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = 已选择 1 个
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = 未选择
library-filter-any-series = 任意系列
library-show-all-shelves = 显示全部 { $count } 个书架
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = 编辑智能书架 { $name }
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
library-filter-more-tags = { $count ->
   *[other] { $total } 个标签中的 { $shown } 个 · 输入文字以查找更多
}
library-filter-more-authors = { $count ->
   *[other] { $total } 位作者中的 { $shown } 位 · 输入文字以查找更多
}
# The button that shows every genre: "All 14".
library-all-genres = 全部 { $count } 个
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = 仅显示 { $name } 上的图书
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = { $name } 上
library-on-the-device = 设备上
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = 发送到 { $maker }
library-send-to-device = 发送到设备
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = 发送
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = 书架：{ $value }
library-chip-author = 作者：{ $value }
library-chip-series = 系列：{ $value }
library-chip-language = 语言：{ $value }
library-chip-format = 格式：{ $value }
library-chip-genre = 类型：{ $value }
library-chip-tag = 标签：{ $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = 显示 { $shown } 本，共 { $books }：
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line }{ $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = { $tab }标签页
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = 移除此筛选条件

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $books } 本，共 { $size } 本
library-with-read = { $count } · 已读 { $read } 本
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = 此处有 { $books } 本，共 { $size } 本
library-series-page-here = 此处有 { $books }
library-series-start = 开始阅读 { $title }
library-series-continue = 继续阅读 { $title }
library-series-read-again = 重新阅读 { $title }
# The books of a series that the library does not have.
library-series-gap-book = 第 { $number } 本
library-series-gap-books = 第 { $from } 至 { $to } 本

### The welcome screen.

library-welcome = 欢迎使用 { -brand-name }
library-welcome-lead = 你的图书、高亮和电子阅读器，尽在一处。从你已有的图书开始。
library-welcome-add = 添加图书
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
library-welcome-add-line = EPUB、MOBI、AZW3、PDF 和 OEB 文件，以及 CBZ、CB7 和 CBT 漫画。较旧的格式会生成一个 EPUB 3 副本用于阅读。
library-welcome-choose = 选择文件…
library-welcome-import = 从 calibre 导入
library-welcome-import-line = 保留封面、系列、标签、评分、书评、Goodreads 书架，以及你的 Kobo 数据。只需导入一次，calibre 保持原样。
library-welcome-remote = 使用另一台电脑上的书库
library-welcome-remote-line = { $system ->
    [mac] 你的图书存放在另一台电脑上；也可以在这台 Mac 上阅读它们。
   *[other] 你的图书存放在另一台电脑上；也可以在这台电脑上阅读它们。
}
library-welcome-drop = 也可以将图书文件拖放到此窗口中的任意位置。
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }，{ $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }。{ $line }

### The import from calibre and the jobs.

library-scan-none = 未找到图书
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
library-scan = 找到 { $books }，{ $size }
library-estimate-short = 此书库所需时间不到一分钟。
library-estimate-minutes = { $minutes ->
   *[other] 此书库大约需要 { $minutes } 分钟。
}
library-estimate-hours = { $hours ->
   *[other] 此书库大约需要 { $hours } 小时。
}
library-estimate-hours-minutes = 此书库大约需要 { $hours ->
   *[other] { $hours } 小时
} { $minutes ->
   *[other] { $minutes } 分钟
}。
# The button that starts the import from calibre, without a count. A verb.
library-import = 导入
# The same button with the count: "Import 1,204 books".
library-import-books = 导入 { $books }
# The progress of a job: "12 of 1,204".
library-done-of-total = 已完成 { $done }，共 { $total }
library-import-headline = 正在导入图书，已完成 { $done } 本，共 { $total } { $count ->
   *[other] 本
}
# The book that the import copies now.
library-import-now = 当前：{ $title }
library-import-now-copying = 当前：{ $title }，正在复制
library-import-now-converting = 当前：{ $title }，正在将 { $format } 转换为 EPUB 3
library-import-note = 图书导入后会陆续显示在下方。导入期间，你可以阅读和同步。
library-stop-import = 停止导入
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = 还剩不到一分钟
library-left-about = 大约还剩 { $time }
library-time-minutes = { $minutes } 分钟
library-time-hours = { $hours } 小时
library-time-hours-minutes = { $hours } 小时 { $minutes } 分钟
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · 还剩 { $time }
library-stack-left-short = { $progress } · 还剩不到一分钟
# The line of the switcher of the libraries during an import.
library-importing = 正在导入 · { $progress }
# The toast of a step of the background that failed: the step, then $reason, the message of
# the error ("The disk is full. Make space on the disk, then try again.") or
# core-job-stopped-unexpectedly.
library-job-failed = { $kind ->
    [import] 从 calibre 导入已停止。
    [compact] 释放空间已停止。
    [covers] 封面查找已停止。
   *[details] 详细信息查找已停止。
}{ $reason }
library-import-stopped = 导入已停止。{ $books }中已有 { $done } 本导入 { $library }。
library-imported = 已将 { $books }导入 { $library }。
library-import-problems = { $count ->
   *[other] { $count } 本书有问题。
}
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-problems = { $count ->
   *[other] 另有 { $count } 本书有问题。
}
library-compact-stopped = 释放空间已停止。没有任何更改。
library-compacted = 已释放 { $library } 的空间。
library-covers-stopped = 封面查找已停止。
library-covers-ended = 封面查找已结束。
library-details-stopped = 详细信息查找已停止。
library-details-ended = 详细信息查找已结束。

### The library of another device and the status card.

library-unreachable = 无法连接到 { $name }。
library-unreachable-text = 可离线使用的图书仍可打开。{ $name } 恢复连接后，你的进度和高亮会发送到该设备。{ -brand-name } 每 30 秒重试一次。
# The Sync button while the other device cannot be reached.
library-sync-needs = 同步需要 { $name }
library-sending-to = 正在发送到 { $name }
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = 已发送 { $sent } 处离线更改，共 { $count ->
   *[other] { $shown } 处
}
# The levels are names of server-level-*.
library-access-request = 请求{ $level }访问权限。目前拥有{ $current }访问权限。
library-pair-request = 请求打开你的书库。它将获得{ $level }访问权限；你可以在设置中更改。
library-libraries-on = { $name } 上的书库
library-connection-to = 与 { $name } 的连接…
library-libraries = { $count ->
    [0] 还没有书库
   *[other] { $shown } 个书库
}
# The books of a library that are available offline: "12 offline".
library-offline-count = { $count } 本可离线使用
