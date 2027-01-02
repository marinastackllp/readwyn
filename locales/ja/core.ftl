core-download-stopped = ダウンロードが停止しました：{ $reason }。
core-download-unreachable = { $system ->
    [mac] このMacからサーバーに接続できませんでした
   *[other] このコンピューターからサーバーに接続できませんでした
}
core-download-busy = サーバーが混み合っています。1分後にもう一度お試しください
core-download-server-answered = サーバーからファイルを取得できませんでした。後でもう一度お試しください
core-download-not-written = このコンピューターにファイルを書き込めません
core-download-not-read = ダウンロードしたファイルを読み込めません
core-download-not-kept = ダウンロードしたファイルを保存できません
core-download-lost = 接続が切れました
core-download-too-large = { $what ->
    [icon] サーバーから届いたデータがアイコンのサイズを超えています
    [materials] サーバーから届いたデータが素材のサイズを超えています
    [font] サーバーから届いたデータがフォントのサイズを超えています
    [voice] サーバーから届いたデータが音声のサイズを超えています
   *[dictionary] サーバーから届いたデータが辞書のサイズを超えています
}
core-download-not-expected = ダウンロードしたファイルが想定と異なります。もう一度ダウンロードをお試しください。
core-download-cannot-start = ダウンロードを開始できませんでした。ほかのアプリを終了してから、もう一度お試しください。
core-icon-gone = このアイコンはサーバーにもうありません。{ -brand-name }をアップデートしてから、もう一度お試しください。
core-materials-gone = この素材はサーバーにもうありません。{ -brand-name }をアップデートしてから、もう一度お試しください。
core-script-font-gone = このフォントはサーバーにもうありません。{ -brand-name }をアップデートしてから、もう一度お試しください。
core-voice-gone = この音声はサーバーにもうありません。{ -brand-name }をアップデートしてから、もう一度お試しください。
core-dictionary-gone = この辞書はサーバーにもうありません。{ -brand-name }をアップデートしてから、もう一度お試しください。

core-icon-helper-not-made = このアクセントカラーのアイコンを設定できませんでした。もう一度お試しください。
core-icon-no-program = { -brand-name }の一部が見つからないため、このアクセントカラーのアイコンを設定できません。{ -brand-name }をもう一度インストールしてください。
core-icon-stopped = 停止されました
core-icon-of-the-app = { $accent }にはダウンロードするアイコンがありません：アプリのアイコンです。

core-dictionary-not-found = { $system ->
    [mac] このMacに辞書「{ $name }」がありません。別の辞書を選択してください。
   *[other] このコンピューターに辞書「{ $name }」がありません。別の辞書を選択してください。
}
core-dictionary-no-download = { $system ->
    [mac] { $name }はこのMacにあるため、ダウンロードは不要です。
   *[other] { $name }はこのコンピューターにあるため、ダウンロードは不要です。
}
core-dictionary-not-removed = { $name }は削除されませんでした。もう一度お試しください。

core-materials-no-tier = 3Dライブラリのサイズ「{ $id }」がありません。
core-materials-not-removed = 素材は削除されませんでした。もう一度お試しください。
core-script-font-not-removed = フォントは削除されませんでした。もう一度お試しください。

core-voice-not-found = 音声「{ $voice }」がありません。別の音声を選択してください。
core-voice-language-needed = 言語が必要です。
core-voice-other-language = { $voice }はこの言語に対応していません。
core-voices-not-removed = 音声は削除されませんでした。もう一度お試しください。
core-voice-did-not-load = 音声を読み込めませんでした。別の音声を選択してください。
core-voice-no-sample = { $voice }にはまだサンプルがありません。
core-voice-none-for-book = このコンピューターには、この本の言語の音声がありません。
core-audiobook-cannot-start = オーディオブックの作成を開始できませんでした。ほかのアプリを終了してから、もう一度お試しください。
core-audiobook-not-removed = オーディオブックは取り除かれませんでした。もう一度お試しください。

