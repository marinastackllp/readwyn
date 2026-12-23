## The messages of the core of the app: crates/ryn-core. A toast, a sheet, a report, or the
## state of a download shows each message.

### The downloads of the dictionaries, the voices, the 3D materials, and the accent icons.

# The state of a download that failed: "The download stopped: the connection was lost." The
# row of the download shows "Try again" beside it. $reason is one of the clauses
# core-download-* below, or core-icon-stopped.
core-download-stopped = 下载已停止：{ $reason }。
core-download-unreachable = { $system ->
    [mac] 这台 Mac 无法连接到服务器
   *[other] 这台电脑无法连接到服务器
}
core-download-busy = 服务器繁忙。请在一分钟后重试
core-download-server-answered = 服务器没有提供该文件。请稍后重试
core-download-not-written = 无法在这台电脑上写入该文件
core-download-not-read = 无法读取下载的文件
core-download-not-kept = 无法保留下载的文件
core-download-lost = 连接已断开
core-download-too-large = { $what ->
    [icon] 服务器发送的数据超过了图标的大小
    [materials] 服务器发送的数据超过了材质的大小
    [font] 服务器发送的数据超过了字体的大小
    [voice] 服务器发送的数据超过了语音的大小
   *[dictionary] 服务器发送的数据超过了词典的大小
}
core-download-not-expected = 下载的文件不是预期的文件。请重试，重新下载该文件。
core-download-cannot-start = 下载未能开始。请退出其他应用，然后重试。
core-icon-gone = 服务器上已没有此图标。请更新 { -brand-name }，然后重试。
core-materials-gone = 服务器上已没有这些材质。请更新 { -brand-name }，然后重试。
core-script-font-gone = 服务器上已没有此字体。请更新 { -brand-name }，然后重试。
core-voice-gone = 服务器上已没有此语音。请更新 { -brand-name }，然后重试。
core-dictionary-gone = 服务器上已没有此词典。请更新 { -brand-name }，然后重试。

### The accent icons of the Dock.

# The icon helper is the small app that gives the Dock the icon of an accent.
core-icon-helper-not-made = 未能设置此强调色的图标。请重试。
core-icon-no-program = { -brand-name } 缺少一个组件，因此无法设置此强调色的图标。请重新安装 { -brand-name }。
# The detail of core-download-stopped when the user stopped the download.
core-icon-stopped = 已手动停止
core-icon-of-the-app = { $accent }没有可下载的图标：它是应用的图标。

### The dictionaries.

core-dictionary-not-found = { $system ->
    [mac] 这台 Mac 上没有词典“{ $name }”。请选择其他词典。
   *[other] 这台电脑上没有词典“{ $name }”。请选择其他词典。
}
core-dictionary-no-download = { $system ->
    [mac] { $name } 已在这台 Mac 上，无需下载。
   *[other] { $name } 已在这台电脑上，无需下载。
}
core-dictionary-not-removed = 未能移除 { $name }。请重试。

### The 3D materials.

# A "tier" is a size of the 3D library (library3d-tier-*). $id is the id of the size, for
# example "nook".
core-materials-no-tier = 没有等级“{ $id }”。
core-materials-not-removed = 未能移除材质。请重试。
core-script-font-not-removed = 未能移除字体。请重试。

### The voices and Listen.

core-voice-not-found = 没有语音“{ $voice }”。请选择其他语音。
core-voice-language-needed = 需要语言。
core-voice-other-language = { $voice } 不支持这种语言。
core-voices-not-removed = 未能移除语音。请重试。
core-voice-did-not-load = 语音未能加载。请选择其他语音。
core-voice-no-sample = { $voice } 暂无试听。
core-voice-none-for-book = 这台电脑上没有这本书所用语言的语音。
core-audiobook-cannot-start = “创建有声书”未能开始。请退出其他应用，然后重试。
core-audiobook-not-removed = 未能移除有声书。请重试。

