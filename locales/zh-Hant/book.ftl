## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = 想讀
book-status-next-up = 接著讀
book-status-reading = 閱讀中
book-status-read = 已讀
book-status-did-not-finish = 放棄閱讀
# The first button of the book page.
book-action-read = 閱讀
book-action-continue = 繼續閱讀
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = 再讀一次
book-action-read-privately = 私密閱讀
book-action-open = 打開
# The kinds of book in the filter of the library.
book-kind-ebooks = 電子書
book-kind-comics = 漫畫

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = 無障礙
# The line at the top of the tab.
book-accessibility-lead = 此書籍檔案的出版社對其無障礙特性的說明。
# The tab while the metadata loads.
book-accessibility-loading = 正在載入⋯
# A group or a statement without metadata.
book-accessibility-no-information = 沒有可用的資訊

## The titles of the groups.

book-accessibility-ways-of-reading = 閱讀方式
book-accessibility-conformance = 符合性
book-accessibility-navigation = 瀏覽
book-accessibility-rich-content = 豐富內容
book-accessibility-hazards = 危害
book-accessibility-summary = 無障礙摘要
book-accessibility-legal = 法律考量
book-accessibility-additional = 其他無障礙資訊
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = 詳細的符合性資訊

## Ways of reading.

book-accessibility-visual-modifiable = 可修改外觀
book-accessibility-visual-unmodifiable = 無法修改外觀
book-accessibility-visual-unknown = 沒有外觀是否可修改的資訊
book-accessibility-nonvisual-readable = 可透過朗讀或動態點字閱讀
book-accessibility-nonvisual-not-fully = 無法完全透過朗讀或動態點字閱讀
book-accessibility-nonvisual-none = 無法透過朗讀或動態點字閱讀
book-accessibility-nonvisual-unknown = 沒有非視覺閱讀的資訊
book-accessibility-alt-text = 含有替代文字
book-accessibility-audio-synchronized = 預錄音訊與文字同步
book-accessibility-audio-only = 僅有預錄音訊
book-accessibility-audio-clips = 含有預錄音訊片段

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = 此出版品符合最低無障礙標準
book-accessibility-conformance-aa = 此出版品符合公認的無障礙標準
book-accessibility-conformance-aaa = 此出版品超越公認的無障礙標準
book-accessibility-conformance-unknown = 無法確定此出版品是否符合公認的無障礙標準
book-accessibility-certifier = 此出版品由 { $certifier } 認證
book-accessibility-credential = 認證者的資格為 { $credential }
book-accessibility-claim = 此出版品聲明符合 EPUB Accessibility { $epub } WCAG { $wcag } { $level } 等級
book-accessibility-certified-on = 此出版品的認證日期為 { $date }
# A link that opens the report of the certifier in the browser.
book-accessibility-report = 如需更多資訊，請參閱認證者的報告

## Navigation.

book-accessibility-toc = 目錄
book-accessibility-index = 索引
book-accessibility-headings = 標題
book-accessibility-page-navigation = 前往頁面

## Rich content.

book-accessibility-math-mathml = 以 MathML 呈現數學
book-accessibility-math-latex = 以 LaTeX 呈現數學
book-accessibility-math-described = 提供數學的文字描述
book-accessibility-chemistry-mathml = 以 MathML 呈現化學式
book-accessibility-chemistry-latex = 以 LaTeX 呈現化學式
book-accessibility-extended-descriptions = 資訊豐富的影像附有延伸描述
book-accessibility-closed-captions = 影片附有隱藏式字幕
book-accessibility-open-captions = 影片附有開放式字幕
book-accessibility-transcript = 提供逐字稿

## Hazards.

book-accessibility-hazards-none = 無危害
book-accessibility-hazards-unknown = 不確定是否有危害
book-accessibility-flashing = 閃爍內容
book-accessibility-motion = 動態模擬
book-accessibility-sound = 聲音
book-accessibility-flashing-unknown = 不確定是否有閃爍危害
book-accessibility-motion-unknown = 不確定是否有動態模擬危害
book-accessibility-sound-unknown = 不確定是否有聲音危害
book-accessibility-flashing-none = 無閃爍危害
book-accessibility-motion-none = 無動態模擬危害
book-accessibility-sound-none = 無聲音危害

## Legal considerations.

book-accessibility-exemption = 在部分司法管轄區聲明享有無障礙豁免

## Additional accessibility information.