core-not-a-book-file = EPUB、MOBI、PDF、OEB、コミックのいずれのファイルでもありません
core-file-does-not-read = ファイルが破損しているか、本の全体ではありません
core-file-protected = ファイルにコピープロテクトがあるため、{ -brand-name }では開けません
core-file-needs-password = ファイルを開くにはパスワードが必要なため、{ -brand-name }では開けません
core-file-changed-while-added = 追加中にファイルが変更されました。ファイルをもう一度追加してください
core-reader-failed = ファイルを読み込めません：このファイルの読み込み処理が失敗しました
core-format-already = この本にはすでに{ $format }ファイルがあります。
core-no-book-file = { $title }には本のファイルがありません
core-no-text-to-count = この本には数えるテキストがありません。語数とページ数は元のままです。
core-book-gone = この本はもうライブラリにありません。別の本を選択してください。
core-highlight-gone = このハイライトはもう本にありません。別のハイライトを選択してください。
core-page-too-large = ページが大きすぎて表示できません：{ $width }×{ $height }ピクセル。ページをめくって読み進めてください。
core-page-damaged = このページは壊れているか、画像ではありません。ページをめくって読み進めてください。
core-page-too-complex = このページは複雑すぎて表示できません。ページをめくって読み進めてください。
core-page-names-files = このページはコミックの外にあるファイルを使用しているため、表示されません。ページをめくって読み進めてください。
core-book-needs-title = 本にはタイトルが必要です。
core-cover-not-image = 表紙がJPEG、PNG、GIFのいずれの画像でもありません。別の画像を選択してください。
core-cover-no-font = { -brand-name }は表紙のテキストに使えるフォントを見つけられませんでした。別の画像を選択してください。
core-file-has-no-cover = 本のファイルに表紙がありません。
core-bookmark-too-long = ブックマークのテキストが長すぎます。短いテキストにしてください。

core-covers-select-books = 表紙を探す本を選択してください。
core-covers-wait = 表紙が見つかるまでお待ちください。
core-no-metadata-source = メタデータの提供元がありません。
core-details-wait = 詳細が見つかるまでお待ちください。

core-no-access = macOSが{ -brand-name }に{ $folder }へのアクセスを許可しませんでした。もう一度フォルダーを選択してください。
core-command-line-no-access = { -brand-name }は{ $folder }にアクセスできません。設定 › ライブラリ › コマンドラインでフォルダーを許可してから、もう一度お試しください。

