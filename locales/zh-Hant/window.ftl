window-place-library = 書庫
window-place-notebook = 筆記本
window-place-stats = 統計資料
window-place-health = 整理
window-place-sync = 同步
window-place-settings = 設定
window-place-library-spoken = { $count ->
   *[other] 書庫，{ $shown } 本書
}
window-place-notebook-spoken = { $count ->
   *[other] 筆記本，{ $shown } 個螢光標記
}
window-place-notebook-words-spoken = { $notebook }，{ $count ->
   *[other] { $shown } 個字詞
}
window-place-notebook-description = 我的字詞，以及你對書籍寫下的筆記
window-place-year-review-description = 以一張張卡片呈現你這一年的簡短故事。每一年都在統計資料中。
window-place-year-review-description-books = { $count ->
   *[other] 已讀完 { $count } 本書。以一張張卡片呈現你這一年的簡短故事。每一年都在統計資料中。
}
window-year-review-line = { $count ->
   *[other] { $count } 本書 · 查看你的這一年
}
window-year-review-line-see = 查看你的這一年
window-sync-description = { $device }：退出裝置、此裝置的選項，以及檢閱它的變更。
window-place-health-spoken = { $count ->
   *[other] 整理，{ $shown } 項檢查結果
}
window-show-sidebar = 顯示側邊欄
window-sidebar = 側邊欄
window-title = { -brand-name }
window-search-placeholder = 搜尋書名、作者、系列
window-search-spoken = 搜尋書名、作者、系列
window-shelf-name-placeholder = 新書架
window-find-author-placeholder = 尋找作者
window-find-tag-placeholder = 尋找標籤
window-review-placeholder = 你覺得這本書如何？
window-search-description = F1 會說出此視窗的按鍵。

window-no-library = 沒有書庫
window-switcher-spoken = { $name }，{ $line }
window-switcher-spoken-remote = { $name }，{ $device } 的書庫，存取權：{ $level }
window-switcher-switch-or-create = 切換到另一個，或新建一個
window-switcher-description-remote = 選擇書庫。你的存取權：{ $access }
window-libraries-here = { $system ->
    [mac] 這台 Mac 上的書庫
   *[other] 這台電腦上的書庫
}
window-create-library = 建立書庫⋯
window-import-calibre = 從 calibre 匯入⋯
window-use-libraries-here = { $system ->
    [mac] 使用這台 Mac 上的書庫
   *[other] 使用這台電腦上的書庫
}
window-use-libraries-other = 使用其他電腦上的書庫⋯
window-manage-libraries = 管理書庫⋯
window-no-device = 沒有裝置
window-pair-deny = 拒絕
window-pair-allow = 允許
window-device-access = 授予存取權⋯
window-device-open-sync = 打開同步
window-device-review = 檢閱變更
window-device-more = 此裝置的更多選項
window-device-more-spoken = { $device } 的更多選項
window-device-menu-sync = 同步
window-eject-device = 退出 { $name }
window-importing-calibre = 正在從 calibre 匯入
window-quit-importing-title = 要停止從 calibre 匯入並結束嗎？
window-quit-importing-device-title = 要停止從 { $device } 匯入並結束嗎？
window-quit-importing-text = { $count ->
   *[other] 匯入會在目前這本書完成後停止。已匯入的 { $count } 本書會保留在「{ $library }」中。
}
window-quit-imports-title = 要停止所有匯入並結束嗎？
window-quit-imports-text = 每項匯入會在其目前這本書完成後停止。已匯入的書會保留在各自的書庫中。
window-quit-importing-keep = 繼續匯入
window-quit-importing-quit = 停止並結束
window-quit-stopping-import = 正在停止匯入⋯
window-quit-merge-title = 要停止合併並結束嗎？
window-quit-split-title = 要停止分割並結束嗎？
window-quit-add-title = 要停止加入書籍並結束嗎？
window-quit-fetch-title = 要停止取得書籍詳細資訊並結束嗎？
window-quit-covers-title = 要停止搜尋封面並結束嗎？
window-quit-count-title = 要停止計算字數並結束嗎？
window-quit-convert-title = 要停止轉換書籍並結束嗎？
window-quit-check-title = 要停止檢查書籍檔案並結束嗎？
window-quit-sync-title = 要停止同步並結束嗎？
window-quit-send-title = 要停止傳送到裝置並結束嗎？
window-quit-remove-title = 要停止從裝置移除這本書並結束嗎？
window-quit-eject-title = 要停止退出裝置並結束嗎？
window-quit-restore-title = 要停止回復備份並結束嗎？
window-quit-goodreads-title = 要停止從 Goodreads 匯入並結束嗎？
window-quit-offline-title = 要停止下載這本書並結束嗎？
window-quit-tasks-title = 要停止這些工作並結束嗎？
window-quit-whole-text = 如果未完成，你的書籍會保持原樣。
window-quit-parts-text = 到目前為止已完成的內容會保留。
window-quit-search-text = 搜尋到目前為止找到的內容不會套用到你的書籍。你可以稍後重新搜尋。
window-quit-device-text = { -brand-name } 會先完成對裝置的寫入，最多需要一分鐘。在 { -brand-name } 結束之前，請讓裝置保持連接。
window-quit-tasks-device-text = 到目前為止已完成的內容會保留。如果已連接裝置，請在 { -brand-name } 結束之前保持連接。
window-quit-tasks-keep = 繼續工作
window-quit-tasks-quit = 停止並結束
window-quit-stopping-tasks = 正在停止工作⋯
window-quit-lost-notes-title = { $count ->
   *[other] 你的筆記尚未儲存。
}
window-quit-lost-notes-text = { $count ->
   *[other] { -brand-name } 無法將筆記儲存到書庫或這台電腦上。如果現在結束，筆記將會遺失。
}
window-quit-lost-reviews-title = { $count ->
   *[other] 你的書評尚未儲存。
}
window-quit-lost-reviews-text = { $count ->
   *[other] { -brand-name } 無法將書評儲存到書庫或這台電腦上。如果現在結束，書評將會遺失。
}
window-quit-lost-both-title = 你的筆記和書評尚未儲存。
window-quit-lost-both-text = { -brand-name } 無法將筆記和書評儲存到書庫或這台電腦上。如果現在結束，筆記和書評將會遺失。
window-quit-lost-quit = 仍要結束
window-quit-lost-cancel = 取消
window-quit-saving-title = 仍在儲存你的變更
window-quit-saving-text = 如果現在結束，未儲存的變更將會遺失。
window-quit-saving-keep = 繼續等待
window-quit-saving-quit = 仍要結束
window-waiting-to-send = 正在等待傳送

