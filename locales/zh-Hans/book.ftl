## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = 想读
book-status-next-up = 接下来读
book-status-reading = 在读
book-status-read = 已读
book-status-did-not-finish = 弃读
# The first button of the book page.
book-action-read = 阅读
book-action-continue = 继续阅读
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = 重新阅读
book-action-read-privately = 私密阅读
book-action-open = 打开
# The kinds of book in the filter of the library.
book-kind-ebooks = 电子书
book-kind-comics = 漫画

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = 无障碍
# The line at the top of the tab.
book-accessibility-lead = 此图书文件的出版社对其无障碍特性的说明。
# The tab while the metadata loads.
book-accessibility-loading = 正在加载…
# A group or a statement without metadata.
book-accessibility-no-information = 没有可用信息

## The titles of the groups.

book-accessibility-ways-of-reading = 阅读方式
book-accessibility-conformance = 符合性
book-accessibility-navigation = 导航
book-accessibility-rich-content = 富内容
book-accessibility-hazards = 风险
book-accessibility-summary = 无障碍摘要
book-accessibility-legal = 法律注意事项
book-accessibility-additional = 其他无障碍信息
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = 详细符合性信息

## Ways of reading.

book-accessibility-visual-modifiable = 可以修改外观
book-accessibility-visual-unmodifiable = 无法修改外观
book-accessibility-visual-unknown = 没有关于外观能否修改的信息
book-accessibility-nonvisual-readable = 可通过朗读或动态盲文阅读
book-accessibility-nonvisual-not-fully = 无法完全通过朗读或动态盲文阅读
book-accessibility-nonvisual-none = 无法通过朗读或动态盲文阅读
book-accessibility-nonvisual-unknown = 没有关于非视觉阅读的信息
book-accessibility-alt-text = 包含替代文字
book-accessibility-audio-synchronized = 预录音频与文字同步
book-accessibility-audio-only = 仅有预录音频
book-accessibility-audio-clips = 预录音频片段

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = 此出版物符合最低无障碍标准
book-accessibility-conformance-aa = 此出版物符合公认的无障碍标准
book-accessibility-conformance-aaa = 此出版物超出公认的无障碍标准
book-accessibility-conformance-unknown = 无法确定此出版物是否符合公认的无障碍标准
book-accessibility-certifier = 此出版物由 { $certifier } 认证
book-accessibility-credential = 认证方的资质为 { $credential }
book-accessibility-claim = 此出版物声明符合 EPUB Accessibility { $epub } WCAG { $wcag } { $level } 级
book-accessibility-certified-on = 此出版物的认证日期为 { $date }
# A link that opens the report of the certifier in the browser.
book-accessibility-report = 如需更多信息，请参阅认证方的报告

## Navigation.

book-accessibility-toc = 目录
book-accessibility-index = 索引
book-accessibility-headings = 标题
book-accessibility-page-navigation = 前往页面

## Rich content.

book-accessibility-math-mathml = MathML 格式的数学内容
book-accessibility-math-latex = LaTeX 格式的数学内容
book-accessibility-math-described = 提供数学内容的文字描述
book-accessibility-chemistry-mathml = MathML 格式的化学式
book-accessibility-chemistry-latex = LaTeX 格式的化学式
book-accessibility-extended-descriptions = 信息丰富的图像附有扩展描述
book-accessibility-closed-captions = 视频带有隐藏式字幕
book-accessibility-open-captions = 视频带有开放式字幕
book-accessibility-transcript = 提供文字记录

## Hazards.

book-accessibility-hazards-none = 无风险
book-accessibility-hazards-unknown = 不确定是否存在风险
book-accessibility-flashing = 闪烁内容
book-accessibility-motion = 动态模拟
book-accessibility-sound = 声音
book-accessibility-flashing-unknown = 闪烁风险未知
book-accessibility-motion-unknown = 动态模拟风险未知
book-accessibility-sound-unknown = 声音风险未知
book-accessibility-flashing-none = 无闪烁风险
book-accessibility-motion-none = 无动态模拟风险
book-accessibility-sound-none = 无声音风险

## Legal considerations.

book-accessibility-exemption = 在某些司法管辖区声明享有无障碍豁免

## Additional accessibility information.