core-device-id-unreadable = { -brand-name }は、ファイル.readwyn/device-idにあるこの電子書籍リーダーのIDを読み取れません。新しいバージョンの{ -brand-name }が書き込んだか、ファイルが壊れている可能性があります。{ -brand-name }はファイルをそのまま残し、電子書籍リーダーには書き込みません。{ -brand-name }をアップデートするか、ファイルを削除して電子書籍リーダーを新しいデバイスにしてください。
core-sync-state-unread = 未読
core-sync-state-reading = 読書中
core-sync-state-finished = 読了
core-sync-minutes = { $minutes }分
core-sync-hours = { $hours }時間
core-sync-hours-minutes = { $hours }時間{ $minutes }分
core-sync-time-and-seconds = { $time }{ $seconds }秒
core-sync-progress-read-on = { $progress } · { $date }に読書
core-sync-kobo-product = Kobo（製品{ $product }）
core-sync-no-place = デバイス上のコピーにハイライトの位置がありません（{ $reason }）。
core-sync-progress-stays = 進捗は{ -brand-name }に残ります。{ $reason }
core-sync-no-epub = ライブラリにこの本のEPUBがありません
core-sync-highlight-in-another-copy = ハイライトはデバイス上の別のコピーにあります
core-sync-no-highlights-kindle = ハイライトはKindleに送られません
core-sync-out-of-date = このプレビューは古くなっています。同期をもう一度開いてください。
core-sync-other-device = 別のデバイスが接続されています。同期をもう一度開いてください。
core-sync-kobo-adding-files = { $count ->
   *[other] { $maker }はまだ{ $count }冊の本（{ $files }）を追加中です。{ $maker }を取り出し、追加が終わるのを待ってから、もう一度接続してください。
}
core-sync-send-first = デバイスにありません。先に本のページから送信してください。
core-sync-not-in-library = このライブラリにありません。
core-sync-words-left-out = デバイス上の単語帳の単語を読み取れないため、この同期では除外します。同期のほかの部分は続行します。
core-sync-highlights-left-out = デバイス上のハイライトを読み取れないため、この同期では除外します。同期のほかの部分は続行します。
core-sync-ratings-left-out = デバイス上の評価を読み取れないため、この同期では除外します。同期のほかの部分は続行します。
core-sync-collections-left-out = デバイス上のコレクションを読み取れないため、この同期では除外します。同期のほかの部分は続行します。
core-sync-highlights-of-another-book = デバイス上の一部のハイライトは、この本のものか別の本のものか判別できないため、この同期では除外します。同期のほかの部分は続行します。
core-sync-highlights-not-written = デバイス上のハイライトを安全に変更できないため、この同期ではその変更を除外します。同期のほかの部分は続行します。
core-sync-ratings-not-written = デバイス上の評価を安全に変更できないため、この同期ではその変更を除外します。同期のほかの部分は続行します。
core-sync-reading-not-written = デバイス上の読書の進捗を安全に変更できないため、この同期ではその変更を除外します。同期のほかの部分は続行します。
core-sync-collections-not-written = デバイス上のコレクションを安全に変更できないため、この同期ではその変更を除外します。同期のほかの部分は続行します。
core-sync-words-not-written = デバイス上の単語帳の単語を安全に変更できないため、この同期ではその変更を除外します。同期のほかの部分は続行します。
core-sync-highlight-too-long = デバイス上のハイライトまたはメモが長すぎて同期できないため、この同期では除外します。同期のほかの部分は続行します。
core-device-not-ejected = デバイスを取り出せませんでした。しばらく待ってから、もう一度お試しください。
core-device-in-use = デバイスを取り出せませんでした：ほかのプログラムが使用しています。そのプログラムを閉じてから、もう一度お試しください。
core-device-eject-timed-out = 時間内にデバイスを取り出せませんでした。もう一度お試しください。
core-device-unknown = このデバイスを認識しているライブラリはありません。
core-device-not-renamed = ライブラリ「{ $library }」に変更を保存できないため、電子書籍リーダーの名前は変更されませんでした。{ $reason }
core-device-not-forgotten = ライブラリ「{ $library }」に変更を保存できないため、電子書籍リーダーの登録は解除されませんでした。{ $reason }
core-device-name = デバイス
core-device-book-not-there = この本はデバイスにありません。もう一度同期して、デバイスの本を表示してください。
core-device-not-connected = デバイスが接続されていません。接続してから、もう一度お試しください。
core-backup-not-found = この名前のバックアップはありません。別のバックアップを選択してください。
core-backup-other-kind = このバックアップは別の種類の電子書籍リーダーのものです。この電子書籍リーダーのバックアップを選択してください。
core-backup-other-device = このバックアップは別の電子書籍リーダーのものです。この電子書籍リーダーのバックアップを選択してください。
core-kindle-converter-failed = この本でコンバーターが失敗しました
core-kindle-no-comics = Kindleはコミックに対応していません
core-book-no-epub = この本にはEPUBファイルがありません
core-kindle-link-out = デバイス上の本のフォルダーが、デバイスの外へのリンクになっています
core-tolino-no-comics = Tolinoはコミックに対応していません
core-tolino-no-file = Tolinoが読めるのはEPUB、PDF、TXTですが、この本にはEPUBファイルもPDFファイルもありません
core-sync-tolino-no-place = { $count ->
   *[other] { $count }件のハイライトのマークされたテキストが本の中で1か所に特定できないため、これらのハイライトは本の中の位置なしで取り込まれます。
}
core-sync-tolino-unknown-entries = { $count ->
   *[other] notes.txtの{ $count }件の項目は{ -brand-name }が認識できない形式のため、この同期では除外されます。
}
core-sync-tolino-no-book = { $count ->
   *[other] notes.txtの{ $count }件のハイライトは、{ -brand-name }がTolinoで見つけられない本のものであるため、この同期では除外されます。
}

