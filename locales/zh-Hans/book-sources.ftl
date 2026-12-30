book-sources-back = 返回书库
book-sources-about = 由 Readwyn 制作的经典图书版本。{ $free }
book-sources-free = 这些图书都是免费的。
book-sources-count = { $count ->
   *[other] { $shown } 本书 · { $size }
}
book-sources-count-owned = { $line } · { $library } 中有 { $owned } 本
book-sources-count-genre = { $count ->
   *[other] { $all } 本书中的 { $shown } 本 · { $size }
}
book-sources-genre = 类型：{ $genre }
book-sources-genre-all = 全部
book-sources-genre-menu-spoken = 类型
book-sources-download-all = 全部下载…
book-sources-download-genre = { $count ->
   *[other] 下载 { $shown } 本书…
}

book-sources-sentence = { $title }。
book-sources-genre-spoken = { $count ->
   *[other] { $all } 本书中的 { $shown } 本
}
book-sources-books-spoken = { $count ->
   *[other] { $shown } 本书
}
book-sources-loading = 正在加载…
book-sources-cancelled = 已取消下载

book-sources-download = 下载
book-sources-read = 阅读
book-sources-try-again = 重试
book-sources-skip = 不下载
book-sources-stop = 停止
book-sources-continue = 继续
book-sources-open = 打开
book-sources-select = 选择
book-sources-deselect = 取消选择
book-sources-not-downloaded = 未能下载
book-sources-in-library = 已在 { $library } 中
book-sources-download-spoken = 下载 { $title }
book-sources-download-size-spoken = 下载 { $title }，{ $size }
book-sources-read-spoken = 阅读 { $title }
book-sources-try-again-spoken = 重试下载 { $title }
book-sources-skip-spoken = 不下载 { $title }
book-sources-stop-spoken = 停止下载
book-sources-continue-spoken = 继续下载
book-sources-menu-spoken = { $title } 的更多操作
book-sources-owned-state = 已在 { $library } 中
book-sources-waits-state = 等待下载
book-sources-downloading-state = 正在下载
book-sources-failed-state = 未能下载

book-sources-selected = { $count ->
   *[other] 已选择 { $shown } 本书
}
book-sources-selected-owned = { $count ->
    [1] { $selected }，已在 { $library } 中
   *[other] { $selected }，都已在 { $library } 中
}
book-sources-selected-nothing = { $selected }，已没有需要下载的图书
book-sources-download-size = 下载 · { $size }
book-sources-download-some = { $count ->
   *[other] 下载 { $shown } 本书 · { $size }
}

book-sources-ask-title = { $count ->
   *[other] 要下载 { $shown } 本书吗？
}
book-sources-ask-size = { $count ->
    [1] 下载大小为 { $size }。这本书下载完成后会添加到 { $library }。
   *[other] 下载大小为 { $size }。每本书下载完成后都会添加到 { $library }。
}
book-sources-ask-owned = { $count ->
   *[other] 你已有的 { $shown } 本书会保持不变。
}
book-sources-ask-download = { $count ->
   *[other] 下载 { $shown } 本书
}
book-sources-ask-cancel = 取消

book-sources-empty = 还没有图书
book-sources-empty-line = 第一批图书即将推出。
book-sources-offline = 没有网络连接
book-sources-offline-line = 这是 { $date } 的图书列表。要下载图书，请连接到互联网。
book-sources-offline-line-no-date = 这是上次获取的图书列表。要下载图书，请连接到互联网。
book-sources-old-list = 无法加载新的图书列表
book-sources-old-list-line = 这是 { $date } 的图书列表。请稍后重试。
book-sources-old-list-line-no-date = 这是上次获取的图书列表。请稍后重试。
book-sources-no-list = 无法加载图书
book-sources-no-list-offline = 请检查互联网连接。
book-sources-no-list-line = 服务器没有提供图书列表。请稍后重试。
book-sources-list-try-again = 重试

book-sources-translators = 译者：{ $names }
book-sources-words = { $count ->
   *[other] { $shown } 字
}
book-sources-year-bc = 公元前 { $year }年
book-sources-genres = 类型
book-sources-more = 更多
book-sources-less = 收起

book-sources-running = { $count ->
   *[other] 正在下载第 { $place } 本书，共 { $shown } 本
}
book-sources-running-to = { $count ->
   *[other] 正在将第 { $place } 本书（共 { $shown } 本）下载到 { $library }
}
book-sources-running-one = 正在下载《{ $title }》
book-sources-running-now = · 当前：《{ $title }》
book-sources-bytes = { $done } / { $size }
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = 大约还剩 { $minutes } 分钟
book-sources-left-hours = 大约还剩 { $hours } 小时
book-sources-left-alone-minutes = 大约还剩 { $minutes } 分钟
book-sources-left-alone-hours = 大约还剩 { $hours } 小时
book-sources-bytes-failed = { $count ->
   *[other] { $shown } 本未能下载 · { $line }
}

