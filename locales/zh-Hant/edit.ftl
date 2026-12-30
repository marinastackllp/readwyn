edit-title = 編輯詳細資訊
edit-fetch-metadata = 取得詳細資訊
edit-fetching-metadata = 正在取得詳細資訊
edit-cancel = 取消
edit-saving = 正在儲存詳細資訊

edit-label-title = 書名
edit-authors = 作者
edit-genres = 類型
edit-tags = 標籤
edit-label-series = 系列
edit-label-number = 系列序號
edit-label-publisher = 出版社
edit-label-published = 出版日期
edit-label-language = 語言
edit-label-pages = 頁數
edit-label-voice = 語音
edit-label-section = 3D 書庫中的分區
edit-label-description = 簡介
edit-identifiers = 識別碼
edit-identifiers-none = 無識別碼
edit-add-identifier = 加入識別碼
edit-placeholder-title = 書名
edit-placeholder-none = 未設定
edit-placeholder-count-words = 先計算字數
edit-placeholder-description = 沒有簡介
edit-placeholder-author = 加入作者
edit-placeholder-genre = 加入類型
edit-placeholder-tag = 加入標籤
edit-add-name-hint = 按 Return 鍵會加入名稱。按 Tab 鍵也會加入，並前往下一個欄位。
edit-remove-name = 移除 { $name }
edit-not-set = 未設定
edit-automatic = 自動
edit-section-automatic = 自動（{ $section }）
edit-automatic-line = 依據類型和標籤
edit-pages-from-word-count = { $pages } 頁（依據字數）
edit-note-word-count = 依據字數

edit-more-details = 更多詳細資訊
edit-more-details-changes = 更多詳細資訊 · { $count ->
   *[other] { $count } 項變更
}
edit-more-details-changes-spoken = 更多詳細資訊，{ $count ->
   *[other] { $count } 項變更
}

edit-was = 原為
edit-added = 已加入 { $names }
edit-undo = 還原

edit-voice-note = 朗讀這本書和查詢過的字詞。
edit-system-voice = 系統語音
edit-voice-name = { $language }（{ $region }）
edit-region-au = 澳洲
edit-region-gb = 英國
edit-region-us = 美國
edit-region-ca = 加拿大
edit-region-in = 印度
edit-region-ie = 愛爾蘭
edit-region-nz = 紐西蘭
edit-region-za = 南非
edit-region-fr = 法國
edit-region-be = 比利時
edit-region-ch = 瑞士
edit-region-es = 西班牙
edit-region-mx = 墨西哥
edit-region-br = 巴西
edit-voice-automatic-from = 自動 · { $source }
edit-voice-from-setting = 依據故事背景
edit-voice-from-spelling = 依據拼字
edit-voice-from-isbn = 依據 ISBN
edit-voice-from-publisher = 依據出版社
edit-voice-from-language-tag = 依據語言標籤
edit-voice-from-settings = 自動 · 依據設定
edit-voice-automatic-none = { $system ->
    [mac] 自動 · 這台 Mac 上還沒有{ $language }語音
   *[other] 自動 · 這台電腦上還沒有{ $language }語音
}
edit-voice-chosen = 由你選擇
edit-voice-chosen-lookup = 由你選擇 · 僅用於查詢過的字詞
edit-voice-automatic = 自動 · { $voice }
edit-voice-line-settings = 設定中的{ $language }語音
edit-voice-line-accent = 最接近這本書的口音
edit-voice-line-none = { $system ->
    [mac] 這台 Mac 上還沒有{ $language }語音
   *[other] 這台電腦上還沒有{ $language }語音
}
edit-voice-system-line = 僅用於查詢過的字詞 · { $accent }

edit-change-cover = 變更封面
edit-choose-image = 選擇影像⋯
edit-choose-prompt = 選擇
edit-paste-image = 貼上影像
edit-clipboard-no-image = 剪貼簿中沒有影像。
edit-cover-from-file = 使用書籍檔案中的封面
edit-fetch-cover = 取得封面
edit-cover-from-open-library = 從 Open Library
edit-cover-from-google = 從 Google Books
edit-fetching-cover = 正在取得封面
edit-remove-cover = 移除封面
edit-no-cover = 沒有封面
edit-new-cover = 新封面
edit-new-cover-from = 新封面 · { $source }
edit-spine = 書脊
edit-change-spine = 變更書脊
edit-spine-from-file = 使用書籍檔案中的書脊
edit-remove-spine = 移除書脊
edit-no-spine = 沒有書脊影像
edit-new-spine = 新書脊
edit-spine-chosen = 選擇的影像
edit-spine-book-file = 來自書籍檔案
edit-spine-from-cover = 由封面製成