### The books and their files.

# The reason of a file that "Add books" skipped.
core-not-a-book-file = 不是 EPUB、MOBI、PDF、OEB 或漫画文件
core-file-does-not-read = 文件已损坏，或不是完整的图书
# The reason of a book file that "Add books" refused, after its name.
core-file-protected = 文件有复制保护，{ -brand-name } 不会打开它
core-file-changed-while-added = 文件在添加时发生了更改；请重新添加该文件
# "The reader" is the part of the app that reads the file, not the reader view of a book.
core-reader-failed = 无法读取文件：读取程序处理此文件时失败
# The book has a file of this format: "The book has a PDF file already."
core-format-already = 这本书已有 { $format } 文件。
core-no-book-file = 《{ $title }》没有图书文件
# The toast after "Count words" on a scanned PDF or a book of pictures only.
core-no-text-to-count = 这本书没有可统计的文字。它的字数和页数保持不变。
# A book that another window or another copy of the app removed while this one showed it.
core-book-gone = 这本书已不在书库中。请选择其他图书。
core-page-too-large = 页面太大，无法显示：{ $width } x { $height } 像素。请翻页继续阅读。
# The placeholder of a comic page whose bytes are no picture that the reader shows.
core-page-damaged = 页面已损坏，或不是图像。请翻页继续阅读。
# The placeholder of a comic page in SVG whose drawing takes too much work or memory.
core-page-too-complex = 页面过于复杂，无法显示。请翻页继续阅读。
# The placeholder of a comic page in SVG that names a picture or another file outside the
# page: the reader does not read files that a page names.
core-page-names-files = 页面使用了漫画之外的文件，因此不会显示。请翻页继续阅读。
core-book-needs-title = 图书需要书名。
core-cover-not-image = 封面不是 JPEG、PNG 或 GIF 图像。请选择其他图像。
core-file-has-no-cover = 图书文件没有封面。
core-bookmark-too-long = 书签的文字太长。请使用较短的文字。

### Find better covers and Fetch missing details.

core-covers-select-books = 请选择要查找封面的图书。
core-covers-wait = 请等待封面查找完成。
core-no-metadata-source = 没有元数据来源。
core-details-wait = 请等待详细信息查找完成。

### The access of the app to a folder.

core-no-access = macOS 没有授予 { -brand-name } 对 { $folder } 的访问权限。请重新选择该文件夹。
# The command-line program in the App Sandbox: the folder of a file of a command is not a folder
# that the user allowed (SettingsLibrariesCommandLineFolders.dc.html). $folder is the path of the folder.
core-command-line-no-access = { -brand-name } 无权访问 { $folder }。请在设置 › 书库 › 命令行中允许该文件夹，然后重试。

### The devices and the sync with a Kobo or a Kindle.