book-sources-stopped = 下载已停止
book-sources-stopped-disk-full = 下载已停止：磁盘已满。
book-sources-stopped-disk-error = 下载已停止：Readwyn 无法写入磁盘。
book-sources-stopped-library = 下载已停止：无法连接到 { $computer }。
book-sources-stopped-library-here = 下载已停止：无法打开 { $library }。
book-sources-stopped-network = 下载已停止：连接已断开。
book-sources-stopped-library-full = 下载已停止：{ $computer } 的存储空间即将用尽。
book-sources-stopped-access = 下载已停止：你需要 { $computer } 的管理员访问权限才能添加图书。
book-sources-stopped-gone = 下载已停止：{ $library } 已不存在。
book-sources-reason-disk-full = 磁盘已满。
book-sources-reason-disk-error = Readwyn 无法写入磁盘。
book-sources-reason-library = 无法连接到 { $computer }。
book-sources-reason-library-here = 无法打开 { $library }。
book-sources-reason-network = 连接已断开。
book-sources-reason-library-full = { $computer } 的存储空间即将用尽。
book-sources-reason-access = 你需要 { $computer } 的管理员访问权限才能添加图书。
book-sources-reason-gone = { $library } 已不存在。
book-sources-step-space = 请在磁盘上腾出空间。
book-sources-step-space-there = 请在那台电脑上腾出空间。
book-sources-arrived = { $count ->
   *[other] { $shown } 本书中有 { $added } 本已在 { $library } 中。
}
book-sources-arrived-somewhere = { $count ->
   *[other] { $shown } 本书中有 { $added } 本已下载。
}
book-sources-arrived-one = 《{ $title }》尚未加入 { $library }。
book-sources-wait = { $count ->
   *[other] { $shown } 本书等待下载。
}
book-sources-wait-for = { $count ->
   *[other] { $shown } 本书等待下载到 { $library }。
}
book-sources-lost = { $count ->
   *[other] { $shown } 本书未能下载。
}
book-sources-cancel = 取消下载

book-sources-failed = { $count ->
   *[other] { $shown } 本书中有 { $failed } 本未能下载
}
book-sources-failed-all = { $count ->
    [1] 这本书未能下载
   *[other] { $shown } 本书都未能下载
}
book-sources-failed-one = 《{ $title }》未能下载
book-sources-fault-damaged = 《{ $title }》：收到的文件已损坏。
book-sources-fault-missing = 《{ $title }》：服务器上没有此文件。
book-sources-fault-refused = 《{ $title }》：{ $library } 没有接受此文件。
book-sources-fault-gone = 《{ $title }》：{ $library } 已不存在。
book-sources-fault-access = 《{ $title }》：你需要 { $computer } 的管理员访问权限才能添加图书。
book-sources-fault-alone-damaged = 收到的文件已损坏。
book-sources-fault-alone-missing = 服务器上没有此文件。
book-sources-fault-alone-refused = { $library } 没有接受此文件。
book-sources-fault-alone-gone = { $library } 已不存在。
book-sources-fault-alone-access = 你需要 { $computer } 的管理员访问权限才能添加图书。
book-sources-others = { $count ->
   *[other] 另外 { $shown } 本书已在 { $library } 中。
}
book-sources-others-somewhere = { $count ->
   *[other] 另外 { $shown } 本书已下载。
}
book-sources-try-again-many-spoken = { $count ->
   *[other] 重试下载 { $shown } 本书
}

book-sources-card = 正在下载图书
book-sources-card-one = 正在下载一本书
book-sources-card-place = 第 { $place } 本，共 { $count } 本
book-sources-card-place-to = 第 { $place } 本，共 { $count } 本，下载到 { $library }
book-sources-card-opens = 打开 { $source }。
book-sources-show = 显示
book-sources-show-spoken = 在 { $source } 中显示下载
book-sources-rail-spoken = 下载已停止

book-sources-added = { $count ->
   *[other] 已将 { $shown } 本书添加到 { $library }。
}
book-sources-added-failed = { $count ->
   *[other] { $shown } 本书未能下载。
}
book-sources-added-none = { $count ->
    [1] 这本书未能下载。
   *[other] { $shown } 本书都未能下载。
}
book-sources-added-one-failed = 《{ $title }》未能下载。

book-sources-waits-for = { $count ->
   *[other] 等待另外 { $shown } 本书先下载
}
book-sources-not-loaded = 无法加载此页面。{ $reason }
book-sources-queue-not-changed = 下载未更改。{ $reason }
book-sources-queue-not-loaded = { -brand-name } 无法检查下载。{ $reason }
