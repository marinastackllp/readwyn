library-title = 书库
library-add-books = 添加图书
library-add-books-more = 更多添加图书的方式
library-add-choose-files = 选择文件…
library-add-import-calibre = 从 calibre 导入…
library-add-import-goodreads = 从 Goodreads 导入…
library-browse-source = 浏览 { $source }
library-menu-open = 打开
library-loading = 正在加载…
library-enter-3d = 进入 3D 书库
library-try-again = 重试
library-empty = 没有匹配的图书。
library-empty-on-device = 此列表中没有图书在设备上。

library-filter = 筛选
library-filter-spoken = { $count ->
    [0] 筛选
   *[other] 筛选，已开启 { $count } 个筛选条件
}
library-filter-description = 书架和智能书架、类型、标签、作者、系列、语言和格式
library-sort-button = 排序：{ $key }
library-sort-by = 排序方式
library-sort-newest = 最新的在前
library-sort-oldest = 最旧的在前
library-sort-most-read = 进度最高的在前
library-sort-least-read = 进度最低的在前
library-sort-highest = 最高的在前
library-sort-lowest = 最低的在前
library-sort-z-a = Z 到 A
library-sort-a-z = A 到 Z
library-sorted-default = 按添加日期排序，最新的在前
library-group-series = 按系列分组
library-group-series-line = 每个系列显示为一项
library-layout-grid = 网格
library-layout-list = 列表
library-status-tabs = 阅读状态
library-tab-all = 全部
library-tab-reading = 在读
library-tab-next-up = 接下来读
library-tab-to-read = 想读
library-tab-read = 已读
library-tab-did-not-finish = 弃读
library-status-tab-spoken = { $label }，{ $books }
library-status-tab-spoken-filtered = { $label }，符合筛选条件的 { $books }
library-offline-all = 全部
library-offline-only = 可离线使用
library-column-title = 书名
library-column-author = 作者
library-column-status = 状态
library-column-progress = 进度
library-column-rating = 评分
library-column-last-read = 上次阅读
library-column-added = 添加日期
library-column-sorted = 已排序，{ $order }
library-layout-tabs = 视图
library-sort-description = 选择图书的顺序，以及系列中的图书是否显示为一组

library-book-no-status = 无阅读状态
library-book-language = 语言为{ $language }
library-book-comic = 漫画
library-book-series = { $series } 系列序号 { $number }
library-book-facts-and = { $facts }，{ $fact }
library-book-spoken-status = { $book }，状态：{ $status }
library-book-selected = 已选择
library-book-place = 第 { $index } 项，共 { $count } 项
library-book-series-group = 此处有 { $books } 本，共 { $size ->
   *[other] { $size } 本
}
library-book-series-group-books = { $books }
library-book-series-group-read = { $group }，已读 { $read } 本
library-book-kept = 可离线使用
library-book-only-on = 仅在 { $device } 上
library-book-audiobook-making = 正在制作有声书
library-book-audiobook-ready = 有声书已就绪
library-book-opens-page = 按 Return 键打开图书页面
library-series-opens-page = 按 Return 键打开系列页面
library-series-item = { $series } 系列
library-book-last-read = 上次阅读：{ $date }
library-book-not-read = 尚未阅读
library-book-no-last-read = 上次阅读：无日期
library-book-added = 添加日期：{ $date }
library-filter-option-spoken = { $name }，{ $books }
library-filter-language-spoken = { $name }，{ $own }

library-clear-search = 清除搜索
library-search-books = 图书
library-search-authors = 作者
library-search-series = 系列
library-search-hint = { $system ->
    [mac] ↑ ↓ 移动 · Return 打开 · Esc 关闭
   *[other] ↑ ↓ 移动 · Enter 打开 · Esc 关闭
}
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library-search-line = 在书名、作者和系列中，{ $count ->
    [0] 没有图书匹配
   *[other] 有 { $shown } 本书匹配
}“{ $query }”
library-search-name-line = { $books } · 仅显示这些
library-search-spoken = { $words }，第 { $place } 个结果，共 { $count } 个
library-search-spoken-keys-book = { $result }。下方向键和上方向键可在结果之间移动，按 Return 键打开图书页面
library-search-spoken-keys-name = { $result }。下方向键和上方向键可在结果之间移动，按 Return 键仅显示这些图书
library-search-spoken-book = { $title }，图书
library-search-spoken-book-sub = { $title }，{ $sub }，图书
library-search-spoken-name = { $name }，{ $kind ->
    [author] 作者
   *[series] 系列
}，{ $books }