# The file .readwyn/device-id on the e-reader holds no ID that this version reads: a newer
# version wrote it, or it is damaged. The app does not write over it, so no sync or send writes
# to the e-reader.
core-device-id-unreadable = { -brand-name } 无法读取此电子阅读器上 .readwyn/device-id 文件中的 ID。该文件可能由更新版本的 { -brand-name } 写入，也可能已损坏。{ -brand-name } 会保留该文件，并且不会向此电子阅读器写入任何内容。请更新 { -brand-name }，或移除该文件，让此电子阅读器成为一台新设备。
# The state of a book on the device in the preview of a sync, for example "Unread → Reading".
core-sync-state-unread = 未读
core-sync-state-reading = 在读
core-sync-state-finished = 已读完
# A time of reading in the preview of a sync: "45 min", "2 h", "2 h 5 min".
core-sync-minutes = { $minutes } 分钟
core-sync-hours = { $hours } 小时
core-sync-hours-minutes = { $hours } 小时 { $minutes } 分钟
# A time read with its seconds, when two times of a change are in the same minute:
# "35 h 26 min 40 s".
core-sync-time-and-seconds = { $time } { $seconds } 秒
# Progress with its last-read date, when two values of a change have the same percent:
# "100% · read 9 Oct 2026".
core-sync-progress-read-on = { $progress } · 阅读于 { $date }
# The name of a Kobo that the app does not know: "Kobo (product 387)".
core-sync-kobo-product = Kobo（产品 { $product }）
# Why the sync leaves out a highlight: the highlight has no position in the copy of the book
# on the device. "place" is the position of the highlight, not the reading position.
core-sync-no-place = 在设备上的副本中没有位置（{ $reason }）。
core-sync-progress-stays = 进度保留在 { -brand-name } 中。{ $reason }
core-sync-no-epub = 书库中这本书没有 EPUB
core-sync-no-highlights-kindle = 高亮不会发送到 Kindle
# A note of the sync: "Middlemarch: highlights cannot go to the device: …".
core-sync-highlights-cannot-go = { $title }：高亮无法发送到设备：{ $reason }
core-sync-out-of-date = 此预览已过期。请重新打开同步。
core-sync-other-device = 现在连接的是另一台设备。请重新打开同步。
# $files names the first book files that the Kobo has not added yet, and $count counts them
# all (kobo-still-adding-files).
core-sync-kobo-adding-files = { $count ->
   *[other] Kobo 仍在添加 { $count } 本图书（{ $files }）。请弹出它，等待添加完成，然后重新连接。
}
# Why the sync leaves out a book of the library: the book is not on the device. "It" is the
# book, and the row of the preview shows its title.
core-sync-send-first = 不在设备上。请先从其图书页面发送它。
core-sync-not-in-library = 不在此书库中。
# A note of the review of a sync: the file of My Words on the device does not read.
core-sync-words-left-out = 无法读取设备上我的生词中的词，因此此次同步将其排除。同步的其余部分会继续进行。
# A note of the review of a sync: a table of the device database does not read (a view, a
# table that computes its values or lacks columns).
core-sync-highlights-left-out = 无法读取设备上的高亮，因此此次同步将其排除。同步的其余部分会继续进行。
core-sync-ratings-left-out = 无法读取设备上的评分，因此此次同步将其排除。同步的其余部分会继续进行。
core-sync-collections-left-out = 无法读取设备上的收藏夹，因此此次同步将其排除。同步的其余部分会继续进行。
# A note of the review of a sync to the device: a table of the device database reads, but
# a write into it is not safe (it runs code of the database, or it lacks columns).
core-sync-highlights-not-written = 无法安全地更改设备上的高亮，因此此次同步将排除对它们的更改。同步的其余部分会继续进行。
core-sync-ratings-not-written = 无法安全地更改设备上的评分，因此此次同步将排除对它们的更改。同步的其余部分会继续进行。
core-sync-reading-not-written = 无法安全地更改设备上的阅读进度，因此此次同步将排除对它的更改。同步的其余部分会继续进行。
core-sync-collections-not-written = 无法安全地更改设备上的收藏夹，因此此次同步将排除对它们的更改。同步的其余部分会继续进行。
core-sync-words-not-written = 无法安全地更改设备上我的生词中的词，因此此次同步将排除对它们的更改。同步的其余部分会继续进行。
# A note of the review of a sync: a highlight of the device is over the length that a sync takes.
core-sync-highlight-too-long = 设备上的某条高亮或笔记太长，无法同步，因此此次同步将其排除。同步的其余部分会继续进行。
core-device-not-ejected = 无法弹出设备。请稍等片刻，然后重试。
core-device-in-use = 无法弹出设备：另一个程序正在使用它。请关闭该程序，然后重试。
# An eject of the system did not end in time, and the app stopped it.
core-device-eject-timed-out = 设备未能及时弹出。请重试。
core-device-unknown = 此设备不属于任何书库。
# The name of a device that has no name.
core-device-name = 设备
core-device-book-not-there = 这本书不在设备上。请重新同步以查看设备上的图书。
core-device-not-connected = 设备未连接。请连接设备，然后重试。
core-device-still-writing = { -brand-name } 仍在向设备写入数据。请在同步结束后重试。
# The restore of a backup of an e-reader (`readwyn-cli device restore`).
core-backup-not-found = 没有使用此名称的备份。请选择其他备份。
core-backup-other-kind = 此备份属于另一种电子阅读器。请选择这台电子阅读器的备份。
core-backup-other-device = 此备份属于另一台电子阅读器。请选择这台电子阅读器的备份。
core-kindle-converter-failed = 转换器处理这本书时失败
core-kindle-no-comics = Kindle 不支持漫画
core-book-no-epub = 这本书没有 EPUB 文件
core-kindle-link-out = 设备上这本书的文件夹是指向设备外部的链接
# The reasons of a send to an Android Tolino that skips a book.
core-tolino-no-comics = Tolino 无法阅读漫画
core-tolino-no-file = Tolino 可阅读 EPUB、PDF 和 TXT，而这本书没有 EPUB 或 PDF 文件
# Notes of the review of a sync from an Android Tolino.
core-sync-tolino-no-place = { $count ->
   *[other] { $count } 条高亮的标记文本在书中并非恰好出现一次，因此这些高亮导入时没有书中的位置。
}
core-sync-tolino-unknown-entries = { $count ->
   *[other] notes.txt 中有 { $count } 个条目的格式是 { -brand-name } 无法识别的，因此此次同步将其排除。
}