core-tolino-lacks-model = Tolinoのストレージには、モデル名が記録されていません。
core-tolino-lacks-firmware = このTolinoは、ファームウェアのバージョンをストレージに書き込みません。
core-tolino-lacks-progress = Tolinoは進捗をデバイス内部のデータベースに保存しており、コンピューターからはアクセスできません。
core-tolino-lacks-status = Tolinoは読書ステータスをデバイス内部に保存しており、コンピューターからはアクセスできません。
core-tolino-lacks-rating = Tolinoには、コンピューターからアクセスできる評価が保存されません。
core-tolino-lacks-time = Tolinoには、コンピューターからアクセスできる読書時間が保存されません。
core-tolino-lacks-colours = Tolinoのファイルnotes.txtには色の情報がありません。ハイライトは黄色で取り込まれ、{ -brand-name }で設定した色はそのまま残ります。
core-tolino-lacks-deletions = ファイルnotes.txtは追記されるだけです：Tolinoで削除したハイライトもファイルに残るため、{ -brand-name }にも残ります。
core-tolino-lacks-highlights-to-device = Tolinoはハイライトをデバイス内部に保存しています。コンピューターから読めるのは、notes.txtにあるそのコピーだけです。
core-tolino-lacks-words = Tolinoには、コンピューターからアクセスできる保存した単語の一覧がありません。
core-tolino-lacks-collections = Tolinoはコレクションをデバイス内部に保存しています。本棚の本を送信すると、その本棚のフォルダーに入り、Tolinoがそのフォルダーからコレクションを作成します。
core-tolino-lacks-collections-old = Tolinoはコレクションをデバイス内部に保存しており、このファームウェアはフォルダーからコレクションを作成しません。送信した本はフォルダーBooksに入ります。
core-tolino-lacks-collections-unknown = Tolinoはコレクションをデバイス内部に保存しています。このTolinoはファームウェアのバージョンを示さないため、送信した本は、どのファームウェアでも見つけられるフォルダーBooksに入ります。

core-word-not-in-library = この単語を調べた本「{ $title }」は、このライブラリにありません。
core-word-book-not-on-device = この単語を調べた本はデバイスにありません。
core-word-book-no-readable-file = この単語を調べた本「{ $title }」には、{ -brand-name }が読めるファイルがデバイスにありません。
core-word-other-library = この単語を調べた本は別のライブラリにあります。
core-word-title-not-on-device = この単語を調べた本「{ $title }」は、デバイスにありません。
core-word-no-book = この単語を調べた本は{ -brand-name }にありません。

core-health-missing = { $fields }なし
core-health-small-cover = 表紙の高さが{ $height }ピクセルです
core-health-isbn = { $why ->
    [digit] ISBN { $isbn }のチェックディジットが正しくありません
    [number] ISBN { $isbn }の本は存在しません
   *[length] ISBN { $isbn }の桁数が正しくありません
}
core-health-series-in-title = タイトル内の「{ $part }」
core-health-title-case = { $case ->
    [upper] タイトルがすべて大文字
   *[lower] タイトルがすべて小文字
}
core-health-author-case = { $case ->
    [upper] 著者名がすべて大文字：{ $author }
   *[lower] 著者名がすべて小文字：{ $author }
}
core-health-more-problems = { $more ->
   *[other] { $first }ほかに{ $more }件の問題があります。
}
core-health-drm = EPUBに、フォント以外の暗号化されたファイルがあります
core-selection-nothing-missing = 選択した本には、クリーンアップの対象の詳細がすべてそろっています。
core-health-series-gap-one = { $series }：{ $number }作目がありません
core-health-series-gap = { $series }：{ $first }～{ $last }作目がありません
core-health-series-same = { $series }の{ $number }作目（「{ $title }」も同じ番号）
core-health-series-order = { $number }作目は{ $year }年に出ており、{ $before }作目（{ $before_year }年）より前です
core-health-spelling = 「{ $name }」、別の表記は「{ $main }」
core-health-epub-not-open = EPUBを開けません：ファイルが破損しています。
core-blob-not-a-file = 本のファイルが、ファイルではなくリンク、パイプ、またはデバイスです。{ -brand-name }はこれを読み取りません。本をそのファイルからもう一度追加してください。
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Open Libraryの版{ $id }
core-health-same-text = 本のテキストが一致
core-health-same-volume = シリーズ、番号、巻が同じ
core-health-same-work = Open Libraryの作品{ $id }
core-health-same-title = タイトルと著者が同じ
core-health-same-file = 同じファイル
core-health-merge-progress-changed = コピーの進捗がプレビューの後に変更されました。「コピーを結合…」をもう一度開いてください。
core-health-merge-comic-and-text = コミックとテキストの本は結合できません。それぞれ別の本のまま残ります。コミックどうし、またはテキストの本どうしだけを結合してください。
core-health-series-book = { $series }、{ $number }作目
core-health-changed-since-preview = 「{ $title }」はプレビューの後に変更されました。診断項目をもう一度開いてください。
core-health-title-needed = 本にはタイトルが必要です

