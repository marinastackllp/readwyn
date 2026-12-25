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
library3d-genre-path = { $family } › { $genre }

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
library3d-sign-reading-room = 阅览室
library3d-directory = 导览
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
library3d-room = { $number } 号房间
library3d-rooms = { $span } 号房间
library3d-floor-reading-room = { $span } 号阅览室
library3d-floor-reading-rooms = { $span } 号阅览室
library3d-floor-rooms-reading-room = { $rooms } · { $span } 号阅览室
library3d-floor-rooms-reading-rooms = { $rooms } · { $span } 号阅览室
library3d-directory-reading-room = 阅览室
library3d-directory-reading-rooms = 阅览室

library3d-tier-nook = 读书角
library3d-tier-home = 家庭书房
library3d-tier-gallery = 长廊书库
library3d-tier-hall = 大厅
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

library3d-enter = 进入 3D 书库
library3d-enter-tip = 进入 3D 书库：在你的书架间漫步 · { $shortcut }
library3d-empty-tip = 添加图书来填满你的书库
library3d-enter-description = 打开 3D 书库：在书架间漫步，浏览你的图书。
library3d-books = { $count ->
   *[other] { $shown } 本书
}
library3d-opening = 正在打开你的书库…
library3d-failed-title = 无法打开 3D 书库
library3d-failed-renderer = 这台电脑的图形硬件无法绘制它。你的图书都在书库中。
library3d-failed-load = 无法加载此书库的图书。你的图书都在书库中。
library3d-screen = 3D 书库
library3d-back = 返回书库
library3d-back-label = 书库
library3d-entered = 3D 书库，{ $tier }，{ $books }。方向键可在图书之间和隔板之间移动。按 L 键可听到你所在的位置。按 Esc 键返回书库。
library3d-entered-card = 3D 书库，{ $tier }，{ $books }。书库上方显示一张卡片：按 Return 或 Esc 键将其关闭。然后方向键可在图书之间和隔板之间移动，按 Esc 键返回书库。
library3d-entered-question = 3D 书库，{ $tier }，{ $books }。书库上方显示一个问题。{ $question }按 Tab 键转到回答选项。按 Esc 键表示{ $answer }。
library3d-card-closed = 卡片已关闭。按 Esc 键返回书库。
library3d-card-closed-next = 卡片已关闭。显示另一张卡片：按 Esc 键将其关闭。
library3d-card-closed-book = 卡片已关闭。按 Esc 键放回图书。
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

library3d-search = 搜索
library3d-show-controls = 显示操作方式
library3d-got-it = 知道了
library3d-controls-title = 在你的书库中漫步
library3d-controls-walk = 行走
library3d-controls-look = 移动鼠标环顾四周
library3d-controls-take = 点击图书将其取出
library3d-controls-search = 搜索
library3d-controls-note = 方向键可在图书之间和隔板之间移动，Page Up 和 Page Down 可在房间之间移动，按 L 键可听到你所在的位置。Shift 加快行走，空格键跳跃，C 下蹲，V 踮脚，Esc 释放指针。
library3d-controls-again-before = 按
library3d-controls-again-after = 可再次查看此说明
library3d-settings-moving = W A S D 行走，Shift 加快行走，空格键跳跃。方向键可在图书之间和隔板之间移动，Page Up 和 Page Down 可在房间之间移动。C 下蹲以看到低处的隔板，V 踮脚以看到高处的隔板，开始行走后恢复。

library3d-search-placeholder = 查找书名、作者或系列
library3d-search-hint = { $system ->
    [mac] 书名、作者和系列 · ↑ ↓ 移动 · Return 前往图书 · Esc 关闭
   *[other] 书名、作者和系列 · ↑ ↓ 移动 · Enter 前往图书 · Esc 关闭
}
library3d-put-back-hint = Esc 或移动键
library3d-details = 详细信息
library3d-put-back = 放回
library3d-panel-name = { $title }，{ $authors } 著
library3d-row-series = 系列
library3d-row-year = 年份
library3d-row-pages = 页数
library3d-row-status = 状态

library3d-walk-book = 图书
library3d-walk-shelf = 隔板
library3d-walk-take-out = 取出
library3d-walk-where = 我在哪里
library3d-walk-library = 书库
library3d-place-run = 第 { $number } 排
library3d-place-room = { $number } 号房间
library3d-place-upper-bay = 上方 { $letter } 列
library3d-place-bay = { $letter } 列
library3d-place-shelf = 第 { $number } 层隔板
library3d-place-book = 第 { $number } 本（共 { $of } 本）
library3d-by = ，{ $authors } 著
library3d-spoken-place = { $place }：{ $title }
library3d-spoken-place-by = { $place }：{ $title }，{ $authors } 著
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
library3d-arrival = { $place }：{ $genres }
library3d-arrival-reading-room = { $place }：阅览室

library3d-tier-automatic = 自动 · { $tier }
library3d-tier-line = { $books } · 自动选择的是{ $tier ->
    [nook] 读书角
    [home] 家庭书房
    [gallery] 长廊书库
   *[hall] 大厅
}
library3d-materials-ask = 要下载书库的木材、灰泥和家具材质吗？下载之前，书库只显示纯色表面。
library3d-materials-downloading = 正在下载材质 · { $bytes }
library3d-materials-downloading-left = 正在下载材质 · { $bytes } · { $left }
library3d-materials-not-now = 暂不
library3d-materials-download = 下载
library3d-materials-retry = 重试
library3d-materials-stop = 停止