### What an Android Tolino lacks: the reasons of "Not available on this Tolino"
### (SyncAndroidTolino.dc.html).

core-tolino-lacks-model = Tolino 的存储空间不会标明其型号。
core-tolino-lacks-firmware = 这台 Tolino 不会将其固件版本写入存储空间。
core-tolino-lacks-progress = Tolino 将进度保存在设备内部的数据库中，电脑无法访问。
core-tolino-lacks-status = Tolino 将阅读状态保存在设备内部，电脑无法访问。
core-tolino-lacks-rating = Tolino 不保存电脑可以访问的评分。
core-tolino-lacks-time = Tolino 不保存电脑可以访问的阅读时长。
core-tolino-lacks-colours = Tolino 的 notes.txt 文件不含颜色。高亮以黄色导入，在 { -brand-name } 中设置的颜色会保留。
core-tolino-lacks-deletions = notes.txt 文件的内容只增不减：你在 Tolino 上删除的高亮仍会留在该文件中，因此也会留在 { -brand-name } 中。
core-tolino-lacks-highlights-to-device = Tolino 将高亮保存在设备内部。电脑只能读取它们在 notes.txt 中的副本。
core-tolino-lacks-words = Tolino 没有电脑可以访问的已保存的词列表。
core-tolino-lacks-collections = Tolino 将收藏夹保存在设备内部。当你发送某个书架中的图书时，它会进入该书架的文件夹，Tolino 会根据该文件夹创建一个收藏夹。
core-tolino-lacks-collections-old = Tolino 将收藏夹保存在设备内部，而此固件不会根据文件夹创建收藏夹。你发送的图书会进入 Books 文件夹。
core-tolino-lacks-collections-unknown = Tolino 将收藏夹保存在设备内部。这台 Tolino 不提供其固件版本，因此你发送的图书会进入 Books 文件夹，任何固件都能在那里找到它。

### My Words on a device.

core-word-not-in-library = 该词所在的图书《{ $title }》不在此书库中。
core-word-book-not-on-device = 该词所在的图书不在设备上。
core-word-other-library = 该词所在的图书在另一个书库中。
core-word-title-not-on-device = 该词所在的图书《{ $title }》不在设备上。
core-word-no-book = 该词在 { -brand-name } 中没有对应的图书。

### Clean up: the findings of the checks. The panel of a check shows them (the boards
### Health*.dc.html of design/quire/).

