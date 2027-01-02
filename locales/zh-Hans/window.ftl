window-place-library = 书库
window-place-notebook = 笔记本
window-place-stats = 统计
window-place-health = 整理
window-place-sync = 同步
window-place-settings = 设置
window-place-library-spoken = { $count ->
   *[other] 书库，{ $shown } 本书
}
window-place-notebook-spoken = { $count ->
   *[other] 笔记本，{ $shown } 条高亮
}
window-place-notebook-words-spoken = { $notebook }，{ $count ->
   *[other] { $shown } 个词
}
window-place-notebook-description = 我的生词，以及你对图书的笔记
window-place-year-review-description = 用一张张卡片简短讲述你的这一年。每一年的内容都在统计中。
window-place-year-review-description-books = { $count ->
   *[other] 已读完 { $count } 本书。用一张张卡片简短讲述你的这一年。每一年的内容都在统计中。
}
window-year-review-line = { $count ->
   *[other] { $count } 本书 · 查看你的一年
}
window-year-review-line-see = 查看你的一年
window-sync-description = { $device }：弹出设备、此设备的选项，以及其更改的审阅。
window-place-health-spoken = { $count ->
   *[other] 整理，{ $shown } 个问题
}
window-show-sidebar = 显示边栏
window-sidebar = 边栏
window-title = { -brand-name }
window-search-placeholder = 搜索书名、作者、系列
window-search-spoken = 搜索书名、作者、系列
window-shelf-name-placeholder = 新书架
window-find-author-placeholder = 查找作者
window-find-tag-placeholder = 查找标签
window-review-placeholder = 你觉得这本书怎么样？
window-search-description = 按 F1 可听到窗口的按键。

window-no-library = 没有书库
window-switcher-spoken = { $name }，{ $line }
window-switcher-spoken-remote = { $name }，{ $device } 的书库，访问权限：{ $level }
window-switcher-switch-or-create = 切换到另一个，或新建一个
window-switcher-description-remote = 选择书库。你的访问权限：{ $access }
window-libraries-here = { $system ->
    [mac] 这台 Mac 上的书库
   *[other] 这台电脑上的书库
}
window-create-library = 创建书库…
window-import-calibre = 从 calibre 导入…
window-use-libraries-here = { $system ->
    [mac] 使用这台 Mac 上的书库
   *[other] 使用这台电脑上的书库
}
window-use-libraries-other = 使用另一台电脑上的书库…
window-manage-libraries = 管理书库…
window-no-device = 没有设备
window-pair-deny = 拒绝
window-pair-allow = 允许
window-device-access = 授予访问权限…
window-device-open-sync = 打开同步
window-device-review = 审阅更改
window-device-more = 此设备的更多操作
window-device-more-spoken = { $device } 的更多操作
window-device-menu-sync = 同步
window-eject-device = 弹出 { $name }
window-importing-calibre = 正在从 calibre 导入
window-quit-importing-title = 要停止从 calibre 导入并退出吗？
window-quit-importing-device-title = 要停止从 { $device } 导入并退出吗？
window-quit-importing-text = { $count ->
   *[other] 导入会在当前图书完成后停止。已导入的 { $count } 本书会保留在“{ $library }”中。
}
window-quit-imports-title = 要停止所有导入并退出吗？
window-quit-imports-text = 每项导入会在其当前图书完成后停止。已导入的书会保留在各自的书库中。
window-quit-importing-keep = 继续导入
window-quit-importing-quit = 停止并退出
window-quit-stopping-import = 正在停止导入…
window-quit-merge-title = 要停止合并图书并退出吗？
window-quit-split-title = 要停止拆分并退出吗？
window-quit-add-title = 要停止添加图书并退出吗？
window-quit-fetch-title = 要停止获取图书详细信息并退出吗？
window-quit-covers-title = 要停止查找封面并退出吗？
window-quit-count-title = 要停止统计字数并退出吗？
window-quit-convert-title = 要停止转换图书并退出吗？
window-quit-check-title = 要停止检查图书文件并退出吗？
window-quit-sync-title = 要停止同步并退出吗？
window-quit-send-title = 要停止发送到设备并退出吗？
window-quit-remove-title = 要停止从设备中移除这本书并退出吗？
window-quit-eject-title = 要停止弹出设备并退出吗？
window-quit-restore-title = 要停止恢复备份并退出吗？
window-quit-goodreads-title = 要停止从 Goodreads 导入并退出吗？
window-quit-offline-title = 要停止下载这本书并退出吗？
window-quit-tasks-title = 要停止这些任务并退出吗？
window-quit-whole-text = 如果未完成，你的图书会保持原样。
window-quit-parts-text = 到目前为止已完成的内容会保留。
window-quit-search-text = 查找到目前为止找到的内容不会应用到你的图书。你可以稍后重新查找。
window-quit-device-text = { -brand-name } 会先完成对设备的写入，最多需要一分钟。在 { -brand-name } 退出之前，请保持设备连接。
window-quit-tasks-device-text = 到目前为止已完成的内容会保留。如果连接了设备，请在 { -brand-name } 退出之前保持连接。
window-quit-tasks-keep = 继续任务
window-quit-tasks-quit = 停止并退出
window-quit-stopping-tasks = 正在停止任务…
window-quit-lost-notes-title = { $count ->
   *[other] 你的笔记尚未保存。
}
window-quit-lost-notes-text = { $count ->
   *[other] { -brand-name } 无法将笔记保存到书库或这台电脑上。如果现在退出，笔记将会丢失。
}
window-quit-lost-reviews-title = { $count ->
   *[other] 你的书评尚未保存。
}
window-quit-lost-reviews-text = { $count ->
   *[other] { -brand-name } 无法将书评保存到书库或这台电脑上。如果现在退出，书评将会丢失。
}
window-quit-lost-both-title = 你的笔记和书评尚未保存。
window-quit-lost-both-text = { -brand-name } 无法将笔记和书评保存到书库或这台电脑上。如果现在退出，笔记和书评将会丢失。
window-quit-lost-quit = 仍要退出
window-quit-lost-cancel = 取消
window-quit-saving-title = 仍在保存你的更改
window-quit-saving-text = 如果现在退出，未保存的更改将会丢失。
window-quit-saving-keep = 继续等待
window-quit-saving-quit = 仍要退出
window-waiting-to-send = 正在等待发送