book-accessibility-page-breaks = 含有分頁符號
book-accessibility-aria = 含有 ARIA 角色
book-accessibility-audio-descriptions = 口述影像
book-accessibility-braille = 點字
book-accessibility-full-ruby = 完整的旁註標記
book-accessibility-high-contrast-audio = 前景與背景音訊高對比
book-accessibility-high-contrast-display = 前景文字與背景高對比
book-accessibility-large-print = 大字版
book-accessibility-some-ruby = 部分旁註標記
book-accessibility-sign-language = 手語
book-accessibility-tactile-graphics = 含有觸覺圖形
book-accessibility-tactile-objects = 觸覺 3D 物件
book-accessibility-tts-hinting = 提供文字轉語音提示

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest }和{ $last }
# The status while the app loads.
book-loading = 正在載入⋯
# The back button.
book-back-library = 書庫
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = 返回書庫
book-back-stats-spoken = 返回統計資料
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = 書籍頁面：{ $book }
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }，狀態：{ $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = 閱讀 { $title }
book-action-continue-spoken = 繼續閱讀 { $title }
book-action-read-privately-spoken = 私密閱讀 { $title }
book-action-open-spoken = 打開 { $title }
book-action-read-again-spoken = 再讀一次 { $title }
# What an author of the page does, for a screen reader.
book-author-description = 在書庫中顯示這位作者的書籍
book-more-actions = 更多動作
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = { $title } 的更多動作
book-edit-details = 編輯詳細資訊
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = 編輯書名、作者、系列、封面和其他詳細資訊，以及朗讀這本書的語音。
book-cancel = 取消
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = 書庫

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = 未知作者
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = 已讀
book-stat-of = 共 { $pages } 頁
book-stat-time-read = 閱讀時間
book-stat-left = 剩餘
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $value }，{ $label }
book-about-hours = 大約 { $hours } 小時
book-about-minutes = 大約 { $minutes } 分鐘
# The place of a comic: "p. 12".
book-comic-page = 第 { $page } 頁
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = { $page }（共 { $pages } 頁）
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = 印刷書籍的頁數（估計值）
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = 以 EPUB 3 閱讀
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format } ({ $size })
book-status-button = 狀態：{ $status }
book-set-status = 設定狀態
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = 設定狀態，無狀態
# What a screen reader hears once the book has no status any more.
book-said-no-status = 無狀態
book-status-heading = 狀態
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = 今天讀完，{ $date } · 進度設為 100%
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = 將這本書標示為已讀，今天讀完，{ $date }
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = 開始新一輪閱讀 · 進度設為 0%
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = 用於你打算日後閱讀的書。
book-status-next-up-spoken = 用於你接下來要讀的書。
book-status-reading-spoken = 用於你正在閱讀的書。
book-status-read-spoken = 用於你已讀完的書。
book-status-did-not-finish-spoken = 用於你已停止閱讀、也不打算讀完的書。
book-no-status = 無狀態
book-no-status-line = 這本書不再出現在任何狀態標籤頁中。進度會保留。
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = { $date } 讀完
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = 開始新一輪閱讀。你在 { $date } 讀完的記錄會保留。
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = 已開始《{ $title }》的新一輪閱讀。你在 { $date } 讀完的記錄會保留在閱讀記錄中。
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = 未能儲存《{ $title }》的評分。{ $reason }
book-status-not-saved = 未能儲存《{ $title }》的狀態。{ $reason }
book-shelf-on-not-saved = 未能將《{ $title }》加入 { $shelf }。{ $reason }
book-shelf-off-not-saved = 未能將《{ $title }》從 { $shelf } 移除。{ $reason }
book-progress-not-saved = 未能儲存《{ $title }》的進度。{ $reason }
# The words under the stars.
book-your-rating-small = 你的評分
book-your-rating = 你的評分
# The name of the stars for a screen reader.
book-your-rating-spoken = 你的評分
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = 你的評分：{ $rating }
book-well-rating-description = 打開書評標籤頁，可在那裡用方向鍵設定評分
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = 打開詳細資訊標籤頁，可在那裡設定進度
book-clear-rating = 清除評分
book-not-rated = 未評分
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = { $stars }½ 顆星（滿分 5 顆星）
book-rating-quarter = { $stars }¼ 顆星（滿分 5 顆星）
book-rating-three-quarters = { $stars }¾ 顆星（滿分 5 顆星）
book-rating-whole = { $stars } 顆星（滿分 5 顆星）
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = 這也是你在 { $date } 讀完的那次閱讀的評分。
# The same line for a finished read without a date.
book-rating-of-last-read = 這也是你上次閱讀的評分。
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = 你下次讀完的那次閱讀也會得到這個評分。