# The missing details of a book: "No cover, ISBN".
core-health-missing = 缺少：{ $fields }
core-health-small-cover = 封面高度为 { $height } 像素
core-health-isbn = { $why ->
    [digit] ISBN { $isbn } 的校验位错误
   *[length] ISBN { $isbn } 的长度错误
}
core-health-series-in-title = 书名中含有“{ $part }”
core-health-title-case = { $case ->
    [upper] 书名全为大写字母
   *[lower] 书名全为小写字母
}
core-health-author-case = { $case ->
    [upper] 作者名全为大写字母：{ $author }
   *[lower] 作者名全为小写字母：{ $author }
}
# The first problem of a broken EPUB and the count of the others.
core-health-more-problems = { $more ->
   *[other] { $first } 另有 { $more } 个问题。
}
core-health-drm = 此 EPUB 含有一个不是字体的加密文件
# The toast after "Fetch missing details…" of the selection bar if no selected book misses a
# field that "Fields that count" of Missing details names: nothing starts.
core-selection-nothing-missing = 所选图书已具备“整理”计入的所有详细信息。
core-health-series-gap-one = { $series }：没有第 { $number } 本
core-health-series-gap = { $series }：没有第 { $first }–{ $last } 本
# Another book has the same number in the series: "Book 3 of The Expanse, as “Caliban’s War”"
# means that “Caliban’s War” is book 3 too.
core-health-series-same = { $series } 第 { $number } 本，与《{ $title }》序号相同
core-health-series-order = 第 { $number } 本出版于 { $year }年，早于第 { $before } 本（{ $before_year }年）
core-health-spelling = “{ $name }”，也写作“{ $main }”
core-health-epub-not-open = 无法打开 EPUB：文件已损坏。
# A file of the library folder that is a link, a pipe, or a device under the name of a
# book file, for example from a folder that another device synced.
core-blob-not-a-file = 图书文件是链接、管道或设备，而不是文件。{ -brand-name } 不会读取它。请从图书文件重新添加这本书。
# The reason of a pair of duplicates.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Open Library 版本 { $id }
core-health-same-text = 图书的文字相同
# The reason of a pair of duplicate comics: the same series, the same issue number, and the
# same volume (the fields Series, Number, and Volume of ComicInfo).
core-health-same-volume = 系列、序号和卷次相同
core-health-same-work = Open Library 作品 { $id }
core-health-same-title = 书名和作者相同
core-health-same-file = 文件相同
# The series of a book in the preview of a fix: "The Expanse, book 3".
core-health-series-book = { $series }，第 { $number } 本
core-health-changed-since-preview = 《{ $title }》在预览后已更改。请重新打开检查。
core-health-title-needed = 图书需要书名

### The libraries and the jobs.

