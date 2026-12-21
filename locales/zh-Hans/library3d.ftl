## The 3D library: crates/ryn-ui/src/library3d/, crates/ryn-view/src/library3d/, the crate
## ryn-library3d, the genres of crates/ryn-api/src/library3d.rs, and the boards
## Library3d*.dc.html and LinuxLibrary3d.dc.html of design/quire/.

### The families and the genres of the shelves (crates/ryn-api/src/library3d.rs).

library3d-family-fiction = 小说
library3d-family-speculative = 幻想文学
library3d-family-young-readers = 少儿读物
library3d-family-poetry-drama-comics = 诗歌、戏剧和漫画
library3d-family-nonfiction = 非虚构
library3d-family-other = 其他
library3d-genre-literary-fiction = 纯文学
library3d-genre-historical-fiction = 历史小说
library3d-genre-mystery-thriller = 悬疑和惊悚
library3d-genre-romance = 爱情小说
library3d-genre-myth-legend = 神话和传说
library3d-genre-science-fiction = 科幻
library3d-genre-fantasy = 奇幻
library3d-genre-horror = 恐怖
library3d-genre-young-adult = 青少年读物
library3d-genre-childrens = 儿童读物
library3d-genre-poetry = 诗歌
library3d-genre-drama = 戏剧
library3d-genre-comics = 漫画和图像小说
library3d-genre-manga = 日本漫画
library3d-genre-biography-memoir = 传记和回忆录
library3d-genre-history = 历史
library3d-genre-science-technology = 科学和技术
library3d-genre-mind-health = 心理和健康
library3d-genre-philosophy-religion = 哲学和宗教
library3d-genre-society-politics = 社会和政治
library3d-genre-business-money = 商业和理财
library3d-genre-arts-culture = 艺术和文化
library3d-genre-travel-places = 旅行和地理
library3d-genre-home-food-hobbies = 家居、美食和爱好
library3d-genre-reference-learning = 参考和学习
library3d-genre-other = 其他
# The family and the genre, as the Details tab shows them: "Speculative › Science fiction".
library3d-genre-path = { $family } › { $genre }

### The signs and the directories of the rooms (crates/ryn-library3d/src/signs.rs and
### layout/hall.rs, the boards Library3dDirectory.dc.html and Library3dWalk.dc.html).

# The short names of the genres on a sign that is too small for the full names.
library3d-short-mystery-thriller = 悬疑
library3d-short-myth-legend = 神话
library3d-short-comics = 漫画
library3d-short-biography-memoir = 传记
library3d-short-science-technology = 科学
library3d-short-philosophy-religion = 哲学
library3d-short-society-politics = 社会
library3d-short-business-money = 商业
library3d-short-arts-culture = 艺术
library3d-short-travel-places = 旅行
library3d-short-home-food-hobbies = 家居和爱好
library3d-short-reference-learning = 参考
# The sign of a reading room.
library3d-sign-reading-room = 阅览室
# The title of the directory at the entrance of the grand hall.
library3d-directory = 导览
# The names of the floors.
library3d-floor = { $floor ->
    [0] 一层
    [1] 二层
    [2] 三层
    [3] 四层
    [4] 五层
    [5] 六层
    [6] 七层
    [7] 八层
    [8] 九层
    [9] 十层
    [10] 十一层
   *[other] 首层以上第 { $floor } 层
}
# The subtitle of the directory: "60,214 books · two floors". $shown is the count with a
# thousands separator.
library3d-directory-books = { $count ->
   *[other] { $shown } 本书
}
library3d-directory-books-floors = { $books } · { $floors ->
    [2] 共两层
    [3] 共三层
    [4] 共四层
    [5] 共五层
    [6] 共六层
    [7] 共七层
    [8] 共八层
    [9] 共九层
    [10] 共十层
   *[other] 共 { $floors } 层
}
# The rooms of a floor: "Room 3", "Rooms 1–4".
library3d-room = { $number } 号房间
library3d-rooms = { $span } 号房间
# The subtitle of the directory of a floor with its reading rooms.
library3d-floor-reading-room = { $span } 号阅览室
library3d-floor-reading-rooms = { $span } 号阅览室
library3d-floor-rooms-reading-room = { $rooms } · { $span } 号阅览室
library3d-floor-rooms-reading-rooms = { $rooms } · { $span } 号阅览室
# The line of the reading rooms in the directory at the entrance.
library3d-directory-reading-room = 阅览室
library3d-directory-reading-rooms = 阅览室

