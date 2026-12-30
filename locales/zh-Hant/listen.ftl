listen-narration = 朗讀
listen-narration-source = 來自書籍
listen-narration-line = 朗讀 · 來自書籍
listen-narration-spoken = 朗讀，來自書籍
listen-voice-name-spoken = { $voice }，{ $accent }，{ $quality }
listen-voice-automatic = { $voice }（自動）

listen-getting-ready = 正在準備 · { $percent }%
listen-download = 下載
listen-try-again = 重試
listen-no-voices = 還沒有{ $language }語音。
listen-credit = { $voices }：{ $source }，採用{ " " }
listen-credit-end = 。
listen-picker-title = { $language }語音
listen-picker-note = { $language }書籍使用勾選的語音。每本書也可以在編輯詳細資訊中設定自己的語音。
listen-picker-note-book = { $language }書籍使用勾選的語音，《{ $title }》也是。每本書也可以在編輯詳細資訊中設定自己的語音。
listen-picker-note-own-voice = { $language }書籍使用勾選的語音。《{ $title }》有自己的語音 { $voice }：請在播放器的語音選單中變更。
listen-picker-voice-reads = 《{ $title }》目前由 { $voice } 朗讀。
listen-picker-narration-plays = 《{ $title }》播放書中內附的朗讀。
listen-natural-note = { $size } · 也會加入{ $languages }
listen-standard-note = 每個語音 { $sizes }
listen-prepares-ahead = { $system ->
    [mac] 在這台 Mac 上較慢：準備時可能會暫停
   *[other] 在這台電腦上較慢：準備時可能會暫停
}
listen-speak-note = { $system ->
    [mac] 書籍在這台 Mac 上朗讀，不需要網路。
   *[other] 書籍在這台電腦上朗讀，不需要網路。
}
listen-words-note = 查詢過的字詞也使用這些語音。如果沒有語音，則使用系統語音。德語單字或短片語一律使用系統語音。

listen-chapter-left-under-minute = 本章剩不到 1 分鐘
listen-chapter-left-hours = 本章還剩 { $hours } 小時 { $minutes } 分鐘
listen-chapter-left-minutes = 本章還剩 { $minutes } 分鐘
listen-preparing = 正在準備語音⋯
listen-offer-title = { $quality ->
    [natural] 要使用{ $language }自然語音聆聽嗎？
   *[standard] 要使用{ $language }標準語音聆聽嗎？
}
listen-offer-note = { $system ->
    [mac] 在這台 Mac 上朗讀，不需要網路。
   *[other] 在這台電腦上朗讀，不需要網路。
}
listen-offer-note-adds = { $system ->
    [mac] 在這台 Mac 上朗讀，不需要網路，並會加入{ $languages }。
   *[other] 在這台電腦上朗讀，不需要網路，並會加入{ $languages }。
}
listen-downloading-title = { $quality ->
    [natural] 正在下載{ $language }自然語音
   *[standard] 正在下載{ $language }標準語音
}