# The name of the first library of the app.
core-first-library = 我的书库
core-library-exists = 名为“{ $name }”的书库已存在。
# A library whose library.json has a higher format than this version knows: a newer
# version of the app made it. The library does not open.
core-library-newer = 此书库由更新版本的 { -brand-name } 创建。请更新 { -brand-name } 以打开它。
# A file of the app that does not parse: a newer version wrote it, or it is damaged. The app
# does not write over the file. $what says what the file holds (`app_file` of
# crates/ryn-host/src/config.rs): the message names no path of the app folder.
core-file-unreadable = { $what ->
    [server] { -brand-name } 服务器的设置
    [access] readwyn-cli 可以使用的文件夹列表
    [tasks] { -brand-name } 会继续执行的任务列表
    [connection] 与另一台设备的连接文件
   *[other] { -brand-name } 的一个设置文件
}无法读取。该文件可能由更新版本的 { -brand-name } 写入，也可能已损坏。{ -brand-name } 会原样保留该文件。
# The error of "Reset" of a file that the app can read again (another process changed it, or
# it is not there): the reset changes nothing. $what is the key of core-file-unreadable.
core-reset-file-reads = { $what ->
    [server] { -brand-name } 服务器的设置
    [access] readwyn-cli 可以使用的文件夹列表
    [tasks] { -brand-name } 会继续执行的任务列表
    [connection] 与另一台设备的连接文件
   *[other] 此文件
}现在可以读取，因此 { -brand-name } 不会重置它。
# The error of "Delete library" for the only library of the server. Settings › Libraries
# dims "Delete…" for it, so the user sees the error only after a change on another device.
core-library-last = 无法删除唯一的书库。请先创建另一个书库。
# The error of "Delete library" when a folder of the deleted library could not be
# deleted: $folder is its path. The reason of the system goes to the log.
core-library-folder-stays = 书库已删除，但其文件夹仍保留：{ $folder }。请自行删除该文件夹。
core-jobs-busy = 书库正在导入、释放空间，或查找封面或详细信息。请等待此操作结束。
# The reason of a step of the background that stopped on a fault of the app (library-job-failed).
core-job-stopped-unexpectedly = { -brand-name } 遇到了意外问题。请重新开始。
# A warning of an import: "book 12: the original stays without a converted EPUB 3: …".
# $book is the id number of the book in the library, not its place in the import.
core-job-no-converted-epub = 图书 { $book }：原文件保留，但没有转换后的 EPUB 3：{ $reason }
# The last warning of a job with more warnings than the report shows.
core-job-more-warnings = { $count ->
   *[other] 另有 { $count } 条警告未显示
}
core-calibre-choose-folder = 请选择 calibre 书库文件夹。
core-calibre-not-a-library = { $folder } 不是 calibre 书库：它没有 metadata.db 文件。请选择你的 calibre 书库所在的文件夹。
# The name of a new library of an import from calibre: the name field of the import sheet
# starts with it, and the import gives it if the folder has no name.
core-calibre-library-name = calibre 书库
core-import-stopped = 导入未完成就停止了。请重新开始导入。
# A call that a process refused before it ran, because it gives the libraries to another
# process.
core-call-not-run = 在调用运行之前，书库已转到另一个进程。请稍后重试。
# A call that reaches the libraries while the switch "Readwyn server" moves them between
# the app and the background server.
core-libraries-moving = 书库正在移入或移出 { -brand-name } 服务器。请稍后重试。
# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-image-not-image = { $what ->
    [spine] 书脊不是 JPEG、PNG 或 GIF 图像。请选择其他图像。
   *[cover] 封面不是 JPEG、PNG 或 GIF 图像。请选择其他图像。
}
core-image-too-large = { $what ->
    [spine] 书脊图像大于 { $size } MB。请选择较小的图像。
   *[cover] 封面图像大于 { $size } MB。请选择较小的图像。
}
core-no-device = 没有已连接的设备。
core-no-source-cover = 没有来源提供这本书的封面。
core-source-no-cover = { $source } 没有这本书的封面。
# A fetch of the metadata sources that failed (Fetch details, Fetch a cover, Fetch missing
# details, Find better covers): one sentence for each source, by its name.
# The source answered that it gets too many requests (HTTP 429).
core-source-busy = { $source } 繁忙。请过几分钟后重试。
# The request did not reach the source.
core-source-unreachable = { -brand-name } 无法连接到 { $source }。请检查互联网连接。
# The source answered with an error of its own.
core-source-failed = { $source } 暂时无法响应。请稍后重试。
# The source answered with a text that is not what it gives.
core-source-unreadable = { $source } 返回的响应 { -brand-name } 无法读取。请稍后重试。
# The source gave a cover that is not an image, or a placeholder.
core-source-cover-unreadable = { $source } 的封面不是 { -brand-name } 可以使用的图像。请选择其他来源的封面。
# No source had the book, and this source answered that it does not know it.
core-source-not-found = { $source } 没有收录这本书。请检查书名和作者，或尝试其他来源。
core-connect-account-first = 请先连接你的 { $service } 账户。
# The request did not reach the service.
core-service-unreachable = { -brand-name } 无法连接到 { $service }。请检查互联网连接。
# The service answered that it gets too many requests (HTTP 429).
core-service-busy = { $service } 繁忙。请过几分钟后重试。
# The service answered with an error of its own.
core-service-failed = { $service } 暂时无法响应。请稍后重试。
# The service answered with a text that is not what it gives.
core-service-unreadable = { $service } 返回的响应 { -brand-name } 无法读取。请稍后重试。
core-service-another-book = 此书库中的另一本书已与 { $service } 上的这本书同步。
# A reading service refused the access (an answer 401 or 403). The message takes no text of
# the answer: `$service` is the name that the app gives the service, for example "Goodreads".
core-service-access-refused = { $service } 拒绝了访问。请重新连接你的 { $service } 账户。
# The service needs a developer key, and the app has none: Connect asks for one
# (`SettingsLibrariesServiceKey.dc.html`).
core-service-needs-key = 请先在设置 › 阅读服务中为 { $service } 添加开发者密钥。
# The sheet "Goodreads developer key": the key or the secret is empty.
core-service-key-blank = 请输入密钥和私钥。
# The sheet "Goodreads developer key": a key or a secret longer than the app takes.
core-service-key-too-long = 此密钥或私钥对 { $service } 来说太长。请检查两者，然后重新保存。
# The sheet "Goodreads developer key": the service refused the key (an answer 401 or 403)
# (`SettingsServiceKeyRefused.dc.html`).
core-service-key-refused = { $service } 不接受此密钥和私钥。请检查两者，然后重新保存。
# The sheet "Import from Goodreads": the chosen file has no column that a library export of
# Goodreads has (`ImportGoodreadsNotExport.dc.html`). $column is the name of the column.
core-goodreads-export-no-column = 此文件不是 Goodreads 书库导出文件：它没有“{ $column }”列。请选择“Export Library”生成的文件。
# The sheet "Import from Goodreads": the chosen file is not a CSV file (a quote that does not
# close, text after a quote).
core-goodreads-export-not-csv = 此文件不是 Goodreads 书库导出文件：它不是 CSV 文件。请选择“Export Library”生成的文件。
# The sheet "Import from Goodreads": the file is larger than the app reads, or has more books.
# $size is the limit in MB.
core-goodreads-export-too-large = 此文件太大，无法导入：{ -brand-name } 最多读取 { $size } MB 和 100,000 本书。未导入任何内容。请拆分该文件，然后分别导入每个部分。
# "Send progress to Goodreads": the book was not on currently-reading on the service at the
# last sync, or has no id there.
core-service-progress-not-reading = 上次同步时，这本书不在 { $service } 的“currently-reading”书架上。请先与 { $service } 同步它的状态。
# A key or a sign-in of a reading service: the secret store of the system did not read or
# save it (a locked Keychain of macOS, no Secret Service on Linux).
core-secret-store-failed = { $system ->
    [mac] { -brand-name } 无法使用这台 Mac 的钥匙串。请解锁钥匙串，然后重试。
   *[other] { -brand-name } 无法使用这台电脑的凭据存储。请将其解锁，然后重试。
}
# The name of this device in the switcher of the libraries.
core-this-mac = { $system ->
    [mac] 这台 Mac
   *[other] 这台电脑
}