book-accessibility-page-breaks = 包含分页标记
book-accessibility-aria = 包含 ARIA 角色
book-accessibility-audio-descriptions = 音频描述
book-accessibility-braille = 盲文
book-accessibility-full-ruby = 完整注音标注
book-accessibility-high-contrast-audio = 前景音频与背景音频对比度高
book-accessibility-high-contrast-display = 前景文字与背景对比度高
book-accessibility-large-print = 大字版
book-accessibility-some-ruby = 部分注音标注
book-accessibility-sign-language = 手语
book-accessibility-tactile-graphics = 包含触觉图形
book-accessibility-tactile-objects = 触觉 3D 物体
book-accessibility-tts-hinting = 提供文字转语音提示

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest }和{ $last }
# The status while the app loads.
book-loading = 正在加载…
# The back button.
book-back-library = 书库
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = 返回书库
book-back-stats-spoken = 返回统计
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = 图书页面：{ $book }
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }，状态：{ $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = 阅读 { $title }
book-action-continue-spoken = 继续阅读 { $title }
book-action-read-privately-spoken = 私密阅读 { $title }
book-action-open-spoken = 打开 { $title }
book-action-read-again-spoken = 重新阅读 { $title }
# What an author of the page does, for a screen reader.
book-author-description = 在书库中显示这位作者的图书
book-more-actions = 更多操作
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = { $title } 的更多操作
book-edit-details = 编辑详细信息
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = 编辑书名、作者、系列、封面和其他详细信息，以及朗读这本书的语音。
book-cancel = 取消
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = 书库

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = 未知作者
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = 已读
book-stat-of = 共 { $pages } 页
book-stat-time-read = 阅读时长
book-stat-left = 剩余
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $value }，{ $label }
book-about-hours = 约 { $hours } 小时
book-about-minutes = 约 { $minutes } 分钟
# The place of a comic: "p. 12".
book-comic-page = 第 { $page } 页
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = { $page }，共 { $pages } 页
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = 按印刷版图书估算的页数
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = 以 EPUB 3 阅读
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format } ({ $size })
book-status-button = 状态：{ $status }
book-set-status = 设置状态
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = 设置状态，无状态
# What a screen reader hears once the book has no status any more.
book-said-no-status = 无状态
book-status-heading = 状态
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = 今天读完，{ $date } · 进度设为 100%
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = 将这本书标记为已读，今天读完，{ $date }
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = 开始新一次阅读 · 进度设为 0%
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = 适用于你打算日后阅读的书。
book-status-next-up-spoken = 适用于你接下来要读的书。
book-status-reading-spoken = 适用于你正在阅读的书。
book-status-read-spoken = 适用于你已读完的书。
book-status-did-not-finish-spoken = 适用于你已停止阅读且不打算读完的书。
book-no-status = 无状态
book-no-status-line = 这本书将不在任何状态标签页中显示。进度会保留。
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = { $date } 读完
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = 开始新一次阅读。你在 { $date } 读完的记录会保留。
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = 已开始《{ $title }》的新一次阅读。你在 { $date } 读完的记录会保留在阅读记录中。
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = 《{ $title }》的评分未能保存。{ $reason }
book-status-not-saved = 《{ $title }》的状态未能保存。{ $reason }
book-shelf-on-not-saved = 《{ $title }》未能添加到 { $shelf }。{ $reason }
book-shelf-off-not-saved = 《{ $title }》未能从 { $shelf } 中移除。{ $reason }
book-progress-not-saved = 《{ $title }》的进度未能保存。{ $reason }
# The words under the stars.
book-your-rating-small = 你的评分
book-your-rating = 你的评分
# The name of the stars for a screen reader.
book-your-rating-spoken = 你的评分
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = 你的评分：{ $rating }
book-well-rating-description = 打开“书评”标签页，可在其中用方向键设置评分
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = 打开“详细信息”标签页，可在其中设置进度
book-clear-rating = 清除评分
book-not-rated = 未评分
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = { $stars }½ 星（满分 5 星）
book-rating-quarter = { $stars }¼ 星（满分 5 星）
book-rating-three-quarters = { $stars }¾ 星（满分 5 星）
book-rating-whole = { $stars } 星（满分 5 星）
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = 也是你在 { $date } 读完的那次阅读的评分。
# The same line for a finished read without a date.
book-rating-of-last-read = 也是你上次阅读的评分。
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = 你接下来读完的那次阅读也会获得此评分。

### The "More actions" menu.