### The sizes of the 3D library (crates/ryn-library3d/src/tier.rs, the board
### Library3dTier.dc.html).

library3d-tier-nook = 读书角
library3d-tier-home = 家庭书房
library3d-tier-gallery = 长廊书库
library3d-tier-hall = 大厅
# The message after the library changes its size. $from and $to are the ids of the sizes:
# nook, home, gallery, or hall.
library3d-tier-grew = { $from ->
    [nook] 读书角
    [home] 家庭书房
    [gallery] 长廊书库
   *[hall] 大厅
}已容纳不下你的书库。欢迎来到{ $to ->
    [nook] 你的读书角
    [home] 你的家庭书房
    [gallery] 长廊书库
   *[hall] 大厅
}。
library3d-tier-shrank = 你的书库现在可以放进更小的空间。欢迎来到{ $to ->
    [nook] 你的读书角
    [home] 你的家庭书房
    [gallery] 长廊书库
   *[hall] 大厅
}。

### The window of the 3D library: crates/ryn-view/src/library3d/ and
### crates/ryn-ui/src/library3d/.

# The entry button of the library: its name for a screen reader, and its tooltips.
library3d-enter = 进入 3D 书库
# "shortcut" is the keys of this system: "⇧⌘L" on macOS, "Ctrl+Shift+L" on Linux.
library3d-enter-tip = 进入 3D 书库：在你的书架间漫步 · { $shortcut }
library3d-empty-tip = 添加图书来填满你的书库
# The description of the entry button for a screen reader.
library3d-enter-description = 打开 3D 书库：在书架间漫步，浏览你的图书。
# The count of the books of the library. "shown" is the count with a group separator.
library3d-books = { $count ->
   *[other] { $shown } 本书
}
# The text over the first frame.
library3d-opening = 正在打开你的书库…
# The state "failed": the 3D library could not open (Library3dFailed.dc.html). The
# button is library3d-back.
library3d-failed-title = 无法打开 3D 书库
# The renderer could not draw the scene.
library3d-failed-renderer = 这台电脑的图形硬件无法绘制它。你的图书都在书库中。
# The books of the visit did not load.
library3d-failed-load = 无法加载此书库的图书。你的图书都在书库中。
# The names of the view and of "‹ Library" for a screen reader.
library3d-screen = 3D 书库
library3d-back = 返回书库
# The label of "‹ Library".
library3d-back-label = 书库
# What a screen reader says when the 3D library opens. "tier" is a name of
# library3d-tier-*, and "books" is a text of library3d-books.
library3d-entered = 3D 书库，{ $tier }，{ $books }。方向键可在图书之间和隔板之间移动。按 L 键可听到你所在的位置。按 Esc 键返回书库。
# The same when a card shows over the 3D library as it opens.
library3d-entered-card = 3D 书库，{ $tier }，{ $books }。书库上方显示一张卡片：按 Return 或 Esc 键将其关闭。然后方向键可在图书之间和隔板之间移动，按 Esc 键返回书库。
# What a screen reader says when a card of the 3D library closes.
library3d-card-closed = 卡片已关闭。按 Esc 键返回书库。
# The names of the keys on the key caps and for a screen reader. The key that takes out a
# book is "Return" on a Mac and has the name of ui-key-enter on Windows and Linux.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

### The top bar and the cards.

# The button of the top bar that opens the search.
library3d-search = 搜索
library3d-show-controls = 显示操作方式
library3d-got-it = 知道了
library3d-controls-title = 在你的书库中漫步
# After the keys W A S D.
library3d-controls-walk = 行走
library3d-controls-look = 移动鼠标环顾四周
library3d-controls-take = 点击图书将其取出
# After the key of the search.
library3d-controls-search = 搜索
library3d-controls-note = 方向键可在图书之间和隔板之间移动，Page Up 和 Page Down 可在房间之间移动，按 L 键可听到你所在的位置。Shift 加快行走，空格键跳跃，C 下蹲，V 踮脚，Esc 释放指针。
# The words before and after the key that shows the card again: "Press ? to see this again".
library3d-controls-again-before = 按
library3d-controls-again-after = 可再次查看此说明
# The row "Moving" of Settings › 3D library.
library3d-settings-moving = W A S D 行走，Shift 加快行走，空格键跳跃。方向键可在图书之间和隔板之间移动，Page Up 和 Page Down 可在房间之间移动。C 下蹲以看到低处的隔板，V 踮脚以看到高处的隔板，开始行走后恢复。

