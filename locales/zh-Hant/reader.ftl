reader-image-no-description = 沒有描述的影像

reader-page-document = 頁面
reader-scroll-document = 捲動檢視

reader-math-part = { $words } { $role }

reader-track = 書中的閱讀位置

reader-page-line = 第 { $page } 頁，共 { $total } 頁
reader-page-line-counting = 第 { $page } 頁，共 ⋯ 頁
reader-spoken-place = { $pages }，{ $percent }
reader-spoken-page-of = 第 { $page } 頁，共 { $total } 頁
reader-spoken-page-counting = 第 { $page } 頁
reader-spoken-pages-of = 第 { $first } 頁到第 { $last } 頁，共 { $total } 頁
reader-spoken-pages-counting = 第 { $first } 頁到第 { $last } 頁
reader-spoken-place-in-view = { $view }：{ $place }
reader-spoken-place-in-view-counting = { $view }：{ $place }。正在重新計算此檢視的頁數。
reader-pages-view = 分頁檢視
reader-spoken-place-caret = { $place }。此行位於第 { $page } 頁。
reader-page-no-text = 此頁沒有文字
reader-page-images-no-text = { $count ->
   *[other] 此頁有 { $count } 張影像，沒有文字
}

reader-add-target-books = { $count ->
   *[other] { $count } 本書
}
reader-add-to-library = 加入 { $library }
reader-file-place-not-saved = 不會儲存你的閱讀位置
reader-file-place-not-saved-until-add = 加入這本書之前，不會儲存你的閱讀位置
reader-file-no-highlights = 加入這本書以保留螢光標記
reader-file-no-bookmark-tip = 將這本書加入書庫以保留書籤
reader-file-no-bookmarks = 將這本書加入書庫以保留書籤。
reader-opened-from-own = 已從 { $library } 打開。
reader-opened-from-named = 已從你的 { $library } 打開。
reader-opened-from = 已從你的 { $library } 書庫打開。
reader-opened-at-device-place = 已在你於 { $device } 上的閱讀位置打開。
reader-other-files = { $count ->
    [1] { -brand-name } 一次只能打開一本書。另一個檔案沒有打開。請單獨打開它。
   *[other] { -brand-name } 一次只能打開一本書。其他 { $count } 個檔案沒有打開。請分別打開每個檔案。
}

reader-pages-left-chapter = { $count ->
   *[other] 本章還剩 { $shown } 頁
}
reader-pages-left-chapter-last = 本章最後一頁
reader-pages-left-book = { $count ->
   *[other] 本書還剩 { $shown } 頁
}
reader-private-nothing-saved = 不會儲存任何內容
reader-private-saved-page = 你儲存的閱讀位置仍在第 { $page } 頁
reader-private-saved-place = 你儲存的閱讀位置維持不變
reader-back-to-place = 返回 { $place }

reader-bookmark-page = 第 { $page } 頁
reader-bookmark-page-here = 第 { $page } 頁 · 此頁
reader-bookmark-here = 此頁
reader-bookmark-tip-private = 私密閱讀時沒有書籤
reader-bookmark-tip-remove = 移除書籤 · { $shortcut }
reader-bookmark-tip-add = 加入書籤 · { $shortcut }
reader-full-screen = 全螢幕
reader-full-screen-tip = 全螢幕 · { $shortcut }
reader-full-screen-exit = 結束全螢幕
reader-full-screen-exit-tip = 結束全螢幕 · { $shortcut }
reader-full-screen-spoken = 全螢幕。工具列和頁尾已隱藏。{ $shortcut } 可結束全螢幕。
reader-full-screen-left = 已結束全螢幕。
reader-bookmark-marks-page = 為第 { $page } 頁加上書籤
reader-bookmarks-empty-private = 私密閱讀不會儲存書籤。
reader-bookmarks-empty-place = 按 { $shortcut } 為此位置加上書籤。
reader-bookmarks-empty-page = 按 { $shortcut } 為此頁加上書籤。

reader-contents-page-here = { $page } · 你在這裡
reader-contents-here = 你在這裡