listen-audiobook-creating = 正在建立有聲書 · { $percent }%
listen-audiobook-starting = 正在開始⋯
listen-audiobook-left-hours = 大約還剩 { $hours } 小時
listen-audiobook-left-minutes = 大約還剩 { $minutes } 分鐘
listen-audiobook-stopped = { $percent ->
    [0] 有聲書已在接近開頭處停止
   *[other] 有聲書已在 { $percent }% 處停止
}
listen-audiobook-stopped-note = 目前已建立的音訊會保留。
listen-audiobook-continue = 繼續
listen-audiobook-ready = 有聲書已就緒 · { $size }
listen-audiobook-creating-spoken = 正在建立有聲書
listen-audiobook-ready-spoken = 整本書的有聲書已就緒：{ $size }。按閱讀器中的聆聽按鈕即可播放。
listen-audiobook-ready-of = 《{ $title }》的有聲書已就緒：{ $size }。從它的書籍頁面打開閱讀器，按聆聽按鈕即可播放。
listen-audiobook-failed-of = 《{ $title }》的有聲書未建立。{ $reason }
listen-audiobook-ready-note = 只能在 { -brand-name } 中播放，無法在其他應用程式中播放。
listen-audiobook-voice-note = 有聲書只能以 { $voice } 播放。使用其他語音朗讀時不會使用有聲書。
listen-read-by = 朗讀語音：{ $voice }
listen-voice-spoken = 語音：{ $voice }
listen-voice-automatic-spoken = 語音：{ $voice }（自動）
listen-create-audiobook-spoken = { $label }，{ $line }
listen-first-download-voice = 請先在設定中下載語音
listen-create-audiobook-ask = 建立有聲書⋯
listen-create-audiobook = 建立有聲書
listen-audiobook-remove-title = 要移除《{ $title }》的有聲書嗎？
listen-audiobook-remove-text = { $system ->
    [mac] 有聲書的 { $size } 將從這台 Mac 上移除。你可以再次建立。
   *[other] 有聲書的 { $size } 將從這台電腦上移除。你可以再次建立。
}
listen-audiobook-stop = 停止
listen-audiobook-listen = 在閱讀器中聆聽
listen-audiobook-remove = 移除⋯
listen-audiobook-alert-remove = 移除有聲書
listen-audiobook-alert-cancel = 取消
listen-voice-sheet-title = 建立有聲書
listen-voice-sheet-note = { -brand-name } 會預先用這個語音朗讀整本書，因此閱讀器中的聆聽按鈕會立即播放，離線時也可以。有聲書只能在 { -brand-name } 中播放。這本書在閱讀器中也使用這個語音。
listen-voice-sheet-note-kept = { -brand-name } 會預先用這個語音朗讀整本書，因此閱讀器中的聆聽按鈕會立即播放，離線時也可以。有聲書只能在 { -brand-name } 中播放。這本書在閱讀器中也使用這個語音。使用其他語音會重新開始建立有聲書，以 { $voice } 建立的 { $percent }% 將會移除。
listen-voice-sheet-other = 其他語音：設定 › 閱讀 › 聆聽。
listen-voice-sheet-cancel = 取消
listen-voice-sheet-create = 建立有聲書
listen-voice-sheet-spoken = { $book }。朗讀有聲書的語音。這本書在閱讀器中也使用這個語音。有聲書包含整本書。方向鍵可選擇語音。其他語音：設定 › 閱讀 › 聆聽。
listen-voice-sheet-create-spoken = 以勾選的語音建立整本書的有聲書。

listen-picker-stop = 停止
listen-picker-remove-ask = 要移除 { $size } 嗎？
listen-picker-cancel = 取消
listen-picker-remove = 移除
listen-picker-remove-group = { $quality ->
    [natural] 移除自然語音⋯
   *[standard] 移除標準語音⋯
}
listen-picker-remove-voice = 移除 { $voice }⋯
listen-voices-not-removed = 語音未移除。{ $reason }
listen-language-not-added = 未能加入語言。{ $reason }
listen-audiobook-not-removed = 有聲書未移除。{ $reason }
listen-picker-ready = 已就緒
listen-picker-stop-sample = 停止試聽
listen-picker-play-sample = 播放試聽
listen-picker-stop-sample-spoken = 停止 { $voice } 的試聽
listen-picker-play-sample-spoken = 播放 { $voice } 的試聽
listen-picker-voice-spoken = { $voice }，{ $accent }
listen-picker-voice-not-ready = 尚未下載。Tab 可前往它的下載按鈕。
listen-picker-download-voice-spoken = 下載 { $voice }，{ $size }
listen-picker-try-again-voice-spoken = 重試下載 { $voice }
listen-picker-note-spoken = { $language }書籍使用 { $voice }，{ $accent }，除非某本書有自己的語音。
listen-picker-note-none-spoken = 還沒有已就緒的{ $language }語音。
listen-picker-keys-spoken = 上下方向鍵可在語音之間移動，空白鍵可選擇語音。語音前面的按鈕會播放它的試聽。
listen-picker-automatic-spoken = 在你於這裡選擇語音之前，採用其他拼寫的書籍會使用符合其口音的語音。
listen-picker-natural-spoken = 自然語音：只需下載一次，{ $size }，也會加入{ $languages }
listen-picker-natural-alone-spoken = 自然語音：只需下載一次，{ $size }
listen-picker-standard-spoken = 標準語音：每個語音 { $sizes }
listen-picker-natural-ready-spoken = 自然語音：已就緒
listen-picker-done = 完成
listen-audiobook-not-made = 有聲書未建立。{ $reason }
listen-audiobook-not-stopped = 未停止建立有聲書。{ $reason }
listen-audiobook-not-loaded = { -brand-name } 無法檢查有聲書。{ $reason }
listen-sample-not-played = 試聽未播放。{ $reason }
listen-sample-not-stopped = 試聽未停止。{ $reason }
listen-voices-not-loaded = 無法載入語音。{ $reason }