### The search and the panel of a book.

library3d-search-placeholder = 查找书名、作者或系列
# The foot of the search. The key that goes to the chosen book is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library3d-search-hint = { $system ->
    [mac] 书名、作者和系列 · ↑ ↓ 移动 · Return 前往图书 · Esc 关闭
   *[other] 书名、作者和系列 · ↑ ↓ 移动 · Enter 前往图书 · Esc 关闭
}
library3d-put-back-hint = Esc 或移动键
# The button of the panel of a book that opens the book page of that book.
library3d-details = 详细信息
library3d-put-back = 放回
# The name of the panel for a screen reader: "Middlemarch, by George Eliot".
library3d-panel-name = { $title }，{ $authors } 著
# The rows of the panel.
library3d-row-series = 系列
library3d-row-year = 年份
library3d-row-pages = 页数
library3d-row-status = 状态

### The caption of the shelf navigation (the board Library3dKeyboard.dc.html).

# What the keys of the caption do.
library3d-walk-book = 图书
library3d-walk-shelf = 隔板
library3d-walk-take-out = 取出
library3d-walk-where = 我在哪里
library3d-walk-library = 书库
# The parts of a place: "Room 3 · Fiction · bay C · shelf 3 · book 12 of 40".
library3d-place-run = 第 { $number } 排
library3d-place-room = { $number } 号房间
library3d-place-upper-bay = 上方 { $letter } 列
library3d-place-bay = { $letter } 列
library3d-place-shelf = 第 { $number } 层隔板
library3d-place-book = 第 { $number } 本（共 { $of } 本）
# After the title in the caption: ", by Ulrich Kestrel".
library3d-by = ，{ $authors } 著
# What a screen reader says for a book: the place with commas, then the title and the
# authors.
library3d-spoken-place = { $place }：{ $title }
library3d-spoken-place-by = { $place }：{ $title }，{ $authors } 著
# The note of an edge that a move met.
library3d-edge-top = 最上层隔板。
library3d-edge-bottom = 最下层隔板。
library3d-edge-shelf-end = 已到隔板尽头。
library3d-edge-run-end = 已到这一排的尽头。
library3d-edge-room-end = 已到房间尽头。
library3d-edge-first-run = 第一排。
library3d-edge-first-room = 第一个房间。
library3d-edge-last-run = 最后一排。
library3d-edge-last-room = 最后一个房间。
library3d-edge-one-room = 此书库只有一个房间。
# What a screen reader says at the end of a glide to a place: "Room 3: Science fiction,
# Fantasy". "place" is a text of library3d-place-run or library3d-place-room.
library3d-arrival = { $place }：{ $genres }
library3d-arrival-reading-room = { $place }：阅览室

### The size and the materials (Settings › 3D library and the boards
### Library3dDownload*.dc.html).

# The size that Automatic chooses: "Automatic · Home library".
library3d-tier-automatic = 自动 · { $tier }
# A chosen size that is larger: "1,204 books · Automatic gives the home library". "tier"
# is the id of the size that Automatic chooses: nook, home, gallery, or hall.
library3d-tier-line = { $books } · 自动选择的是{ $tier ->
    [nook] 读书角
    [home] 家庭书房
    [gallery] 长廊书库
   *[hall] 大厅
}
library3d-materials-ask = 要下载书库的木材、灰泥和家具材质吗？下载之前，书库只显示纯色表面。
# The progress: "Downloading the materials · 12 of 40 MB · about 2 min left".
library3d-materials-downloading = 正在下载材质 · { $bytes }
library3d-materials-downloading-left = 正在下载材质 · { $bytes } · { $left }
library3d-materials-not-now = 暂不
library3d-materials-download = 下载
library3d-materials-retry = 重试
library3d-materials-stop = 停止