### The "More actions" menu.

book-read-privately = 私密閱讀
book-available-offline = 可離線使用
book-offline-kept = { $system ->
    [mac] 已保留在這台 Mac 上
   *[other] 已保留在這台電腦上
}
book-offline-kept-size = { $system ->
    [mac] 已保留在這台 Mac 上 · { $size }
   *[other] 已保留在這台電腦上 · { $size }
}
book-offline-keeps = { $system ->
    [mac] 在這台 Mac 上保留副本
   *[other] 在這台電腦上保留副本
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] 正在將書籍保留在這台 Mac 上
   *[other] 正在將書籍保留在這台電腦上
}
book-edit-details-menu = 編輯詳細資訊⋯
book-fetch-metadata = 取得詳細資訊
book-fetch-again = 重新取得
book-fetch-metadata-line = 來自 Open Library 和 Google Books
# The status while the app fetches.
book-fetching-metadata = 正在取得詳細資訊
book-metadata-up-to-date = 詳細資訊已是最新狀態（{ $sources }）。
book-metadata-updated = 已更新 { $fields }。
# The name of a changed field in book-metadata-updated.
book-field-title = 書名
book-field-authors = 作者
book-field-series = 系列
book-field-publisher = 出版社
book-field-published = 出版日期
book-field-language = 語言
book-field-voice = 語音
book-field-section = 分區
book-field-pages = 頁數
book-field-page-count = 頁數
book-field-genres = 類型
book-field-tags = 標籤
book-field-description = 簡介
book-field-cover = 封面
# An identifier of the book: "isbn identifier".
book-field-identifier = { $scheme } 識別碼
book-count-words = 計算字數
# The status while the app counts.
book-counting-words = 正在計算字數
book-words-counted-toast = { $words } 字，大約 { $pages } 頁。
book-split = 分割為多本書⋯
book-split-line = 每個部分成為一本新書
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = 與其他書籍合併⋯
book-send = 傳送到裝置
book-send-again = 再次傳送到裝置
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }。這本書會以 Kobo 的格式 KEPUB 傳送。同步頁面上的「此裝置的選項」可變更此設定。
book-send-as-epub = { $device }。這本書會以 EPUB 傳送。同步頁面上的「此裝置的選項」可變更此設定。
book-send-as-either = { $device }。這本書會依同步頁面上「此裝置的選項」的設定，以 KEPUB 或 EPUB 傳送。
# The status while the app copies.
book-copying-to-device = 正在複製到裝置
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = 未複製：{ $reason }。裝置沒有任何變更。
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = 未複製：{ $reason }裝置沒有任何變更。
book-send-already = 這本書已在裝置上。
book-send-copied = 已複製到裝置。請退出裝置，讓裝置加入這本書。
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = 將進度傳送到 { $service }
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent }% · 上次傳送 { $last }%（{ $date }）
book-send-progress-never = { $percent }% · 從未傳送
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = 先與 { $service } 同步狀態
# The status while the app sends the progress.
book-sending-progress = 正在傳送進度
book-progress-sent = 已將 { $percent }% 傳送到 { $service }。
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] 在 Finder 中顯示
    [windows] 在檔案總管中顯示
   *[other] 在資料夾中顯示
}
book-open-in = 在 { $app } 中打開
book-open-in-default = 在預設應用程式中打開
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = { $format } 檔案的預設應用程式
book-default-app = 書籍檔案的預設應用程式
book-remove-menu = 從書庫移除⋯
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = 聆聽
book-menu-set-progress = 設定進度⋯
book-menu-highlights = 螢光標記
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = 分享書評⋯
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = 你的評分：{ $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = 已讀 { $percent } · 在詳細資訊標籤頁中
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] 尚無 · 在螢光標記標籤頁中
   *[other] { $count } 個螢光標記 · 在螢光標記標籤頁中
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · 仍保留在書庫中
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = 右方向鍵可打開選項。左方向鍵或 Escape 可返回。
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = { $title } 的狀態
book-menu-shelves-spoken = { $title } 的書架
book-menu-rating-spoken = 你對 { $title } 的評分
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = 你的評分
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
   *[other] { $count } 顆星
}
book-menu-clear-rating = 清除評分

### The alert of "Remove from library…".

