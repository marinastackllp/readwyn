## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = 追加
# The status while the app adds the books.
import-adding-books = 本を追加中
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = { $total }冊中{ $current }冊目を追加中
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = { $total }冊中{ $current }冊目をEPUB 3に変換中
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = { $total }冊中{ $current }冊目をアップロード中
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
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
# A comic archive without a page image.
import-no-pages = 「{ $name }」をスキップしました：ページの画像がありません。
# The reason is a sentence of the importer.
import-failed = { $name }を追加できませんでした：{ $reason }
import-more-failed = ほかに{ $count }個のファイルを追加できませんでした。
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = ライブラリ

### The overlay of a drop.

import-drop-accepted = { -brand-name }はEPUB、MOBI、AZW3、PDF、OEBのファイルと、CBZ、CB7、CBTのコミックを追加し、MOBI、AZW3、PDF、OEBをEPUB 3に変換します。
import-drop-unsaved = 先に変更を保存またはキャンセルしてください
import-drop-no-library = 本を追加するにはライブラリを開いてください
import-drop-no-library-note = 先にライブラリを作成するか、calibreからインポートしてください。
import-drop-cant-add = { -brand-name }ではこれらのファイルを追加できません
import-drop-cant-add-books = { $system ->
    [mac] このMacでは本を追加できません
   *[other] このコンピューターでは本を追加できません
}
# The name is the name of the other device.
import-drop-needs-admin = 本を追加するには、{ $name }で管理者のアクセスレベルが必要です。
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = ドロップして{ $library }に{ $count ->
   *[other] { $count }冊の本
}を追加
# Before import-drop-accepted.
import-drop-skipped = { $count ->
   *[other] { $count }個のファイルはスキップされます。
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
   *[other] { -brand-name }が詳細を読み込みます。
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
   *[other] { -brand-name }が詳細を読み込み、{ $formats }をEPUB 3に変換します。
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest }と{ $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = スキップ
import-drop-folder = フォルダー
import-drop-file = ファイル
# The files after the first rows of the list: "and 7 more".
import-drop-more = ほか{ $count }個

### Import from calibre.

import-title = calibreからインポート
import-subtitle = { -brand-name }はcalibreライブラリを一度だけコピーします。calibreはそのまま変わりません。
# The labels of the fields.
import-field-source = calibreライブラリ
import-field-into = インポート先
import-field-keeps = 引き継がれる内容
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = 引き継がれる内容：{ $items }
import-keeps-and = { $all }、{ $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }。{ $time }{ $using }
# What comes over from calibre.
import-keep-details = タイトル、著者、シリーズ、タグ
import-keep-files = 本のファイルと表紙
import-keep-ids = 本のIDと識別子
import-keep-ratings = 評価とレビュー
import-keep-kobo = Koboの読書データ
import-keep-goodreads = Goodreadsの本棚と日付
import-keep-converted = EPUB 3に変換したMOBI、AZW3、PDF
import-choose = 選択…
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = 別のcalibreライブラリを選択…
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = 現在のcalibreライブラリ：{ $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $folder }で{ $line }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }。新しいライブラリの名前は{ $name }になりました。
# The button of the folder dialog.
import-choose-prompt = 選択
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = ライブラリを読み込み中…
import-new-library = 新規ライブラリ
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = 新規ライブラリにインポート
import-name-placeholder = ライブラリ名
# A library without books, in the list of the libraries.
import-empty = 空
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }、空
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }、{ $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = { $count }件中{ $index }件目
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = 識別子
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = 本
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = { $library }にある本を確認中…
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] { $library }には、このcalibreライブラリの本がすべてあります。
   *[other] { $new }冊の本は、まだ{ $library }にありません。
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = 別のコピーをインポートするには、末尾の本にチェックを入れてください。
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = { $library }にすでにある本 · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = ライブラリを選択すると、所要時間が表示されます。
import-keep-using = インポート中も{ -brand-name }を引き続き使用できます。本はインポートされたものから順に表示されます。
import-cancel = キャンセル
# The status while the app starts the import.
import-starting = インポートを開始中
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = ウィンドウに、本のインポート先のライブラリが表示されました。
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = calibreライブラリのフォルダーを選択してください。
import-sandbox-note = { $system ->
    [mac] { -brand-name }が開けるのは、選択したフォルダーだけです。Finderは{ $default }で開きます。
   *[other] { -brand-name }が開けるのは、選択したフォルダーだけです。フォルダーを選択するウィンドウは{ $default }で開きます。
}
import-sandbox-button = calibreライブラリを選択…

