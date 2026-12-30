book-sources-back = 返回書庫
book-sources-about = 由 Readwyn 製作的經典書籍版本。{ $free }
book-sources-free = 這些書籍都是免費的。
book-sources-count = { $count ->
   *[other] { $shown } 本書 · { $size }
}
book-sources-count-owned = { $line } · { $library } 中有 { $owned } 本
book-sources-count-genre = { $count ->
   *[other] { $all } 本書中的 { $shown } 本 · { $size }
}
book-sources-genre = 類型：{ $genre }
book-sources-genre-all = 全部
book-sources-genre-menu-spoken = 類型
book-sources-download-all = 全部下載⋯
book-sources-download-genre = { $count ->
   *[other] 下載 { $shown } 本書⋯
}

book-sources-sentence = { $title }。
book-sources-genre-spoken = { $count ->
   *[other] { $all } 本書中的 { $shown } 本
}
book-sources-books-spoken = { $count ->
   *[other] { $shown } 本書
}
book-sources-loading = 正在載入⋯
book-sources-cancelled = 已取消下載

book-sources-download = 下載
book-sources-read = 閱讀
book-sources-try-again = 重試
book-sources-skip = 不要下載
book-sources-stop = 停止
book-sources-continue = 繼續
book-sources-open = 打開
book-sources-select = 選取
book-sources-deselect = 取消選取
book-sources-not-downloaded = 未能下載
book-sources-in-library = 已在 { $library } 中
book-sources-download-spoken = 下載 { $title }
book-sources-download-size-spoken = 下載 { $title }，{ $size }
book-sources-read-spoken = 閱讀 { $title }
book-sources-try-again-spoken = 重試下載 { $title }
book-sources-skip-spoken = 不要下載 { $title }
book-sources-stop-spoken = 停止下載
book-sources-continue-spoken = 繼續下載
book-sources-menu-spoken = { $title } 的更多動作
book-sources-owned-state = 已在 { $library } 中
book-sources-waits-state = 等待下載
book-sources-downloading-state = 正在下載
book-sources-failed-state = 未能下載

book-sources-selected = { $count ->
   *[other] 已選取 { $shown } 本書
}
book-sources-selected-owned = { $count ->
    [1] { $selected }，已在 { $library } 中
   *[other] { $selected }，都已在 { $library } 中
}
book-sources-selected-nothing = { $selected }，已沒有需要下載的書籍
book-sources-download-size = 下載 · { $size }
book-sources-download-some = { $count ->
   *[other] 下載 { $shown } 本書 · { $size }
}

book-sources-ask-title = { $count ->
   *[other] 要下載 { $shown } 本書嗎？
}
book-sources-ask-size = { $count ->
    [1] 下載大小為 { $size }。這本書下載完成後會加入 { $library }。
   *[other] 下載大小為 { $size }。每本書下載完成後都會加入 { $library }。
}
book-sources-ask-owned = { $count ->
   *[other] 你已有的 { $shown } 本書會保持原樣。
}
book-sources-ask-download = { $count ->
   *[other] 下載 { $shown } 本書
}
book-sources-ask-cancel = 取消

book-sources-empty = 還沒有書籍
book-sources-empty-line = 第一批書籍即將推出。
book-sources-offline = 沒有網路連線
book-sources-offline-line = 這是 { $date } 的書籍清單。若要下載書籍，請連線到網際網路。
book-sources-offline-line-no-date = 這是上次取得的書籍清單。若要下載書籍，請連線到網際網路。
book-sources-old-list = 無法載入新的書籍清單
book-sources-old-list-line = 這是 { $date } 的書籍清單。請稍後再試一次。
book-sources-old-list-line-no-date = 這是上次取得的書籍清單。請稍後再試一次。
book-sources-no-list = 無法載入書籍
book-sources-no-list-offline = 請檢查網際網路連線。
book-sources-no-list-line = 伺服器沒有提供書籍清單。請稍後再試一次。
book-sources-list-try-again = 重試

book-sources-translators = 譯者：{ $names }
book-sources-words = { $count ->
   *[other] { $shown } 字
}
book-sources-year-bc = 西元前 { $year }年
book-sources-genres = 類型
book-sources-more = 更多
book-sources-less = 收合

book-sources-running = { $count ->
   *[other] 正在下載第 { $place } 本書，共 { $shown } 本
}
book-sources-running-to = { $count ->
   *[other] 正在將第 { $place } 本書（共 { $shown } 本）下載到 { $library }
}
book-sources-running-one = 正在下載《{ $title }》
book-sources-running-now = · 目前：《{ $title }》
book-sources-bytes = { $done } / { $size }
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = 大約還剩 { $minutes } 分鐘
book-sources-left-hours = 大約還剩 { $hours } 小時
book-sources-left-alone-minutes = 大約還剩 { $minutes } 分鐘
book-sources-left-alone-hours = 大約還剩 { $hours } 小時
book-sources-bytes-failed = { $count ->
   *[other] { $shown } 本未能下載 · { $line }
}