book-read-privately = 私密阅读
book-available-offline = 可离线使用
book-offline-kept = { $system ->
    [mac] 已保留在这台 Mac 上
   *[other] 已保留在这台电脑上
}
book-offline-kept-size = { $system ->
    [mac] 已保留在这台 Mac 上 · { $size }
   *[other] 已保留在这台电脑上 · { $size }
}
book-offline-keeps = { $system ->
    [mac] 在这台 Mac 上保留一份副本
   *[other] 在这台电脑上保留一份副本
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] 正在将这本书保留在这台 Mac 上
   *[other] 正在将这本书保留在这台电脑上
}
book-edit-details-menu = 编辑详细信息…
book-fetch-metadata = 获取详细信息
book-fetch-again = 重新获取
book-fetch-metadata-line = 从 Open Library 和 Google Books 获取
# The status while the app fetches.
book-fetching-metadata = 正在获取详细信息
book-metadata-up-to-date = 详细信息已是最新（{ $sources }）。
book-metadata-updated = 已更新 { $fields }。
# The name of a changed field in book-metadata-updated.
book-field-title = 书名
book-field-authors = 作者
book-field-series = 系列
book-field-publisher = 出版社
book-field-published = 出版日期
book-field-language = 语言
book-field-voice = 语音
book-field-section = 分区
book-field-pages = 页数
book-field-page-count = 页数
book-field-genres = 类型
book-field-tags = 标签
book-field-description = 简介
book-field-cover = 封面
# An identifier of the book: "isbn identifier".
book-field-identifier = { $scheme } 标识符
book-count-words = 统计字数
# The status while the app counts.
book-counting-words = 正在统计字数
book-words-counted-toast = { $words } 字，约 { $pages } 页。
book-split = 拆分为多本书…
book-split-line = 每个部分生成一本新书
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = 与其他图书合并…
book-send = 发送到设备
book-send-again = 再次发送到设备
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }。这本书将以 KEPUB（Kobo 的格式）发送。可在同步页面上的“此设备的选项”中更改。
book-send-as-epub = { $device }。这本书将以 EPUB 发送。可在同步页面上的“此设备的选项”中更改。
book-send-as-either = { $device }。这本书将按同步页面上“此设备的选项”的设置，以 KEPUB 或 EPUB 发送。
# The status while the app copies.
book-copying-to-device = 正在复制到设备
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = 未复制：{ $reason }。设备没有任何更改。
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = 未复制：{ $reason }设备没有任何更改。
book-send-already = 这本书已在设备上。
book-send-copied = 已复制到设备。请弹出设备，以便设备添加这本书。
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = 将进度发送到 { $service }
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent }% · 上次发送 { $last }%（{ $date }）
book-send-progress-never = { $percent }% · 从未发送
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = 先与 { $service } 同步状态
# The status while the app sends the progress.
book-sending-progress = 正在发送进度
book-progress-sent = 已将 { $percent }% 发送到 { $service }。
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] 在访达中显示
    [windows] 在文件资源管理器中显示
   *[other] 在文件夹中显示
}
book-open-in = 在 { $app } 中打开
book-open-in-default = 在默认应用中打开
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = { $format } 文件的默认应用
book-default-app = 图书文件的默认应用
book-remove-menu = 从书库中移除…
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = 收听
book-menu-set-progress = 设置进度…
book-menu-highlights = 高亮
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = 分享书评…
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = 你的评分：{ $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = 已读 { $percent } · 在“详细信息”标签页中
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] 暂无 · 在“高亮”标签页中
   *[other] { $count } 条高亮 · 在“高亮”标签页中
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · 保留在书库中
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = 右方向键可打开选项。左方向键或 Esc 键可返回。
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = { $title } 的状态
book-menu-shelves-spoken = { $title } 的书架
book-menu-rating-spoken = 你对 { $title } 的评分
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = 你的评分
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
   *[other] { $count } 星
}
book-menu-clear-rating = 清除评分

### The alert of "Remove from library…".

book-remove-title = 要从 { $library } 中移除《{ $title }》吗？
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = 它的文件
book-remove-highlights = { $count ->
    [1] 书中的 1 条高亮
   *[other] 全部 { $count } 条高亮
}
book-remove-review = 你的书评
book-remove-go-too = { $items }也将一并移除。
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = 你的 { $kind } 上的副本会保留。
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = 移除后出现的提示会在几秒钟内提供“撤销”。之后你将无法恢复它。释放书库的空间时，它的数据会从磁盘上清除。
book-remove-button = 移除图书
# The held toast after "Remove book", with Undo and Dismiss. The alert already said what
# goes and that Undo is in the toast: this text says only which book went.
book-removed-title = 已移除《{ $title }》。

