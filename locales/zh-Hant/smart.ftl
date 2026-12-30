smart-field-status = 狀態
smart-field-pages = 頁數
smart-field-language = 語言
smart-field-author = 作者
smart-field-genre = 類型
smart-field-rating = 評分
smart-field-last-read = 上次閱讀
smart-field-date-added = 加入日期
smart-field-tag = 標籤
smart-field-shelf = 書架
smart-field-series = 系列
smart-field-format = 格式
smart-condition-is = 是
smart-condition-is-not = 不是
smart-condition-contains = 包含
smart-condition-is-under = 低於
smart-condition-is-over = 高於
smart-condition-in-last-days = 在過去
smart-condition-not-in-last-days = 不在過去
smart-condition-not-rated = 未評分
smart-condition-never = 從未

smart-title-new = 新增智慧型書架
smart-title-edit = 編輯智慧型書架
smart-sheet-line = 書籍會自動加入和離開這個書架。
smart-title-shelf = 編輯書架
smart-sheet-line-hand = 這個書架上的書籍是你手動放上的。
smart-name = 名稱
smart-name-placeholder = 為這個書架命名
smart-name-taken = 已有書架使用這個名稱。請選擇其他名稱。
smart-matching-before = 符合以下
smart-matching-after = 規則的書籍
smart-match-all = 所有
smart-match-any = 任一
smart-matching-spoken = 符合以下{ $matching ->
    [all] 所有
    [any] 任一
   *[other] { $matching }
}規則的書籍
smart-rule-field-spoken = 規則 { $number }，欄位：{ $value }
smart-rule-condition-spoken = 規則 { $number }，條件：{ $value }
smart-rule-value-spoken = 規則 { $number }，值：{ $value }
smart-choice-description = 打開選項選單
smart-rule-value-field-spoken = 規則 { $number }，值
smart-remove-rule-spoken = 移除規則 { $number }
smart-add-rule = 加入規則
smart-rule-unknown = 這條規則由較新版本的 { -brand-name } 建立。它在這裡不會符合任何書籍。
smart-rule-days-unit = { $count ->
   *[other] 天
}
smart-value-none = 尚無
smart-no-status = 無狀態
smart-placeholder-days = 數字
smart-placeholder-pages = 頁數
smart-placeholder-status = 選擇狀態
smart-placeholder-language = 選擇語言
smart-placeholder-genre = 選擇類型
smart-placeholder-rating = 選擇評分
smart-placeholder-shelf = 選擇書架
smart-placeholder-format = 選擇格式
smart-placeholder-author = 姓名
smart-placeholder-tag = 標籤
smart-placeholder-series = 系列
smart-rating-stars = { $count ->
   *[other] { $stars } 顆星
}
smart-rating-stars-half = { $whole ->
   *[other] { $stars } 顆星
}
smart-save = 儲存
smart-create = 建立書架
smart-cancel = 取消
smart-delete = 刪除書架⋯

smart-panel-no-rules = 還沒有規則
smart-panel-no-rules-line = 加入規則，即可查看符合的書籍。
smart-panel-none-complete = 還沒有完整的規則
smart-panel-none-complete-line = 完成一條規則，即可查看符合的書籍。
smart-panel-counting = 正在計算⋯
smart-panel-failed = 目前無法計算書籍數量。
smart-panel-failed-line = 請稍後再試一次。
smart-panel-no-match = 沒有符合的書籍
smart-panel-match = { $count ->
   *[other] { $shown } 本書符合
}
smart-panel-not-complete = { $count ->
   *[other] 有 { $count } 條規則尚未完整，目前還不會計入。
}
smart-panel-finishing-leaves = 讀完其中一本，它就會離開這個書架。
smart-no-match = 只要書籍符合，就會立即加入這個書架。
smart-no-match-unknown = { $system ->
    [mac] 這個書架需要符合每條規則，但這台 Mac 無法讀取其中一條。請更新 { -brand-name }，或變更該規則。
   *[other] 這個書架需要符合每條規則，但這台電腦無法讀取其中一條。請更新 { -brand-name }，或變更該規則。
}

smart-delete-title = 要刪除「{ $name }」嗎？
smart-delete-message = { $count ->
    [0] 你的書籍會留在你的書庫中。
   *[other] 這 { $shown } 本書會留在你的書庫中。
}{ $system ->
    [mac] 只會在每台 Mac 上刪除這個書架。
   *[other] 只會在每台電腦上刪除這個書架。
}此動作無法還原。
smart-delete-hand-message = { $count ->
    [0] 你的書籍會留在你的書庫中，並在
   *[other] 這 { $shown } 本書會留在你的書庫中，並在
}{ $system ->
    [mac] 每台 Mac 上離開這個書架。
   *[other] 每台電腦上離開這個書架。
}此動作無法還原。
smart-delete-confirm = 刪除書架
smart-not-saved = 未能儲存書架。{ $reason }
smart-not-deleted = 未能刪除書架。{ $reason }