book-sources-stopped = 下載已停止
book-sources-stopped-disk-full = 下載已停止：磁碟已滿。
book-sources-stopped-disk-error = 下載已停止：Readwyn 無法寫入磁碟。
book-sources-stopped-library = 下載已停止：無法連線到 { $computer }。
book-sources-stopped-library-here = 下載已停止：無法打開 { $library }。
book-sources-stopped-network = 下載已停止：連線已中斷。
book-sources-stopped-library-full = 下載已停止：{ $computer } 的儲存空間即將用完。
book-sources-stopped-access = 下載已停止：你需要 { $computer } 的管理者存取權才能加入書籍。
book-sources-stopped-gone = 下載已停止：{ $library } 已不存在。
book-sources-reason-disk-full = 磁碟已滿。
book-sources-reason-disk-error = Readwyn 無法寫入磁碟。
book-sources-reason-library = 無法連線到 { $computer }。
book-sources-reason-library-here = 無法打開 { $library }。
book-sources-reason-network = 連線已中斷。
book-sources-reason-library-full = { $computer } 的儲存空間即將用完。
book-sources-reason-access = 你需要 { $computer } 的管理者存取權才能加入書籍。
book-sources-reason-gone = { $library } 已不存在。
book-sources-step-space = 請騰出磁碟空間。
book-sources-step-space-there = 請在那台電腦上騰出空間。
book-sources-arrived = { $count ->
   *[other] { $shown } 本書中有 { $added } 本已在 { $library } 中。
}
book-sources-arrived-somewhere = { $count ->
   *[other] { $shown } 本書中有 { $added } 本已下載。
}
book-sources-arrived-one = 《{ $title }》尚未在 { $library } 中。
book-sources-wait = { $count ->
   *[other] { $shown } 本書等待下載。
}
book-sources-wait-for = { $count ->
   *[other] { $shown } 本書等待下載到 { $library }。
}
book-sources-lost = { $count ->
   *[other] { $shown } 本書未能下載。
}
book-sources-cancel = 取消下載

book-sources-failed = { $count ->
   *[other] { $shown } 本書中有 { $failed } 本未能下載
}
book-sources-failed-all = { $count ->
    [1] 這本書未能下載
   *[other] { $shown } 本書都未能下載
}
book-sources-failed-one = 《{ $title }》未能下載
book-sources-fault-damaged = 《{ $title }》：收到的檔案已損毀。
book-sources-fault-missing = 《{ $title }》：伺服器上沒有這個檔案。
book-sources-fault-refused = 《{ $title }》：{ $library } 沒有接受這個檔案。
book-sources-fault-gone = 《{ $title }》：{ $library } 已不存在。
book-sources-fault-access = 《{ $title }》：你需要 { $computer } 的管理者存取權才能加入書籍。
book-sources-fault-alone-damaged = 收到的檔案已損毀。
book-sources-fault-alone-missing = 伺服器上沒有這個檔案。
book-sources-fault-alone-refused = { $library } 沒有接受這個檔案。
book-sources-fault-alone-gone = { $library } 已不存在。
book-sources-fault-alone-access = 你需要 { $computer } 的管理者存取權才能加入書籍。
book-sources-others = { $count ->
    [1] 另一本書已在 { $library } 中。
   *[other] 其他 { $shown } 本書已在 { $library } 中。
}
book-sources-others-somewhere = { $count ->
    [1] 另一本書已下載。
   *[other] 其他 { $shown } 本書已下載。
}
book-sources-try-again-many-spoken = { $count ->
   *[other] 重試下載 { $shown } 本書
}

book-sources-card = 正在下載書籍
book-sources-card-one = 正在下載一本書
book-sources-card-place = 第 { $place } 本，共 { $count } 本
book-sources-card-place-to = 第 { $place } 本，共 { $count } 本，下載到 { $library }
book-sources-card-opens = 打開 { $source }。
book-sources-show = 顯示
book-sources-show-spoken = 在 { $source } 中顯示下載
book-sources-rail-spoken = 下載已停止

book-sources-added = { $count ->
   *[other] 已將 { $shown } 本書加入 { $library }。
}
book-sources-added-failed = { $count ->
   *[other] { $shown } 本書未能下載。
}
book-sources-added-none = { $count ->
    [1] 這本書未能下載。
   *[other] { $shown } 本書都未能下載。
}
book-sources-added-one-failed = 《{ $title }》未能下載。

book-sources-waits-for = { $count ->
   *[other] 等待其他 { $shown } 本書先下載
}
book-sources-not-loaded = 無法載入此頁面。{ $reason }
book-sources-queue-not-changed = 下載項目未變更。{ $reason }
book-sources-queue-not-loaded = { -brand-name } 無法檢查下載項目。{ $reason }
