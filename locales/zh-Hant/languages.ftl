languages-section = 語言
languages-choice = 語言
languages-same-as-system = { $system ->
    [mac] 跟隨 Mac
   *[other] 跟隨系統
}
languages-system-now = 目前：{ $language }
languages-choice-note = { -brand-name } 會在下次啟動時切換為新語言。
languages-restart = 立即重新啟動
languages-needs-font = 需要字體 · { $size }
languages-font-downloading = 正在下載字體 · { $progress }

languages-fonts = 語言字體
languages-fonts-note = { $system ->
    [mac] { -brand-name } 會使用這台 Mac 上的字體或你下載的 { -brand-name } 字體來顯示這些文字。
   *[other] { -brand-name } 會使用這台電腦上的字體或你下載的 { -brand-name } 字體來顯示這些文字。
}
languages-script-tamil = 坦米爾文
languages-script-japanese = 日文
languages-script-simplified-chinese = 簡體中文
languages-script-traditional-chinese = 繁體中文
languages-script-korean = 韓文
languages-font-system = 系統字體 · { $name }
languages-font-readwyn = { -brand-name } 字體
languages-font-none = { $system ->
    [mac] 這台 Mac 上沒有字體
   *[other] 這台電腦上沒有字體
}
languages-download = 下載 · { $size }
languages-cancel = 取消
languages-retry = 重試
languages-use-readwyn = { -brand-name } 字體
languages-use-system = 系統字體
languages-remove = 移除
languages-remove-title = 要移除{ $script }字體嗎？
languages-remove-message = { $system ->
    [mac] { -brand-name } 的語言是{ $language }，而這台 Mac 上沒有適用於它的其他字體。下次啟動時，{ -brand-name } 會使用英文。
   *[other] { -brand-name } 的語言是{ $language }，而這台電腦上沒有適用於它的其他字體。下次啟動時，{ -brand-name } 會使用英文。
}
languages-remove-message-next = { $system ->
    [mac] { -brand-name } 的語言是{ $language }，而這台 Mac 上沒有適用於它的其他字體。下次啟動時，{ -brand-name } 會使用{ $next }。
   *[other] { -brand-name } 的語言是{ $language }，而這台電腦上沒有適用於它的其他字體。下次啟動時，{ -brand-name } 會使用{ $next }。
}
languages-font-ready-spoken = { $script }字體已下載。
languages-font-progress-spoken = { $script }字體，百分之 { $percent }

languages-offer = { -brand-name } 現已支援{ $language }。請下載{ $script }字體（{ $size }）。
languages-offer-download = 下載
languages-offer-not-now = 現在不要
languages-offer-downloading = 正在下載{ $script }字體 · { $progress }
languages-offer-ready = { $script }字體已就緒。
languages-offer-restart = 以{ $language }重新啟動
languages-offer-retry = 重試

languages-reader-offer = 這本書使用{ $script }。下載{ $script }字體（{ $size }）即可閱讀。
languages-reader-download = 下載
languages-reader-not-now = 現在不要
languages-reader-downloading = 正在下載{ $script }字體 · { $progress }
languages-reader-retry = 重試
languages-not-loaded = 無法載入語言。{ $reason }
languages-font-not-downloaded = 未能下載語言的字體。{ $reason }