core-first-library = マイライブラリ
core-library-exists = 「{ $name }」という名前のライブラリがすでにあります。
core-library-newer = このライブラリは新しいバージョンの{ -brand-name }で作成されました。開くには{ -brand-name }をアップデートしてください。
core-library-damaged = このライブラリは破損しているため、{ -brand-name }で読み込めません。バックアップからライブラリのフォルダーを復元するか、別のライブラリを開いてください。
core-library-unread = { -brand-name }は、ライブラリのリストにある「{ $name }」を読み取れません。新しいバージョンの{ -brand-name }が書き込んだか、リストが壊れている可能性があります。{ -brand-name }はこの項目をそのまま残し、ほかのライブラリを開きます。
core-library-unread-nameless = { -brand-name }は、ライブラリのリストにあるライブラリの1つを読み取れません。新しいバージョンの{ -brand-name }が書き込んだか、リストが壊れている可能性があります。{ -brand-name }はこの項目をそのまま残し、ほかのライブラリを開きます。
core-file-unreadable = { -brand-name }は{ $what ->
    [server] { -brand-name }サーバーの設定
    [access] readwyn-cliが使用できるフォルダーのリスト
    [tasks] { -brand-name }が続行するタスクのリスト
    [connection] 相手のデバイスとの接続のファイル
    [devices] ペアリング済みのデバイスのリスト
    [apps] リーダーアプリのリスト
   *[other] 設定ファイルの1つ
}を読み取れません。新しいバージョンの{ -brand-name }が書き込んだか、破損している可能性があります。{ -brand-name }はそのまま残します。
core-reset-file-reads = { -brand-name }は{ $what ->
    [server] { -brand-name }サーバーの設定
    [access] readwyn-cliが使用できるフォルダーのリスト
    [tasks] { -brand-name }が続行するタスクのリスト
    [connection] 相手のデバイスとの接続のファイル
    [devices] ペアリング済みのデバイスのリスト
    [apps] リーダーアプリのリスト
   *[other] このファイル
}を読み取れるようになったため、リセットしません。
core-library-last = ライブラリが1つしかないため、削除できません。先に別のライブラリを作成してください。
core-library-folder-stays = ライブラリは削除されましたが、そのフォルダーは残っています：{ $folder }。フォルダーを手動で削除してください。
core-jobs-busy = ライブラリでインポート、容量の解放、または表紙や詳細の検索を実行中です。終わるまでお待ちください。
core-job-stopped-unexpectedly = { -brand-name }で予期しない問題が発生しました。もう一度開始してください。
core-job-no-converted-epub = 本{ $book }：変換したEPUB 3なしで、元のファイルが残ります：{ $reason }
core-job-more-warnings = { $count ->
   *[other] ほか{ $count }件の警告は表示されていません
}
core-calibre-choose-folder = calibreライブラリのフォルダーを選択してください。
core-calibre-not-a-library = { $folder }はcalibreライブラリではありません：ファイルmetadata.dbがありません。calibreライブラリのフォルダーを選択してください。
core-calibre-not-read = { $folder }を読み込めません：ファイルmetadata.dbが破損しているか、calibreのデータベースではありません。calibreでライブラリを開いて確認するか、別のフォルダーを選択してください。
core-calibre-too-large = { $folder }をインポートできません：ファイルmetadata.dbのデータが多すぎて、{ -brand-name }では読み込めません。calibreでライブラリを開いて確認するか、別のフォルダーを選択してください。
core-calibre-library-name = calibreライブラリ
core-import-stopped = インポートが途中で停止しました。もう一度開始してください。
core-call-not-run = ライブラリが一時的に使用中でした。もう一度お試しください。
core-libraries-moving = ライブラリを{ -brand-name }サーバーとの間で移動中です。しばらくしてから、もう一度お試しください。
core-image-not-image = { $what ->
    [spine] 背表紙がJPEG、PNG、GIFのいずれの画像でもありません。別の画像を選択してください。
   *[cover] 表紙がJPEG、PNG、GIFのいずれの画像でもありません。別の画像を選択してください。
}
core-image-too-large = { $what ->
    [spine] 背表紙の画像が{ $size } MBを超えています。小さい画像を選択してください。
   *[cover] 表紙の画像が{ $size } MBを超えています。小さい画像を選択してください。
}
core-no-device = デバイスが接続されていません。
core-no-source-cover = どの提供元にも、この本の表紙がありません。
core-source-no-cover = { $source }には、この本の表紙がありません。
core-source-busy = { $source }は混み合っています。数分後にもう一度お試しください。
core-source-unreachable = { -brand-name }は{ $source }に接続できませんでした。インターネット接続を確認してください。
core-source-failed = { $source }は現在応答できません。後でもう一度お試しください。
core-source-unreadable = { $source }から、{ -brand-name }が読み取れない応答が返されました。後でもう一度お試しください。
core-source-cover-unreadable = { $source }の表紙は、{ -brand-name }が使用できる画像ではありません。別の提供元の表紙を選択してください。
core-source-not-found = { $source }にはこの本の情報がありません。タイトルと著者を確認するか、別の提供元をお試しください。
core-connect-account-first = 先に{ $service }アカウントに接続してください。
core-service-unreachable = { -brand-name }は{ $service }に接続できませんでした。インターネット接続を確認してください。
core-service-busy = { $service }は混み合っています。数分後にもう一度お試しください。
core-service-failed = { $service }は現在応答できません。後でもう一度お試しください。
core-service-unreadable = { $service }から、{ -brand-name }が読み取れない応答が返されました。後でもう一度お試しください。
core-service-another-book = このライブラリの別の本が、{ $service }のこの本とすでに同期しています。
core-service-access-refused = { $service }がアクセスを拒否しました。{ $service }アカウントにもう一度接続してください。
core-service-needs-key = 先に設定 › 読書サービスで、{ $service }の開発者キーを追加してください。
core-service-key-blank = キーとシークレットを入力してください。
core-service-key-too-long = このキーまたはシークレットは、{ $service }には長すぎます。両方を確認してから、もう一度保存してください。
core-service-key-refused = { $service }はこのキーとシークレットを受け付けませんでした。両方を確認してから、もう一度保存してください。
core-goodreads-export-no-column = このファイルはGoodreadsのライブラリエクスポートではありません：「{ $column }」列がありません。「Export Library」で作成されるファイルを選択してください。
core-goodreads-export-not-csv = このファイルはGoodreadsのライブラリエクスポートではありません：CSVファイルではありません。「Export Library」で作成されるファイルを選択してください。
core-goodreads-export-too-large = このファイルはインポートするには大きすぎます：{ -brand-name }が読み込めるのは{ $size } MB、100,000冊までです。何もインポートされていません。ファイルを分割してから、各部分をインポートしてください。
core-service-progress-not-reading = 前回の同期の時点で、この本は{ $service }の「currently-reading」本棚にありませんでした。先にこの本のステータスを{ $service }と同期してください。
core-secret-store-failed = { $system ->
    [mac] { -brand-name }はこのMacのキーチェーンを使用できませんでした。キーチェーンのロックを解除するか、アクセスを許可してから、もう一度お試しください。
   *[other] { -brand-name }はこのコンピューターのシークレットストアを使用できませんでした。ロックを解除してから、もう一度お試しください。
}
core-secret-refused = macOSは、{ -brand-name }がキーチェーンのキーまたはサインイン情報を読み取ることを許可しませんでした。アクセスを許可してから、もう一度お試しください。
core-secret-not-decrypted = { -brand-name }は、このコンピューターに保存したキーまたはサインイン情報を復号できませんでした。保存されているデータは、そのまま残ります。
core-this-mac = { $system ->
    [mac] このMac
   *[other] このコンピューター
}