reader-find-no-matches = 沒有符合項目
reader-find-position = { $current } / { $count }
reader-find-matches = { $count ->
   *[other] { $shown } 個符合項目
}
reader-find-count = { $count ->
   *[other] { $shown } 個符合項目 · 不分大小寫，也比對字詞的一部分
}
reader-find-place-page = 第 { $page } 頁

reader-lookup-download = 下載 { $name }
reader-lookup-stop = 停止
reader-lookup-try-again = 重試
reader-lookup-not-ready = 還沒有可用的辭典
reader-lookup-downloading = 正在下載 { $name }
reader-lookup-ready = { $name } 已可使用
reader-lookup-stop-spoken = 停止下載 { $name }
reader-lookup-getting-ready-spoken = 正在準備 { $name }
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows 沒有內建辭典。
   *[other] Linux 沒有內建辭典。
}
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows 沒有內建辭典。{ $offer }
   *[other] Linux 沒有內建辭典。{ $offer }
}
reader-lookup-offer = { $name } 可離線使用。
reader-lookup-offer-language = { $name } 可離線使用，語言為 { $language }。
reader-lookup-offer-size = { $name } 可離線使用：只需下載一次，約 { $size }。
reader-lookup-offer-language-size = { $name } 可離線使用，語言為 { $language }：只需下載一次，約 { $size }。
reader-lookup-speaking-voice = 正在朗讀，{ $voice }
reader-lookup-speaking = 正在朗讀

reader-footnote-title-label = 註釋 { $label }
reader-footnote-title = 註釋
reader-open-away = { $title } 無法離線使用。它的書庫恢復連線後，即可打開這本書。
reader-open-away-no-title = 這本書無法離線使用。它的書庫恢復連線後，即可打開這本書。
reader-key-selected = { $words }，已選取
reader-end-of-book = 已到書的結尾
reader-start-of-book = 已到書的開頭
reader-caret-cell = 第 { $row } 列，第 { $column } 欄
reader-caret-cell-header = 第 { $row } 列，第 { $column } 欄，{ $header }
reader-caret-highlight = { $colour }螢光標記
reader-caret-cell-highlight = { $cell }。{ $highlight }
reader-look-up-label = 查詢「{ $text }」
reader-find-label = 在書中尋找「{ $text }」

reader-text-size = { $size } pt
reader-spacing-normal = 標準
reader-spacing-custom = 自訂
reader-font-failed = 無法加入「{ $name }」。{ $reason }

reader-private = 私密閱讀 · 不會儲存任何內容
reader-private-spoken = 私密閱讀：不會儲存任何內容
reader-back-library = 書庫
reader-back-library-tip = 返回書庫
reader-back-book-tip = 返回書籍頁面
reader-back-book-spoken = 返回 { $title }
reader-back-book-spoken-tip = 關閉這本書，返回你打開它的地方
reader-aa = Aa
reader-contents = 目錄
reader-find = 尋找
reader-find-tip = 在這本書中尋找 { $shortcut }
reader-text = 文字
reader-text-tip = 文字和版面配置
reader-contents-holds = 章節和書籤
reader-text-holds = 大小、頁面顏色、樣式、字體、間距和版面配置
reader-keys-spoken = 上下方向鍵可逐行閱讀。Page Down 可翻頁。Tab 可前往下一個連結或註釋，Return 可前往它指向的位置。按住 Shift 再按方向鍵可選取文字，{ $word } 可選取一個字詞。{ $start } 可前往書的開頭，{ $end } 可前往書的結尾。{ $page } 可依頁碼前往頁面。{ $menu } 可打開文字的選單。{ $toolbar } 可前往工具列。{ $tab ->
    [highlights] { $highlights } 可打開這本書的螢光標記。按 F1 可再次聽到這些按鍵。
   *[none] 按 F1 可再次聽到這些按鍵。
}
reader-previous-page = 上一頁
reader-next-page = 下一頁
reader-loading = 正在載入⋯

