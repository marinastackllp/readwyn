import-add-prompt = 追加
import-adding-books = 本を追加中
import-adding-progress = { $total }冊中{ $current }冊目を追加中
import-converting-progress = { $total }冊中{ $current }冊目をEPUB 3に変換中
import-uploading-progress = { $total }冊中{ $current }冊目をアップロード中
import-added = { $count ->
    [0] 本は追加されませんでした。
   *[other] { $count }冊の本を追加しました。
}
import-added-to = { $count ->
    [0] 本は追加されませんでした。
   *[other] { $library }に{ $count }冊の本を追加しました。
}
import-files-skipped = { $count ->
   *[other] { $count }個のファイルをスキップしました。
}
import-already = { $count }冊はすでにライブラリにあります。
import-no-pages = 「{ $name }」をスキップしました：ページの画像がありません。
import-failed = { $name }を追加できませんでした：{ $reason }
import-more-failed = ほかに{ $count }個のファイルを追加できませんでした。
import-not-reviewed = { $count ->
   *[other] { $count }個のファイルは、ライブラリにある本と同じと思われるため、追加しませんでした。
}
import-the-library = ライブラリ

import-drop-accepted = { -brand-name }はEPUB、MOBI、AZW3、PDF、OEBのファイルと、CBZ、CB7、CBTのコミックを追加し、MOBI、AZW3、PDF、OEBをEPUB 3に変換します。
import-drop-unsaved = 先に変更を保存またはキャンセルしてください
import-drop-no-library = 本を追加するにはライブラリを開いてください
import-drop-no-library-note = 先にライブラリを作成するか、calibreからインポートしてください。
import-drop-cant-add = { -brand-name }ではこれらのファイルを追加できません
import-drop-cant-add-books = { $system ->
    [mac] このMacでは本を追加できません
   *[other] このコンピューターでは本を追加できません
}
import-drop-needs-admin = 本を追加するには、{ $name }で管理者のアクセスレベルが必要です。
import-drop-add = ドロップして{ $library }に{ $count ->
   *[other] { $count }冊の本
}を追加
import-drop-skipped = { $count ->
   *[other] { $count }個のファイルはスキップされます。
}
import-drop-details = { $files ->
   *[other] { -brand-name }が詳細を読み込みます。
}
import-drop-details-converts = { $files ->
   *[other] { -brand-name }が詳細を読み込み、{ $formats }をEPUB 3に変換します。
}
import-drop-list-and = { $rest }と{ $last }
import-drop-row-skipped = スキップ
import-drop-folder = フォルダー
import-drop-file = ファイル
import-drop-more = ほか{ $count }個

import-title = calibreからインポート
import-subtitle = { -brand-name }はcalibreライブラリを一度だけコピーします。calibreはそのまま変わりません。
import-field-source = calibreライブラリ
import-field-into = インポート先
import-field-keeps = 引き継がれる内容
import-keeps-spoken = 引き継がれる内容：{ $items }
import-keeps-and = { $all }、{ $item }
import-sheet-spoken = { $keeps }。{ $time }{ $using }
import-keep-details = タイトル、著者、シリーズ、タグ
import-keep-files = 本のファイルと表紙
import-keep-ids = 本のIDと識別子
import-keep-ratings = 評価とレビュー
import-keep-kobo = Koboの読書データ
import-keep-goodreads = Goodreadsの本棚と日付
import-keep-converted = EPUB 3に変換したMOBI、AZW3、PDF
import-choose = 選択…
import-choose-name = 別のcalibreライブラリを選択…
import-choose-spoken = 現在のcalibreライブラリ：{ $folder }
import-scan-spoken = { $folder }で{ $line }
import-scan-renamed-spoken = { $found }。新しいライブラリの名前は{ $name }になりました。
import-choose-prompt = 選択
import-reading = ライブラリを読み込み中…
import-new-library = 新規ライブラリ
import-into-new-spoken = 新規ライブラリにインポート
import-name-placeholder = ライブラリ名
import-empty = 空
import-into-empty-spoken = { $name }、空
import-into-library-spoken = { $name }、{ $books }
import-into-place-spoken = { $count }件中{ $index }件目
import-keep-identifiers = 識別子
import-field-books = 本
import-books-comparing = { $library }にある本を確認中…
import-books-new = { $new ->
    [0] { $library }には、このcalibreライブラリの本がすべてあります。
   *[other] { $new }冊の本は、まだ{ $library }にありません。
}
import-books-have-note = 別のコピーをインポートするには、末尾の本にチェックを入れてください。
import-books-have = { $library }にすでにある本 · { $count }
import-time-after-choose = ライブラリを選択すると、所要時間が表示されます。
import-keep-using = インポート中も{ -brand-name }を引き続き使用できます。本はインポートされたものから順に表示されます。
import-cancel = キャンセル
import-starting = インポートを開始中
import-window-shows-library = ウィンドウに、本のインポート先のライブラリが表示されました。
import-sandbox-choose = calibreライブラリのフォルダーを選択してください。
import-sandbox-note = { $system ->
    [mac] { -brand-name }が開けるのは、選択したフォルダーだけです。Finderは{ $default }で開きます。
   *[other] { -brand-name }が開けるのは、選択したフォルダーだけです。フォルダーを選択するウィンドウは{ $default }で開きます。
}
import-sandbox-button = calibreライブラリを選択…

