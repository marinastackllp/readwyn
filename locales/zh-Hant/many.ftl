many-books = { $count ->
   *[other] { $shown } 本書
}

many-selected = 已選取 { $books }
many-bar-spoken = 針對已選取 { $books }的動作
many-merge-hint = { $system ->
    [mac] 按住 ⌘ 並按一下其他書籍，然後選擇 ⋯ › 合併為一本書⋯
   *[other] 按住 Ctrl 並按一下其他書籍，然後選擇 ⋯ › 合併為一本書⋯
}
many-bar-edit = 編輯詳細資訊⋯
many-bar-shelf = 加入書架
many-bar-status = 狀態
many-bar-remove = 移除⋯
many-bar-clear = 取消選取
many-key-esc = Esc
many-selection-cleared = 已取消選取
many-status-heading = { $books }的狀態
many-status-set = 已將 { $books }的狀態設為{ $status }
many-no-status = 無狀態
many-no-status-line = 這些書籍不會再出現在任何狀態標籤頁中。進度會保留。
many-reread-line = 進度 100% 的書籍會從 0% 開始新一輪閱讀
many-shelves-heading = 將 { $books }加入書架
many-shelf-share = { $count } 本中的 { $on } 本
many-shelf-add = 加入
many-shelves-after = 書架之後是新書架、用於輸入新書架名稱的欄位，然後是加入按鈕。在最後一個書架上，下方向鍵可前往該欄位。
many-shelf-first-share = { $count } 本中的 { $on } 本。書架之後是新書架、用於輸入新書架名稱的欄位，然後是加入按鈕。在最後一個書架上，下方向鍵可前往該欄位。
many-shelf-added = 已將 { $books }加入 { $shelf }
many-cancel = 取消

many-remove-title = 要從 { $library } 移除 { $books }嗎？
many-the-library = 書庫
many-quoted-title = 《{ $title }》
many-remove-others = { $named }和其他 { $others ->
   *[other] { $others } 本書
}
many-remove-go = { $subject }會連同檔案一起移除。
many-remove-go-highlights = { $subject }會連同檔案和 { $highlights ->
   *[other] { $highlights } 個螢光標記
}一起移除。
many-remove-go-reviews = { $subject }會連同檔案和{ $reviews ->
   *[other] 你的書評
}一起移除。
many-remove-go-highlights-reviews = { $subject }會連同檔案、{ $highlights ->
   *[other] { $highlights } 個螢光標記
}和{ $reviews ->
   *[other] 你的書評
}一起移除。
many-remove-copies-stay = 你的 { $kind } 上的副本會保留。
many-remove-cant-undo = 移除後出現的提示訊息會在幾秒內提供「還原」。之後你就無法將它們找回。釋放書庫的空間時，它們的資料會從磁碟上移除。
many-remove-button = 移除 { $books }
many-removed = 已移除 { $count ->
   *[other] { $shown } 本書
}。

many-title = 編輯 { $books }的詳細資訊
many-more = 還有 { $count } 本
many-authors-others = { $first }、{ $second } 和其他 { $others ->
   *[other] { $others } 位作者
}
many-reading = 正在讀取詳細資訊
many-authors = 作者
many-genres = 類型
many-tags = 標籤
many-series = 系列
many-number = 系列序號
many-number-in-order = 依序編號
many-number-from = 起始序號
many-publisher = 出版社
many-published = 出版日期
many-language = 語言
many-section = 3D 書庫中的分區
many-mode-replace = 取代為
many-mode-add = 加入
many-mode-remove = 移除
many-mixed = 多個值
many-add-author = 加入作者
many-add-genre = 加入類型
many-add-tag = 加入標籤
many-not-set = 未設定
many-automatic = 自動
many-automatic-line = 依據類型和標籤
many-was = 原為
many-undo = 還原
many-was-add = { $field ->
    [authors] 每本書會保留其他作者。
    [genres] 每本書會保留其他類型。
   *[tags] 每本書會保留其他標籤。
}
many-was-remove = 含有此項的每本書都會移除它。
many-was-number = { $from } 到 { $last }，依書庫的順序：{ $order }
many-changes = { $count ->
    [0] 沒有變更。
   *[other] { $count } 項變更。
}
many-on-device = { $count ->
   *[other] 這些書籍中有 { $count } 本在你的 { $kind } 上。在你重新傳送之前，裝置上的書籍會保留舊的詳細資訊。
}
many-save = 儲存 { $books }
many-saving = 正在儲存詳細資訊
many-nothing-changed = 沒有任何變更。
many-saved = 已儲存 { $count ->
   *[other] { $shown } 本書
}。

many-discard-title = { $count ->
   *[other] 要捨棄 { $count } 項變更嗎？
}
many-field-authors = 作者
many-field-series = 系列
many-field-number = 系列序號
many-field-publisher = 出版社
many-field-published = 出版日期
many-field-language = 語言
many-field-genres = 類型
many-field-tags = 標籤
many-field-section = 3D 書庫中的分區
many-fields-others = { $first }、{ $second }和其他 { $others ->
   *[other] { $others } 個欄位
}
many-discard-text = { $fields }{ $number ->
   *[other] 將恢復原狀。
}
many-keep-editing = 繼續編輯
many-discard = 捨棄變更

many-field-mixed-spoken = { $label }，多個值
many-from-spoken = 起始序號（留空則為 1）
many-undo-spoken = 還原{ $field }的變更
many-titles-and = { $all }、{ $title }
many-titles-more = { $all }，{ $more }
many-status-not-saved = 未能儲存書籍的狀態。{ $reason }
many-shelf-on-not-saved = 未能將書籍加入 { $shelf }。{ $reason }
many-shelf-off-not-saved = 未能將書籍從 { $shelf } 移除。{ $reason }
many-details-not-loaded = 無法載入這些書籍的詳細資訊。{ $reason }
many-not-removed = 書籍未移除。{ $reason }