reader-contents-close = 關閉
reader-contents-close-spoken = 關閉目錄面板
reader-contents-tab = 目錄
reader-bookmarks-tab = 書籤
reader-contents-no-match = 沒有符合此名稱的章節
reader-contents-filter-spoken = { $count ->
   *[other] { $count } 章，第一個：{ $first }。下方向鍵可前往。
}
reader-contents-panel = 目錄
reader-contents-tabs = 目錄和書籤
reader-contents-panel-spoken = 目錄和書籤標籤頁位於面板頂端。
reader-contents-row-page = { $title }，第 { $page } 頁
reader-contents-row-page-here = { $title }，第 { $page } 頁，你在這裡
reader-contents-row-here = { $title }，你在這裡
reader-contents-parts = { $title } 的各個部分
reader-bookmarks-none = 還沒有書籤
reader-bookmark-remove-tip = 移除書籤
reader-bookmark-row-spoken = { $title }，{ $page }，{ $date }
reader-bookmark-row-spoken-no-page = { $title }，{ $date }
reader-bookmark-row-remove-hint = Tab 或 { $menu } 可前往移除按鈕。
reader-bookmark-row-described = { $passage }。{ $hint }
reader-bookmark-row-described-ended = { $passage } { $hint }
reader-bookmark-removed = 已移除書籤
reader-bookmark-remove-spoken = 移除書籤：{ $title }，{ $page }
reader-bookmark-remove-spoken-no-page = 移除書籤：{ $title }
reader-bookmark-added = 已加入書籤
reader-bookmark-added-page = 已在第 { $page } 頁加入書籤
reader-bookmark-added-spread = 已在第 { $page } 頁的開頭加入書籤，位於第 { $page } 頁到第 { $last } 頁的跨頁
reader-bookmarks-none-spoken = 還沒有書籤。{ $line }
reader-highlights-tab = 螢光標記
reader-highlights-tab-tip = 螢光標記 { $shortcut }
reader-contents-panel-highlights = 目錄、書籤和螢光標記
reader-contents-tabs-highlights = 目錄、書籤和螢光標記
reader-contents-panel-highlights-spoken = 目錄、書籤和螢光標記標籤頁位於面板頂端。
reader-highlights-list = 這本書的螢光標記
reader-highlight-row-spoken = { $colour }螢光標記，{ $chapter }，第 { $page } 頁：{ $text }
reader-highlight-row-spoken-about = { $colour }螢光標記，{ $chapter }，大約第 { $page } 頁：{ $text }
reader-highlight-row-spoken-no-page = { $colour }螢光標記，{ $chapter }：{ $text }
reader-highlight-row-spoken-note = { $row }。筆記：{ $note }
reader-highlight-row-spoken-note-ended = { $row } 筆記：{ $note }
reader-highlight-row-keys = 上下方向鍵可在螢光標記之間移動。Return 會在螢光標記所在的頁面上顯示它，並提供它的顏色、筆記，以及拷貝和刪除按鈕。
reader-highlight-row-keys-private = 上下方向鍵可在螢光標記之間移動。Return 會在螢光標記所在的頁面上顯示它。
reader-highlights-none = 還沒有螢光標記
reader-highlights-empty-line = 請在頁面上選取文字，然後選擇顏色。
reader-highlights-empty-private = 私密閱讀不會建立螢光標記。
reader-highlights-none-spoken = 還沒有螢光標記。{ $line }
reader-highlights-not-in-copy = { $count ->
   *[other] 此副本中沒有你的 { $count } 個螢光標記
}
reader-highlights-not-loaded = 無法載入螢光標記
reader-highlights-not-loaded-spoken = 無法載入螢光標記。{ $reason }
reader-highlights-try-again = 重試
reader-highlights-export = 匯出
reader-highlights-open-in-notebook = 在筆記本中打開