### The alerts of "Remove from device" (BookRemoveFromDevice.dc.html) and "Send to device
### again" (BookSendAgain.dc.html). Each alert tells what the device loses. Its default button
### runs the sync Device → Readwyn of the book first, then the action. The tag
### sync-notice-experimental shows over that button: the sync with an e-reader is
### experimental. The last button of each alert is book-cancel.

# "title" is the title of the book, "device" the name of the device: "Remove “Middlemarch”
# from Kobo Clara 2E?"
book-remove-device-title = 要从 { $device } 移除《{ $title }》吗？
book-remove-device-text = { $device } 会丢失这本书中 { -brand-name } 尚未拥有的高亮、笔记和阅读进度。要保留它们，请先同步“设备 → { -brand-name }”。这本书仍保留在你的书库中。
book-remove-device-sync-first = 先同步，再移除
book-remove-device-now = 不同步，直接移除
book-send-again-title = 要再次将《{ $title }》发送到 { $device } 吗？
book-send-again-text = 新副本会替换 { $device } 上的这本书。设备可能会丢失这本书中 { -brand-name } 尚未拥有的高亮、笔记和阅读进度。要保留它们，请先同步“设备 → { -brand-name }”。
book-send-again-sync-first = 先同步，再发送
book-send-again-now = 不同步，直接发送
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = 正在从设备同步
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = “设备 → { -brand-name }”同步未完成，因此 { $device } 没有任何更改。{ $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-unread = 设备上的部分高亮或笔记无法读取，或因太长而无法同步。若要在不保留它们的情况下继续，请选择不同步，然后重试。

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = 要将进度发送到 { $service } 吗？
book-send-progress-text = { -brand-name } 会发送《{ $title }》的进度 { $percent }%。上次发送的进度是 { $last }%（{ $date }）。{ $service } 会将它发布到你的动态中。
book-send-progress-text-first = { -brand-name } 会发送《{ $title }》的进度 { $percent }%。{ $service } 会将它发布到你的动态中。
book-send-progress-button = 发送 { $percent }%

### The Overview tab.

book-shelves = 书架
book-shelves-menu = 书架
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = 这本书的书架
book-add-to-shelf = 添加到书架
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = 在书库中显示此书架的图书
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = 更多
book-description-less = 收起
book-shelf-add = 添加
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = 书架之后：新书架（用于输入新书架名称的字段），然后是添加。在最后一个书架上，下方向键可转到该字段。
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = 已添加到 { $shelf }
book-said-shelf-off = 已从 { $shelf } 中移除
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = 进度：{ $percent }%
book-reading-history = 阅读记录
book-read-since = 自 { $date } 起
book-read-in-progress = 正在阅读
book-read-finished = 已读完
book-read-abandoned = 弃读
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = 新一次阅读
book-words = { $count ->
   *[other] { $shown } 字
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = 图书页面的各个部分
book-tab-overview = 概览
book-tab-highlights = 高亮
book-tab-review = 书评
book-tab-details = 详细信息

### The Highlights tab.

book-highlights-loading = 正在加载…
book-no-highlights = 还没有高亮。请在阅读器中高亮，或同步设备。
book-copy-all = 全部复制
book-open-in-notebook = 在笔记本中打开
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }。按 Return 键可转到它的操作。
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = 此副本中未找到
# The label of such a highlight: "From Kobo".
book-unplaced-from = 来自 { $source }
book-editing-note = 正在编辑笔记
# The label above a highlight while the text around it shows.
book-in-context = 上下文
book-copy = 复制
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = 已复制。
book-hide-context = 隐藏上下文
book-show-context = 显示上下文
book-show-in-book = 在书中显示
book-edit-note = 编辑笔记
book-add-note = 添加笔记
book-note-placeholder = 写笔记。
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save } 保存 · { $new_line } 换行 · 空笔记将被移除
book-save-note = 保存笔记
# The status while the app saves the note.
book-saving-note = 正在保存笔记
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = 已保存笔记。
book-note-removed = 已移除笔记。
book-delete-highlight = 删除高亮
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = 删除高亮及其笔记
# The status while the app deletes the highlight.
book-deleting-highlight = 正在删除高亮
book-highlight-deleted = 已删除高亮。
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = 已删除高亮及其笔记。
book-undo = 撤销
# The status while the app restores the highlight.
book-restoring-highlight = 正在恢复高亮

### The Review tab.