import-device-title = { $device }からインポート
import-device-menu = { $device }からインポート…
import-device-welcome-line = 本をこのライブラリにコピーします。電子書籍リーダーはそのまま変わりません。
import-device-subtitle = { -brand-name }は本をコピーします。電子書籍リーダーはそのまま変わりません。
import-device-books = 本
import-device-reading = 電子書籍リーダーを読み込み中…
import-device-new = { $count ->
   *[other] 電子書籍リーダーの{ $count }冊の本は{ $library }にありません。
}
import-device-have = { $count ->
   *[other] ほかの{ $count }冊はすでにあります。
}
import-device-all = すべての本
import-device-chosen = { $total }冊中{ $chosen }冊を選択
import-device-cannot = インポートできない本 · { $count }
import-device-protected = コピープロテクトがあります
import-device-needs-password = パスワードが必要です
import-device-cloud = クラウドにのみあり、電子書籍リーダーにはありません
import-device-format = { -brand-name }は{ $format }ファイルを読み込めません
import-device-gone = ファイルが電子書籍リーダーにありません
import-device-damaged = ファイルが壊れています
import-device-read = { $percent }読了
import-device-finished = 読了
import-device-not-opened = まだ開いていない
import-device-row-spoken = { $author }著。{ $facts }
import-device-sync = 進捗、ハイライト、メモは同期で取り込まれます。
import-device-sync-offer = 本が入ると、{ -brand-name }が同期を提案します。
import-device-none = { $device }の本はすべて、すでに{ $library }にあります。
import-device-no-books = { $device }に本はありません。
import-device-cancel = キャンセル
import-device-done = 完了
import-device-running = { $device }からインポート中
import-device-note = { $device }を接続したままにしてください。インポート中も本を読めます。
import-device-imported = { $device }から{ $books }を{ $library }にインポートしました。
import-device-imported-none = { $device }から新しい本は入りませんでした。
import-device-left-out = { $count ->
   *[other] { $count }冊の本はインポートされませんでした。
}
import-device-why-protected = { $title }：コピープロテクトがあります
import-device-why-needs-password = { $title }：パスワードが必要です
import-device-why-cloud = { $title }：クラウドにのみあり、電子書籍リーダーにはありません
import-device-why-format = { $title }：{ -brand-name }は{ $format }ファイルを読み込めません
import-device-why-gone = { $title }：ファイルが電子書籍リーダーにありません
import-device-why-damaged = { $title }：ファイルが壊れています
import-device-more = { $count ->
   *[other] ほかに{ $count }冊の本がインポートされませんでした。
}
import-device-show = 新しい本を表示
import-device-bring = 進捗とハイライトを取り込む…
import-device-unplugged = インポートが停止しました：電子書籍リーダーの接続が解除されました。
import-device-stopped = インポートが停止しました。
import-device-connect-again = { $books }のうち{ $done }冊が{ $library }にあります。残りを取り込むには、電子書籍リーダーを接続して、もう一度インポートしてください。
import-device-again = { $books }のうち{ $done }冊が{ $library }にあります。残りを取り込むには、もう一度インポートしてください。