reader-find-previous-tip = 上一個符合項目 { $shortcut }
reader-find-next-tip = 下一個符合項目 { $shortcut }
reader-find-done = 完成
reader-back-tip = 返回你剛才閱讀的位置 { $shortcut }
reader-back-spoken-tip = 返回你剛才閱讀的位置
reader-stay-here = 留在這裡
reader-stay-spoken-tip = 將此頁設為你的閱讀位置，下次會從這裡打開這本書
reader-back-kept = 你的閱讀位置仍在 { $place }。按 Escape，再按 Tab，即可前往頁尾的返回 { $place } 按鈕和留在這裡按鈕。
reader-back-offered = 你剛才在 { $place }。按 { $shortcut } 即可返回。
reader-stayed = 你的閱讀位置現在在這裡
reader-find-spoken-match = 第 { $current } 個符合項目，共 { $count } 個：{ $context }
reader-find-spoken-position = 第 { $current } 個符合項目，共 { $count } 個
reader-find-spoken-match-keys = { $total ->
   *[other] 第 { $current } 個符合項目，共 { $count } 個：{ $context }。Return 可在頁面上顯示它。如有多個符合項目，再按一次 Return 或 { $next } 可前往下一個符合項目。
}
reader-find-spoken-position-keys = { $total ->
   *[other] 第 { $current } 個符合項目，共 { $count } 個。Return 可在頁面上顯示它。如有多個符合項目，再按一次 Return 或 { $next } 可前往下一個符合項目。
}
reader-find-spoken-match-keys-ended = { $total ->
   *[other] 第 { $current } 個符合項目，共 { $count } 個：{ $context } Return 可在頁面上顯示它。如有多個符合項目，再按一次 Return 或 { $next } 可前往下一個符合項目。
}

reader-go-to-page-pages-tip = 前往頁面⋯ { $shortcut } · 依目前文字大小計算的頁數
reader-go-to-page-title = 前往頁面
reader-go-to-page-field = 頁碼
reader-go-to-page-go = 前往

reader-listen = 聆聽
reader-listen-tip = 聆聽 · 選取一個字詞，從那裡開始
reader-listen-stop-tip = 停止聆聽
reader-listen-back-to-voice = 返回朗讀處
reader-listen-back-to-voice-tip = 顯示正在朗讀的句子
reader-listen-here = 從這裡聆聽
reader-listen-here-tip = 從此頁頂端開始聆聽
reader-listen-no-voices = 還沒有{ $language }語音。
reader-listen-close = 關閉
reader-listen-offer-stop = 停止
reader-listen-offer-voices = 語音⋯
reader-listen-offer-later = 現在不要
reader-listen-offer-try-again = 重試
reader-listen-offer-download = 下載
reader-listen-pause-tip = 暫停 · 空白鍵
reader-listen-play-tip = 播放 · 空白鍵
reader-listen-ended = 本書結束
reader-listen-started = 正在以 { $voice } 聆聽。播放器列位於頁面下方：Tab 會在頁碼之後到達它。
reader-listen-started-no-voice = 正在聆聽。播放器列位於頁面下方：Tab 會在頁碼之後到達它。
reader-listen-chapter = 章節：{ $title }
reader-listen-previous = 上一句
reader-listen-next = 下一句
reader-listen-speed = 速度
reader-listen-voices = 語音⋯
reader-listen-player = 正在聆聽
reader-listen-player-chapter-left = 正在聆聽，{ $chapter }，{ $left }
reader-listen-player-chapter = 正在聆聽，{ $chapter }
reader-listen-player-left = 正在聆聽，{ $left }
reader-listen-speed-spoken = 速度，{ $speed }
reader-listen-voice-spoken = 語音，{ $voice }
reader-listen-voice-menu = 語音
reader-listen-voice-menu-book = 你在這裡選擇的語音會成為這本書的語音。
reader-listen-voice-automatic-tip = 自動選擇了 { $voice }：這本書沒有自己的語音。Return 會將 { $voice } 設為這本書的語音。
reader-listen-spoken-tip = 朗讀這本書：如果書中有錄製的朗讀，就播放它，否則使用語音朗讀。

