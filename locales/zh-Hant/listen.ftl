## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = 朗讀
# The note beside "Narration" in the voice menu.
listen-narration-source = 來自書籍
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = 朗讀 · 來自書籍
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = 朗讀，來自書籍
# What a screen reader hears of a voice: its name, its accent, and its quality ("Emma,
# British, Natural"). The chip of the player bar shows "Emma · Natural", and the voice menu
# shows the name and the accent: the spoken name is the same everywhere.
listen-voice-name-spoken = { $voice }，{ $accent }，{ $quality }
# What a screen reader hears of the voice chip of the player bar and of its item in the
# voice menu if the book has no voice of its own: the voice that Automatic picked ("Heart,
# American, Natural"). The chip shows only the voice.
listen-voice-automatic = { $voice }（自動）

## Settings › Reading › Listen, the voice picker, and the credits (design/quire/SettingsSpeak.dc.html,
## design/quire/SettingsSpeakPicker.dc.html).

# The line of a download that the app makes ready after its bytes arrived. The code puts
# the quality of the voice and its separator before it ("Natural · ").
listen-getting-ready = 正在準備 · { $percent }%
# The button of a download that has not started, and of a download that failed.
listen-download = 下載
listen-try-again = 重試
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = 還沒有{ $language }語音。
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices }：{ $source }，採用{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = 。
# The title of the voice picker of a language.
listen-picker-title = { $language }語音
listen-picker-note = { $language }書籍使用勾選的語音。每本書也可以在編輯詳細資訊中設定自己的語音。
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too (design/quire/ReaderVoicePicker.dc.html).
listen-picker-note-book = { $language }書籍使用勾選的語音，《{ $title }》也是。每本書也可以在編輯詳細資訊中設定自己的語音。
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = { $language }書籍使用勾選的語音。《{ $title }》有自己的語音 { $voice }：請在播放器的語音選單中變更。
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · 也會加入{ $languages }
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = 每個語音 { $sizes }
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] 在這台 Mac 上較慢：準備時可能會暫停
   *[other] 在這台電腦上較慢：準備時可能會暫停
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] 書籍在這台 Mac 上朗讀，不需要網路。
   *[other] 書籍在這台電腦上朗讀，不需要網路。
}
# The note on looked-up words under the list.
listen-words-note = 查詢過的字詞也使用這些語音。如果沒有語音，則使用系統語音。

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = 本章剩不到 1 分鐘
listen-chapter-left-hours = 本章還剩 { $hours } 小時 { $minutes } 分鐘
listen-chapter-left-minutes = 本章還剩 { $minutes } 分鐘
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = 正在準備語音⋯
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] 要使用{ $language }自然語音聆聽嗎？
   *[standard] 要使用{ $language }標準語音聆聽嗎？
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] 在這台 Mac 上朗讀，不需要網路。
   *[other] 在這台電腦上朗讀，不需要網路。
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] 在這台 Mac 上朗讀，不需要網路，並會加入{ $languages }。
   *[other] 在這台電腦上朗讀，不需要網路，並會加入{ $languages }。
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] 正在下載{ $language }自然語音
   *[standard] 正在下載{ $language }標準語音
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = 正在建立有聲書 · { $percent }%
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = 正在開始⋯
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = 大約還剩 { $hours } 小時
listen-audiobook-left-minutes = 大約還剩 { $minutes } 分鐘
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] 有聲書已在接近開頭處停止
   *[other] 有聲書已在 { $percent }% 處停止
}
# The muted line under it.
listen-audiobook-stopped-note = 目前已建立的音訊會保留。
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = 繼續
listen-audiobook-ready = 有聲書已就緒 · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = 正在建立有聲書
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = 整本書的有聲書已就緒：{ $size }。按閱讀器中的聆聽按鈕即可播放。
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = 《{ $title }》的有聲書已就緒：{ $size }。從它的書籍頁面打開閱讀器，按聆聽按鈕即可播放。
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = 《{ $title }》的有聲書未建立。{ $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = 只能在 { -brand-name } 中播放，無法在其他應用程式中播放。
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = 有聲書只能以 { $voice } 播放。使用其他語音朗讀時不會使用有聲書。
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = 朗讀語音：{ $voice }
# What a screen reader hears of that line: the voice, named as a voice ("Read by Heart"
# sounded like "by heart") with its spoken name ("Heart, American, Natural"), and if the
# book has no voice of its own, "(Automatic)" after the voice that Automatic picked, as
# Edit details says. The menu shows "Read by".
listen-voice-spoken = 語音：{ $voice }
listen-voice-automatic-spoken = 語音：{ $voice }（自動）
# The name of the item "Create audiobook" for a screen reader: its label (`$label`) and its
# second line (`$line`) in one name, as the other items of the menu say theirs.
listen-create-audiobook-spoken = { $label }，{ $line }
# The line under "Create audiobook" if no voice of the language of the book is ready.
listen-first-download-voice = 請先在設定中下載語音
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = 建立有聲書⋯
listen-create-audiobook = 建立有聲書
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = 要移除《{ $title }》的有聲書嗎？
listen-audiobook-remove-text = { $system ->
    [mac] 有聲書的 { $size } 將從這台 Mac 上移除。你可以再次建立。
   *[other] 有聲書的 { $size } 將從這台電腦上移除。你可以再次建立。
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = 停止
listen-audiobook-listen = 在閱讀器中聆聽
listen-audiobook-remove = 移除⋯
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = 移除有聲書
listen-audiobook-alert-cancel = 取消
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = 建立有聲書
listen-voice-sheet-note = { -brand-name } 會預先用這個語音朗讀整本書，因此閱讀器中的聆聽按鈕會立即播放，離線時也可以。有聲書只能在 { -brand-name } 中播放。這本書在閱讀器中也使用這個語音。
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = { -brand-name } 會預先用這個語音朗讀整本書，因此閱讀器中的聆聽按鈕會立即播放，離線時也可以。有聲書只能在 { -brand-name } 中播放。這本書在閱讀器中也使用這個語音。使用其他語音會重新開始建立有聲書，以 { $voice } 建立的 { $percent }% 將會移除。
listen-voice-sheet-other = 其他語音：設定 › 閱讀 › 聆聽。
listen-voice-sheet-cancel = 取消
listen-voice-sheet-create = 建立有聲書
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }。朗讀有聲書的語音。這本書在閱讀器中也使用這個語音。有聲書包含整本書。方向鍵可選擇語音。其他語音：設定 › 閱讀 › 聆聽。
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = 以勾選的語音建立整本書的有聲書。

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = 停止
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = 要移除 { $size } 嗎？
listen-picker-cancel = 取消
listen-picker-remove = 移除
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] 移除自然語音⋯
   *[standard] 移除標準語音⋯
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = 移除 { $voice }⋯
# The mark of a group whose download is ready.
listen-picker-ready = 已就緒
# The tooltip of the play button of a voice.
listen-picker-stop-sample = 停止試聽
listen-picker-play-sample = 播放試聽
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = 停止 { $voice } 的試聽
listen-picker-play-sample-spoken = 播放 { $voice } 的試聽
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }，{ $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = 尚未下載。Tab 可前往它的下載按鈕。
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = 下載 { $voice }，{ $size }
listen-picker-try-again-voice-spoken = 重試下載 { $voice }
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = { $language }書籍使用 { $voice }，{ $accent }，除非某本書有自己的語音。
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = 還沒有已就緒的{ $language }語音。
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = 上下方向鍵可在語音之間移動，空白鍵可選擇語音。語音前面的按鈕會播放它的試聽。
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = 在你於這裡選擇語音之前，採用其他拼寫的書籍會使用符合其口音的語音。
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = 自然語音：只需下載一次，{ $size }，也會加入{ $languages }
listen-picker-natural-alone-spoken = 自然語音：只需下載一次，{ $size }
listen-picker-standard-spoken = 標準語音：每個語音 { $sizes }
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = 自然語音：已就緒
listen-picker-done = 完成
