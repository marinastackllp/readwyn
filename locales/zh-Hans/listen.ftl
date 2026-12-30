listen-narration = 朗读
listen-narration-source = 来自本书
listen-narration-line = 朗读 · 来自本书
listen-narration-spoken = 朗读，来自本书
listen-voice-name-spoken = { $voice }，{ $accent }，{ $quality }
listen-voice-automatic = { $voice }（自动）

listen-getting-ready = 正在准备 · { $percent }%
listen-download = 下载
listen-try-again = 重试
listen-no-voices = 还没有{ $language }语音。
listen-credit = { $voices }：{ $source }，许可协议为{ " " }
listen-credit-end = 。
listen-picker-title = { $language }语音
listen-picker-note = { $language }图书使用已勾选的语音。在“编辑详细信息”中，一本书可以有自己的语音。
listen-picker-note-book = { $language }图书使用已勾选的语音，《{ $title }》也是如此。在“编辑详细信息”中，一本书可以有自己的语音。
listen-picker-note-own-voice = { $language }图书使用已勾选的语音。《{ $title }》有自己的语音 { $voice }：请在播放栏的语音菜单中更改它。
listen-picker-voice-reads = 《{ $title }》目前由 { $voice } 朗读。
listen-picker-narration-plays = 《{ $title }》播放书中自带的朗读。
listen-natural-note = { $size } · 还会添加{ $languages }
listen-standard-note = 每个语音 { $sizes }
listen-prepares-ahead = { $system ->
    [mac] 在这台 Mac 上较慢：准备时可能会暂停
   *[other] 在这台电脑上较慢：准备时可能会暂停
}
listen-speak-note = { $system ->
    [mac] 图书在这台 Mac 上朗读，无需网络。
   *[other] 图书在这台电脑上朗读，无需网络。
}
listen-words-note = 查询过的词也使用这些语音。没有这些语音时，使用系统语音。德语单词或短语始终使用系统语音。

listen-chapter-left-under-minute = 本章还剩不到 1 分钟
listen-chapter-left-hours = 本章还剩 { $hours } 小时 { $minutes } 分钟
listen-chapter-left-minutes = 本章还剩 { $minutes } 分钟
listen-preparing = 正在准备语音…
listen-offer-title = { $quality ->
    [natural] 要使用{ $language }自然语音收听吗？
   *[standard] 要使用{ $language }标准语音收听吗？
}
listen-offer-note = { $system ->
    [mac] 它在这台 Mac 上朗读，无需网络。
   *[other] 它在这台电脑上朗读，无需网络。
}
listen-offer-note-adds = { $system ->
    [mac] 它在这台 Mac 上朗读，无需网络，并会添加{ $languages }。
   *[other] 它在这台电脑上朗读，无需网络，并会添加{ $languages }。
}
listen-downloading-title = { $quality ->
    [natural] 正在下载{ $language }自然语音
   *[standard] 正在下载{ $language }标准语音
}

