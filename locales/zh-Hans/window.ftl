## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = 书库
window-place-notebook = 笔记本
window-place-stats = 统计
window-place-health = 整理
window-place-sync = 同步
window-place-settings = 设置
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
window-place-library-spoken = { $count ->
   *[other] 书库，{ $shown } 本书
}
window-place-notebook-spoken = { $count ->
   *[other] 笔记本，{ $shown } 条高亮
}
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }，{ $count ->
   *[other] { $shown } 个词
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = 我的生词，以及你对图书的笔记
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = 用一张张卡片简短讲述你的这一年。每一年的内容都在统计中。
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
   *[other] 已读完 { $count } 本书。用一张张卡片简短讲述你的这一年。每一年的内容都在统计中。
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
   *[other] { $count } 本书 · 查看你的一年
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = 查看你的一年
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device }：弹出设备、此设备的选项，以及其更改的审阅。
window-place-health-spoken = { $count ->
   *[other] 整理，{ $shown } 个问题
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = 显示边栏
window-sidebar = 边栏
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = 搜索书名、作者、系列
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = 搜索书名、作者、系列
window-shelf-name-placeholder = 新书架
window-find-author-placeholder = 查找作者
window-find-tag-placeholder = 查找标签
window-review-placeholder = 你觉得这本书怎么样？
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = 按 F1 可听到窗口的按键。

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = 没有书库
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }，{ $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }，{ $device } 的书库，访问权限：{ $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = 切换到另一个，或新建一个
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync a Kobo." The name said only "access: Read", which sounded
# like read-only.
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
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = 管理书库…
# The title of the device card without a device.
window-no-device = 没有设备
# The buttons of a request to pair.
window-pair-deny = 拒绝
window-pair-allow = 允许
window-device-access = 授予访问权限…
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = 打开同步
window-device-review = 审阅更改
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = 此设备的更多操作
window-device-more-spoken = { $device } 的更多操作
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = 同步
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = 弹出 { $name }
window-importing-calibre = 正在从 calibre 导入
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = 要停止从 calibre 导入并退出吗？
# The same question for an import from an e-reader.
window-quit-importing-device-title = 要停止从 { $device } 导入并退出吗？
window-quit-importing-text = { $count ->
   *[other] 导入会在当前图书完成后停止。已导入的 { $count } 本书会保留在“{ $library }”中。
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = 要停止所有导入并退出吗？
window-quit-imports-text = 每项导入会在其当前图书完成后停止。已导入的书会保留在各自的书库中。
window-quit-importing-keep = 继续导入
window-quit-importing-quit = 停止并退出
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = 正在停止导入…
window-waiting-to-send = 正在等待发送

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = 私密阅读
# The badge of the card. It shows in capitals.
window-guest-badge = 访客
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = 已连接到 { $name }
window-guest-unreachable-line = 无法连接到 { $name }
window-guest-open = 打开并阅读每一本书
window-guest-nothing-saved = 没有保存任何内容：不保存进度、高亮或评分

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = 错误
window-toast-dismiss = 关闭
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = 撤销
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text }可在提示中撤销。
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = 正在打开文件选择器…
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }，{ $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }，{ $name } 上的书库
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = 选择书库。阅读权限级别可让你设置图书的阅读状态、保存阅读位置、高亮、离线保留图书，并同步 Kobo。
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = 打开设置中的“其他设备”：连接、你的访问权限和“断开连接”。
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }，{ $line }。“{ $action }”位于边栏中：在搜索框中按 { $back } 三次即可到达。
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = { $name } 请求连接，配对编号为 { $number }。“允许”和“拒绝”位于边栏中：在搜索框中按 { $back } 即可转到它们。也可以在设置的“其他设备”中选择它的访问权限。
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = 正在显示 { $name } 上的书库。
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = 窗口现在显示 { $place }。
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Tab 键可从边栏转到搜索和图书，按 { $back } 可返回。边栏包含书库、笔记本（含你的高亮和我的生词）、统计，以及同步（含电子阅读器的审阅和“弹出设备”）。方向键可在图书之间移动，按 Return 键可打开图书页面。按 { $menu } 可打开图书的菜单。按 { $search } 可转到搜索。按 { $add } 可添加图书。按 { $settings } 可打开设置，其中有语音、电子阅读器和其他设备。按 Esc 键返回书库。按 F1 可再次听到这些按键。
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = 在标签页上，左方向键和右方向键可显示“高亮”或“我的生词”。Tab 键可转到搜索、图书和列表。在列表中，上方向键和下方向键可在项目之间移动。在高亮上，按 Return 键可转到它的操作。在词上，按 Return 键可显示它的完整条目，按 Tab 键可转到“移除”。按 Esc 键返回书库。按 F1 可再次听到这些按键。
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Tab 键可在图书的操作之间移动并转到其标签页，按 { $back } 可返回。在标签页上，左方向键和右方向键可显示“概览”、“高亮”、“书评”和“详细信息”。“概览”包含这本书所在的书架。按 Esc 键返回书库。按 F1 可再次听到这些按键。
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Tab 键可转到下一个复选框或部分，按 { $back } 可返回。空格键可勾选复选框或选择选项。在选项部分中，左方向键和右方向键可在选项之间移动。按 Esc 键关闭筛选。按 F1 可再次听到这些按键。
# What a screen reader hears after F1 on Stats, Clean up, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Tab 键可依次浏览此页面和边栏，按 { $back } 可返回。按 Esc 键返回书库。按 { $search } 可转到搜索。按 { $settings } 可打开设置。按 F1 可再次听到这些按键。
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = { -brand-name } 无法启动
window-start-failed-text = { $reason }请退出 { -brand-name } 并重新打开。
window-start-failed-quit = 退出
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = 系统没有为 { -brand-name } 打开窗口。
