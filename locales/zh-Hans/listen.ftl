## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = 朗读
# The note beside "Narration" in the voice menu.
listen-narration-source = 来自本书
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = 朗读 · 来自本书
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = 朗读，来自本书
# What a screen reader hears of a voice: its name, its accent, and its quality ("Emma,
# British, Natural"). The chip of the player bar shows "Emma · Natural", and the voice menu
# shows the name and the accent: the spoken name is the same everywhere.
listen-voice-name-spoken = { $voice }，{ $accent }，{ $quality }
# What a screen reader hears of the voice chip of the player bar and of its item in the
# voice menu if the book has no voice of its own: the voice that Automatic picked ("Heart,
# American, Natural"). The chip shows only the voice.
listen-voice-automatic = { $voice }（自动）

## Settings › Reading › Listen, the voice picker, and the credits (design/quire/SettingsSpeak.dc.html,
## design/quire/SettingsSpeakPicker.dc.html).

# The line of a download that the app makes ready after its bytes arrived. The code puts
# the quality of the voice and its separator before it ("Natural · ").
listen-getting-ready = 正在准备 · { $percent }%
# The button of a download that has not started, and of a download that failed.
listen-download = 下载
listen-try-again = 重试
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = 还没有{ $language }语音。
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices }：{ $source }，许可协议为{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = 。
# The title of the voice picker of a language.
listen-picker-title = { $language }语音
listen-picker-note = { $language }图书使用已勾选的语音。在“编辑详细信息”中，一本书可以有自己的语音。
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too (design/quire/ReaderVoicePicker.dc.html).
listen-picker-note-book = { $language }图书使用已勾选的语音，《{ $title }》也是如此。在“编辑详细信息”中，一本书可以有自己的语音。
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = { $language }图书使用已勾选的语音。《{ $title }》有自己的语音 { $voice }：请在播放栏的语音菜单中更改它。
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · 还会添加{ $languages }
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = 每个语音 { $sizes }
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] 在这台 Mac 上较慢：准备时可能会暂停
   *[other] 在这台电脑上较慢：准备时可能会暂停
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] 图书在这台 Mac 上朗读，无需网络。
   *[other] 图书在这台电脑上朗读，无需网络。
}
# The note on looked-up words under the list.
listen-words-note = 查询过的词也使用这些语音。没有这些语音时，使用系统语音。

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = 本章还剩不到 1 分钟
listen-chapter-left-hours = 本章还剩 { $hours } 小时 { $minutes } 分钟
listen-chapter-left-minutes = 本章还剩 { $minutes } 分钟
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = 正在准备语音…
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] 要使用{ $language }自然语音收听吗？
   *[standard] 要使用{ $language }标准语音收听吗？
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] 它在这台 Mac 上朗读，无需网络。
   *[other] 它在这台电脑上朗读，无需网络。
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] 它在这台 Mac 上朗读，无需网络，并会添加{ $languages }。
   *[other] 它在这台电脑上朗读，无需网络，并会添加{ $languages }。
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] 正在下载{ $language }自然语音
   *[standard] 正在下载{ $language }标准语音
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = 正在创建有声书 · { $percent }%
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = 正在开始…
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = 大约还剩 { $hours } 小时
listen-audiobook-left-minutes = 大约还剩 { $minutes } 分钟
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] 有声书已在开头附近停止
   *[other] 有声书已在 { $percent }% 处停止
}
# The muted line under it.
listen-audiobook-stopped-note = 已生成的音频会保留。
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = 继续
listen-audiobook-ready = 有声书已就绪 · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = 正在创建有声书
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = 整本书的有声书已就绪：{ $size }。“在阅读器中收听”按钮会播放它。
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = 《{ $title }》的有声书已就绪：{ $size }。它的图书页面上的“在阅读器中收听”按钮会播放它。
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = 《{ $title }》的有声书未能创建。{ $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = 它只能在 { -brand-name } 中播放，不能在其他应用中播放。
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = 有声书只能以 { $voice } 播放。使用其他语音朗读时不使用有声书。
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = 朗读语音：{ $voice }
# What a screen reader hears of that line: the voice, named as a voice ("Read by Heart"
# sounded like "by heart") with its spoken name ("Heart, American, Natural"), and if the
# book has no voice of its own, "(Automatic)" after the voice that Automatic picked, as
# Edit details says. The menu shows "Read by".
listen-voice-spoken = 语音：{ $voice }
listen-voice-automatic-spoken = 语音：{ $voice }（自动）
# The name of the item "Create audiobook" for a screen reader: its label (`$label`) and its
# second line (`$line`) in one name, as the other items of the menu say theirs.
listen-create-audiobook-spoken = { $label }，{ $line }
# The line under "Create audiobook" if no voice of the language of the book is ready.
listen-first-download-voice = 请先在设置中下载语音
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = 创建有声书…
listen-create-audiobook = 创建有声书
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = 要移除《{ $title }》的有声书吗？
listen-audiobook-remove-text = { $system ->
    [mac] 它占用的 { $size } 将从这台 Mac 中移除。你可以重新创建它。
   *[other] 它占用的 { $size } 将从这台电脑中移除。你可以重新创建它。
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = 停止
listen-audiobook-listen = 在阅读器中收听
listen-audiobook-remove = 移除…
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = 移除有声书
listen-audiobook-alert-cancel = 取消
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = 创建有声书
listen-voice-sheet-note = { -brand-name } 会提前用这个语音朗读整本书，因此阅读器中的“收听”会立即播放，离线时也可以。有声书只能在 { -brand-name } 中播放。这本书在阅读器中也使用这个语音。
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = { -brand-name } 会提前用这个语音朗读整本书，因此阅读器中的“收听”会立即播放，离线时也可以。有声书只能在 { -brand-name } 中播放。这本书在阅读器中也使用这个语音。换用其他语音会重新开始创建有声书，以 { $voice } 生成的 { $percent }% 将被移除。
listen-voice-sheet-other = 其他语音：设置 › 阅读 › 收听。
listen-voice-sheet-cancel = 取消
listen-voice-sheet-create = 创建有声书
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }。朗读有声书的语音。这本书在阅读器中也使用它。有声书包含整本书。方向键可选择语音。其他语音：设置 › 阅读 › 收听。
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = 使用已勾选的语音为整本书创建有声书。

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = 停止
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = 要移除 { $size } 吗？
listen-picker-cancel = 取消
listen-picker-remove = 移除
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] 移除自然语音…
   *[standard] 移除标准语音…
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = 移除 { $voice }…
# The mark of a group whose download is ready.
listen-picker-ready = 就绪
# The tooltip of the play button of a voice.
listen-picker-stop-sample = 停止试听
listen-picker-play-sample = 播放试听
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = 停止 { $voice } 的试听
listen-picker-play-sample-spoken = 播放 { $voice } 的试听
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }，{ $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = 尚未下载。按 Tab 键可转到它的“下载”按钮。
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = 下载 { $voice }，{ $size }
listen-picker-try-again-voice-spoken = 重试下载 { $voice }
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = { $language }图书使用 { $voice }，{ $accent }，除非某本书有自己的语音。
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = 还没有可用的{ $language }语音。
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = 上方向键和下方向键可在语音之间移动，按空格键可选择一个语音。语音前面的按钮可播放它的试听。
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = 在你于此处选择语音之前，以其他拼写方式写成的图书会使用与其口音相符的语音。
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = 自然语音：一次下载 { $size }，还会添加{ $languages }
listen-picker-natural-alone-spoken = 自然语音：一次下载 { $size }
listen-picker-standard-spoken = 标准语音：每个语音 { $sizes }
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = 自然语音：已就绪
listen-picker-done = 完成