listen-audiobook-creating = 正在创建有声书 · { $percent }%
listen-audiobook-starting = 正在开始…
listen-audiobook-left-hours = 大约还剩 { $hours } 小时
listen-audiobook-left-minutes = 大约还剩 { $minutes } 分钟
listen-audiobook-stopped = { $percent ->
    [0] 有声书已在开头附近停止
   *[other] 有声书已在 { $percent }% 处停止
}
listen-audiobook-stopped-note = 已生成的音频会保留。
listen-audiobook-continue = 继续
listen-audiobook-ready = 有声书已就绪 · { $size }
listen-audiobook-creating-spoken = 正在创建有声书
listen-audiobook-ready-spoken = 整本书的有声书已就绪：{ $size }。“在阅读器中收听”按钮会播放它。
listen-audiobook-ready-of = 《{ $title }》的有声书已就绪：{ $size }。它的图书页面上的“在阅读器中收听”按钮会播放它。
listen-audiobook-failed-of = 《{ $title }》的有声书未能创建。{ $reason }
listen-audiobook-ready-note = 它只能在 { -brand-name } 中播放，不能在其他应用中播放。
listen-audiobook-voice-note = 有声书只能以 { $voice } 播放。使用其他语音朗读时不使用有声书。
listen-read-by = 朗读语音：{ $voice }
listen-voice-spoken = 语音：{ $voice }
listen-voice-automatic-spoken = 语音：{ $voice }（自动）
listen-create-audiobook-spoken = { $label }，{ $line }
listen-first-download-voice = 请先在设置中下载语音
listen-create-audiobook-ask = 创建有声书…
listen-create-audiobook = 创建有声书
listen-audiobook-remove-title = 要移除《{ $title }》的有声书吗？
listen-audiobook-remove-text = { $system ->
    [mac] 它占用的 { $size } 将从这台 Mac 中移除。你可以重新创建它。
   *[other] 它占用的 { $size } 将从这台电脑中移除。你可以重新创建它。
}
listen-audiobook-stop = 停止
listen-audiobook-listen = 在阅读器中收听
listen-audiobook-remove = 移除…
listen-audiobook-alert-remove = 移除有声书
listen-audiobook-alert-cancel = 取消
listen-voice-sheet-title = 创建有声书
listen-voice-sheet-note = { -brand-name } 会提前用这个语音朗读整本书，因此阅读器中的“收听”会立即播放，离线时也可以。有声书只能在 { -brand-name } 中播放。这本书在阅读器中也使用这个语音。
listen-voice-sheet-note-kept = { -brand-name } 会提前用这个语音朗读整本书，因此阅读器中的“收听”会立即播放，离线时也可以。有声书只能在 { -brand-name } 中播放。这本书在阅读器中也使用这个语音。换用其他语音会重新开始创建有声书，以 { $voice } 生成的 { $percent }% 将被移除。
listen-voice-sheet-other = 其他语音：设置 › 阅读 › 收听。
listen-voice-sheet-cancel = 取消
listen-voice-sheet-create = 创建有声书
listen-voice-sheet-spoken = { $book }。朗读有声书的语音。这本书在阅读器中也使用它。有声书包含整本书。方向键可选择语音。其他语音：设置 › 阅读 › 收听。
listen-voice-sheet-create-spoken = 使用已勾选的语音为整本书创建有声书。

listen-picker-stop = 停止
listen-picker-remove-ask = 要移除 { $size } 吗？
listen-picker-cancel = 取消
listen-picker-remove = 移除
listen-picker-remove-group = { $quality ->
    [natural] 移除自然语音…
   *[standard] 移除标准语音…
}
listen-picker-remove-voice = 移除 { $voice }…
listen-voices-not-removed = 未能移除语音。{ $reason }
listen-language-not-added = 语言未能添加。{ $reason }
listen-audiobook-not-removed = 未能移除有声书。{ $reason }
listen-picker-ready = 就绪
listen-picker-stop-sample = 停止试听
listen-picker-play-sample = 播放试听
listen-picker-stop-sample-spoken = 停止 { $voice } 的试听
listen-picker-play-sample-spoken = 播放 { $voice } 的试听
listen-picker-voice-spoken = { $voice }，{ $accent }
listen-picker-voice-not-ready = 尚未下载。按 Tab 键可转到它的“下载”按钮。
listen-picker-download-voice-spoken = 下载 { $voice }，{ $size }
listen-picker-try-again-voice-spoken = 重试下载 { $voice }
listen-picker-note-spoken = { $language }图书使用 { $voice }，{ $accent }，除非某本书有自己的语音。
listen-picker-note-none-spoken = 还没有可用的{ $language }语音。
listen-picker-keys-spoken = 上方向键和下方向键可在语音之间移动，按空格键可选择一个语音。语音前面的按钮可播放它的试听。
listen-picker-automatic-spoken = 在你于此处选择语音之前，以其他拼写方式写成的图书会使用与其口音相符的语音。
listen-picker-natural-spoken = 自然语音：一次下载 { $size }，还会添加{ $languages }
listen-picker-natural-alone-spoken = 自然语音：一次下载 { $size }
listen-picker-standard-spoken = 标准语音：每个语音 { $sizes }
listen-picker-natural-ready-spoken = 自然语音：已就绪
listen-picker-done = 完成
listen-audiobook-not-made = 有声书未能创建。{ $reason }
listen-audiobook-not-stopped = 未能停止创建有声书。{ $reason }
listen-audiobook-not-loaded = { -brand-name } 无法检查有声书。{ $reason }
listen-sample-not-played = 试听未播放。{ $reason }
listen-sample-not-stopped = 试听未停止。{ $reason }
listen-voices-not-loaded = 无法加载语音。{ $reason }
