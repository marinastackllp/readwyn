library3d-family-fiction = 小說
library3d-family-speculative = 推想小說
library3d-family-young-readers = 青少年和兒童
library3d-family-poetry-drama-comics = 詩、戲劇和漫畫
library3d-family-nonfiction = 非小說
library3d-family-other = 其他
library3d-genre-literary-fiction = 純文學
library3d-genre-historical-fiction = 歷史小說
library3d-genre-mystery-thriller = 推理和驚悚
library3d-genre-romance = 愛情小說
library3d-genre-myth-legend = 神話和傳說
library3d-genre-science-fiction = 科幻
library3d-genre-fantasy = 奇幻
library3d-genre-horror = 恐怖
library3d-genre-young-adult = 青少年文學
library3d-genre-childrens = 童書
library3d-genre-poetry = 詩
library3d-genre-drama = 戲劇
library3d-genre-comics = 漫畫和圖像小說
library3d-genre-manga = 日本漫畫
library3d-genre-biography-memoir = 傳記和回憶錄
library3d-genre-history = 歷史
library3d-genre-science-technology = 科學和科技
library3d-genre-mind-health = 心理和健康
library3d-genre-philosophy-religion = 哲學和宗教
library3d-genre-society-politics = 社會和政治
library3d-genre-business-money = 商業和理財
library3d-genre-arts-culture = 藝術和文化
library3d-genre-travel-places = 旅遊和地理
library3d-genre-home-food-hobbies = 居家、美食和嗜好
library3d-genre-reference-learning = 工具書和學習
library3d-genre-other = 其他
library3d-genre-path = { $family } › { $genre }

library3d-short-mystery-thriller = 推理
library3d-short-myth-legend = 神話
library3d-short-comics = 漫畫
library3d-short-biography-memoir = 傳記
library3d-short-science-technology = 科學
library3d-short-philosophy-religion = 哲學
library3d-short-society-politics = 社會
library3d-short-business-money = 商業
library3d-short-arts-culture = 藝術
library3d-short-travel-places = 旅遊
library3d-short-home-food-hobbies = 居家和嗜好
library3d-short-reference-learning = 工具書
library3d-sign-reading-room = 閱覽室
library3d-directory = 樓層指南
library3d-floor = { $floor ->
    [0] 1樓
    [1] 2樓
    [2] 3樓
    [3] 4樓
    [4] 5樓
    [5] 6樓
    [6] 7樓
    [7] 8樓
    [8] 9樓
    [9] 10樓
    [10] 11樓
   *[other] 1樓以上第 { $floor } 層
}
library3d-directory-books = { $count ->
   *[other] { $shown } 本書
}
library3d-directory-books-floors = { $books } · { $floors ->
    [2] 兩層樓
    [3] 三層樓
    [4] 四層樓
    [5] 五層樓
    [6] 六層樓
    [7] 七層樓
    [8] 八層樓
    [9] 九層樓
    [10] 十層樓
   *[other] { $floors } 層樓
}
library3d-room = { $number } 號房間
library3d-rooms = { $span } 號房間
library3d-floor-reading-room = { $span } 號閱覽室
library3d-floor-reading-rooms = { $span } 號閱覽室
library3d-floor-rooms-reading-room = { $rooms } · { $span } 號閱覽室
library3d-floor-rooms-reading-rooms = { $rooms } · { $span } 號閱覽室
library3d-directory-reading-room = 閱覽室
library3d-directory-reading-rooms = 閱覽室

library3d-tier-nook = 閱讀角
library3d-tier-home = 家庭書庫
library3d-tier-gallery = 長廊書庫
library3d-tier-hall = 大廳
library3d-tier-grew = { $from ->
    [nook] 閱讀角
    [home] 家庭書庫
    [gallery] 長廊書庫
   *[hall] 大廳
}已容納不下你的書庫。歡迎來到{ $to ->
    [nook] 你的閱讀角
    [home] 你的家庭書庫
    [gallery] 長廊書庫
   *[hall] 大廳
}。
library3d-tier-shrank = 你的書庫現在可以放進較小的空間。歡迎來到{ $to ->
    [nook] 你的閱讀角
    [home] 你的家庭書庫
    [gallery] 長廊書庫
   *[hall] 大廳
}。