edit-fetch-nothing-new = { $sources } 沒有新的資料。
edit-fetch-nothing-new-line = 各欄位保留原本的值。
edit-fetched = 已從 { $sources } 取得。{ $count ->
   *[other] 已變更 { $count } 個欄位
}。
edit-fetched-line = 請檢查這些欄位，還原你不要的變更，然後儲存。取得中繼資料絕不會變更標籤。

edit-summary = { $count ->
    [0] 沒有變更
   *[other] { $count } 項變更
}
edit-summary-device = { $count ->
   *[other] { $count } 項變更
} · 在你再次傳送這本書之前，你的 { $kind } 會保留舊的詳細資訊
edit-save = { $count ->
    [0] 儲存
   *[other] 儲存 { $count } 項變更
}
edit-changes = { $count ->
    [0] 沒有變更。
   *[other] { $count } 項變更。
}
edit-device-keeps = 在你再次傳送這本書之前，你的 { $kind } 會保留舊的詳細資訊。
edit-saved = { $count ->
    [0] 沒有任何變更。
   *[other] 已儲存 { $count } 項變更。
}

edit-discard-title = { $count ->
   *[other] 要捨棄 { $count } 項變更嗎？
}
edit-field-title = 書名
edit-field-authors = 作者
edit-field-series = 系列
edit-field-number = 系列序號
edit-field-publisher = 出版社
edit-field-published = 出版日期
edit-field-language = 語言
edit-field-pages = 頁數
edit-field-voice = 語音
edit-field-genres = 類型
edit-field-tags = 標籤
edit-field-section = 3D 書庫中的分區
edit-field-description = 簡介
edit-field-cover = 封面
edit-field-spine = 書脊
edit-field-isbn = ISBN
edit-field-identifier = { $scheme } ID
edit-identifier-spoken = 識別碼，{ $scheme }
edit-fields-others = { $first }、{ $second }和{ $others ->
   *[other] 其他 { $others } 個欄位
}
edit-discard-text = { $fields }{ $number ->
   *[other] 將恢復原狀。
}
edit-keep-editing = 繼續編輯
edit-discard = 捨棄變更

edit-label-with-note = { $label }（{ $note }）
edit-choice-spoken = { $label }：{ $value }
edit-voice-spoken = { $voice }，{ $note }
edit-undo-spoken = 還原{ $field }的變更
edit-was-spoken = 原為 { $old }
edit-added-spoken = 已加入 { $names }
edit-name-added-spoken = 已將 { $name } 加入{ $field }
edit-name-removed-spoken = 已從{ $field }移除 { $name }
edit-fetched-spoken = { $title }{ $line }
edit-name-place-spoken = { $kind ->
    [authors] 第 { $index } 位作者，共 { $count } 位
    [genres] 第 { $index } 個類型，共 { $count } 個
   *[tags] 第 { $index } 個標籤，共 { $count } 個
}
edit-note-number-default = 留空則為 1
edit-saved-with-number = { $saved }系列序號為 { $number }。
edit-dialog-spoken = 編輯 { $title } 的詳細資訊，{ $authors } 著
edit-dialog-spoken-no-author = 編輯 { $title } 的詳細資訊
edit-reader-closed-spoken = 閱讀器已關閉。編輯詳細資訊會在書籍頁面上方打開。
edit-dialog-keys = 在欄位中按 Return 鍵會儲存。描述之後的更多詳細資訊按鈕會顯示其他欄位。在儲存按鈕之後，按 Tab 鍵會依序前往取得詳細資訊按鈕和封面。
edit-not-saved = 未能儲存詳細資訊。{ $reason }
edit-cover-not-loaded = 無法載入封面。{ $reason }
edit-spine-not-loaded = 無法載入書背。{ $reason }