book-remove-title = 要從 { $library } 移除《{ $title }》嗎？
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = 書籍檔案
book-remove-highlights = { $count ->
    [1] 書中的 1 個螢光標記
   *[other] 全部 { $count } 個螢光標記
}
book-remove-review = 你的書評
book-remove-go-too = { $items }也會一併移除。
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = 你的 { $kind } 上的副本會保留。
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = 移除後出現的提示訊息會在幾秒內提供「還原」。之後你就無法將它找回。釋放書庫的空間時，它的資料會從磁碟上移除。
book-remove-button = 移除書籍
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
book-remove-device-title = 要從 { $device } 移除《{ $title }》嗎？
book-remove-device-text = { $device } 會遺失這本書中 { -brand-name } 尚未取得的螢光標記、筆記和閱讀進度。若要保留它們，請先同步「裝置 → { -brand-name }」。這本書會保留在你的書庫中。
book-remove-device-sync-first = 先同步，再移除
book-remove-device-now = 不同步，直接移除
book-send-again-title = 要再次將《{ $title }》傳送到 { $device } 嗎？
book-send-again-text = 新的副本會取代 { $device } 上的這本書。裝置可能會遺失這本書中 { -brand-name } 尚未取得的螢光標記、筆記和閱讀進度。若要保留它們，請先同步「裝置 → { -brand-name }」。
book-send-again-sync-first = 先同步，再傳送
book-send-again-now = 不同步，直接傳送
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = 正在從裝置同步
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = 「裝置 → { -brand-name }」同步未完成，因此 { $device } 沒有任何變更。{ $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-unread = 裝置上的部分螢光標記或筆記無法讀取，或因太長而無法同步。若要在不保留它們的情況下繼續，請選擇不同步，然後再試一次。

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = 要將進度傳送到 { $service } 嗎？
book-send-progress-text = { -brand-name } 會傳送《{ $title }》的進度 { $percent }%。上次傳送的進度是 { $last }%（{ $date }）。{ $service } 會將它發布到你的動態中。
book-send-progress-text-first = { -brand-name } 會傳送《{ $title }》的進度 { $percent }%。{ $service } 會將它發布到你的動態中。
book-send-progress-button = 傳送 { $percent }%

### The Overview tab.

book-shelves = 書架
book-shelves-menu = 書架
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = 這本書的書架
book-add-to-shelf = 加入書架
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = 在書庫中顯示此書架的書籍
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = 更多
book-description-less = 收合
book-shelf-add = 加入
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = 書架之後是新書架、用於輸入新書架名稱的欄位，然後是加入按鈕。在最後一個書架上，下方向鍵可前往該欄位。
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = 已加入 { $shelf }
book-said-shelf-off = 已從 { $shelf } 移除
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = 進度：{ $percent }%
book-reading-history = 閱讀記錄
book-read-since = 自 { $date } 起
book-read-in-progress = 正在閱讀
book-read-finished = 已讀完
book-read-abandoned = 放棄閱讀
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = 新一輪閱讀
book-words = { $count ->
   *[other] { $shown } 字
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = 書籍的各個部分
book-tab-overview = 概覽
book-tab-highlights = 螢光標記
book-tab-review = 書評
book-tab-details = 詳細資訊

### The Highlights tab.

book-highlights-loading = 正在載入⋯
book-no-highlights = 還沒有螢光標記。請在閱讀器中標記文字，或同步裝置。
book-copy-all = 全部拷貝
book-open-in-notebook = 在筆記本中打開
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }。Return 可前往它的動作。
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = 在此副本中找不到
# The label of such a highlight: "From Kobo".
book-unplaced-from = 來自 { $source }
book-editing-note = 正在編輯筆記
# The label above a highlight while the text around it shows.
book-in-context = 前後文
book-copy = 拷貝
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = 已拷貝。
book-hide-context = 隱藏前後文
book-show-context = 顯示前後文
book-show-in-book = 在書中顯示
book-edit-note = 編輯筆記
book-add-note = 加入筆記
book-note-placeholder = 寫下筆記。
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save } 儲存 · { $new_line } 換行 · 空白的筆記會被移除
book-save-note = 儲存筆記
# The status while the app saves the note.
book-saving-note = 正在儲存筆記
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = 已儲存筆記。
book-note-removed = 已移除筆記。
book-delete-highlight = 刪除螢光標記
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = 刪除螢光標記及其筆記
# The status while the app deletes the highlight.
book-deleting-highlight = 正在刪除螢光標記
book-highlight-deleted = 已刪除螢光標記。
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = 已刪除螢光標記及其筆記。
book-undo = 還原
# The status while the app restores the highlight.
book-restoring-highlight = 正在還原螢光標記