library3d-enter = 進入 3D 書庫
library3d-enter-tip = 進入 3D 書庫：在你的書架間漫步 · { $shortcut }
library3d-empty-tip = 加入書籍來填滿你的書庫
library3d-enter-description = 打開 3D 書庫：在層板之間走動，瀏覽你的書籍。
library3d-books = { $count ->
   *[other] { $shown } 本書
}
library3d-opening = 正在打開你的書庫⋯
library3d-failed-title = 無法打開 3D 書庫
library3d-failed-renderer = 這台電腦的圖形硬體無法繪製它。你的書籍都在書庫中。
library3d-failed-load = 無法載入這個書庫的書籍。你的書籍都在書庫中。
library3d-screen = 3D 書庫
library3d-back = 返回書庫
library3d-back-label = 書庫
library3d-entered = 3D 書庫，{ $tier }，{ $books }。方向鍵可在書與書之間、層板與層板之間移動。按 L 鍵會說出你所在的位置。按 Escape 鍵會返回書庫。
library3d-entered-card = 3D 書庫，{ $tier }，{ $books }。書庫上方顯示一張卡片：按 Return 或 Escape 鍵會關閉它。然後方向鍵可在書與書之間、層板與層板之間移動，按 Escape 鍵會返回書庫。
library3d-entered-question = 3D 書庫，{ $tier }，{ $books }。書庫上方顯示一個問題。{ $question }按 Tab 鍵會移到回答選項。按 Escape 鍵表示{ $answer }。
library3d-card-closed = 卡片已關閉。按 Escape 鍵會返回書庫。
library3d-card-closed-next = 卡片已關閉。顯示另一張卡片：按 Escape 鍵會關閉它。
library3d-card-closed-book = 卡片已關閉。按 Escape 鍵會放回書籍。
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

library3d-search = 搜尋
library3d-show-controls = 顯示操作方式
library3d-got-it = 知道了
library3d-controls-title = 在你的書庫中漫步
library3d-controls-walk = 行走
library3d-controls-look = 移動滑鼠以環顧四周
library3d-controls-take = 按一下書籍即可取出
library3d-controls-search = 搜尋
library3d-controls-note = 方向鍵可在書與書之間、層板與層板之間移動，Page Up 和 Page Down 可在房間之間移動，L 會說出你所在的位置。Shift 可加快行走，空白鍵可跳躍，C 可蹲下，V 可踮起腳尖，Esc 可釋放指標。
library3d-controls-again-before = 按
library3d-controls-again-after = 可再次查看此說明
library3d-settings-moving = W A S D 可行走，Shift 可加快行走，空白鍵可跳躍。方向鍵可在書與書之間、層板與層板之間移動，Page Up 和 Page Down 可在房間之間移動。C 可蹲下看低處的層板，V 可踮起腳尖看高處的層板，直到你開始行走。

library3d-search-placeholder = 尋找書名、作者或系列
library3d-search-hint = { $system ->
    [mac] 書名、作者和系列 · ↑ ↓ 移動 · Return 前往書籍 · Esc 關閉
   *[other] 書名、作者和系列 · ↑ ↓ 移動 · Enter 前往書籍 · Esc 關閉
}
library3d-put-back-hint = Esc 或移動鍵
library3d-details = 詳細資訊
library3d-put-back = 放回
library3d-panel-name = { $title }，{ $authors } 著
library3d-row-series = 系列
library3d-row-year = 年份
library3d-row-pages = 頁數
library3d-row-status = 狀態

library3d-walk-book = 書籍
library3d-walk-shelf = 層板
library3d-walk-take-out = 取出
library3d-walk-where = 我在哪裡
library3d-walk-library = 書庫
library3d-place-run = 第 { $number } 排
library3d-place-room = { $number } 號房間
library3d-place-upper-bay = 上方 { $letter } 欄
library3d-place-bay = { $letter } 欄
library3d-place-shelf = 第 { $number } 層板
library3d-place-book = 第 { $number } 本（共 { $of } 本）
library3d-by = ，{ $authors } 著
library3d-spoken-place = { $place }：{ $title }
library3d-spoken-place-by = { $place }：{ $title }，{ $authors } 著
library3d-edge-top = 最上層的層板。
library3d-edge-bottom = 最下層的層板。
library3d-edge-shelf-end = 已到層板盡頭。
library3d-edge-run-end = 已到這一排的盡頭。
library3d-edge-room-end = 已到房間盡頭。
library3d-edge-first-run = 第一排。
library3d-edge-first-room = 第一個房間。
library3d-edge-last-run = 最後一排。
library3d-edge-last-room = 最後一個房間。
library3d-edge-one-room = 這個書庫只有一個房間。
library3d-arrival = { $place }：{ $genres }
library3d-arrival-reading-room = { $place }：閱覽室

library3d-tier-automatic = 自動 · { $tier }
library3d-tier-line = { $books } · 自動會選擇{ $tier ->
    [nook] 閱讀角
    [home] 家庭書庫
    [gallery] 長廊書庫
   *[hall] 大廳
}
library3d-materials-ask = 要下載書庫的木材、灰泥和家具嗎？在下載之前，書庫只會顯示純色的表面。
library3d-materials-downloading = 正在下載素材 · { $bytes }
library3d-materials-downloading-left = 正在下載素材 · { $bytes } · { $left }
library3d-materials-not-now = 現在不要
library3d-materials-download = 下載
library3d-materials-retry = 重試
library3d-materials-stop = 停止