window-guest-private = 私密閱讀
window-guest-badge = 訪客
window-guest-connected-line = 已連線到 { $name }
window-guest-unreachable-line = 無法連線到 { $name }
window-guest-open = 打開並閱讀每本書
window-guest-nothing-saved = 不會儲存任何內容：沒有進度、螢光標記或評分

window-toast-error = 錯誤
window-toast-dismiss = 關閉
window-toast-undo = 還原
window-toast-held-spoken = { $text }可在提示訊息中還原。
window-toast-more-failures = { $more ->
   *[other] { $shown } 另外還有 { $more } 個問題。
}
window-chooser-opens = 正在打開檔案選擇器⋯
window-chooser-failed = { $system ->
    [mac] 檔案選擇器無法打開。請重新啟動 { -brand-name }，然後再試一次。
    [windows] { -brand-name } 沒有從檔案選擇器取得檔案或資料夾。請選擇這台電腦磁碟上的檔案或資料夾，然後再試一次。
   *[other] 檔案選擇器無法打開。請安裝 xdg-desktop-portal-gtk，然後再試一次。
}
window-device-spoken = { $device }，{ $line }
window-title-remote = { -brand-name }，{ $name } 上的書庫
window-switcher-description-remote-read = 選擇書庫。閱讀權限可讓你設定書籍的閱讀狀態、保留閱讀位置、標記、將書籍保留供離線使用，並同步電子書閱讀器。
window-connection-description = 打開設定中的其他裝置：連線、你的存取權和中斷連線按鈕。
window-device-status-spoken = { $device }，{ $line }。{ $action }在側邊欄中：從搜尋欄按三次 { $back }。
window-pair-request-spoken = { $name } 要求連線，配對編號為 { $number }。允許和拒絕按鈕在側邊欄中：從搜尋欄按 { $back } 即可前往。你也可以在設定中的其他裝置選擇它的存取權。
window-remote-status-spoken = 正在顯示 { $name } 上的書庫。
window-library-opened-spoken = 視窗現在顯示 { $place }。
window-keys-spoken = Tab 會從側邊欄前往搜尋欄和書籍，{ $back } 會返回。側邊欄包含書庫、含有螢光標記和我的字詞的筆記本、統計資料，以及同步（含電子書閱讀器的檢閱和退出裝置）。方向鍵可在書與書之間移動，Return 會打開書籍頁面。{ $menu } 會打開書籍的選單。{ $search } 會前往搜尋欄。{ $add } 會加入書籍。{ $settings } 會打開設定，其中有語音、電子書閱讀器和其他裝置。Escape 會返回書庫。按 F1 可再次聽到這些按鍵。
window-keys-notebook-spoken = 在標籤頁上按左右方向鍵可顯示螢光標記或我的字詞。Tab 會前往搜尋欄、書籍和列表。在列表中，上下方向鍵可在項目之間移動。在螢光標記上，Return 會前往它的動作。在字詞上，Return 會顯示它的完整項目，Tab 會前往移除按鈕。Escape 會返回書庫。按 F1 可再次聽到這些按鍵。
window-keys-book-spoken = Tab 會依序經過書籍的動作並前往它的標籤頁，{ $back } 會返回。在標籤頁上按左右方向鍵可顯示概覽、螢光標記、書評和詳細資訊。概覽包含書籍所在的書架。Escape 會返回書庫。按 F1 可再次聽到這些按鍵。
window-keys-filter-spoken = Tab 會前往下一個核取方塊或區塊，{ $back } 會返回。空白鍵可勾選核取方塊或選擇選項。在選項區塊中，左右方向鍵可在選項之間移動。Escape 會關閉篩選。按 F1 可再次聽到這些按鍵。
window-keys-place-spoken = Tab 會依序經過此頁面，然後前往側邊欄，{ $back } 會返回。Escape 會返回書庫。{ $search } 會前往搜尋欄。{ $settings } 會打開設定。按 F1 可再次聽到這些按鍵。
window-start-failed-title = { -brand-name } 無法啟動
window-start-failed-text = { $reason }請結束 { -brand-name } 並重新打開。
window-start-failed-quit = 結束
window-start-failed-no-window = 系統沒有為 { -brand-name } 打開視窗。