reader-lookup-phrases = 片語
reader-lookup-derivatives = 衍生詞
reader-lookup-origin = 詞源
reader-lookup-spoken-part = { $name }：
reader-lookup-spoken-sense = 釋義 { $number }：{ $text }
reader-lookup-spoken-sense-label = 釋義 { $number }，{ $label }：{ $text }
reader-lookup-spoken-sense-plain-label = { $label }：{ $text }
reader-lookup-spoken-example = 例如：{ $example }
reader-lookup-spoken-parent = 來自項目 { $headword }：
reader-lookup-spoken-phrase = { $term }：{ $text }
reader-lookup-spoken-section = { $heading }：{ $text }
reader-lookup-saved = 已在我的字詞中
reader-lookup-save = 儲存到我的字詞
reader-lookup-unsave-tip = 從我的字詞中移除
reader-lookup-looked-up = 你查詢的是{ " " }
reader-lookup-no-entry = { $system ->
    [mac] 這台 Mac 上的辭典中沒有此項目。
   *[other] 這台電腦上的辭典中沒有此項目。
}
reader-lookup-turn-on-more = 請在辭典 › 設定中開啟更多辭典。
reader-lookup-settings-path = 設定 › 閱讀 › 查詢
reader-lookup-listen-tip = 從這裡開始聆聽
reader-menu-highlight = 螢光標記
reader-menu-add-note = 加入筆記
reader-menu-edit-note = 編輯筆記
reader-menu-copy = 拷貝
reader-menu-delete-highlight = 刪除螢光標記
reader-menu-spoken = { $target }：「{ $text }」
reader-menu-spoken-long = { $target }，從「{ $start }」到「{ $end }」
reader-menu-spoken-note = { $menu }，筆記為「{ $note }」
reader-menu-spoken-no-note-first = { $target }，沒有筆記：「{ $text }」
reader-menu-spoken-long-no-note-first = { $target }，沒有筆記，從「{ $start }」到「{ $end }」
reader-menu-target-selection = 選取範圍
reader-menu-target-highlight = 螢光標記
reader-menu-target-highlight-colour = { $colour }螢光標記
reader-menu-add-note-colour-spoken = 加入筆記或變更顏色
reader-menu-edit-note-colour-spoken = 編輯筆記或變更顏色
reader-menu-look-up-spoken = 查詢字詞「{ $word }」
reader-menu-no-text = 這裡沒有文字。請按住 Shift 再按方向鍵選取文字，然後按選單鍵。
reader-note-placeholder = 寫下筆記。
reader-find-placeholder = 在書中搜尋
reader-contents-placeholder = 尋找章節