library-filter-title = 筛选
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
library-filter-find-author-cut = { $find }。显示了 { $total } 位作者中的 { $shown } 位。输入文字以查找其他作者。
library-filter-find-tag-cut = { $find }。显示了 { $total } 个标签中的 { $shown } 个。输入文字以查找其他标签。
library-filter-chip-place = 第 { $index } 个，共 { $count } 个
library-filter-chip-first = 第 1 个，共 { $count } 个，左方向键和右方向键可移到其他项
library-filter-check-first = 第 1 个，共 { $count } 个，上方向键和下方向键可移到其他项
library-filter-checked-first = 已勾选的{ $kind ->
    [shelf] 书架
    [tag] 标签
   *[author] 作者
}排在前面
library-filter-smart-shelf = 智能书架
library-filter-one-chosen = 已选择 1 个
library-filter-none-chosen = 未选择
library-filter-any-series = 任意系列
library-show-all-shelves = 显示全部 { $count } 个书架
library-edit-smart-shelf = 编辑智能书架 { $name }
library-filter-more-tags = { $count ->
   *[other] { $total } 个标签中的 { $shown } 个 · 输入文字以查找更多
}
library-filter-more-authors = { $count ->
   *[other] { $total } 位作者中的 { $shown } 位 · 输入文字以查找更多
}
library-all-genres = 全部 { $count } 个
library-only-on-device = 仅显示 { $name } 上的图书
library-on-device = { $name } 上
library-on-the-device = 设备上
library-send-to = 发送到 { $maker }
library-send-to-device = 发送到设备
library-send-short = 发送
library-chip-shelf = 书架：{ $value }
library-chip-author = 作者：{ $value }
library-chip-series = 系列：{ $value }
library-chip-language = 语言：{ $value }
library-chip-format = 格式：{ $value }
library-chip-genre = 类型：{ $value }
library-chip-tag = 标签：{ $value }
library-showing = 显示 { $shown } 本，共 { $books }：
library-showing-spoken = { $line }{ $filters }
library-showing-tab = { $tab }标签页
library-filter-chip-description = 移除此筛选条件

library-series-of = { $books } 本，共 { $size } 本
library-with-read = { $count } · 已读 { $read } 本
library-series-page-of = 此处有 { $books } 本，共 { $size } 本
library-series-page-here = 此处有 { $books }
library-series-start = 开始阅读 { $title }
library-series-continue = 继续阅读 { $title }
library-series-read-again = 重新阅读 { $title }
library-series-gap-book = 第 { $number } 本
library-series-gap-books = 第 { $from } 至 { $to } 本

library-welcome = 欢迎使用 { -brand-name }
library-welcome-lead = 你的图书、高亮和电子阅读器，尽在一处。从你已有的图书开始。
library-welcome-add = 添加图书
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
library-welcome-spoken = { $name }，{ $line }
library-welcome-add-spoken = { $place }。{ $line }

library-scan-none = 未找到图书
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
library-import = 导入
library-import-books = 导入 { $books }
library-done-of-total = 已完成 { $done }，共 { $total }
library-import-headline = 正在导入图书，已完成 { $done } 本，共 { $total } { $count ->
   *[other] 本
}
library-import-now = 当前：{ $title }
library-import-now-copying = 当前：{ $title }，正在复制
library-import-now-converting = 当前：{ $title }，正在将 { $format } 转换为 EPUB 3
library-import-note = 图书导入后会陆续显示在下方。导入期间，你可以阅读和同步。
library-stop-import = 停止导入
library-left-short = 还剩不到一分钟
library-left-about = 大约还剩 { $time }
library-time-minutes = { $minutes } 分钟
library-time-hours = { $hours } 小时
library-time-hours-minutes = { $hours } 小时 { $minutes } 分钟
library-stack-left = { $progress } · 还剩 { $time }
library-stack-left-short = { $progress } · 还剩不到一分钟
library-importing = 正在导入 · { $progress }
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
library-import-more-warnings = { $count ->
   *[other] 另有 { $count } 个问题。
}
library-compact-stopped = 释放空间已停止。没有任何更改。
library-compacted = 已释放 { $library } 的空间。
library-covers-stopped = 封面查找已停止。
library-covers-ended = 封面查找已结束。
library-details-stopped = 详细信息查找已停止。
library-details-ended = 详细信息查找已结束。

library-unreachable = 无法连接到 { $name }。
library-unreachable-text = 可离线使用的图书仍可打开。{ $name } 恢复连接后，你的进度和高亮会发送到该设备。{ -brand-name } 每 30 秒重试一次。
library-connection-unread = { -brand-name } 无法打开你的书库
library-connection-unread-text = { $system ->
    [mac] { -brand-name } 在此之前不会更改任何内容。你也可以使用这台 Mac 上的书库。
   *[other] { -brand-name } 在此之前不会更改任何内容。你也可以使用这台电脑上的书库。
}
library-connection-unread-here = { $system ->
    [mac] 使用这台 Mac 上的书库
   *[other] 使用这台电脑上的书库
}
library-sync-needs = 同步需要 { $name }
library-sending-to = 正在发送到 { $name }
library-sending = 已发送 { $sent } 处离线更改，共 { $count ->
   *[other] { $shown } 处
}
library-access-request = 请求{ $level }访问权限。目前拥有{ $current }访问权限。
library-pair-request = 请求打开你的书库。它将获得{ $level }访问权限；你可以在设置中更改。
library-libraries-on = { $name } 上的书库
library-connection-to = 与 { $name } 的连接…
library-libraries = { $count ->
    [0] 还没有书库
   *[other] { $shown } 个书库
}
library-offline-count = { $count } 本可离线使用
