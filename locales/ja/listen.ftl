listen-narration = ナレーション
listen-narration-source = 本に収録
listen-narration-line = ナレーション · 本に収録
listen-narration-spoken = ナレーション、本に収録
listen-voice-name-spoken = { $voice }、{ $accent }、{ $quality }
listen-voice-automatic = { $voice }（自動）

listen-getting-ready = 準備中 · { $percent }%
listen-download = ダウンロード
listen-try-again = 再試行
listen-no-voices = { $language }の音声はまだありません。
listen-credit = { $voices }：{ $source }、ライセンス{ " " }
listen-credit-end = 。
listen-picker-title = { $language }の音声
listen-picker-note = { $language }の本には、チェックの付いた音声が使われます。本ごとの音声は「詳細を編集」で設定できます。
listen-picker-note-book = { $language }の本には、チェックの付いた音声が使われます。「{ $title }」も同じです。本ごとの音声は「詳細を編集」で設定できます。
listen-picker-note-own-voice = { $language }の本には、チェックの付いた音声が使われます。「{ $title }」には本ごとの音声{ $voice }が設定されています：プレーヤーの音声メニューで変更してください。
listen-picker-voice-reads = 現在、「{ $title }」は{ $voice }が読み上げています。
listen-picker-narration-plays = 「{ $title }」では、本に付属のナレーションが再生されます。
listen-natural-note = { $size } · { $languages }も追加されます
listen-standard-note = 音声ごとに{ $sizes }
listen-prepares-ahead = { $system ->
    [mac] このMacでは遅め：準備中に一時停止することがあります
   *[other] このコンピューターでは遅め：準備中に一時停止することがあります
}
listen-speak-note = { $system ->
    [mac] 本はこのMacで読み上げられます。ネットワークは使用しません。
   *[other] 本はこのコンピューターで読み上げられます。ネットワークは使用しません。
}
listen-words-note = 調べた単語にもこれらの音声が使われます。音声がない場合は、システムの音声が使われます。ドイツ語の単語や短い語句には、常にシステムの音声が使われます。

listen-chapter-left-under-minute = 章の残り1分未満
listen-chapter-left-hours = 章の残り{ $hours }時間{ $minutes }分
listen-chapter-left-minutes = 章の残り{ $minutes }分
listen-preparing = 音声を準備中…
listen-offer-title = { $quality ->
    [natural] { $language }のナチュラル音声で聴きますか？
   *[standard] { $language }の標準音声で聴きますか？
}
listen-offer-note = { $system ->
    [mac] このMacで読み上げます。ネットワークは使用しません。
   *[other] このコンピューターで読み上げます。ネットワークは使用しません。
}
listen-offer-note-adds = { $system ->
    [mac] このMacで読み上げます。ネットワークは使用しません。{ $languages }も追加されます。
   *[other] このコンピューターで読み上げます。ネットワークは使用しません。{ $languages }も追加されます。
}
listen-downloading-title = { $quality ->
    [natural] { $language }のナチュラル音声をダウンロード中
   *[standard] { $language }の標準音声をダウンロード中
}