window-guest-private = 私密阅读
window-guest-badge = 访客
window-guest-connected-line = 已连接到 { $name }
window-guest-unreachable-line = 无法连接到 { $name }
window-guest-open = 打开并阅读每一本书
window-guest-nothing-saved = 没有保存任何内容：不保存进度、高亮或评分

window-toast-error = 错误
window-toast-dismiss = 关闭
window-toast-undo = 撤销
window-toast-held-spoken = { $text }可在提示中撤销。
window-toast-more-failures = { $more ->
   *[other] { $shown } 另有 { $more } 个问题。
}
window-chooser-opens = 正在打开文件选择器…
window-chooser-failed = { $system ->
    [mac] 文件选择器未能打开。请重新启动 { -brand-name }，然后重试。
    [windows] { -brand-name } 未能从文件选择器获得文件或文件夹。请选择这台电脑磁盘上的文件或文件夹，然后重试。
   *[other] 文件选择器未能打开。请安装 xdg-desktop-portal-gtk，然后重试。
}
window-device-spoken = { $device }，{ $line }
window-title-remote = { -brand-name }，{ $name } 上的书库
window-switcher-description-remote-read = 选择书库。阅读权限级别可让你设置图书的阅读状态、保存阅读位置、高亮、离线保留图书，并同步电子阅读器。
window-connection-description = 打开设置中的“其他设备”：连接、你的访问权限和“断开连接”。
window-device-status-spoken = { $device }，{ $line }。“{ $action }”位于边栏中：在搜索框中按 { $back } 三次即可到达。
window-pair-request-spoken = { $name } 请求连接，配对编号为 { $number }。“允许”和“拒绝”位于边栏中：在搜索框中按 { $back } 即可转到它们。也可以在设置的“其他设备”中选择它的访问权限。
window-remote-status-spoken = 正在显示 { $name } 上的书库。
window-library-opened-spoken = 窗口现在显示 { $place }。
window-keys-spoken = Tab 键可从边栏转到搜索和图书，按 { $back } 可返回。边栏包含书库、笔记本（含你的高亮和我的生词）、统计，以及同步（含电子阅读器的审阅和“弹出设备”）。方向键可在图书之间移动，按 Return 键可打开图书页面。按 { $menu } 可打开图书的菜单。按 { $search } 可转到搜索。按 { $add } 可添加图书。按 { $settings } 可打开设置，其中有语音、电子阅读器和其他设备。按 Esc 键返回书库。按 F1 可再次听到这些按键。
window-keys-notebook-spoken = 在标签页上，左方向键和右方向键可显示“高亮”或“我的生词”。Tab 键可转到搜索、图书和列表。在列表中，上方向键和下方向键可在项目之间移动。在高亮上，按 Return 键可转到它的操作。在词上，按 Return 键可显示它的完整条目，按 Tab 键可转到“移除”。按 Esc 键返回书库。按 F1 可再次听到这些按键。
window-keys-book-spoken = Tab 键可在图书的操作之间移动并转到其标签页，按 { $back } 可返回。在标签页上，左方向键和右方向键可显示“概览”、“高亮”、“书评”和“详细信息”。“概览”包含这本书所在的书架。按 Esc 键返回书库。按 F1 可再次听到这些按键。
window-keys-filter-spoken = Tab 键可转到下一个复选框或部分，按 { $back } 可返回。空格键可勾选复选框或选择选项。在选项部分中，左方向键和右方向键可在选项之间移动。按 Esc 键关闭筛选。按 F1 可再次听到这些按键。
window-keys-place-spoken = Tab 键可依次浏览此页面和边栏，按 { $back } 可返回。按 Esc 键返回书库。按 { $search } 可转到搜索。按 { $settings } 可打开设置。按 F1 可再次听到这些按键。
window-start-failed-title = { -brand-name } 无法启动
window-start-failed-text = { $reason }请退出 { -brand-name } 并重新打开。
window-start-failed-quit = 退出
window-start-failed-no-window = 系统没有为 { -brand-name } 打开窗口。
