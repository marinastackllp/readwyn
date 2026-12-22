## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = 状态
sync-field-progress = 进度
sync-field-rating = 评分
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = 阅读时长
# What a row of the preview does.
sync-action-add = 添加
sync-action-update = 更新
sync-action-delete = 删除
sync-action-keep = 保留
sync-action-set = 设置
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = 添加
sync-change-update = 更新
sync-change-delete = 删除
sync-change-keep = 保留
# The thing that a change changes: "Add · Note".
sync-item-note = 笔记
sync-item-highlight = 高亮
sync-item-colour = 颜色
sync-item-date = 日期
sync-item-word = 词
sync-item-shelf = 书架

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = 型号
sync-feature-firmware = 固件版本
sync-feature-progress = 进度
sync-feature-status = 阅读状态
sync-feature-rating = 评分
sync-feature-time-read = 阅读时长
sync-feature-progress-to-device = 将进度发送到设备
sync-feature-reading-to-device = 将阅读状态、评分和阅读时长发送到设备
sync-feature-highlight-colours = 高亮颜色
sync-feature-highlight-deletions = 高亮删除
sync-feature-highlights-to-device = 将高亮和笔记发送到设备
sync-feature-my-words = 我的生词
sync-feature-my-words-to-device = 将我的生词发送到设备
sync-feature-collections = 将书架作为收藏夹
sync-feature-collections-to-device = 将书架发送到设备
# The title of a sync in the history.
sync-record-from-device = 设备 → { -brand-name }
sync-record-to-device = { -brand-name } → 设备
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = 文件
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = 进度
sync-carries-highlights = 高亮
sync-carries-notes = 笔记
sync-carries-status = 状态
sync-carries-rating = 评分
# How long the reader read the book.
sync-carries-time-read = 阅读时长
sync-carries-shelves = 书架
sync-carries-my-words = 我的生词

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = 设备 → { -brand-name }
sync-rules-app-device = { -brand-name } → 设备
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = 重新审阅
sync-rules-review = 审阅
sync-rules-counted-again-after-last-sync = 上次同步后已重新计算。
sync-rules-connected = 已连接
sync-rules-app-can-see-model-books = 授予访问权限后，{ -brand-name } 可以看到型号和你的图书。
sync-rules-not-yet-added-by-device = 尚未被设备添加
sync-rules-not-opened = 未打开
sync-rules-on-the-sd-card = 在 SD 卡上
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = 书架、评分、书评和阅读日期
sync-rules-convert-epub-kepub-when-sending = 发送时将 EPUB 转换为 KEPUB
sync-rules-kobos-own-format-better-page = Kobo 自己的格式：页码和阅读统计更准确。文字保持不变。
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = 以个人文档形式发送图书
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = Kindle 会将它们列在“文档”下，而不是“图书”下。
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = 保留已读完的图书
sync-rules-device-app-leaves-out-status = 对于在 { -brand-name } 中已读 100% 的图书，设备 → { -brand-name } 不会更改其状态、进度或阅读时长。
sync-rules-merge-highlights-notes-words = 合并高亮、笔记和生词
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = 关闭时会替换它们，因此目标上的每本书都与源完全相同。
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = 请在浏览器中允许访问，然后完成连接。
sync-rules-not-connected = 未连接
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = 需要开发者密钥 · 设置 › 阅读服务
sync-rules-connected-needs-access = 已连接 · 需要访问权限
sync-rules-connected-up-to-date = 已连接 · 已是最新
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html).
sync-rules-connected-busy = 已连接 · 忙碌
sync-rules-connected-in-use = 已连接 · 被占用
sync-rules-connected-no-permission = 已连接 · 无权限
sync-rules-connect-kobo-kindle-usb-cable = 使用 USB 数据线连接 Kobo 或 Kindle
sync-rules-in-app = 在 { -brand-name } 中
sync-rules-on-the-device = 在设备上
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = 无
sync-rules-no-note = 无笔记
sync-rules-a-shelf-in-app = { -brand-name } 中的书架
sync-rules-not-device-replacing-deletes-here = 不在设备上。替换会将它从这里删除。
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = 未勾选

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = 已连接。
sync-state-allow-access-browser-then-click = 请在浏览器中允许访问，然后点击“完成连接”。
sync-state-disconnected = 已断开连接。
sync-state-apply = 应用

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = 同步
sync-screen-eject-device = 弹出设备
sync-screen-no-device-connected = 未连接设备
sync-screen-connect-kobo-kindle-sync-reads = 使用 USB 数据线连接你的 Kobo 或 Kindle。在 Kobo 上，轻点其屏幕上的“连接”（Connect）。在你审阅之前，同步只会读取设备。
sync-screen-options = 选项
sync-screen-your-devices = 你的电子阅读器
sync-screen-finder-window-opens-at-device = 访达窗口将在设备位置打开。请点击“允许”。
sync-screen-choose-what-to-sync = 选择要同步的内容
sync-screen-run-either-direction-first-only = 可以先运行任一方向，也可以只运行一个方向。在写入任何内容之前，你会看到每一处更改。
sync-screen-where-two-differ-target-takes = 两者不同时，目标采用源的值。
sync-screen-so-order-matters-after-you = 因此顺序很重要：应用一个方向后，另一个方向会重新计算其更改。
sync-screen-up-to-date = 已是最新
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = 还没有两边都有的书
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = 请先将一本书发送到 { $maker }
sync-screen-how-to-send = 同步不会复制图书。请在书库中将指针移到封面上，然后点击“{ $button }”。
# The button of the notice: it shows the library.
sync-screen-open-library = 打开书库
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = 无更改
sync-screen-counting-changes = 正在计算更改…
sync-screen-hide = 隐藏
sync-screen-show = 显示
# Send to device and Remove from device write to the device: only a sync never adds or
# removes books there.
sync-screen-sync-never-adds-or-removes = { $count ->
    [1] 同步会跳过它。同步从不在设备上添加或移除图书：请在图书页面上发送或移除图书。
   *[other] 同步会跳过它们。同步从不在设备上添加或移除图书：请在图书页面上发送或移除图书。
}
sync-screen-keep-one-app-add-its = 要在 { -brand-name } 中保留其中一本，请通过“添加图书”添加它的文件。下一次同步就会包含它。
sync-screen-app-leaves-these-out-every = { -brand-name } 在与此设备的每次同步中都会排除这些内容。
sync-screen-options-for-this-device = 此设备的选项
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = 在此设备首次同步或发送之前，这些开关会更改设置 › 电子阅读器中的默认值，适用于所有没有自己选项的电子阅读器。
sync-screen-reading-services = 阅读服务
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = 断开连接…
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = 取消
sync-screen-recent-syncs = 最近同步
sync-screen-wait = 等待
sync-screen-stop-and-eject = 停止并弹出
sync-screen-wait-sync-finish-before-you = 请等待同步完成后再拔下设备，否则设备可能会丢失其高亮。
sync-screen-ejecting-the-device = 正在弹出设备
sync-screen-allow = 允许
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = 重命名…
sync-screen-rename-spoken = 重命名 { $device }…
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = 设备名称
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = 保存

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = 合并高亮、笔记和生词
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = 保留已读完的图书
sync-review-review-the-sync = 审阅同步
sync-review-nothing-change-device-app-agree = 没有需要更改的内容：设备和 { -brand-name } 一致。
sync-review-left-out = 已排除

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = 实验性

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = 正在读取设备
sync-ui-actions-syncing = 正在同步
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = 正在连接

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = 设备
sync-not-available = 在此 { $maker } 上不可用
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = 在此设备上不可用
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = { $maker } 正忙
sync-blocked-held = 另一个程序正在使用 { $maker }
sync-blocked-no-permission = { -brand-name } 无法打开 { $maker }
sync-try-again = 重试
sync-changes = { $count ->
   *[other] { $count } 处更改
}
sync-in-books = { $count ->
   *[other] 涉及 { $count } 本书
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $changes }，{ $books }
sync-review-changes = 审阅 { $changes }
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = 上次同步后已重新计算：{ $books } 不再回退。
sync-counted-again-many = 上次同步后已重新计算：{ $books } 不再回退。
sync-nothing-goes = 没有任何内容会从书库发送到此 { $maker }。下方列表说明了原因。
# The same text for a device without a model name.
sync-nothing-goes-device = 没有任何内容会从书库发送到此设备。下方列表说明了原因。
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = 请在图书页面上发送和移除图书：EPUB、PDF 和 TXT 会进入 Books 文件夹，书架中的图书会进入该书架的文件夹。其他内容都不会发送到这台 Tolino。下方列表说明了原因。
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest }和{ $last }
# $library is the name of the open library.
sync-bring = 将 { $maker } 上的{ $list }带入 { $library }。
sync-send = 将 { $library } 中的{ $list }发送到 { $maker }。
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = { $maker } 会在你弹出它时添加你发送的图书。请弹出它，等待添加完成，然后重新连接，以发送这些更改。
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = { $when }已应用 { $changes }。
sync-applied-unticked = { $applied }{ $count } 处未勾选。
# The facts of the device box.
sync-books-on-device = { $count ->
   *[other] 设备上有 { $count } 本书
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
   *[other] 已发送 { $count } 本，将在你弹出后添加
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
   *[other] 弹出后将添加 { $count } 本书
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
   *[other] 还连接了 { $count } 台电子阅读器
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }。{ $hint }
sync-free = { $size } 可用
sync-firmware = 固件 { $version }
sync-since = 自 { $date } 起同步
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
   *[other] 已同步 { $count } 本书
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = 选择要同步的内容 · { $changes }
sync-menu-sync-up-to-date = 选择要同步的内容 · 已是最新
sync-connected-over = 连接方式：{ $connection }
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB（MTP）
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
   *[other] { $count } 本书
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = 此书库
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
   *[other] { $books }在 { $device } 上，但不在 { $library } 中
}
sync-read-on-device = 在设备上已读 { $percent }
# A time of a sync: "Today, 14:02".
sync-today-at = 今天 { $time }
sync-yesterday-at = 昨天 { $time }
# A time of a sync in the middle of a line: "last synced today, 14:02".
sync-today-at-in-line = 今天 { $time }
sync-yesterday-at-in-line = 昨天 { $time }
# A time on a day before yesterday: "3 Dec, 20:19". "date" is the short date of the day,
# with the year if it is not this year.
sync-date-at = { $date } { $time }
sync-today = 今天
sync-yesterday = 昨天
sync-last-synced = 上次同步：{ $when }
sync-service-line = { $what } · 上次同步：{ $when }
# The button of a row of a reading service while the user connects its account, and before.
# $name is the service, for example Goodreads.
sync-finish-connecting = 完成连接 { $name }
sync-connect = 连接 { $name }
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = 添加密钥…
# The result of a sync in the list of recent syncs.
sync-applied = 已应用 { $changes }
sync-applied-left-out = 已应用 { $changes } · 已排除 { $left_out } 项
sync-books-changed = { $count ->
   *[other] 已更改 { $count } 本书
}
sync-connected-changes = 已连接 · { $changes }待审阅
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = 已连接 · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
   *[other] 来自 { $maker } 的 { $count } 处更改
}
sync-changes-to-maker = { $count ->
   *[other] 发往 { $maker } 的 { $count } 处更改
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }，{ $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
   *[other] 已连接 · { $count } 本书不在此书库中
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = 上次：{ $name }，{ $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = “{ $word }”仍保留{ $place }；合并不会删除任何内容。
sync-on-maker = 在 { $maker } 上
sync-shelf-stays = { $place }，这本书仍在“{ $shelf }”中；合并不会删除任何内容。
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = 这本书将移出这个 { $place }
sync-collection-on = { $maker } 上的收藏夹
sync-moves-back = { $maker } 的进度领先。此操作会将它退回到 { $to }。请先运行设备 → { -brand-name } 以保留 { $keep }。
sync-here = 在这里
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · 之后{ $side }有更改
sync-changed-later-on = · 之后{ $side }有更改（{ $date }）
sync-not-in-app = 不在 { -brand-name } 中。替换会将它从 { $maker } 上删除。
sync-highlight-stays = 仍保留{ $place }；合并不会删除任何内容。
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = 已勾选 { $on } 处
sync-kept = 合并后保留 { $kept } 项
sync-ticked-of = 已勾选 { $on } 处，共 { $all ->
   *[other] { $all } 处更改
}
sync-left-out-word = 词 · “{ $word }”
sync-left-out-highlight = 高亮 · { $title }
sync-left-out-shelf = 书架 · “{ $shelf }”
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = 已从 { $device } 应用 { $changes }。
sync-applied-to = 已将 { $changes }应用到 { $device }。
sync-backed-up-kobo = 设备数据库已备份。
sync-backed-up-kindle = Kindle 的文件已备份。
sync-review-subtitle = { $device } · 勾选要更改的内容。在你应用之前，不会写入任何内容。
sync-quote-note = 笔记：“{ $note }”
sync-still-writing = { -brand-name } 仍在向 { $maker } 写入数据
sync-state-sent-received = 已发送 { $sent } 本书，已接收 { $received } 本书。
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [1] 1 本书未同步。{ $first }
   *[other] { $count } 本书未同步。第一本：{ $first }
}
sync-state-ejected = 已弹出 { $name }。现在可以拔下它。
sync-state-apply-changes = { $count ->
   *[other] 应用 { $count } 处更改
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = 请选择 { $name } 本身。
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { " " }· 这些不会同步
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = 授予 { -brand-name } 访问 { $name } 的权限
sync-screen-pick-once = macOS 会要求你选择一次该设备。{ -brand-name } 会记住它，因此对于此 { $maker }，你不会再看到此提示。
# The same text for a device without a model name.
sync-screen-pick-once-device = macOS 会要求你选择一次该设备。{ -brand-name } 会记住它，因此对于此设备，你不会再看到此提示。
sync-screen-select = 选择 { $name }…
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }，{ $connection }。
sync-device-spoken-facts = { $name }，{ $connection }。{ $facts }。
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = 已是最新。{ $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = 还没有两边都有的书。{ $text }
sync-direction-spoken-count = { $changes }，{ $books }。{ $text }
sync-direction-spoken-counting = 正在计算更改。{ $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = 无更改。{ $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }，{ $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
   *[other] { $device } 上有 { $count } 本书不在此书库中
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = 更改
sync-review-book-spoken = { $title }，{ $summary }
sync-review-change-spoken = { $label }：{ $content }
sync-review-change-spoken-hint = { $label }：{ $content }。{ $hint }
sync-review-values-spoken = 从 { $old } 改为 { $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }，新增
sync-review-change-changed-spoken = { $field }，已更改
sync-review-change-deleted-spoken = { $field }，将删除
sync-review-change-kept-spoken = { $field }，已保留
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = 大约第 { $page } 页
sync-review-page-spoken = 第 { $page } 页
sync-review-quote-spoken = { $text }。{ $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text }{ $note }
sync-review-shelf-spoken = { $name }，{ $tail }
sync-review-stars-spoken = { $count ->
   *[other] { $count } 星
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = 自 { $date } 起已与 { -brand-name } 同步
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = 开启时，会保留只有接收方才有的高亮、笔记和生词。关闭时会替换它们，因此每本书在书库中和在 { $maker } 上都相同。
sync-merge-spoken-from-device = 开启时，会保留只有书库才有的高亮、笔记和生词。关闭时会替换它们，因此书库中的每本书都与 { $maker } 上的完全相同。
sync-merge-spoken-to-device = 开启时，会保留只有 { $maker } 才有的高亮、笔记和生词。关闭时会替换它们，因此 { $maker } 上的每本书都与书库中的完全相同。
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = 开启时，在书库中已读 100% 的图书会保持已读完：来自 { $maker } 的同步会排除它们的状态、进度和阅读时长。关闭时，这些内容会从 { $maker } 获取，已读完的图书也是如此。
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = 不在此书库中的图书
sync-device-book-spoken = { $title }，{ $author } 著。{ $facts }
sync-device-book-spoken-no-author = { $title }。{ $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }，{ $summary }：{ $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
   *[other] { $count } 处状态更改
}
sync-review-kind-progress = { $count ->
   *[other] { $count } 处进度更改
}
sync-review-kind-rating = { $count ->
   *[other] { $count } 处评分更改
}
sync-review-kind-time-read = { $count ->
   *[other] { $count } 处阅读时长更改
}
sync-review-kind-highlight = { $count ->
   *[other] { $count } 条高亮
}
sync-review-kind-note = { $count ->
   *[other] { $count } 条笔记
}
sync-review-kind-colour = { $count ->
   *[other] { $count } 种颜色
}
sync-review-kind-date = { $count ->
   *[other] { $count } 个日期
}
sync-review-kind-word = { $count ->
   *[other] { $count } 个词
}
sync-review-kind-shelf = { $count ->
   *[other] { $count } 个书架
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, and SyncServiceReviewNoneLeftOut.dc.html). $service is the
# name of the service, for example "Goodreads".
sync-service-review-subtitle-changes = { $service } · 勾选要同步的更改。在你同步之前，不会发送任何内容。
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = 尚未添加到 { $service }
sync-service-review-removed-on-service = 已从 { $service } 移除
# $date is a short date: "20 Nov".
sync-service-review-changed-on = 于 { $date } 在 { $service } 上更改
sync-service-review-ticked-changes = 已勾选 { $on } 处，共 { $all ->
   *[other] { $all } 处更改
}
sync-service-review-sync-changes = { $count ->
   *[other] 同步 { $count } 处更改
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service } 会同时更改这些内容。
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = 进度
sync-service-review-progress-tail = { "\u00A0" }· 不在同步范围内
sync-service-review-progress-note = 同步不会发送进度。要发送一本书的进度，请在这本书的菜单中使用“将进度发送到 { $service }”。
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent }% · 上次发送 { $last }%（{ $date }）
sync-service-review-progress-never = { $percent }% · 从未发送
sync-service-review-review-date = { $service } 会将新的或更改过的书评的日期设为它收到该书评的那一天。
sync-service-review-fetching = 正在读取你的 { $service } 书架…
sync-service-review-fetching-note = { $service } 每秒只接受一个请求，因此大型书库需要一些时间。
sync-service-review-nothing = 没有需要同步的内容
sync-service-review-nothing-note = 你的书架、评分、书评和阅读日期在 { -brand-name } 中和 { $service } 上相同。
sync-service-review-nothing-left-out-note = 其他图书在 { -brand-name } 中和 { $service } 上相同。
sync-service-review-done = 完成
# The fields of a change in the review: "Update · Rating".
sync-service-field-status = 状态
sync-service-field-shelf = 书架
sync-service-field-rating = 评分
sync-service-field-review = 书评
sync-service-field-spoilers = 剧透
sync-service-field-date-read = 阅读日期
sync-service-spoilers-yes = 包含剧透
sync-service-spoilers-no = 无剧透
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
   *[other] { $count } 本书在审阅后发生了更改，因此未包含在内：请重新同步以查看。
}
sync-service-review-sync-plain = 同步
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = 正在与 { $service } 同步…
sync-service-syncing-changes = { $count ->
   *[other] 已勾选 { $count } 处更改
} · 其他内容不会更改。
sync-service-syncing-send-take = 正在发送 { $sent ->
   *[other] { $sent } 本书
}，并接收 { $taken ->
   *[other] { $taken } 本书
}
sync-service-syncing-send = 正在发送 { $sent ->
   *[other] { $sent } 本书
}
sync-service-syncing-take = 正在接收 { $taken ->
   *[other] { $taken } 本书
}
sync-service-syncing-note = { $service } 每秒只接受一个请求，因此每本书需要几秒钟。请保持应用打开，直到同步结束。
sync-service-syncing-button = 正在同步…
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = 已与 { $service } 同步
sync-service-done-counts = 已发送 { $sent ->
   *[other] { $sent } 本书
}，已接收 { $received ->
   *[other] { $received } 本书
}
sync-service-done-sent-books = 已发送 { $sent ->
   *[other] { $sent } 本书
}
sync-service-done-received-books = 已接收 { $received ->
   *[other] { $received } 本书
}
sync-service-done-nothing = 没有发送或接收任何内容。
sync-service-done-sent = 已发送到 { $service }
sync-service-done-received = 已从 { $service } 接收
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
   *[other] { $count } 本书
}
sync-service-done-didnt-sync = { " " }· 这些未同步
sync-service-done-added = 已添加到 { $service }
sync-service-left-unticked = 未勾选。下次审阅时会再次显示。
sync-service-left-changed = 审阅后已更改。请重新同步以查看此更改。
sync-service-left-while-syncing = 同步期间已更改。下次同步会发送此更改。
