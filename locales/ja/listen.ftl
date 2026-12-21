## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = ナレーション
# The note beside "Narration" in the voice menu.
listen-narration-source = 本に収録
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = ナレーション · 本に収録
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = ナレーション、本に収録
# What a screen reader hears of a voice: its name, its accent, and its quality ("Emma,
# British, Natural"). The chip of the player bar shows "Emma · Natural", and the voice menu
# shows the name and the accent: the spoken name is the same everywhere.
listen-voice-name-spoken = { $voice }、{ $accent }、{ $quality }
# What a screen reader hears of the voice chip of the player bar and of its item in the
# voice menu if the book has no voice of its own: the voice that Automatic picked ("Heart,
# American, Natural"). The chip shows only the voice.
listen-voice-automatic = { $voice }（自動）

## Settings › Reading › Listen, the voice picker, and the credits (design/quire/SettingsSpeak.dc.html,
## design/quire/SettingsSpeakPicker.dc.html).

# The line of a download that the app makes ready after its bytes arrived. The code puts
# the quality of the voice and its separator before it ("Natural · ").
listen-getting-ready = 準備中 · { $percent }%
# The button of a download that has not started, and of a download that failed.
listen-download = ダウンロード
listen-try-again = 再試行
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = { $language }の音声はまだありません。
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices }：{ $source }、ライセンス{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = 。
# The title of the voice picker of a language.
listen-picker-title = { $language }の音声
listen-picker-note = { $language }の本には、チェックの付いた音声が使われます。本ごとの音声は「詳細を編集」で設定できます。
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too (design/quire/ReaderVoicePicker.dc.html).
listen-picker-note-book = { $language }の本には、チェックの付いた音声が使われます。「{ $title }」も同じです。本ごとの音声は「詳細を編集」で設定できます。
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = { $language }の本には、チェックの付いた音声が使われます。「{ $title }」には本ごとの音声{ $voice }が設定されています：プレーヤーの音声メニューで変更してください。
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · { $languages }も追加されます
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = 音声ごとに{ $sizes }
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] このMacでは遅め：準備中に一時停止することがあります
   *[other] このコンピューターでは遅め：準備中に一時停止することがあります
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] 本はこのMacで読み上げられます。ネットワークは使用しません。
   *[other] 本はこのコンピューターで読み上げられます。ネットワークは使用しません。
}
# The note on looked-up words under the list.
listen-words-note = 調べた単語にもこれらの音声が使われます。音声がない場合は、システムの音声が使われます。

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = 章の残り1分未満
listen-chapter-left-hours = 章の残り{ $hours }時間{ $minutes }分
listen-chapter-left-minutes = 章の残り{ $minutes }分
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = 音声を準備中…
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] { $language }のナチュラル音声で聴きますか？
   *[standard] { $language }の標準音声で聴きますか？
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] このMacで読み上げます。ネットワークは使用しません。
   *[other] このコンピューターで読み上げます。ネットワークは使用しません。
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] このMacで読み上げます。ネットワークは使用しません。{ $languages }も追加されます。
   *[other] このコンピューターで読み上げます。ネットワークは使用しません。{ $languages }も追加されます。
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] { $language }のナチュラル音声をダウンロード中
   *[standard] { $language }の標準音声をダウンロード中
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = オーディオブックを作成中 · { $percent }%
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = 開始中…
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = 残り約{ $hours }時間
listen-audiobook-left-minutes = 残り約{ $minutes }分
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] オーディオブックは冒頭付近で停止中
   *[other] オーディオブックは{ $percent }%で停止中
}
# The muted line under it.
listen-audiobook-stopped-note = ここまでに作成したオーディオは保持されます。
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = 続行
listen-audiobook-ready = オーディオブックの準備完了 · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = オーディオブックを作成中
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = 本全体のオーディオブックの準備ができました：{ $size }。リーダーの「聴く」ボタンで再生します。
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = 「{ $title }」のオーディオブックの準備ができました：{ $size }。その本のページから開くリーダーの「聴く」ボタンで再生します。
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = 「{ $title }」のオーディオブックは作成されませんでした。{ $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = { -brand-name }でのみ再生でき、ほかのアプリでは再生できません。
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = オーディオブックは{ $voice }でのみ再生されます。別の音声では、オーディオブックを使わずに読み上げます。
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = 読み上げ：{ $voice }
# What a screen reader hears of that line: the voice, named as a voice ("Read by Heart"
# sounded like "by heart") with its spoken name ("Heart, American, Natural"), and if the
# book has no voice of its own, "(Automatic)" after the voice that Automatic picked, as
# Edit details says. The menu shows "Read by".
listen-voice-spoken = 音声：{ $voice }
listen-voice-automatic-spoken = 音声：{ $voice }（自動）
# The name of the item "Create audiobook" for a screen reader: its label (`$label`) and its
# second line (`$line`) in one name, as the other items of the menu say theirs.
listen-create-audiobook-spoken = { $label }、{ $line }
# The line under "Create audiobook" if no voice of the language of the book is ready.
listen-first-download-voice = まず設定で音声をダウンロードしてください
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = オーディオブックを作成…
listen-create-audiobook = オーディオブックを作成
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = 「{ $title }」のオーディオブックを取り除きますか？
listen-audiobook-remove-text = { $system ->
    [mac] { $size }がこのMacから削除されます。オーディオブックはもう一度作成できます。
   *[other] { $size }がこのコンピューターから削除されます。オーディオブックはもう一度作成できます。
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = 停止
listen-audiobook-listen = リーダーで聴く
listen-audiobook-remove = 取り除く…
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = オーディオブックを取り除く
listen-audiobook-alert-cancel = キャンセル
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = オーディオブックを作成
listen-voice-sheet-note = { -brand-name }がこの音声で本全体を前もって読み上げておくので、リーダーの「聴く」はすぐに、オフラインでも再生されます。オーディオブックは{ -brand-name }でのみ再生できます。この本はリーダーでもこの音声を使います。
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = { -brand-name }がこの音声で本全体を前もって読み上げておくので、リーダーの「聴く」はすぐに、オフラインでも再生されます。オーディオブックは{ -brand-name }でのみ再生できます。この本はリーダーでもこの音声を使います。別の音声を選ぶとオーディオブックは最初から作り直しになり、{ $voice }で作成済みの{ $percent }%は失われます。
listen-voice-sheet-other = ほかの音声：設定 › 読書 › 聴⁠く
listen-voice-sheet-cancel = キャンセル
listen-voice-sheet-create = オーディオブックを作成
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }。オーディオブックを読み上げる音声です。この本はリーダーでもこの音声を使います。オーディオブックには本全体が入ります。矢印キーで音声を選択します。ほかの音声：設定 › 読書 › 聴く。
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = チェックの付いた音声で、本全体のオーディオブックを作成します。

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = 停止
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = { $size }を削除しますか？
listen-picker-cancel = キャンセル
listen-picker-remove = 削除
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] ナチュラル音声を削除…
   *[standard] 標準音声を削除…
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = { $voice }を削除…
# The mark of a group whose download is ready.
listen-picker-ready = 準備完了
# The tooltip of the play button of a voice.
listen-picker-stop-sample = サンプルを停止
listen-picker-play-sample = サンプルを再生
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = { $voice }のサンプルを停止
listen-picker-play-sample-spoken = { $voice }のサンプルを再生
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }、{ $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = まだダウンロードされていません。Tabキーで「ダウンロード」ボタンに移動します。
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = { $voice }をダウンロード、{ $size }
listen-picker-try-again-voice-spoken = { $voice }のダウンロードを再試行
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = 本ごとの音声がない場合、{ $language }の本には{ $voice }、{ $accent }が使われます。
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = { $language }の音声はまだ準備できていません。
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = 上下の矢印キーで音声から音声へ移動し、Spaceキーで選択します。音声の前のボタンでサンプルを再生します。
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = ここで音声を選択するまでは、別のつづりの本にはそのつづりのアクセントの音声が使われます。
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = ナチュラル音声：{ $size }を1回でダウンロードすると、{ $languages }も追加されます
listen-picker-natural-alone-spoken = ナチュラル音声：{ $size }を1回でダウンロード
listen-picker-standard-spoken = 標準音声：音声ごとに{ $sizes }
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = ナチュラル音声：準備完了
listen-picker-done = 完了
