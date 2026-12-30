notebook-format-markdown = Markdown
notebook-format-plain-text = 純文字
notebook-export-file = { $title } - 螢光標記.{ $extension }
notebook-untitled = 未命名
notebook-word-in-book = ，出自《{ $title }》

notebook-title = 筆記本
notebook-tab-highlights = 螢光標記
notebook-tab-words = 我的字詞
notebook-search-highlights = 搜尋螢光標記和筆記
notebook-search-words = 搜尋我的字詞
notebook-export = 匯出
notebook-exported = 已匯出。
notebook-exported-file = 已匯出「{ $file }」。
notebook-show-in-folder = { $system ->
    [mac] 在 Finder 中顯示
    [windows] 在檔案總管中顯示
   *[other] 在資料夾中顯示
}
notebook-exported-spoken = 已將「{ $file }」儲存到 { $folder }。
notebook-export-chooser-opens = 正在 { $folder } 中打開檔案選擇器⋯
notebook-could-not-save = 檔案未儲存。請選擇其他資料夾，然後再試一次。
notebook-copy-all-highlights = 全部拷貝
notebook-open-book = 打開書籍
notebook-opening-book = 正在打開書籍
notebook-not-offline = 這本書無法離線使用。它的書庫恢復連線後，即可打開這本書。

notebook-book-line = { $highlights ->
   *[other] { $highlights } 個螢光標記
}
notebook-book-line-with-notes = { $highlights ->
   *[other] { $highlights } 個螢光標記
} · { $notes ->
   *[other] { $notes } 則筆記
}
notebook-chip-all = 全部 { $count }
notebook-source-this-mac = { $system ->
    [mac] 這台 Mac
   *[other] 這台電腦
}
notebook-from-a-kobo = { $maker }
notebook-unplaced = { $system ->
    [mac] 這些螢光標記來自 { $from }。這台 Mac 上的副本是另一個版本，沒有這些螢光標記的文字，因此它們沒有頁碼，也沒有前後文。它們會保留在筆記本和該裝置上。
   *[other] 這些螢光標記來自 { $from }。這台電腦上的副本是另一個版本，沒有這些螢光標記的文字，因此它們沒有頁碼，也沒有前後文。它們會保留在筆記本和該裝置上。
}
notebook-unplaced-tolino = 這些螢光標記來自 Tolino。notes.txt 檔案沒有提供它們在書中的位置，而它們的標記文字在書中並非剛好出現一次，所以它們沒有頁碼，也沒有上下文。它們會保留在筆記本中。
notebook-matches = { $count ->
   *[other] { $count } 個符合項目
}
notebook-no-hits = 沒有螢光標記或筆記包含「{ $query }」。
notebook-no-highlights-yet = 還沒有螢光標記。請在閱讀器中標記文字，或同步裝置。
notebook-loading = 正在載入⋯
notebook-highlights-not-loaded = 無法載入螢光標記
notebook-try-again = 重試
notebook-highlight-spoken = { $colour }螢光標記
notebook-highlight-spoken-page = { $colour }螢光標記，{ $page }
notebook-highlight-spoken-note = { $highlight }。筆記：{ $note }
notebook-page-spoken = 第 { $page } 頁
notebook-page-estimated-spoken = 大約第 { $page } 頁
notebook-percent-spoken = 大約在 { $percent }% 處
notebook-highlight-spoken-keys = { $highlight }。{ $keys }
notebook-highlight-keys = 上下方向鍵可在螢光標記之間移動，Return 可前往它的動作。
notebook-highlight-start = { $start }⋯
notebook-highlight-action = { $action }：「{ $highlight }」
notebook-export-format = { $format }⋯
notebook-export-count = { $count ->
   *[other] 匯出 { $count } 個螢光標記
}
notebook-highlight-colour = 顏色：{ $colour }
notebook-colour-menu = 顏色
notebook-book-first-row = { $highlight } Shift+Tab 可前往在筆記本中打開、匯出和全部拷貝按鈕。

notebook-words = { $count ->
   *[other] { $count } 個字詞
}
notebook-all-words = { $count ->
   *[other] { $count } 個字詞
} · 所有書庫
notebook-all-books = 所有書籍
notebook-words-loading = 正在載入⋯
notebook-words-not-loaded = 無法載入字詞
notebook-no-words-yet = 還沒有字詞
notebook-no-words-help = 請在閱讀器中按住字詞來查詢，然後將它儲存到我的字詞。
notebook-no-words-help-sync = 請在閱讀器中按住字詞來查詢，然後將它儲存到我的字詞。在 Kobo 或 Kindle 上儲存的字詞會透過同步匯入：請在同步頁面上檢閱裝置 → { -brand-name }。
notebook-go-to-sync = 前往同步
notebook-no-words-hold = 沒有字詞包含「{ $query }」。
notebook-words-order = 最新的在前 · 按一下字詞以查看完整項目
notebook-copy-all-words = 全部拷貝
notebook-term-in-book = 出自《{ $title }》
notebook-no-entry = { $system ->
    [mac] 這台 Mac 上的辭典中沒有此項目。
   *[other] 這台電腦上的辭典中沒有此項目。
}
notebook-no-dictionary = 沒有已就緒的辭典。請在設定 › 閱讀 › 查詢中下載辭典。
notebook-remove-words = { $count ->
    [0] 移除
    [1] 移除
   *[other] 移除 { $count } 個字詞
}
notebook-remove-words-name = { $count ->
    [0] 移除 { $word }
    [1] 移除 { $word }
   *[other] 移除 { $count } 個字詞：{ $word }
}
notebook-word-remove-keys = Tab 可前往{ $remove }按鈕。
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
   *[other] 已從我的字詞中移除 { $count } 個字詞：{ $word }。
}
notebook-not-exported = 螢光標記未匯出。{ $reason }
notebook-word-not-spoken = 未朗讀字詞。{ $reason }
notebook-words-not-loaded-reason = 無法載入字詞。{ $reason }
