## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = 文字
settings-accessibility-seeing = 视觉
settings-accessibility-motion = 动态效果
settings-accessibility-sound = 声音
settings-larger-text = 更大的文字
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] 放大应用和图书中的文字。也在“显示”菜单中。
   *[other] 放大应用和图书中的文字。也可以用 { $larger } 和 { $smaller } 更改。
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = 关
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent }%
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = 第 { $index } 个，共 { $count } 个
settings-easy-books = 易读图书
settings-easy-books-explanation = 图书以易读样式在阅读器中打开：字体清晰，间距更大。更换字体、间距或页边距会关闭此样式。
settings-stronger-contrast = 更强的对比度
settings-stronger-contrast-explanation = 更强的边缘和线条，并在阅读器中使用高对比度页面。
settings-shapes = 形状，而不只是颜色
settings-shapes-explanation = 阅读状态和错误会显示形状或文字。
settings-less-motion = 减少动态效果
settings-less-motion-explanation = 没有卷曲翻页，也没有滑动效果。3D 书库以淡入淡出代替滑行。
settings-sound-cues = 3D 书库中的声音提示
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = 听到隔板的边缘、一排的尽头和门的声音，声音来自它们所在的方位。
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] 初始值跟随这台 Mac 上的“增强对比度”设置。
    [windows] 初始值跟随这台电脑上的“对比度主题”设置。
   *[other] 初始值跟随这台电脑上的“高对比度”设置。
}
settings-motion-system = { $system ->
    [mac] 初始值跟随这台 Mac 上的“减弱动态效果”设置。
    [windows] 初始值跟随这台电脑上的“动画效果”设置。
   *[other] 初始值跟随桌面的动画设置。
}
# macOS only: the other systems have no such setting.
settings-shapes-system = 初始值跟随这台 Mac 上的“非彩色区分”设置。
# The line at the foot of the tab.
settings-accessibility-foot = 更改会立即生效。

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = 自然
settings-voice-standard = 标准

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = 名称
settings-mod-save = 保存
settings-mod-cancel = 取消
settings-mod-settings = 设置
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = 打开选项菜单。
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = 已保存。设置中的更改会立即生效。

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = 主题
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = 窗口的颜色。图书也会使用这些颜色，除非你打开图书，并在文字面板中选择其他页面颜色。
settings-appearance-accent-colour = 强调色
settings-appearance-show-progress-under-covers = 在封面下方显示进度
settings-appearance-bar-under-each-book-you = 在你正在阅读的每本书下方显示一条进度条。
settings-appearance-show-counts-sidebar = 在边栏中显示数量
settings-appearance-show-covers-larger = 显示较大的封面
settings-appearance-fewer-books-row-more-each = 每行的书更少，每张封面显示得更多。
settings-appearance-library = 书库
settings-appearance-changes-apply-right-away = 更改会立即生效。
settings-appearance-about-app = 关于 { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = 键盘快捷键
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = { -brand-name } 帮助
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = { -brand-name } 介绍

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = 当前打开
# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = 打开
settings-libraries-rename = 重命名…
settings-libraries-stop = 停止
settings-libraries-compact = 释放空间
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = 删除…
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] 在访达中显示
    [windows] 在文件资源管理器中显示
   *[other] 在文件夹中显示
}
settings-libraries-create = 创建
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = 新书库的名称
settings-libraries-new-name-hint-spoken = 输入名称，然后按 Return 键创建书库。
settings-libraries-cancel = 取消
settings-libraries-create-library = 创建书库…
settings-libraries-import-from-calibre = 从 calibre 导入…
settings-libraries-libraries = 书库
settings-libraries-storage = 存储空间
settings-libraries-app-keeps-every-change-log = { -brand-name } 会把每处更改记录在日志中，以便其他设备跟上最新状态。已移除的图书及其文件会保留在日志中，直到你释放它所在书库的空间。
settings-libraries-compact-deletes-removed-books = 在上方书库所在的行中点击“释放空间”。这会永久删除已移除的图书。其他图书、高亮和笔记会保留。

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = 阅读服务
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = 与阅读服务的同步在同步页面的“阅读服务”中进行。
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = 命令行
settings-command-line-intro = 通过 readwyn-cli，在“终端”中使用你的书库，或让 AI 智能体使用它们。
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = 安装…
# The spoken name of the button "Install…".
settings-command-line-install-spoken = 安装 readwyn-cli…
# The button while the password dialog of macOS is open.
settings-command-line-installing = 正在安装…
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = “安装”会将 readwyn-cli 放入 { $folder }，让“终端”能按名称找到它。macOS 会要求你输入密码。
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link } 是另一个程序。“安装”会替换它。
# The line of the group when the link leads to this app.
settings-command-line-installed = 已安装。在“终端”中输入 readwyn-cli help 即可查看命令。
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = 复制命令
settings-command-line-copied = 已复制
settings-command-line-copy-note = 在“终端”中运行此命令，让“终端”能按名称找到 readwyn-cli。
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = readwyn-cli 可以读取你“下载”文件夹中的图书。添加一个文件夹，即可让它读写其中的文件。
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = 添加文件夹…
settings-command-line-allow-folder = 允许
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = 移除
settings-command-line-remove-folder-spoken = 移除 { $folder }
settings-libraries-disconnect = 断开连接…
settings-libraries-allow-access-browser-then-click = 请在浏览器中允许访问，然后点击“完成连接”。
settings-libraries-finish-connecting = 完成连接
settings-libraries-not-connected = 未连接
settings-libraries-connect = 连接…
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = 需要开发者密钥
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = 添加密钥…
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = 开发者密钥…

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = { $service } 开发者密钥
settings-service-key-intro = { $service } 不再发放新的开发者密钥。如果你有密钥及其私钥，{ -brand-name } 会用它们同步你的 { $service } 账户。
# The label of the field of the key.
settings-service-key-key = 密钥
# The label of the field of the secret of the key.
settings-service-key-secret = 私钥
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] { -brand-name } 会向 { $service } 验证此密钥，并将其保存在这台 Mac 的钥匙串中。
   *[other] { -brand-name } 会向 { $service } 验证此密钥，并将其保存在这台电脑的凭据存储中。
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = { -brand-name } 会向 { $service } 验证此密钥，并将其保存在 { $name } 上。
# The note of a connected account.
settings-service-key-disconnects = 你的 { $service } 账户已使用当前密钥连接。更换密钥会断开此连接：保存后请重新连接。
settings-service-key-remove = 移除密钥
settings-service-key-cancel = 取消
settings-service-key-save = 保存
# The button Save while the app checks the key with the service.
settings-service-key-checking = 正在检查…

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = 空间
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = 每个书库的空间
settings-library3d-look-speed = 视角速度
settings-library3d-slower = 较慢
settings-library3d-faster = 较快
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = 移动
settings-library3d-materials = 材质
settings-library3d-changes-apply-right-away = 更改会立即生效。
settings-library3d-remove = 移除…
settings-library3d-stop = 停止
settings-library3d-automatic-chooses-space-from-number = 自动模式会根据图书数量选择空间。你可以选择更大的空间，但不能选择更小的空间：每本书始终有自己的位置。

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = …因为世上善的增长，部分有赖于那些未载入史册的行为；而你我的境况没有变得像原本可能的那样糟糕，有一半要归功于那些忠实地过着隐秘的生活、安息在无人探访的坟墓中的人。
settings-reading-text = 文字
settings-reading-two-pages-when-window-wide = 窗口较宽时显示两页
settings-reading-side-by-side-from-1000 = 从 1000 px 起左右并排，就像一本打开的书。
settings-reading-always-one-page = 始终显示一页
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = 页面
settings-reading-turning-pages = 翻页
settings-reading-animation = 翻页效果
settings-reading-slide-cover-fade-curl-flip = 滑动、覆盖、淡入淡出、卷曲、翻转或无
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = “减少动态效果”已开启：页面以淡入淡出切换。
settings-reading-turn-page-click-its-left = 点击页面的左侧或右侧来翻页
settings-reading-look-up = 查询
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = 第一个收录该词的词典
settings-reading-speak = 收听
settings-reading-one-voice-each-language = 每种语言一个语音
settings-reading-font = 字体
settings-reading-size = 大小
settings-reading-line-spacing = 行距
settings-reading-margins = 页边距
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = 以磅为单位的文字大小
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }，第 { $stop } 档，共 { $count } 档
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = 页面颜色
settings-reading-look-speed = 视角速度
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = 第 { $stop } 档，共 { $count } 档，从较慢到较快
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }。就绪
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = 上方向键和下方向键可在列表中移动它
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = 就绪
settings-reading-remove = 移除…
settings-reading-stop = 停止

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = 更改…
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = 语音…
settings-speak-another-language = 其他语言…
settings-speak-open-spoken-content-settings = 打开朗读内容设置
settings-speak-stop = 停止
settings-speak-remove = 移除…
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = 自然语音

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = 还没有电子阅读器同步过。请用 USB 数据线连接 Kobo 或 Kindle 来同步它。
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = { $name } 已连接。首次同步或发送后，它会显示在这里。
settings-ereaders-connected = ● 已连接
settings-ereaders-rename = 重命名…
settings-ereaders-forget = 忘记…
settings-ereaders-your-e-readers = 你的电子阅读器
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = 显示同步页面及更改数量
settings-ereaders-stay-where-i-am = 停留在当前位置
settings-ereaders-sidebar-still-shows-device-its = 边栏仍会显示该设备及其更改。
settings-ereaders-when-e-reader-connects = 电子阅读器连接时
settings-ereaders-sending-books = 发送图书
settings-ereaders-convert-epub-kepub-kobo-e = 发送时将 EPUB 转换为 KEPUB
settings-ereaders-same-text-kobos-page-numbers = 文字相同，并带有 Kobo 的页码和阅读统计。
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = 将 Kindle 图书发送为
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = 图书
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = Kindle 会将它们列在“图书”下。
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = Kindle 会显示图书文件中的封面。
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = 个人文档
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = Kindle 会将它们列在“文档”下。
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = Kindle 会显示图书文件中的封面。
settings-ereaders-syncing = 同步
settings-ereaders-defaults-each-review-can-change = 默认值；每次审阅都可以更改
settings-ereaders-merge-highlights-notes-words-instead = 合并高亮、笔记和生词
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = 关闭时会替换它们，因此目标上的每本书都与源完全相同。
settings-ereaders-keep-finished-books = 保留已读完的图书
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = 对于在 { -brand-name } 中已读 100% 的图书，设备 → { -brand-name } 不会更改其状态、进度或阅读时长。
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = 关闭时会替换它们，因此目标上的每本书都与源完全相同。
settings-ereaders-backups = 备份
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] 在同步写入电子阅读器之前，或在发送操作更改 Kobo 的数据库之前，{ -brand-name } 都会在这台 Mac 上保存此次写入所更改的每个文件的副本。
   *[other] 在同步写入电子阅读器之前，或在发送操作更改 Kobo 的数据库之前，{ -brand-name } 都会在这台电脑上保存此次写入所更改的每个文件的副本。
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] 在访达中显示备份
    [windows] 在文件资源管理器中显示备份
   *[other] 显示备份文件夹
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = 未连接。连接后才能恢复备份。
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = 其他 { $maker } 备份
# What a backup of a Kobo holds.
settings-ereaders-backup-kobo-database = Kobo 数据库
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
   *[other] { $count } 个文件：{ $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names }，以及另外 { $more } 个
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = 显示全部 { $count } 个备份
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = 恢复…
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = 将 { $time } 的备份恢复到 { $device }…
# The button while its restore runs.
settings-ereaders-restoring = 正在恢复…
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = 连接 { $device } 后才能恢复此备份。
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = 连接此备份所属的 { $maker } 后才能恢复它。
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = 只连接一台 { $maker } 时才能恢复此备份。
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = { $device } 已连接，但 { -brand-name } 现在无法读取它。打开“同步”查看原因。
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = 要将 { $time } 的备份恢复到 { $device } 吗？
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
settings-ereaders-restore-kobo-text = 备份中的数据库会替换 { $device } 上的数据库：Kobo 会丢失备份之后得到的进度、高亮和笔记。{ -brand-name } 会先将 Kobo 的数据库保存为一个新备份，位于此列表顶部。要撤销恢复，请恢复那个备份。
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = 备份会将其文件放回 { $device }：{ $files }。{ $maker } 会丢失这些文件中备份之后得到的进度、高亮和笔记。{ -brand-name } 会先将恢复要替换的文件保存为一个新备份，位于此列表顶部。要撤销恢复，请恢复那个备份。
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = 要在 { -brand-name } 中保留阅读记录，请先同步“设备 → { -brand-name }”。
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = 先同步，再恢复
settings-ereaders-restore-now = 不同步，直接恢复
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = 恢复
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = 已将 { $time } 的备份恢复到 { $device }。{ $new } 的备份保存了恢复所替换的内容：恢复它即可撤销此次恢复。
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = { $device } 已有 { $time } 的备份中的文件。没有任何更改。

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = { -brand-name } 服务器
settings-devices-show-libraries-from = 显示来自以下设备的书库
settings-devices-your-access = 你的访问权限
settings-devices-offline-books = 离线图书
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] 这台 Mac 显示其他设备的书库时，此项关闭。
   *[other] 这台电脑显示其他设备的书库时，此项关闭。
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] 服务器共享这台 Mac 的书库。在上方选择“这台 Mac”即可开启服务器并配对设备。
   *[other] 服务器共享这台电脑的书库。在上方选择“这台电脑”即可开启服务器并配对设备。
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] 开。其他设备仍可打开这台 Mac 的书库。
   *[other] 开。其他设备仍可打开这台电脑的书库。
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] 服务器共享这台 Mac 的书库。在上方选择“这台 Mac”即可关闭服务器或配对设备。
   *[other] 服务器共享这台电脑的书库。在上方选择“这台电脑”即可关闭服务器或配对设备。
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = 网络
settings-devices-paired-devices = 已配对的设备
settings-devices-reader-apps = 阅读器应用
settings-devices-while-server-shows-who-connected = 服务器开启时可用。它会显示谁已连接，并让你配对设备。
settings-devices-loading = 正在加载…
settings-devices-on = 开
settings-devices-off = 关
settings-devices-no-other-device-can-open = { $system ->
    [mac] 没有其他设备可以打开这台 Mac 的书库。开启它即可与你配对的设备共享书库。
   *[other] 没有其他设备可以打开这台电脑的书库。开启它即可与你配对的设备共享书库。
}
settings-devices-this-mac = { $system ->
    [mac] 这台 Mac
   *[other] 这台电脑
}
settings-devices-another-device = 另一台设备
settings-devices-address = 地址
settings-devices-connect = 连接
settings-devices-pair = 配对
settings-devices-choose-allow-there-notification-settings = 请在那里选择“允许”：在通知中，或在设置 › 其他设备中。
settings-devices-pairing-number = 配对编号
settings-devices-cancel = 取消
settings-devices-try-again = 重试
settings-devices-disconnect = 断开连接…
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = 全部移除…
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = 设备端口
settings-devices-turn-app-server-let-other = 开启 { -brand-name } 服务器，让其他设备连接。
settings-devices-devices-below-connect-again-when = 服务器开启后，下方的设备会重新连接。
settings-devices-turn-on = 开启
settings-devices-deny = 拒绝
settings-devices-allow = 允许
settings-devices-no-device-paired-yet = 还没有配对任何设备。
settings-devices-pair-a-device = 配对设备…
settings-devices-remove = 移除…
settings-devices-copy = 复制
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] 这台 Mac 只监听自身。请先在“网络”中选择一个网络。
   *[other] 这台电脑只监听自身。请先在“网络”中选择一个网络。
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = 仅可使用一次，在接下来的 10 分钟内有效，点按“完成”后也有效。
settings-devices-new-code = 新配对码
settings-devices-pair-a-device-2 = 配对设备
settings-devices-other-device-connect-then-code = 在另一台设备上，打开 { -brand-name } › 设置 › 其他设备，选择“另一台设备”，输入地址，然后点按“连接”。接着输入配对码。
settings-devices-code = 配对码
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = 访问权限
settings-devices-done = 完成

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = 正在加载…
settings-reader-apps-share-reader-apps-opds = 与阅读器应用共享（OPDS）
settings-reader-apps-address = 地址
settings-reader-apps-copy = 复制
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = 书目端口
settings-reader-apps-other-names = 其他名称
settings-reader-apps-other-names-example = 例如：nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] 用于通过其他名称连接到这台 Mac 的阅读器应用，例如路由器提供的名称。多个名称请用逗号分隔。这台 Mac 的地址和 .local 名称始终可用。
   *[other] 用于通过其他名称连接到这台电脑的阅读器应用，例如路由器提供的名称。多个名称请用逗号分隔。这台电脑的地址和 .local 名称始终可用。
}
settings-reader-apps-no-reader-apps-yet-add = 还没有阅读器应用。添加一个即可获得它的用户名和密码。
settings-reader-apps-add-a-reader-app = 添加阅读器应用…
settings-reader-apps-currently-reading = 正在阅读
settings-reader-apps-remove = 移除…
settings-reader-apps-name = 名称
settings-reader-apps-name-helps-you-tell-reader = 名称可帮助你区分各个阅读器应用。
settings-reader-apps-show-currently-reading = 显示正在阅读
settings-reader-apps-reader-app-also-lists-books = 阅读器应用还会列出你正在阅读的图书。它永远不会获得你的进度、评分或书评。
settings-reader-apps-add = 添加
settings-reader-apps-cancel = 取消
settings-reader-apps-add-a-reader-app-2 = 添加阅读器应用
settings-reader-apps-app-makes-user-name-password = { -brand-name } 会为一个阅读器应用生成用户名和密码。在这里移除该应用即可立即停止它的访问。
settings-reader-apps-catalogue-off-turn-share-reader = 书目已关闭。请先开启与阅读器应用共享。
settings-reader-apps-user-name = 用户名
settings-reader-apps-password = 密码
settings-reader-apps-shows-only-now-if-you = 仅显示这一次。如果丢失，请移除该阅读器应用并重新添加。
settings-reader-apps-done = 完成
settings-reader-apps-reader-app-add-opds-catalogue = 在阅读器应用中添加 OPDS 书目，然后输入：

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = 外观
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = 应用的语言，以及你的图书所用语言的字体。
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = 主题、强调色和书库：封面下方的进度、边栏中的数量以及较大的封面。
settings-state-reading = 阅读
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = 文字、页面、翻页、查询和收听，以及朗读图书的语音。要使用其他页面颜色，请打开图书并在文字面板中选择。
settings-state-accessibility = 辅助功能
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = 更大的文字、易读图书、更强的对比度、形状、减少动态效果，以及 3D 书库中的声音提示。
settings-state-libraries = 书库
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = 重命名和打开书库，释放书库占用的磁盘空间，创建和删除书库，显示书库的文件夹，以及从 calibre 导入。
settings-state-3d-library = 3D 书库
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = 每个书库的空间、视角速度、移动和材质。声音提示位于辅助功能中。
settings-state-e-readers = 电子阅读器
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = 重命名或忘记电子阅读器、电子阅读器连接时的操作、发送图书、同步的默认值和备份。
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = 阅读服务
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = 连接或断开 Goodreads，以及它的开发者密钥。同步在同步页面中进行。
settings-state-other-devices = 其他设备
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = 另一台电脑的书库、配对、这台电脑的 { -brand-name } 服务器，以及阅读器应用。
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] 菜单栏
    [windows] 通知区域
   *[other] 系统托盘
}
settings-state-tray-option = { $system ->
    [mac] 在菜单栏中显示 { -brand-name } 图标
    [windows] 在通知区域中显示 { -brand-name } 图标
   *[other] 在系统托盘中显示 { -brand-name } 图标
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] 菜单栏图标已隐藏。要重新显示它，请开启“在菜单栏中显示 { -brand-name } 图标”。
    [windows] 通知区域图标已隐藏。要重新显示它，请开启“在通知区域中显示 { -brand-name } 图标”。
   *[other] 系统托盘图标已隐藏。要重新显示它，请开启“在系统托盘中显示 { -brand-name } 图标”。
}
settings-state-colours-main-button-current-place = 为主按钮、当前位置和进度着色。
settings-state-colours-main-button-current-place-progress-app-icon-dock = 为主按钮、当前位置、进度和程序坞中的应用图标着色。
settings-state-how-far-view-turns-when = 指针锁定时，移动鼠标或在触摸板上移动一根手指，视角转动的幅度。
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = 指针锁定时，移动鼠标或在触控板上移动一根手指，视角转动的幅度。
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] 在系统设置 › 辅助功能 › 显示中开启减弱动态效果后，滑行到一本书会变为短暂的淡入淡出。
    [windows] 在设置中关闭动画效果后，滑行到一本书会变为短暂的淡入淡出。
   *[other] 在桌面设置中关闭动画后，滑行到一本书会变为短暂的淡入淡出。
}
settings-state-nothing-to-free = 没有可释放的空间
settings-state-never-compacted = 从未释放
settings-state-on-this-mac-2 = { $system ->
    [mac] 在这台 Mac 上
   *[other] 在这台电脑上
}
settings-state-not-on-this-mac = { $system ->
    [mac] 不在这台 Mac 上
   *[other] 不在这台电脑上
}
settings-state-off = 关
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] 其他设备可以打开这台 Mac 的书库。退出 { -brand-name } 后它仍会运行，并在登录时启动。
   *[other] 其他设备可以打开这台电脑的书库。退出 { -brand-name } 后它仍会运行，并在登录时启动。
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] { -brand-name } 打开时，其他设备可以打开这台 Mac 的书库。关闭 { -brand-name } 服务器再重新开启，即可在退出后让它继续运行。
   *[other] { -brand-name } 打开时，其他设备可以打开这台电脑的书库。关闭 { -brand-name } 服务器再重新开启，即可在退出后让它继续运行。
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] 现在只有这台 Mac 可以连接到服务器。要与其他设备共享书库，请在“网络”中选择这台 Mac 的网络。
   *[other] 现在只有这台电脑可以连接到服务器。要与其他设备共享书库，请在“网络”中选择这台电脑的网络。
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] 共享已暂停：这台 Mac 所在的网络不是你选择共享的网络。此网络上的其他设备无法连接到它。
   *[other] 共享已暂停：这台电脑所在的网络不是你选择共享的网络。此网络上的其他设备无法连接到它。
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = 在此网络上共享
settings-state-connected = 已连接
settings-state-never-connected = 从未连接
settings-state-1-week-ago = 1 周前
settings-state-just-now = 刚刚
settings-state-no-code-is-open = 当前没有有效的配对码。
settings-state-waiting-other-device = 正在等待另一台设备…
settings-state-no-libraries-yet = 还没有书库
settings-state-shelves-ratings-reviews-progress-dates = 书架、评分、书评和阅读日期
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = 在重新配对之前，它无法打开这些书库。它保存的内容会保留在这里。
settings-state-remove-device = 移除设备
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = 它将无法再打开书目。它下载的图书会保留在设备上。
settings-state-remove-reader-app = 移除阅读器应用
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = 它的同步记录和选项将被移除。它的图书、高亮和阅读数据会保留在你的书库中。下次同步时会重新添加它。
settings-state-forget-e-reader = 忘记电子阅读器
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] 它将从这台 Mac 中移除。你可以重新下载它。
   *[other] 它将从这台电脑中移除。你可以重新下载它。
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = 移除
settings-state-disconnect = 断开连接
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] 这台 Mac 将重新显示自己的书库。要重新连接，请输入该设备的地址。
   *[other] 这台电脑将重新显示自己的书库。要重新连接，请输入该设备的地址。
}
settings-state-forget = 忘记
settings-state-remove-all-offline-books = 要移除所有离线图书吗？
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = 全部移除
settings-state-remove-materials-3d-library = 要移除 3D 书库的材质吗？
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = 删除书库
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = 它没有图书。此操作无法撤销。
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = 无法删除唯一的书库。请先创建另一个书库。
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = 请等待此书库的任务结束。
settings-state-this-mac = { $system ->
    [mac] 这台 Mac
   *[other] 这台电脑
}
settings-state-wood-plaster-furniture-3d-libraries = 你的 3D 书库的木材、灰泥和家具。更大的书库只下载它新增的部分。
settings-state-not-downloaded-3d-library-asks = 尚未下载。打开 3D 书库时会询问你。

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] 仅这台 Mac
   *[other] 仅这台电脑
}
settings-devices-all-networks = 所有网络
settings-devices-port-number-from-1-65535 = 端口必须是 1 到 65535 之间的数字。
settings-devices-read-from-device-that-keeps = 从保存你的书库的设备读取。这里的书库保持不变。
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = 从保存你的书库的设备读取。{ -brand-name } 服务器无需开启。
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = 正在启动…
settings-devices-stopping = 正在停止…

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] KOReader、Thorium 或 Moon+ Reader 等阅读器应用可以浏览这台 Mac 的书库并下载图书。它们不会更改任何内容。
   *[other] KOReader、Thorium 或 Moon+ Reader 等阅读器应用可以浏览这台电脑的书库并下载图书。它们不会更改任何内容。
}
settings-reader-apps-turn-app-server-share-reader = 开启 { -brand-name } 服务器以与阅读器应用共享。

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = 下载
settings-reading-try-again = 重试

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = 移动 { $name }

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = 字体：{ $font }
settings-reading-page-turn-spoken = 翻页效果：{ $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = 翻页的动画效果，以及点击页面一侧来翻页。
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = 所有电子阅读器的默认设置。电子阅读器同步页面上的“此设备的选项”可为该电子阅读器更改此设置。
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first }{ $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = 第 { $index } 个，共 { $count } 个
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = 第 { $index } 个，共 { $count } 个。{ $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = 要使用单栏滚动，请打开图书，依次进入“文字”、“自定义”、“布局”，然后选择“滚动”。
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = 左右并排，就像一本打开的书。
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = 每种语言一个语音。
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = { -brand-name } 会在列表中第一个收录该词的词典中查询这个词。
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }。{ $compact }。
settings-state-library-lines-open-spoken = 当前打开。{ $size }。{ $compact }。
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }。
settings-state-library-lines-open-short-spoken = 当前打开。{ $size }。
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }。{ $line }。
settings-state-ereader-row-connected-spoken = { $name }，已连接。{ $line }。
settings-reading-remove-spoken = 移除 { $name }…
settings-reading-stop-spoken = 停止下载 { $name }
settings-reading-download-spoken = 下载 { $name }
settings-reading-try-again-spoken = 重试下载 { $name }
settings-speak-change-spoken = 更改{ $language }语音…
settings-speak-play-sample = 试听{ $language }语音
settings-speak-stop-sample = 停止试听{ $language }语音
# What a screen reader hears of a language of Speak, as a sentence: the language and its
# line, for example "English: Natural, 330 MB.".
settings-speak-row-spoken = { $language }：{ $line }。
# The same for a line that names its language already: "No voices for Tamil yet."
settings-speak-line-spoken = { $line }。
# What a screen reader hears of a language of Speak with its chosen voice: the language,
# the voice, its accent as the voice picker names it, and its quality. "English: George,
# British, Natural."
settings-speak-voice-spoken = { $language }：{ $voice }，{ $accent }，{ $quality }。
# The name of "Open" for a screen reader: "Open Fiction archive".
settings-libraries-open-spoken = 打开 { $name }
settings-libraries-rename-spoken = 重命名 { $name }…
settings-libraries-compact-spoken = 释放 { $name } 的空间
settings-libraries-delete-spoken = 删除 { $name }…
settings-libraries-stop-spoken = 停止释放 { $name } 的空间
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] 在访达中显示 { $name }
   *[other] 显示 { $name } 的文件夹
}
settings-libraries-disconnect-spoken = 断开与 { $name } 的连接…
settings-libraries-connect-spoken = 连接 { $name }…
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = { $name } 的 3D 空间：{ $tier }
settings-ereaders-rename-spoken = 重命名 { $name }…
settings-ereaders-forget-spoken = 忘记 { $name }…
settings-devices-listen-on-spoken = 网络：{ $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = { $name } 的访问权限：{ $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = { $name } 的访问权限
settings-devices-deny-spoken = 拒绝 { $name }
settings-devices-allow-spoken = 允许 { $name }
settings-devices-remove-spoken = 移除 { $name }…
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = 断开与 { $name } 的连接…
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = 配对码
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = 六位数字。输入第六位数字后即开始配对。
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = 空。例如：{ $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = 如果另一台设备要求，接下来需要输入配对码。
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = 已连接
settings-devices-unreachable-spoken = 无法连接到它

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] 这台 Mac：
   *[other] 这台电脑：
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = { "\u00A0" }请求连接

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
   *[other] { $shown } 个书库
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · 在“{ $volume }”上
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = 可释放 { $size }
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = 上次释放：{ $date }
settings-state-compacting = 正在释放空间 · { $percent }%
# A day in a line, in lower case.
settings-state-today = 今天
settings-state-yesterday = 昨天
settings-state-days-ago = { $days } 天前
settings-state-weeks-ago = { $weeks } 周前
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = 上次连接：{ $when }
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · 上次同步：{ $date }
settings-state-ereader-since = { $books } · 自 { $date } 起同步
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] 在这台 Mac 上占用 { $size }
   *[other] 在这台电脑上占用 { $size }
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = 上次更新：{ $date }
settings-state-kept = 已保留 { $size }。下载将从此处继续。
settings-state-offline-size = 离线使用约需 { $size }
settings-state-getting-ready = 正在准备 · { $percent }%
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = 正在重试…
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason }已保留目前下载的 { $size }。
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $done } / { $total }
# The state of the server: "Running · 2 devices connected".
settings-state-running = 正在运行 · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = 正在运行。{ $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = 在 { $name } 上
settings-state-connected-scope = 已连接 · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = 要移除“{ $name }”吗？
settings-state-forget-quoted-title = 要忘记“{ $name }”吗？
settings-state-remove-title = 要移除 { $name } 吗？
settings-state-dictionary-leaves = { $system ->
    [mac] 它占用的 { $size } 将从这台 Mac 中移除。你可以重新下载它。
   *[other] 它占用的 { $size } 将从这台电脑中移除。你可以重新下载它。
}
settings-state-voices-leave = { $system ->
    [mac] 它们占用的 { $size } 将从这台 Mac 中移除。你可以重新下载它们。
   *[other] 它们占用的 { $size } 将从这台电脑中移除。你可以重新下载它们。
}
settings-state-disconnect-service-title = 要断开与 { $name } 的连接吗？
settings-state-disconnect-service = { -brand-name } 将停止与 { $name } 同步。你的图书及其阅读数据会保留。
settings-state-disconnect-title = 要断开与“{ $name }”的连接吗？
settings-state-forget-server = { $system ->
    [mac] 这台 Mac 将忘记 { $name } 的密钥。请重新配对以使用它的书库。仅当 { $name } 获得了新密钥时（例如重新安装后）才这样做。
   *[other] 这台电脑将忘记 { $name } 的密钥。请重新配对以使用它的书库。仅当 { $name } 获得了新密钥时（例如重新安装后）才这样做。
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }。离线时所做的更改仍会在 { $name } 恢复连接后发送到它。
settings-state-materials-leave = { $system ->
    [mac] 它们占用的 { $size } 将从这台 Mac 中移除。3D 书库需要时会再次询问。
   *[other] 它们占用的 { $size } 将从这台电脑中移除。3D 书库需要时会再次询问。
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server under the line "Network" (SettingsMacsDamaged.dc.html,
# SettingsMacsKeyDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = 重置…
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = 重置
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = 要重置 { -brand-name } 服务器的设置吗？
settings-state-reset-server-settings = { -brand-name } 服务器将恢复默认设置：服务器处于关闭状态，在你开启它之前，其他设备无法连接。已配对的设备和阅读器应用会保留。{ -brand-name } 会以新名称将旧文件保留在同一文件夹中。
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = 要重置此服务器的密钥吗？
settings-state-reset-server-key = { $system ->
    [mac] { -brand-name } 会为这台 Mac 创建新密钥。之后，每台已配对的设备都会拒绝这台 Mac：请在每台设备上选择“忘记”，然后重新配对。阅读器应用会保留。{ -brand-name } 会以新名称保留旧密钥。
   *[other] { -brand-name } 会为这台电脑创建新密钥。之后，每台已配对的设备都会拒绝这台电脑：请在每台设备上选择“忘记”，然后重新配对。阅读器应用会保留。{ -brand-name } 会以新名称保留旧密钥。
}
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = 要重置文件夹访问权限吗？
settings-state-reset-folder-access = { -brand-name } 会忘记你允许的文件夹、calibre 书库和电子阅读器。{ -brand-name } 请求时，请重新选择每一项。{ -brand-name } 会以新名称将旧文件保留在同一文件夹中。
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = 要删除“{ $name }”吗？
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
   *[other] 它的 { $books }及其高亮、笔记和进度将在所有设备上被永久删除。这将释放 { $size }。此操作无法撤销。
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = 移动 { $name }

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = 在 { $name } 上设置
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] 已找到 { $name }。它需要先识别这台 Mac。
   *[other] 已找到 { $name }。它需要先识别这台电脑。
}
settings-devices-forget-device = 忘记 { $name }…
settings-devices-ask-to-pair = { $system ->
    [mac] 改为请求 { $name } 允许这台 Mac
   *[other] 改为请求 { $name } 允许这台电脑
}
settings-devices-waiting-for = 正在等待 { $name }
settings-devices-unreachable-at = 无法连接 · { $address }
settings-devices-connected-at = 已连接 · { $address }
settings-devices-asked = 你已向 { $name } 请求{ $access }。请求会在那里处理。
settings-devices-offline-note = 在图书的 … 菜单中开启“可离线使用”。离线时产生的进度、高亮和笔记会在 { $name } 恢复连接后发送到它。
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { "\u00A0" }请求{ $access }
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = 当前为{ $level } · { $when }
settings-devices-paired = { $name } 已配对。
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = { $name } 请求连接。{ $when }。
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = 配对编号 { $number }。{ $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = { $name } 请求{ $access }。{ $when }。它当前的访问权限：{ $level }。
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync a Kobo." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = 你的访问权限：{ $level }。{ $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = { $name } 已配对，拥有{ $access }。
settings-devices-answer-not-paired-spoken = { $name } 未配对。
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = { $name } 现在拥有{ $access }。
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = { $name } 保留{ $access }。