### Import from an e-reader: crates/ryn-view/src/import/device.rs, and the boards
### ImportDevice*.dc.html and WelcomeDevice.dc.html. "device" is the name of the e-reader:
### "Kobo Clara 2E".

# The title of the sheet, and the way on the welcome page.
import-device-title = { $device }からインポート
# The item of the menu of "Add books".
import-device-menu = { $device }からインポート…
# The line under import-device-title on the welcome page.
import-device-welcome-line = 本をこのライブラリにコピーします。電子書籍リーダーはそのまま変わりません。
import-device-subtitle = { -brand-name }は本をコピーします。電子書籍リーダーはそのまま変わりません。
# The label of the list.
import-device-books = 本
# While the app reads the list of the books from the e-reader.
import-device-reading = 電子書籍リーダーを読み込み中…
# Under the label "Books": the count of the books that the library does not have.
import-device-new = { $count ->
   *[other] 電子書籍リーダーの{ $count }冊の本は{ $library }にありません。
}
# After import-device-new, if the library has some of the books.
import-device-have = { $count ->
   *[other] ほかの{ $count }冊はすでにあります。
}
# The check box that ticks every book, or none.
import-device-all = すべての本
# At the right of import-device-all: "3 of 4 chosen".
import-device-chosen = { $total }冊中{ $chosen }冊を選択
# The heading over the books that cannot come in, with their count.
import-device-cannot = インポートできない本 · { $count }
# Why a book cannot come in, at the right of its row.
import-device-protected = コピープロテクトがあります
import-device-cloud = クラウドにのみあり、電子書籍リーダーにはありません
# "format" is the extension of the file: "TXT".
import-device-format = { -brand-name }は{ $format }ファイルを読み込めません
import-device-gone = ファイルが電子書籍リーダーにありません
import-device-damaged = ファイルが壊れています
# How far the user read a book on the e-reader, after its size: "1.1 MB · 62% read".
import-device-read = { $percent }読了
import-device-finished = 読了
import-device-not-opened = まだ開いていない
# A row for a screen reader, after its title: "by Jane Austen. 1.1 MB, 62% read". "facts"
# also holds a reason: "by Andy Weir. Has copy protection".
import-device-row-spoken = { $author }著。{ $facts }
# The notice under the list, and under it, when the sheet offers books.
import-device-sync = 進捗、ハイライト、メモは同期で取り込まれます。
import-device-sync-offer = 本が入ると、{ -brand-name }が同期を提案します。
# The sheet when the library has every book of the e-reader.
import-device-none = { $device }の本はすべて、すでに{ $library }にあります。
# The sheet when the e-reader has no book.
import-device-no-books = { $device }に本はありません。
import-device-cancel = キャンセル
import-device-done = 完了
# The title of the import in the sidebar while it runs.
import-device-running = { $device }からインポート中
# The notice in the library while the import runs, under its bar.
import-device-note = { $device }を接続したままにしてください。インポート中も本を読めます。
# The notice after the import. "books" is a count: "10 books".
import-device-imported = { $device }から{ $books }を{ $library }にインポートしました。
import-device-imported-none = { $device }から新しい本は入りませんでした。
import-device-left-out = { $count ->
   *[other] { $count }冊の本はインポートされませんでした。
}
# A book that did not come in, and why, under import-device-left-out.
import-device-why-protected = { $title }：コピープロテクトがあります
import-device-why-cloud = { $title }：クラウドにのみあり、電子書籍リーダーにはありません
import-device-why-format = { $title }：{ -brand-name }は{ $format }ファイルを読み込めません
import-device-why-gone = { $title }：ファイルが電子書籍リーダーにありません
import-device-why-damaged = { $title }：ファイルが壊れています
import-device-more = { $count ->
   *[other] ほかに{ $count }冊の本がインポートされませんでした。
}
# The buttons of the notice.
import-device-show = 新しい本を表示
import-device-bring = 進捗とハイライトを取り込む…
# The notice after a fault. The message of the fault follows import-device-stopped, for
# example "The disk is full. Make space on the disk, then try again."
import-device-unplugged = インポートが停止しました：電子書籍リーダーの接続が解除されました。
import-device-stopped = インポートが停止しました。
import-device-connect-again = { $books }のうち{ $done }冊が{ $library }にあります。残りを取り込むには、電子書籍リーダーを接続して、もう一度インポートしてください。
import-device-again = { $books }のうち{ $done }冊が{ $library }にあります。残りを取り込むには、もう一度インポートしてください。

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = Goodreadsからインポート
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = Goodreadsのエクスポートから、本棚、評価、レビュー、読んだ日付を取り込みます。
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = goodreads.comで{ $books }を開き、次に{ $export }を開きます。
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = { $button }をクリックします。エクスポートの準備ができたら、ダウンロードします。
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = ここでファイルを選択します。ファイル名は{ $file }です。
# The notice under the steps: the import adds no book.
import-goodreads-notice = 変更されるのは、{ $library }にすでにある本だけです。
import-goodreads-notice-note = 各変更は先に確認できます。レビューは長いものも全文が取り込まれます。
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = ファイルを選択…
import-goodreads-prompt = 選択
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = { -brand-name }はこのファイルを読み取れませんでした。「Export Library」で作成されるファイルを選択してください。
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = このファイルはインポートするには大きすぎます：{ -brand-name }が読み込めるのは{ $size } MBまでです。何もインポートされていません。ファイルを分割してから、各部分をインポートしてください。
# The chosen file is not text.
import-goodreads-not-text = このファイルはGoodreadsのライブラリエクスポートではありません：テキストファイルではありません。「Export Library」で作成されるファイルを選択してください。
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = エクスポートを読み込み中…
import-goodreads-reading-note = { -brand-name }が、エクスポートの各本を{ $library }で探します。
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · インポートする変更にチェックを入れてください。インポートするまで何も変更されません。
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = GoodreadsのIDで一致
import-goodreads-found-by-isbn = ISBNで一致
import-goodreads-found-by-title = タイトルと著者で一致
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
import-goodreads-whole-review = レビューの全文（{ $length }文字）。{ $library }にあるのは最初の{ $start }文字だけです：Goodreadsとの同期では、それ以上は取得できません。
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = これらはまとめて取り込まれます。
# The button of the review.
import-goodreads-import-changes = { $count ->
   *[other] { $count }件の変更をインポート
}
# The button of the review while the app reads the export.
import-goodreads-import = インポート
# The button of the review while the import runs.
import-goodreads-importing = インポート中…
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = インポート対象外
import-goodreads-not-imported-tail = { " " }· { $count ->
   *[other] エクスポートの{ $count }冊
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = { $library }にありません
import-goodreads-several-books = { $library }の{ $count }冊の本に一致
import-goodreads-another-edition = エクスポート内の別の版がこの本に一致しています
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
   *[other] エクスポートのほかの{ $count }冊は、{ $library }と同じです。
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = インポートするものはありません
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
   *[other] エクスポートの残りの{ $count }冊は、{ $library }と同じです。
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
    [1] エクスポートの本は、{ $library }と同じです。
   *[other] エクスポートの{ $count }冊はすべて、{ $library }と同じです。
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = エクスポートの本は、どれも{ $library }にありません。
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = Goodreadsからインポートしました
import-goodreads-done-changed = { $count ->
   *[other] { $library }の{ $count }冊の本を変更しました
}
import-goodreads-done-nothing = { $library }では何も変更されませんでした。
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· これらは取り込まれませんでした
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = チェックなし。
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
   *[other] Goodreadsから{ $count }冊の本の変更をインポートしました。
}