listen-audiobook-creating = オーディオブックを作成中 · { $percent }%
listen-audiobook-starting = 開始中…
listen-audiobook-left-hours = 残り約{ $hours }時間
listen-audiobook-left-minutes = 残り約{ $minutes }分
listen-audiobook-stopped = { $percent ->
    [0] オーディオブックは冒頭付近で停止中
   *[other] オーディオブックは{ $percent }%で停止中
}
listen-audiobook-stopped-note = ここまでに作成したオーディオは保持されます。
listen-audiobook-continue = 続行
listen-audiobook-ready = オーディオブックの準備完了 · { $size }
listen-audiobook-creating-spoken = オーディオブックを作成中
listen-audiobook-ready-spoken = 本全体のオーディオブックの準備ができました：{ $size }。リーダーの「聴く」ボタンで再生します。
listen-audiobook-ready-of = 「{ $title }」のオーディオブックの準備ができました：{ $size }。その本のページから開くリーダーの「聴く」ボタンで再生します。
listen-audiobook-failed-of = 「{ $title }」のオーディオブックは作成されませんでした。{ $reason }
listen-audiobook-ready-note = { -brand-name }でのみ再生でき、ほかのアプリでは再生できません。
listen-audiobook-voice-note = オーディオブックは{ $voice }でのみ再生されます。別の音声では、オーディオブックを使わずに読み上げます。
listen-read-by = 読み上げ：{ $voice }
listen-voice-spoken = 音声：{ $voice }
listen-voice-automatic-spoken = 音声：{ $voice }（自動）
listen-create-audiobook-spoken = { $label }、{ $line }
listen-first-download-voice = まず設定で音声をダウンロードしてください
listen-create-audiobook-ask = オーディオブックを作成…
listen-create-audiobook = オーディオブックを作成
listen-audiobook-remove-title = 「{ $title }」のオーディオブックを取り除きますか？
listen-audiobook-remove-text = { $system ->
    [mac] { $size }がこのMacから削除されます。オーディオブックはもう一度作成できます。
   *[other] { $size }がこのコンピューターから削除されます。オーディオブックはもう一度作成できます。
}
listen-audiobook-stop = 停止
listen-audiobook-listen = リーダーで聴く
listen-audiobook-remove = 取り除く…
listen-audiobook-alert-remove = オーディオブックを取り除く
listen-audiobook-alert-cancel = キャンセル
listen-voice-sheet-title = オーディオブックを作成
listen-voice-sheet-note = { -brand-name }がこの音声で本全体を前もって読み上げておくので、リーダーの「聴く」はすぐに、オフラインでも再生されます。オーディオブックは{ -brand-name }でのみ再生できます。この本はリーダーでもこの音声を使います。
listen-voice-sheet-note-kept = { -brand-name }がこの音声で本全体を前もって読み上げておくので、リーダーの「聴く」はすぐに、オフラインでも再生されます。オーディオブックは{ -brand-name }でのみ再生できます。この本はリーダーでもこの音声を使います。別の音声を選ぶとオーディオブックは最初から作り直しになり、{ $voice }で作成済みの{ $percent }%は失われます。
listen-voice-sheet-other = ほかの音声：設定 › 読書 › 聴⁠く
listen-voice-sheet-cancel = キャンセル
listen-voice-sheet-create = オーディオブックを作成
listen-voice-sheet-spoken = { $book }。オーディオブックを読み上げる音声です。この本はリーダーでもこの音声を使います。オーディオブックには本全体が入ります。矢印キーで音声を選択します。ほかの音声：設定 › 読書 › 聴く。
listen-voice-sheet-create-spoken = チェックの付いた音声で、本全体のオーディオブックを作成します。

listen-picker-stop = 停止
listen-picker-remove-ask = { $size }を削除しますか？
listen-picker-cancel = キャンセル
listen-picker-remove = 削除
listen-picker-remove-group = { $quality ->
    [natural] ナチュラル音声を削除…
   *[standard] 標準音声を削除…
}
listen-picker-remove-voice = { $voice }を削除…
listen-voices-not-removed = 音声は削除されませんでした。{ $reason }
listen-language-not-added = 言語は追加されませんでした。{ $reason }
listen-audiobook-not-removed = オーディオブックは取り除かれませんでした。{ $reason }
listen-picker-ready = 準備完了
listen-picker-stop-sample = サンプルを停止
listen-picker-play-sample = サンプルを再生
listen-picker-stop-sample-spoken = { $voice }のサンプルを停止
listen-picker-play-sample-spoken = { $voice }のサンプルを再生
listen-picker-voice-spoken = { $voice }、{ $accent }
listen-picker-voice-not-ready = まだダウンロードされていません。Tabキーで「ダウンロード」ボタンに移動します。
listen-picker-download-voice-spoken = { $voice }をダウンロード、{ $size }
listen-picker-try-again-voice-spoken = { $voice }のダウンロードを再試行
listen-picker-note-spoken = 本ごとの音声がない場合、{ $language }の本には{ $voice }、{ $accent }が使われます。
listen-picker-note-none-spoken = { $language }の音声はまだ準備できていません。
listen-picker-keys-spoken = 上下の矢印キーで音声から音声へ移動し、Spaceキーで選択します。音声の前のボタンでサンプルを再生します。
listen-picker-automatic-spoken = ここで音声を選択するまでは、別のつづりの本にはそのつづりのアクセントの音声が使われます。
listen-picker-natural-spoken = ナチュラル音声：{ $size }を1回でダウンロードすると、{ $languages }も追加されます
listen-picker-natural-alone-spoken = ナチュラル音声：{ $size }を1回でダウンロード
listen-picker-standard-spoken = 標準音声：音声ごとに{ $sizes }
listen-picker-natural-ready-spoken = ナチュラル音声：準備完了
listen-picker-done = 完了
listen-audiobook-not-made = オーディオブックは作成されませんでした。{ $reason }
listen-audiobook-not-stopped = オーディオブックの作成は停止されませんでした。{ $reason }
listen-audiobook-not-loaded = { -brand-name }はオーディオブックを確認できませんでした。{ $reason }
listen-sample-not-played = サンプルは再生されませんでした。{ $reason }
listen-sample-not-stopped = サンプルは停止されませんでした。{ $reason }
listen-voices-not-loaded = 音声を読み込めませんでした。{ $reason }