### A file that the app opens from the desktop, the reader, and the narration.

core-open-unreadable = { -brand-name } 无法打开“{ $name }”。该文件已损坏，或不是图书。请打开这本书的另一个副本。
core-open-gone = “{ $name }”已不存在。请找到该文件，然后重新打开。
core-open-no-access = { -brand-name } 没有“{ $name }”的访问权限。请重新选择该文件，以授予 { -brand-name } 访问权限。
core-open-cannot-read = { -brand-name } 无法读取“{ $name }”。请重新复制该文件，然后打开副本。
core-open-folder = “{ $name }”是文件夹，不是图书文件。请选择图书文件。
core-open-not-a-book = “{ $name }”不是图书文件。请选择图书文件。
core-open-too-large = “{ $name }”太大，无法打开：上限为 { $size } GB。
core-reader-no-epub = 《{ $title }》没有 EPUB 文件
core-narration-no-part = 书中没有朗读的这一部分。请从其他位置开始收听。
# The narration of the book (EPUB media overlays) does not read.
core-narration-audio = 这本书的音频已损坏，因此无法播放。

### Merge and split of books.

core-omnibus-comic = 《{ $title }》是漫画。漫画无法合并或拆分。
core-omnibus-no-epub = 《{ $title }》没有 EPUB。
core-omnibus-two-books = 合并需要两本或更多图书。
core-omnibus-check-entry = 请勾选一个条目，从这里开始一本新书。

