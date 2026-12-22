## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = 狀態
sync-field-progress = 進度
sync-field-rating = 評分
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = 閱讀時間
# What a row of the preview does.
sync-action-add = 加入
sync-action-update = 更新
sync-action-delete = 刪除
sync-action-keep = 保留
sync-action-set = 設定
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = 加入
sync-change-update = 更新
sync-change-delete = 刪除
sync-change-keep = 保留
# The thing that a change changes: "Add · Note".
sync-item-note = 筆記
sync-item-highlight = 螢光標記
sync-item-colour = 顏色
sync-item-date = 日期
sync-item-word = 字詞
sync-item-shelf = 書架

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = 型號
sync-feature-firmware = 韌體版本
sync-feature-progress = 進度
sync-feature-status = 閱讀狀態
sync-feature-rating = 評分
sync-feature-time-read = 閱讀時間
sync-feature-progress-to-device = 傳送進度到裝置
sync-feature-reading-to-device = 傳送閱讀狀態、評分和閱讀時間到裝置
sync-feature-highlight-colours = 螢光標記顏色
sync-feature-highlight-deletions = 刪除螢光標記
sync-feature-highlights-to-device = 傳送螢光標記和筆記到裝置
sync-feature-my-words = 我的字詞
sync-feature-my-words-to-device = 傳送我的字詞到裝置
sync-feature-collections = 將書架作為收藏集
sync-feature-collections-to-device = 傳送書架到裝置
# The title of a sync in the history.
sync-record-from-device = 裝置 → { -brand-name }
sync-record-to-device = { -brand-name } → 裝置
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = 檔案
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = 進度
sync-carries-highlights = 螢光標記
sync-carries-notes = 筆記
sync-carries-status = 狀態
sync-carries-rating = 評分
# How long the reader read the book.
sync-carries-time-read = 閱讀時間
sync-carries-shelves = 書架
sync-carries-my-words = 我的字詞

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = 裝置 → { -brand-name }
sync-rules-app-device = { -brand-name } → 裝置
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = 重新檢閱
sync-rules-review = 檢閱
sync-rules-counted-again-after-last-sync = 上次同步後已重新計算。
sync-rules-connected = 已連線
sync-rules-app-can-see-model-books = 授予存取權後，{ -brand-name } 就能看到型號和你的書籍。
sync-rules-not-yet-added-by-device = 尚未由裝置加入
sync-rules-not-opened = 尚未打開
sync-rules-on-the-sd-card = 在 SD 卡上
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = 書架、評分、書評和閱讀日期
sync-rules-convert-epub-kepub-when-sending = 傳送時將 EPUB 轉換為 KEPUB
sync-rules-kobos-own-format-better-page = Kobo 自有的格式：頁碼和閱讀統計資料更準確。文字內容不變。
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = 以個人文件形式傳送書籍
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = Kindle 會將它們列在「文件」中，而不是「書籍」中。
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = 保留已讀完的書籍
sync-rules-device-app-leaves-out-status = 對於在 { -brand-name } 中已讀 100% 的書籍，裝置 → { -brand-name } 不會變更其狀態、進度或閱讀時間。
sync-rules-merge-highlights-notes-words = 合併螢光標記、筆記和字詞
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = 關閉時會取代它們，讓目標端的每本書與來源端完全相同。
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = 請在瀏覽器中允許存取，然後完成連結。
sync-rules-not-connected = 未連結
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = 需要開發者金鑰 · 設定 › 閱讀服務
sync-rules-connected-needs-access = 已連線 · 需要存取權
sync-rules-connected-up-to-date = 已連線 · 已是最新狀態
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html).
sync-rules-connected-busy = 已連線 · 忙碌中
sync-rules-connected-in-use = 已連線 · 使用中
sync-rules-connected-no-permission = 已連線 · 沒有權限
sync-rules-connect-kobo-kindle-usb-cable = 使用 USB 線連接 Kobo 或 Kindle
sync-rules-in-app = 在 { -brand-name } 中
sync-rules-on-the-device = 在裝置上
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = 無
sync-rules-no-note = 沒有筆記
sync-rules-a-shelf-in-app = { -brand-name } 中的書架
sync-rules-not-device-replacing-deletes-here = 不在裝置上。取代會將它從這裡刪除。
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = 未勾選

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = 已連結。
sync-state-allow-access-browser-then-click = 請在瀏覽器中允許存取，然後按一下完成連結按鈕。
sync-state-disconnected = 已取消連結。
sync-state-apply = 套用

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = 同步
sync-screen-eject-device = 退出裝置
sync-screen-no-device-connected = 未連接裝置
sync-screen-connect-kobo-kindle-sync-reads = 請使用 USB 線連接你的 Kobo 或 Kindle。若是 Kobo，請在它的螢幕上點一下「連接」（Connect）。在你檢閱之前，同步只會讀取裝置。
sync-screen-options = 選項
sync-screen-your-devices = 你的電子書閱讀器
sync-screen-finder-window-opens-at-device = Finder 視窗會打開裝置的位置。請按一下允許。
sync-screen-choose-what-to-sync = 選擇要同步的內容
sync-screen-run-either-direction-first-only = 可以先執行任一方向，或只執行一個方向。寫入任何內容之前，你會看到每一項變更。
sync-screen-where-two-differ-target-takes = 兩端不同時，目標端會採用來源端的值。
sync-screen-so-order-matters-after-you = 因此順序很重要：套用一個方向後，另一個方向會重新計算其變更。
sync-screen-up-to-date = 已是最新狀態
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = 還沒有兩邊都有的書
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = 請先將一本書傳送到 { $maker }
sync-screen-how-to-send = 同步不會複製書籍。請在書庫中將指標移到封面上，然後按一下「{ $button }」。
# The button of the notice: it shows the library.
sync-screen-open-library = 開啟書庫
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = 沒有變更
sync-screen-counting-changes = 正在計算變更⋯
sync-screen-hide = 隱藏
sync-screen-show = 顯示
# Send to device and Remove from device write to the device: only a sync never adds or
# removes books there.
sync-screen-sync-never-adds-or-removes = { $count ->
    [1] 同步會略過它。同步絕不會在裝置上加入或移除書籍：請在書籍頁面上傳送或移除書籍。
   *[other] 同步會略過它們。同步絕不會在裝置上加入或移除書籍：請在書籍頁面上傳送或移除書籍。
}
sync-screen-keep-one-app-add-its = 若要在 { -brand-name } 中保留其中一本，請使用加入書籍功能加入它的檔案。下次同步就會包含它。
sync-screen-app-leaves-these-out-every = { -brand-name } 與此裝置的每次同步都會排除這些項目。
sync-screen-options-for-this-device = 此裝置的選項
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = 在此裝置第一次同步或傳送之前，這些開關會變更設定 › 電子書閱讀器的預設值，套用到每台沒有自身選項的電子書閱讀器。
sync-screen-reading-services = 閱讀服務
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = 取消連結⋯
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = 取消
sync-screen-recent-syncs = 最近的同步
sync-screen-wait = 等待
sync-screen-stop-and-eject = 停止並退出
sync-screen-wait-sync-finish-before-you = 請等同步完成再拔除裝置，否則裝置可能會遺失螢光標記。
sync-screen-ejecting-the-device = 正在退出裝置
sync-screen-allow = 允許
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = 重新命名⋯
sync-screen-rename-spoken = 重新命名 { $device }⋯
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = 裝置名稱
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = 儲存

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = 合併螢光標記、筆記和字詞
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = 保留已讀完的書籍
sync-review-review-the-sync = 檢閱同步
sync-review-nothing-change-device-app-agree = 沒有要變更的項目：裝置與 { -brand-name } 一致。
sync-review-left-out = 已排除

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = 實驗性

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = 正在讀取裝置
sync-ui-actions-syncing = 正在同步
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = 正在連結

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = 裝置
sync-not-available = 在這台 { $maker } 上無法使用
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = 在這台裝置上無法使用
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = { $maker } 正在忙碌
sync-blocked-held = 另一個程式正在使用 { $maker }
sync-blocked-no-permission = { -brand-name } 無法打開 { $maker }
sync-try-again = 再試一次
sync-changes = { $count ->
   *[other] { $count } 項變更
}
sync-in-books = { $count ->
   *[other] 涉及 { $count } 本書
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $changes }，{ $books }
sync-review-changes = 檢閱 { $changes }
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = 上次同步後已重新計算：{ $books } 不會再倒退。
sync-counted-again-many = 上次同步後已重新計算：{ $books } 不會再倒退。
sync-nothing-goes = 沒有任何內容會從書庫傳送到這台 { $maker }。下方列表說明原因。
# The same text for a device without a model name.
sync-nothing-goes-device = 沒有任何內容會從書庫傳送到這台裝置。下方列表說明原因。
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = 請在書籍頁面上傳送和移除書籍：EPUB、PDF 和 TXT 會放進 Books 資料夾，書架中的書籍則會放進該書架的資料夾。不會有其他內容傳送到這台 Tolino。下方列表說明原因。
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest }和{ $last }
# $library is the name of the open library.
sync-bring = 將{ $list }從 { $maker } 帶入 { $library }。
sync-send = 將{ $list }從 { $library } 傳送到 { $maker }。
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = 你退出 { $maker } 時，它才會加入你傳送的書籍。請退出它，讓它完成，然後重新連接以傳送這些變更。
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = { $when }已套用 { $changes }。
sync-applied-unticked = { $applied }{ $count } 項未勾選。
# The facts of the device box.
sync-books-on-device = { $count ->
   *[other] 裝置上有 { $count } 本書
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
   *[other] 已傳送 { $count } 本，將在你退出後加入
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
   *[other] 退出後將加入 { $count } 本書
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
   *[other] 還連接了 { $count } 部電子書閱讀器
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }。{ $hint }
sync-free = { $size } 可用
sync-firmware = 韌體 { $version }
sync-since = 自 { $date } 起同步
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
   *[other] 已同步 { $count } 本書
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = 選擇要同步的內容 · { $changes }
sync-menu-sync-up-to-date = 選擇要同步的內容 · 已是最新狀態
sync-connected-over = 連線方式：{ $connection }
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB（MTP）
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
   *[other] { $count } 本書
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = 此書庫
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
   *[other] { $books }在 { $device } 上，但不在 { $library } 中
}
sync-read-on-device = 在裝置上已讀 { $percent }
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
sync-finish-connecting = 完成連結 { $name }
sync-connect = 連結 { $name }
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = 加入金鑰⋯
# The result of a sync in the list of recent syncs.
sync-applied = 已套用 { $changes }
sync-applied-left-out = 已套用 { $changes } · 已排除 { $left_out } 項
sync-books-changed = { $count ->
   *[other] 已變更 { $count } 本書
}
sync-connected-changes = 已連線 · { $changes }待檢閱
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = 已連線 · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
   *[other] 來自 { $maker } 的 { $count } 項變更
}
sync-changes-to-maker = { $count ->
   *[other] 傳送到 { $maker } 的 { $count } 項變更
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }，{ $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
   *[other] 已連線 · { $count } 本書不在此書庫中
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = 上次：{ $name }，{ $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = 「{ $word }」仍保留{ $place }；合併不會刪除任何內容。
sync-on-maker = 在 { $maker } 上
sync-shelf-stays = { $place }，書籍仍在「{ $shelf }」中；合併不會刪除任何內容。
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = 書籍將離開 { $place }
sync-collection-on = { $maker } 上的收藏集
sync-moves-back = { $maker } 上的進度領先。這會將它倒退到 { $to }。若要保留 { $keep }，請先執行裝置 → { -brand-name }。
sync-here = 在這裡
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · 之後{ $side }有變更
sync-changed-later-on = · 之後{ $side }有變更（{ $date }）
sync-not-in-app = 不在 { -brand-name } 中。取代會將它從 { $maker } 刪除。
sync-highlight-stays = 仍保留{ $place }；合併不會刪除任何內容。
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = 已勾選 { $on } 項
sync-kept = 合併後保留 { $kept } 項
sync-ticked-of = 已勾選 { $on } 項，共 { $all ->
   *[other] { $all } 項變更
}
sync-left-out-word = 字詞 · 「{ $word }」
sync-left-out-highlight = 螢光標記 · { $title }
sync-left-out-shelf = 書架 · 「{ $shelf }」
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = 已從 { $device } 套用 { $changes }。
sync-applied-to = 已將 { $changes }套用到 { $device }。
sync-backed-up-kobo = 已備份裝置資料庫。
sync-backed-up-kindle = 已備份 Kindle 的檔案。
sync-review-subtitle = { $device } · 勾選要變更的項目。套用之前不會寫入任何內容。
sync-quote-note = 筆記：「{ $note }」
sync-still-writing = { -brand-name } 仍在寫入 { $maker }
sync-state-sent-received = 已傳送 { $sent } 本書，已接收 { $received } 本書。
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [1] 有 1 本書未同步。{ $first }
   *[other] 有 { $count } 本書未同步。第一本：{ $first }
}
sync-state-ejected = 已退出 { $name }。現在可以拔除。
sync-state-apply-changes = { $count ->
   *[other] 套用 { $count } 項變更
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = 請選取 { $name } 本身。
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { "\u00A0" }· 這些項目不會同步
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = 授予 { -brand-name } 對 { $name } 的存取權
sync-screen-pick-once = macOS 會要求你選取裝置一次。{ -brand-name } 會記住它，因此對於這台 { $maker }，你不會再看到此提示。
# The same text for a device without a model name.
sync-screen-pick-once-device = macOS 會要求你選取裝置一次。{ -brand-name } 會記住它，因此對於這台裝置，你不會再看到此提示。
sync-screen-select = 選取 { $name }⋯
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }，{ $connection }。
sync-device-spoken-facts = { $name }，{ $connection }。{ $facts }。
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = 已是最新狀態。{ $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = 還沒有兩邊都有的書。{ $text }
sync-direction-spoken-count = { $changes }，{ $books }。{ $text }
sync-direction-spoken-counting = 正在計算變更。{ $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = 沒有變更。{ $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }，{ $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
   *[other] { $device } 上有 { $count } 本書不在此書庫中
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = 變更
sync-review-book-spoken = { $title }，{ $summary }
sync-review-change-spoken = { $label }：{ $content }
sync-review-change-spoken-hint = { $label }：{ $content }。{ $hint }
sync-review-values-spoken = 從 { $old } 到 { $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }，新增
sync-review-change-changed-spoken = { $field }，變更
sync-review-change-deleted-spoken = { $field }，將刪除
sync-review-change-kept-spoken = { $field }，保留
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = 大約第 { $page } 頁
sync-review-page-spoken = 第 { $page } 頁
sync-review-quote-spoken = { $text }。{ $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text }{ $note }
sync-review-shelf-spoken = { $name }，{ $tail }
sync-review-stars-spoken = { $count ->
   *[other] { $count } 顆星
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = 自 { $date } 起已與 { -brand-name } 同步
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = 開啟時會保留只有接收端才有的螢光標記、筆記和字詞。關閉時會取代它們，讓每本書在書庫中和 { $maker } 上都相同。
sync-merge-spoken-from-device = 開啟時會保留只有書庫才有的螢光標記、筆記和字詞。關閉時會取代它們，讓書庫中的每本書與 { $maker } 上的完全相同。
sync-merge-spoken-to-device = 開啟時會保留只有 { $maker } 才有的螢光標記、筆記和字詞。關閉時會取代它們，讓 { $maker } 上的每本書與書庫中的完全相同。
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = 開啟時，書庫中已讀 100% 的書籍會保持已讀完：從 { $maker } 同步時會排除它們的狀態、進度和閱讀時間。關閉時會從 { $maker } 取得這些資料，已讀完的書籍也一樣。
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = 不在此書庫中的書籍
sync-device-book-spoken = { $title }，{ $author } 著。{ $facts }
sync-device-book-spoken-no-author = { $title }。{ $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }，{ $summary }：{ $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
   *[other] { $count } 項狀態變更
}
sync-review-kind-progress = { $count ->
   *[other] { $count } 項進度變更
}
sync-review-kind-rating = { $count ->
   *[other] { $count } 項評分變更
}
sync-review-kind-time-read = { $count ->
   *[other] { $count } 項閱讀時間變更
}
sync-review-kind-highlight = { $count ->
   *[other] { $count } 個螢光標記
}
sync-review-kind-note = { $count ->
   *[other] { $count } 則筆記
}
sync-review-kind-colour = { $count ->
   *[other] { $count } 個顏色
}
sync-review-kind-date = { $count ->
   *[other] { $count } 個日期
}
sync-review-kind-word = { $count ->
   *[other] { $count } 個字詞
}
sync-review-kind-shelf = { $count ->
   *[other] { $count } 個書架
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, and SyncServiceReviewNoneLeftOut.dc.html). $service is the
# name of the service, for example "Goodreads".
sync-service-review-subtitle-changes = { $service } · 勾選要同步的變更。同步之前不會傳送任何內容。
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = 尚未在 { $service } 上
sync-service-review-removed-on-service = 已從 { $service } 移除
# $date is a short date: "20 Nov".
sync-service-review-changed-on = 於 { $date } 在 { $service } 上變更
sync-service-review-ticked-changes = 已勾選 { $on } 項，共 { $all ->
   *[other] { $all } 項變更
}
sync-service-review-sync-changes = { $count ->
   *[other] 同步 { $count } 項變更
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service } 會同時變更這些項目。
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = 進度
sync-service-review-progress-tail = { "\u00A0" }· 不在同步範圍內
sync-service-review-progress-note = 同步不會傳送進度。若要傳送一本書的進度，請在這本書的選單中使用「將進度傳送到 { $service }」。
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent }% · 上次傳送 { $last }%（{ $date }）
sync-service-review-progress-never = { $percent }% · 從未傳送
sync-service-review-review-date = { $service } 會以收到書評的那一天，作為新書評或變更後書評的日期。
sync-service-review-fetching = 正在讀取你的 { $service } 書架⋯
sync-service-review-fetching-note = { $service } 每秒只接受一個請求，因此大型書庫需要一些時間。
sync-service-review-nothing = 沒有要同步的內容
sync-service-review-nothing-note = 你的書架、評分、書評和閱讀日期在 { -brand-name } 中和 { $service } 上都相同。
sync-service-review-nothing-left-out-note = 其他書籍在 { -brand-name } 中和 { $service } 上都相同。
sync-service-review-done = 完成
# The fields of a change in the review: "Update · Rating".
sync-service-field-status = 狀態
sync-service-field-shelf = 書架
sync-service-field-rating = 評分
sync-service-field-review = 書評
sync-service-field-spoilers = 爆雷
sync-service-field-date-read = 閱讀日期
sync-service-spoilers-yes = 含有爆雷內容
sync-service-spoilers-no = 不含爆雷內容
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
   *[other] 有 { $count } 本書在檢閱後有變更，因此未納入同步：請再次同步以查看。
}
sync-service-review-sync-plain = 同步
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = 正在與 { $service } 同步⋯
sync-service-syncing-changes = { $count ->
   *[other] 已勾選 { $count } 項變更
} · 其他內容不會變更。
sync-service-syncing-send-take = 正在傳送 { $sent ->
   *[other] { $sent } 本書
}並取得 { $taken ->
   *[other] { $taken } 本書
}
sync-service-syncing-send = 正在傳送 { $sent ->
   *[other] { $sent } 本書
}
sync-service-syncing-take = 正在取得 { $taken ->
   *[other] { $taken } 本書
}
sync-service-syncing-note = { $service } 每秒只接受一個請求，因此每本書需要幾秒鐘。請讓應用程式保持開啟，直到同步結束。
sync-service-syncing-button = 正在同步⋯
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = 已與 { $service } 同步
sync-service-done-counts = 已傳送 { $sent ->
   *[other] { $sent } 本書
}，已接收 { $received ->
   *[other] { $received } 本書
}
sync-service-done-sent-books = 已傳送 { $sent ->
   *[other] { $sent } 本書
}
sync-service-done-received-books = 已接收 { $received ->
   *[other] { $received } 本書
}
sync-service-done-nothing = 沒有傳送或接收任何內容。
sync-service-done-sent = 已傳送到 { $service }
sync-service-done-received = 已從 { $service } 接收
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
   *[other] { $count } 本書
}
sync-service-done-didnt-sync = { " " }· 這些項目未同步
sync-service-done-added = 已加入 { $service }
sync-service-left-unticked = 未勾選。下次檢閱時會再次顯示。
sync-service-left-changed = 檢閱後有變更。請再次同步以查看變更。
sync-service-left-while-syncing = 同步執行期間有變更。下次同步會傳送此變更。