core-open-unreadable = { -brand-name }は「{ $name }」を開けません。ファイルが破損しているか、本ではありません。この本の別のコピーを開いてください。
core-open-protected = { -brand-name }は「{ $name }」を開けません。ファイルにコピープロテクトがあります。販売元のストアのアプリなど、このコピープロテクトに対応するアプリで開いてください。
core-open-needs-password = { -brand-name }は「{ $name }」を開けません。ファイルを開くにはパスワードが必要です。PDFビューアなど、パスワードを入力できるアプリで開いてください。
core-open-gone = 「{ $name }」はもうありません。ファイルを見つけてから、もう一度開いてください。
core-open-no-access = { -brand-name }には「{ $name }」へのアクセス権がありません。ファイルをもう一度選択して、{ -brand-name }にアクセスを許可してください。
core-open-cannot-read = { -brand-name }は「{ $name }」を読み込めません。ファイルをもう一度コピーしてから、そのコピーを開いてください。
core-open-folder = 「{ $name }」はフォルダーです。本のファイルではありません。本のファイルを選択してください。
core-open-not-a-book = 「{ $name }」は本のファイルではありません。本のファイルを選択してください。
core-open-too-large = 「{ $name }」は大きすぎて開けません：上限は{ $size } GBです。
core-reader-no-epub = { $title }にはEPUBファイルがありません
core-narration-no-part = ナレーションのこの部分は本にありません。別の場所から聴いてください。
core-narration-audio = この本のオーディオは破損しているため、再生されません。