book-your-review = 你的书评
book-spoilers = 包含剧透
book-review-saving = 正在保存…
book-review-saved = 输入时自动保存

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = 分享书评…
# The head of the sheet.
book-share-title = 分享你的书评
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = 图像形状
book-share-portrait = 竖版
book-share-wide = 横版
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = 你对 { $title } 的书评图像
book-share-copy = 复制图像
book-share-save = 另存为图像…
book-share-close = 关闭
# The toasts after "Copy image" and "Save as image…".
book-share-copied = 已复制图像。
book-share-saved = 已保存图像。
book-share-not-copied = 图像未复制。请重试。
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = 图像未保存。{ $reason }
# The kicker of the card, above the title.
book-share-kicker = 书评
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = 包含剧透
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = { $date } 读完
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – 书评.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = 书评.png
book-sync-now = 立即同步
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = 将在下次 { -brand-name } ⇄ { $name } 同步时发送到 { $name }。
book-review-sync-shows = 同步在更改任何内容之前会同时显示两者。
book-review-updated = { $name } 上的书评上次更新于 { $date }。同步在更改任何内容之前会同时显示两者。

### The Details tab.

book-your-reading = 你的阅读
book-row-progress = 进度
# The name of the progress field for a screen reader.
book-progress-spoken = 进度，以百分比表示
# The button that sets the progress.
book-set-progress = 设置
book-progress-note = 移动你的阅读位置，但不打开这本书。阅读器将从该页开头打开。
book-progress-note-comic = 移动你的阅读位置，但不打开这本漫画。阅读器将从该页打开。
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = 你的 { $device } 将在下次 { -brand-name } → 设备同步时获得此进度。
book-files = 文件
book-file-for-reading = 用于阅读
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = 原始文件
book-file = 文件
book-file-converted = 已转换
book-file-converted-from = 从 { $format } 转换
book-file-on-device = 设备上
book-file-sent = · 发送于 { $date }
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = 在 { $devices } 上
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] 在访达中显示
    [windows] 在文件资源管理器中显示
   *[other] 在文件夹中显示
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = { -brand-name } 会为每个文件保留自己的副本。你的文件仍在原处。
book-remove-from-device = 从设备中移除
# The name of the button of a file for a screen reader. "show" is a text of
# book-file-show-in-finder, "file" a label of the row (book-file-original,
# book-file-for-reading): "Show in folder: Original, EPUB".
book-file-show-spoken = { $show }：{ $file }，{ $format }
# The name of the button of a file when another file has the same label and format (two
# converted copies). "name" is the name of the line (book-file-converted-from or the name of
# the file): "Show in folder: File, EPUB 3, Converted from the PDF".
book-file-show-spoken-named = { $show }：{ $file }，{ $format }，{ $name }
# The name of "Remove from device" for a screen reader: "Remove Meditations from Kobo
# Libra Colour (KEPUB)". "title" is the title of the book, "format" the format of the copy.
book-remove-copy-from-device-spoken = 从 { $device } 中移除 { $title }（{ $format }）
# The status while the app removes the book from the device.
book-removing-from-device = 正在从设备中移除这本书
book-removed-from-device = 已从 { $device } 中移除这本书。
book-about-edition = 关于此版本
book-row-publisher = 出版社
book-row-published = 出版日期
book-row-series = 系列
book-row-language = 语言
book-row-pages = 页数
# The row of the reading direction of a comic.
book-row-reading = 阅读方向
book-row-words = 字数
book-row-genres = 类型
book-row-tags = 标签
book-row-section = 3D 书库中
book-row-details-from = 详细信息来源
book-row-in-library = 书库中
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = 未设置
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = 来自标签：{ $genre }
book-count-again = 重新统计
book-section-change = 更改…
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = 更改 3D 书库中的分区…
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label }：{ $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label }：{ $value }，{ $note }
book-left-to-right = 从左到右
book-right-to-left = 从右到左
book-from-comicinfo = 来自 ComicInfo.xml
# The notes of the values.
book-voice = 语音：{ $voice }
book-voice-chosen = 语音：{ $voice }，由你选择
# "source" is a text of edit-voice-from-*.
book-voice-from = 语音：{ $voice }，{ $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = 根据归档文件
book-pages-from-word-count = 根据字数
book-words-counted = 统计于 { $date }
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = 自动
book-identifiers = 标识符和来源
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = 在 { $site } 中打开
book-identifier-copy = 复制
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = 复制 { $label }
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = 获取于 { $date }
book-metadata-sources = 元数据来源
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = 尚未获取
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = 自 { $date } 起
book-origin-added = 已添加
book-origin-calibre = 从 calibre 导入，编号 { $book }