### The Review tab.

book-your-review = 你的書評
book-spoilers = 含有爆雷內容
book-review-saving = 正在儲存⋯
book-review-saved = 輸入時自動儲存

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = 分享書評⋯
# The head of the sheet.
book-share-title = 分享你的書評
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = 影像形狀
book-share-portrait = 直式
book-share-wide = 橫式
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = 你對《{ $title }》的書評影像
book-share-copy = 拷貝影像
book-share-save = 儲存為影像⋯
book-share-close = 關閉
# The toasts after "Copy image" and "Save as image…".
book-share-copied = 已拷貝影像。
book-share-saved = 已儲存影像。
book-share-not-copied = 影像未拷貝。請再試一次。
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = 影像未儲存。{ $reason }
# The kicker of the card, above the title.
book-share-kicker = 書評
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = 含有爆雷內容
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = { $date } 讀完
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – 書評.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = 書評.png
book-sync-now = 立即同步
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = 將在下次 { -brand-name } ⇄ { $name } 同步時傳送到 { $name }。
book-review-sync-shows = 同步會先顯示兩者，再進行任何變更。
book-review-updated = { $name } 上的書評上次更新於 { $date }。同步會先顯示兩者，再進行任何變更。

### The Details tab.

book-your-reading = 你的閱讀
book-row-progress = 進度
# The name of the progress field for a screen reader.
book-progress-spoken = 進度（百分比）
# The button that sets the progress.
book-set-progress = 設定
book-progress-note = 不必打開書籍即可移動你的閱讀位置。閱讀器會從該頁的開頭打開。
book-progress-note-comic = 不必打開漫畫即可移動你的閱讀位置。閱讀器會在該頁打開。
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = 你的 { $device } 會在下次 { -brand-name } → 裝置同步時取得此進度。
book-files = 檔案
book-file-for-reading = 用於閱讀
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = 原始檔案
book-file = 檔案
book-file-converted = 已轉換
book-file-converted-from = 從 { $format } 轉換
book-file-on-device = 裝置上
book-file-sent = · 已於 { $date } 傳送
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = 在 { $devices } 上
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] 在 Finder 中顯示
    [windows] 在檔案總管中顯示
   *[other] 在資料夾中顯示
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = { -brand-name } 會為每個檔案保留自己的副本。你的檔案會留在原處。
book-remove-from-device = 從裝置移除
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
book-remove-copy-from-device-spoken = 從 { $device } 移除 { $title }（{ $format }）
# The status while the app removes the book from the device.
book-removing-from-device = 正在從裝置移除書籍
book-removed-from-device = 已從 { $device } 移除書籍。
book-about-edition = 關於此版本
book-row-publisher = 出版社
book-row-published = 出版日期
book-row-series = 系列
book-row-language = 語言
book-row-pages = 頁數
# The row of the reading direction of a comic.
book-row-reading = 閱讀方向
book-row-words = 字數
book-row-genres = 類型
book-row-tags = 標籤
book-row-section = 3D 書庫中
book-row-details-from = 詳細資訊來源
book-row-in-library = 書庫中
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = 未設定
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = 來自標籤：{ $genre }
book-count-again = 重新計算
book-section-change = 變更⋯
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = 變更 3D 書庫中的分區⋯
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label }：{ $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label }：{ $value }，{ $note }
book-left-to-right = 由左至右
book-right-to-left = 由右至左
book-from-comicinfo = 來自 ComicInfo.xml
# The notes of the values.
book-voice = 語音：{ $voice }
book-voice-chosen = 語音：{ $voice }，由你選擇
# "source" is a text of edit-voice-from-*.
book-voice-from = 語音：{ $voice }，{ $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = 來自封存檔
book-pages-from-word-count = 依字數推算
book-words-counted = 已於 { $date } 計算
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = 自動
book-identifiers = 識別碼和來源
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = 在 { $site } 中打開
book-identifier-copy = 拷貝
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = 拷貝 { $label }
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = 已於 { $date } 取得
book-metadata-sources = 中繼資料來源
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = 尚未取得
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = 自 { $date } 起
book-origin-added = 加入
book-origin-calibre = 從 calibre 匯入，書籍編號 { $book }