import-goodreads-title = Goodreadsからインポート
import-goodreads-subtitle = Goodreadsのエクスポートから、本棚、評価、レビュー、読んだ日付を取り込みます。
import-goodreads-step-open = goodreads.comで{ $books }を開き、次に{ $export }を開きます。
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = { $button }をクリックします。エクスポートの準備ができたら、ダウンロードします。
import-goodreads-export-library = Export Library
import-goodreads-step-choose = ここでファイルを選択します。ファイル名は{ $file }です。
import-goodreads-notice = 変更されるのは、{ $library }にすでにある本だけです。
import-goodreads-notice-note = 各変更は先に確認できます。レビューは長いものも全文が取り込まれます。
import-goodreads-choose = ファイルを選択…
import-goodreads-prompt = 選択
import-goodreads-not-read = { -brand-name }はこのファイルを読み取れませんでした。「Export Library」で作成されるファイルを選択してください。
import-goodreads-too-large = このファイルはインポートするには大きすぎます：{ -brand-name }が読み込めるのは{ $size } MBまでです。何もインポートされていません。ファイルを分割してから、各部分をインポートしてください。
import-goodreads-not-text = このファイルはGoodreadsのライブラリエクスポートではありません：テキストファイルではありません。「Export Library」で作成されるファイルを選択してください。
import-goodreads-reading = エクスポートを読み込み中…
import-goodreads-reading-note = { -brand-name }が、エクスポートの各本を{ $library }で探します。
import-goodreads-review-subtitle = { $file } · インポートする変更にチェックを入れてください。インポートするまで何も変更されません。
import-goodreads-found-by-id = GoodreadsのIDで一致
import-goodreads-found-by-isbn = ISBNで一致
import-goodreads-found-by-title = タイトルと著者で一致
import-goodreads-whole-review = レビューの全文（{ $length }文字）。{ $library }にあるのは最初の{ $start }文字だけです：Goodreadsとの同期では、それ以上は取得できません。
import-goodreads-linked = これらはまとめて取り込まれます。
import-goodreads-import-changes = { $count ->
   *[other] { $count }件の変更をインポート
}
import-goodreads-import = インポート
import-goodreads-importing = インポート中…
import-goodreads-not-imported = インポート対象外
import-goodreads-not-imported-tail = { " " }· { $count ->
   *[other] エクスポートの{ $count }冊
}
import-goodreads-not-in-library = { $library }にありません
import-goodreads-several-books = { $library }の{ $count }冊の本に一致
import-goodreads-another-edition = エクスポート内の別の版がこの本に一致しています
import-goodreads-same = { $count ->
   *[other] エクスポートのほかの{ $count }冊は、{ $library }と同じです。
}
import-goodreads-nothing = インポートするものはありません
import-goodreads-nothing-other-same = { $count ->
   *[other] エクスポートの残りの{ $count }冊は、{ $library }と同じです。
}
import-goodreads-nothing-all-same = { $count ->
    [1] エクスポートの本は、{ $library }と同じです。
   *[other] エクスポートの{ $count }冊はすべて、{ $library }と同じです。
}
import-goodreads-nothing-none = エクスポートの本は、どれも{ $library }にありません。
import-goodreads-nothing-reasons = エクスポートの本は、どれも{ $library }にインポートできません。理由はリストにあります。
import-goodreads-done-title = Goodreadsからインポートしました
import-goodreads-done-changed = { $count ->
   *[other] { $library }の{ $count }冊の本を変更しました
}
import-goodreads-done-nothing = { $library }では何も変更されませんでした。
import-goodreads-done-didnt-come = { " " }· これらは取り込まれませんでした
import-goodreads-left-unticked = チェックなし。
import-goodreads-state-imported = { $count ->
   *[other] Goodreadsから{ $count }冊の本の変更をインポートしました。
}
import-device-not-loaded = デバイスの本を読み込めませんでした。{ $reason }
import-goodreads-not-complete = Goodreadsからのインポートは完了しませんでした。{ $reason }
import-library-not-read = calibreのライブラリは読み取られませんでした。{ $reason }
import-not-compared = 本はライブラリと比較されませんでした。{ $reason }
import-not-started = インポートは開始されませんでした。{ $reason }
import-not-stopped = インポートは停止されませんでした。{ $reason }