reader-highlight-colour = 顏色
reader-highlight-popover = 螢光標記
reader-highlight-popover-spoken = Escape 可返回頁面；螢光標記會保留。
reader-highlight-delete = 刪除螢光標記
reader-highlight-copy = 拷貝
reader-highlight-add-note = 加入筆記
reader-highlight-edit-note = 編輯筆記
reader-highlight-edit-note-tip = 編輯筆記
reader-note-new-line = { $shortcut } 換行
reader-note-editor-spoken = { $shortcut } 換行。螢光標記的顏色位於筆記之前：請按兩次 { $back }。
reader-note-cancel = 取消
reader-note-save = 儲存筆記
reader-note-cancel-spoken-tip = 讓筆記維持原樣。新的顏色已經保留。
reader-note-save-spoken-tip = 保留筆記。新的顏色已經保留。
reader-note-saved = 已儲存筆記
reader-highlight-saved-no-note = 已儲存螢光標記，沒有筆記
reader-highlight-colour-saved = 螢光標記現在是{ $colour }
reader-highlight-made = 已建立{ $colour }螢光標記：「{ $text }」
reader-highlight-made-no-text = 已建立{ $colour }螢光標記
reader-highlight-not-saved = 未能儲存螢光標記。{ $reason }
reader-highlight-colour-not-saved = 未能儲存螢光標記的顏色。{ $reason }
reader-highlight-not-deleted = 未能刪除螢光標記。{ $reason }
reader-highlight-not-restored = 未能還原螢光標記。{ $reason }
reader-note-not-saved = 未能儲存筆記。{ $reason }
reader-setting-not-saved = 未能儲存設定。{ $reason }
reader-font-not-removed = 未能移除字體。{ $reason }
reader-bookmark-not-saved = 未能儲存書籤。{ $reason }
reader-bookmark-not-removed = 未能移除書籤。{ $reason }
reader-word-not-saved = 未能儲存字詞。{ $reason }
reader-word-not-removed = 未能移除字詞。{ $reason }
reader-place-not-saved = 未能儲存你的閱讀位置。{ $reason }
reader-chapter-not-loaded = 無法載入章節。{ $reason }
reader-word-not-looked-up = 未能在字典中查詢字詞。{ $reason }
reader-search-stopped = 搜尋已停止。{ $reason }
reader-listen-not-started = 聆聽未開始。{ $reason }
reader-listen-not-stopped = 未能停止聆聽。{ $reason }
reader-listen-not-moved = 聆聽未能移至其他位置。{ $reason }
reader-listen-voice-not-changed = 語音未變更。{ $reason }
reader-listen-not-followed = 頁面未能跟隨語音。{ $reason }
reader-selection-add-note = 加入筆記
reader-selection-private = 私密閱讀時沒有螢光標記
reader-selection-copy-tip = 拷貝 { $shortcut }
reader-selection-find = 在書中尋找
reader-selection-look-up = 查詢 · 或按住字詞
reader-selection-listen = 從這裡開始聆聽
reader-footnote-go-to-note = 前往註釋
reader-picture-title = 影像
reader-picture-opens = 在整個視窗中打開影像
reader-picture-back = 返回頁面
reader-picture-back-tip = 返回頁面 · Esc
reader-picture-fit = 返回符合大小 · { $shortcut }
reader-picture-keys = Escape 可返回頁面。{ $larger } 可放大影像，方向鍵可移動影像。
reader-notes-heading = 註釋
reader-text-font = 字體
reader-text-spacing = 間距
reader-text-layout = 版面配置
reader-text-add-font-prompt = 加入
reader-text-remove-font = 移除字體
reader-text-add-font = 加入字體⋯
reader-text-font-missing = 不在這台電腦上
reader-text-smaller = 較小的文字
reader-text-larger = 較大的文字
reader-text-page-colour = 頁面顏色
reader-text-choice-place-spoken = 第 { $index } 項，共 { $count } 項
reader-text-page-app-tip = 跟隨應用程式的淺色或深色外觀
reader-text-customize-row = 自訂
reader-text-customize-title = 自訂
reader-text-customize-spoken = 自訂，字體 { $font }，顯示方式 { $view }
reader-text-customize-tip = 打開字體、間距和版面配置。
reader-text-page = 頁面
reader-text-style = 樣式
reader-text-fonts-note = Atkinson 專為低視能者設計。Lexend 專為更易閱讀而設計。
reader-text-font-low-vision-spoken = 專為低視能者設計，第 { $index } 項，共 { $count } 項
reader-text-font-easier-reading-spoken = 專為更易閱讀而設計，第 { $index } 項，共 { $count } 項
reader-text-page-app-spoken = 跟隨應用程式的主題（淺色或深色），第 { $index } 項，共 { $count } 項
reader-text-line = 行距
reader-text-letters = 字距
reader-text-words = 詞距
reader-text-line-spoken = 行距
reader-text-letters-spoken = 字距
reader-text-words-spoken = 詞距
reader-text-view = 顯示方式
reader-text-margins = 邊界
reader-text-page-turn = 翻頁效果
reader-text-turn-spoken = 翻頁效果，{ $turn }
reader-text-row-spoken = { $row }，{ $summary }
reader-text-less-motion-fades = 較少動態效果已開啟：頁面會淡出。
reader-text-back = 文字
reader-text-back-spoken = 返回文字和版面配置
reader-text-reset-to-style = 重設為{ $style }
reader-text-applies = { $system ->
    [mac] 套用到這台 Mac 上的每本書。
   *[other] 套用到這台電腦上的每本書。
}
reader-text-customize-dialog-spoken = { $system ->
    [mac] 自訂：字體、間距和版面配置。套用到這台 Mac 上的每本書。
   *[other] 自訂：字體、間距和版面配置。套用到這台電腦上的每本書。
}
reader-opening = 正在打開書籍
reader-file-not-in-library = 不在你的書庫中
reader-file-not-in-library-tip = 這本書加入書庫之前，不會儲存任何內容
reader-add-menu-heading = 加入到
reader-notice-dismiss = 關閉

reader-toc-section = 第 { $number } 節