### The fonts of the reader.

core-font-unreadable = { -brand-name } 无法读取此文件。请重新选择字体文件。
core-font-damaged = 此字体文件已损坏。请选择其他字体文件。
core-font-exists = { -brand-name } 已有名为“{ $family }”的字体。
core-font-too-many = { -brand-name } 无法保留更多字体。请先移除一个字体。
core-font-not-kept = { -brand-name } 未能保留该字体。请重试。
core-font-not-removed = { -brand-name } 未能移除该字体。请重试。

### Smart shelves.

core-smart-shelf-exists = 已有同名书架。
core-smart-needs-name = 智能书架需要名称。
core-smart-name-too-long = 书架名称太长。请使用较短的名称。
core-smart-rules-too-long = 这些规则太长。请移除一些规则。
core-smart-needs-rule = 智能书架至少需要一条规则，且每条规则都必须完整。
core-smart-gone = 此智能书架已不存在。请新建一个智能书架。
core-smart-too-many = 此书库的智能书架太多。请先移除一个智能书架。
core-smart-name-taken = 已有同名智能书架。

### Spines, My Words, the notebook, and the sync with reading services.

# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-spine-none = 图书文件没有书脊图像。
core-spine-not-image = 书脊不是 JPEG、PNG、GIF、TIFF、WebP 或 BMP 图像。请选择其他图像。
core-word-none = 没有要保存的词。
core-notebook-search-too-long = 搜索内容太长：最多只能有 { $max } 个字符。
# An error of the sync of a book with a reading service: "book 12: …". $book is the id
# number of the book in the library.
# A book that a sync with a reading service left out, in the summary of the sync. $reason is
# the message of the error of the service, for example core-service-failed.
core-service-book-error = { $title }：{ $reason }

### The accents of the voices of Listen.

core-accent-american = 美式
core-accent-brazilian = 巴西
core-accent-british = 英式
core-accent-british-scottish = 英式 · 苏格兰
core-accent-chinese = 中国
core-accent-czech = 捷克
core-accent-dutch = 荷兰
core-accent-finnish = 芬兰
core-accent-flemish = 弗拉芒
core-accent-french = 法国
core-accent-german = 德国
core-accent-italian = 意大利
core-accent-polish = 波兰
core-accent-russian = 俄罗斯
core-accent-spanish = 西班牙

# Settings › Libraries › Command line. "Install…" did not
# make the link /usr/local/bin/readwyn-cli: macOS refused it, or the program ran into an error.
core-command-line-install-failed = { -brand-name } 无法安装 readwyn-cli。请重试，或复制命令并在“终端”中运行。
# "Install…" of a copy of the app that is not an app bundle, for example a build for developers.
core-command-line-not-in-app = readwyn-cli 是 { -brand-name }.app 的一部分。请从该应用中安装它。
# "Install…" in the Mac App Store build: the App Sandbox does not let the app ask for the password.
core-command-line-sandboxed = { -brand-name } 无法自行安装 readwyn-cli。请复制命令并在“终端”中运行。