core-omnibus-comic = 「{ $title }」はコミックです。コミックは結合も分割もできません。
core-omnibus-no-epub = 「{ $title }」にはEPUBがありません。
core-omnibus-two-books = 結合には2冊以上の本が必要です。
core-omnibus-check-entry = 新しい本の始まりになる項目にチェックを入れてください。

core-font-unreadable = { -brand-name }はこのファイルを読み込めませんでした。もう一度フォントファイルを選択してください。
core-font-damaged = このフォントファイルは破損しています。別のフォントファイルを選択してください。
core-font-exists = { -brand-name }には「{ $family }」という名前のフォントがすでにあります。
core-font-too-many = { -brand-name }にはこれ以上フォントを保存できません。先にフォントを削除してください。
core-font-not-kept = { -brand-name }はフォントを保存できませんでした。もう一度お試しください。
core-font-not-removed = { -brand-name }はフォントを削除できませんでした。もう一度お試しください。

core-smart-shelf-exists = この名前の本棚がすでにあります。
core-smart-needs-name = スマート本棚には名前が必要です。
core-smart-name-too-long = 本棚の名前が長すぎます。短い名前にしてください。
core-smart-rules-too-long = ルールが長すぎます。ルールをいくつか削除してください。
core-smart-needs-rule = スマート本棚には少なくとも1つのルールが必要です。また、各ルールをすべて入力する必要があります。
core-smart-gone = このスマート本棚はもうありません。新しいスマート本棚を作成してください。
core-smart-too-many = このライブラリにはスマート本棚が多すぎます。先にスマート本棚を削除してください。
core-smart-name-taken = この名前のスマート本棚がすでにあります。

core-spine-none = 本のファイルに背表紙の画像がありません。
core-spine-not-image = 背表紙がJPEG、PNG、GIF、TIFF、WebP、BMPのいずれの画像でもありません。別の画像を選択してください。
core-word-none = 保存する単語がありません。
core-notebook-search-too-long = 検索語が長すぎます：最大{ $max }文字までです。
core-service-book-error = { $title }：{ $reason }

core-accent-american = アメリカ
core-accent-brazilian = ブラジル
core-accent-british = イギリス
core-accent-british-scottish = イギリス · スコットランド
core-accent-chinese = 中国
core-accent-czech = チェコ
core-accent-dutch = オランダ
core-accent-finnish = フィンランド
core-accent-flemish = フランドル
core-accent-french = フランス
core-accent-german = ドイツ
core-accent-italian = イタリア
core-accent-polish = ポーランド
core-accent-russian = ロシア
core-accent-spanish = スペイン

core-command-line-install-failed = { -brand-name }はreadwyn-cliをインストールできませんでした。もう一度試すか、コマンドをコピーしてターミナルで実行してください。
core-command-line-not-in-app = readwyn-cliは{ -brand-name }.appの一部です。アプリからインストールしてください。
core-command-line-sandboxed = { -brand-name }からはreadwyn-cliを自動でインストールできません。コマンドをコピーしてターミナルで実行してください。
