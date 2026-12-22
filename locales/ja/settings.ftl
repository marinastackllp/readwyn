## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = テキスト
settings-accessibility-seeing = 視覚
settings-accessibility-motion = 動き
settings-accessibility-sound = サウンド
settings-larger-text = 大きい文字
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] アプリと本の文字を大きくします。「表示」メニューからも設定できます。
   *[other] アプリと本の文字を大きくします。{ $larger }と{ $smaller }でも変更できます。
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = オフ
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent }%
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = { $count }件中{ $index }件目
settings-easy-books = 読みやすい本
settings-easy-books-explanation = 本がリーダーのスタイル「読みやすい」で開きます。はっきりしたフォントと広めの間隔です。フォント、間隔、余白を変えるとオフになります。
settings-stronger-contrast = コントラストを強める
settings-stronger-contrast-explanation = 輪郭と線を強くし、リーダーではハイコントラストのページを使います。
settings-shapes = 色だけでなく形でも表示
settings-shapes-explanation = 読書ステータスとエラーを、形や言葉でも示します。
settings-less-motion = 動きを減らす
settings-less-motion-explanation = ページのカールとスライドをなくします。3Dライブラリでは、滑らかな移動の代わりにフェードを使います。
settings-sound-cues = 3Dライブラリの効果音
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = 段の端、列の端、ドアの音が、それぞれの位置から聞こえます。
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] 最初はこのMacの「コントラストを上げる」の設定に従います。
    [windows] 最初はこのコンピューターの「コントラストテーマ」の設定に従います。
   *[other] 最初はこのコンピューターの「ハイコントラスト」の設定に従います。
}
settings-motion-system = { $system ->
    [mac] 最初はこのMacの「視差効果を減らす」の設定に従います。
    [windows] 最初はこのコンピューターの「アニメーション効果」の設定に従います。
   *[other] 最初はデスクトップのアニメーションの設定に従います。
}
# macOS only: the other systems have no such setting.
settings-shapes-system = 最初はこのMacの「カラーなしで区別」の設定に従います。
# The line at the foot of the tab.
settings-accessibility-foot = 変更はすぐに適用されます。

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = ナチュラル
settings-voice-standard = 標準

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = 名前
settings-mod-save = 保存
settings-mod-cancel = キャンセル
settings-mod-settings = 設定
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = 選択肢のメニューを開きます。
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = 保存しました。設定の変更はすぐに適用されます。

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = テーマ
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = ウィンドウの色です。本を開いて「テキスト」で別のページの色を選択しない限り、本にもこの色が使われます。
settings-appearance-accent-colour = アクセントカラー
settings-appearance-show-progress-under-covers = 表紙の下に進捗を表示
settings-appearance-bar-under-each-book-you = 読んでいる本の下にバーを表示します。
settings-appearance-show-counts-sidebar = サイドバーに件数を表示
settings-appearance-show-covers-larger = 表紙を大きく表示
settings-appearance-fewer-books-row-more-each = 1行の本の数を減らし、表紙を大きく見せます。
settings-appearance-library = ライブラリ
settings-appearance-changes-apply-right-away = 変更はすぐに適用されます。
settings-appearance-about-app = { -brand-name }について
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = キーボードショートカット
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = { -brand-name }ヘルプ
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = { -brand-name }の紹介

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = 使用中
# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = 開く
settings-libraries-rename = 名前を変更…
settings-libraries-stop = 停止
settings-libraries-compact = 容量を解放
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = 削除…
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] Finderで表示
    [windows] エクスプローラーで表示
   *[other] フォルダーで表示
}
settings-libraries-create = 作成
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = 新しいライブラリの名前
settings-libraries-new-name-hint-spoken = 名前を入力してからReturnキーを押すと、ライブラリが作成されます。
settings-libraries-cancel = キャンセル
settings-libraries-create-library = ライブラリを作成…
settings-libraries-import-from-calibre = calibreからインポート…
settings-libraries-libraries = ライブラリ
settings-libraries-storage = ストレージ
settings-libraries-app-keeps-every-change-log = { -brand-name }はすべての変更をログに保存するため、ほかのデバイスも最新の状態に追いつけます。取り除いた本は、そのライブラリの容量を解放するまで、ファイルとともにログに残ります。
settings-libraries-compact-deletes-removed-books = 上のライブラリの行で「容量を解放」をクリックしてください。取り除いた本が完全に削除されます。ほかの本、ハイライト、メモは残ります。

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = 読書サービス
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = 読書サービスとの同期は、「同期」画面の「読書サービス」から行います。
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = コマンドライン
settings-command-line-intro = readwyn-cliを使うと、ターミナルからライブラリを使用したり、AIエージェントに使用させたりできます。
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = インストール…
# The spoken name of the button "Install…".
settings-command-line-install-spoken = readwyn-cliをインストール…
# The button while the password dialog of macOS is open.
settings-command-line-installing = インストール中…
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = インストールすると、readwyn-cliが{ $folder }に置かれ、ターミナルで名前だけで実行できるようになります。macOSがパスワードを求めます。
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link }は別のプログラムです。インストールすると置き換えられます。
# The line of the group when the link leads to this app.
settings-command-line-installed = インストール済みです。コマンドの一覧は、ターミナルでreadwyn-cli helpと入力すると表示されます。
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = コマンドをコピー
settings-command-line-copied = コピーしました
settings-command-line-copy-note = このコマンドをターミナルで実行すると、ターミナルで名前だけでreadwyn-cliを実行できるようになります。
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = readwyn-cliは「ダウンロード」フォルダーの本を読み込めます。フォルダーを追加すると、そのフォルダー内のファイルの読み書きを許可できます。
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = フォルダーを追加…
settings-command-line-allow-folder = 許可
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = 取り除く
settings-command-line-remove-folder-spoken = { $folder }を取り除く
settings-libraries-disconnect = 接続解除…
settings-libraries-allow-access-browser-then-click = ブラウザーでアクセスを許可してから、「接続を完了」をクリックしてください。
settings-libraries-finish-connecting = 接続を完了
settings-libraries-not-connected = 未接続
settings-libraries-connect = 接続…
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = 開発者キーが必要
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = キーを追加…
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = 開発者キー…

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = { $service }の開発者キー
settings-service-key-intro = { $service }は新しい開発者キーを発行していません。キーとそのシークレットがあれば、{ -brand-name }はそれを使って{ $service }アカウントを同期します。
# The label of the field of the key.
settings-service-key-key = キー
# The label of the field of the secret of the key.
settings-service-key-secret = シークレット
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] { -brand-name }は、キーを{ $service }で確認し、このMacのキーチェーンに保存します。
   *[other] { -brand-name }は、キーを{ $service }で確認し、このコンピューターのシークレットストアに保存します。
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = { -brand-name }は、キーを{ $service }で確認し、{ $name }に保存します。
# The note of a connected account.
settings-service-key-disconnects = { $service }アカウントは、使用中のキーで接続されています。別のキーにすると接続が解除されます。保存した後で、もう一度接続してください。
settings-service-key-remove = キーを取り除く
settings-service-key-cancel = キャンセル
settings-service-key-save = 保存
# The button Save while the app checks the key with the service.
settings-service-key-checking = 確認中…

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = スペース
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = 各ライブラリの使用容量
settings-library3d-look-speed = 視点の速度
settings-library3d-slower = 遅く
settings-library3d-faster = 速く
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = 移動
settings-library3d-materials = 素材
settings-library3d-changes-apply-right-away = 変更はすぐに適用されます。
settings-library3d-remove = 削除…
settings-library3d-stop = 停止
settings-library3d-automatic-chooses-space-from-number = 「自動」では、本の数に合わせてスペースを選びます。大きいスペースは選べますが、小さいスペースは選べません。どの本にも必ず置き場所があるためです。

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = …というのも、世の中の善が育ってゆくのは、ひとつには歴史に残らない行いのおかげであり、あなたやわたしの境遇が、ありえたかもしれないほどには悪くないのも、半ばは、人知れず誠実に生き、今は訪れる人もない墓に眠る多くの人々のおかげなのだから。
settings-reading-text = テキスト
settings-reading-two-pages-when-window-wide = ウィンドウが広いときは2ページ
settings-reading-side-by-side-from-1000 = 1000 px以上では、開いた本のように左右に並べます。
settings-reading-always-one-page = 常に1ページ
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = ページ
settings-reading-turning-pages = ページめくり
settings-reading-animation = 効果
settings-reading-slide-cover-fade-curl-flip = スライド、カバー、フェード、カール、フリップ、またはなし
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = 「動きを減らす」がオンのため、ページはフェードでめくられます。
settings-reading-turn-page-click-its-left = ページの左側または右側をクリックしてページをめくる
settings-reading-look-up = 単語の検索
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = 単語が載っている最初の辞書を使用
settings-reading-speak = 聴く
settings-reading-one-voice-each-language = 言語ごとに1つの音声
settings-reading-font = フォント
settings-reading-size = サイズ
settings-reading-line-spacing = 行間
settings-reading-margins = 余白
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = 文字サイズ（ポイント）
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }、{ $count }段階中{ $stop }段階目
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = ページの色
settings-reading-look-speed = 視点の速度
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = { $count }段階中{ $stop }段階目、遅いほうから速いほうへ
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }。準備完了
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = 上矢印キーと下矢印キーで、リスト内の順番を変更します
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = 準備完了
settings-reading-remove = 削除…
settings-reading-stop = 停止

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = 変更…
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = 音声…
settings-speak-another-language = 別の言語…
settings-speak-open-spoken-content-settings = 読み上げコンテンツの設定を開く
settings-speak-stop = 停止
settings-speak-remove = 削除…
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = ナチュラル音声

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = まだ同期した電子書籍リーダーはありません。KoboまたはKindleをUSBケーブルで接続して同期してください。
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = { $name }が接続されています。最初の同期または送信の後に、ここに表示されます。
settings-ereaders-connected = ● 接続済み
settings-ereaders-rename = 名前を変更…
settings-ereaders-forget = 登録を解除…
settings-ereaders-your-e-readers = お使いの電子書籍リーダー
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = 変更の件数とともに「同期」を表示
settings-ereaders-stay-where-i-am = 今の画面のまま
settings-ereaders-sidebar-still-shows-device-its = サイドバーには、デバイスとその変更が引き続き表示されます。
settings-ereaders-when-e-reader-connects = 電子書籍リーダーの接続時
settings-ereaders-sending-books = 本の送信
settings-ereaders-convert-epub-kepub-kobo-e = 送信時にEPUBをKEPUBに変換
settings-ereaders-same-text-kobos-page-numbers = テキストは同じまま、Koboのページ番号と読書統計を使えます。
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = Kindleへの本の送信形式
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = 本
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = Kindleでは「本」に表示されます。
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = Kindleは本のファイルに含まれる表紙を表示します。
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = パーソナルドキュメント
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = Kindleでは「ドキュメント」に表示されます。
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = Kindleは本のファイルに含まれる表紙を表示します。
settings-ereaders-syncing = 同期
settings-ereaders-defaults-each-review-can-change = デフォルト値（確認のたびに変更可能）
settings-ereaders-merge-highlights-notes-words-instead = ハイライト、メモ、単語を結合
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = オフにするとこれらを置き換えるため、同期先の各本は同期元とまったく同じになります。
settings-ereaders-keep-finished-books = 読み終えた本を残す
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = デバイス → { -brand-name }では、{ -brand-name }で100%読んだ本のステータス、進捗、読書時間を変更しません。
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = オフにするとこれらを置き換えるため、同期先の各本は同期元とまったく同じになります。
settings-ereaders-backups = バックアップ
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] 同期で電子書籍リーダーに書き込む前、または送信でKoboのデータベースを変更する前に、{ -brand-name }は、書き込みで変更される各ファイルのコピーをこのMacに保存します。
   *[other] 同期で電子書籍リーダーに書き込む前、または送信でKoboのデータベースを変更する前に、{ -brand-name }は、書き込みで変更される各ファイルのコピーをこのコンピューターに保存します。
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] バックアップをFinderで表示
    [windows] バックアップをエクスプローラーで表示
   *[other] バックアップのフォルダーを表示
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = 未接続です。バックアップを復元するには接続してください。
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = その他の{ $maker }のバックアップ
# What a backup of a Kobo holds.
settings-ereaders-backup-kobo-database = Koboのデータベース
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
   *[other] { $count }個のファイル：{ $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names }、ほか{ $more }個
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = { $count }件のバックアップをすべて表示
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = 復元…
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = { $device }の{ $time }のバックアップを復元…
# The button while its restore runs.
settings-ereaders-restoring = 復元中…
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = このバックアップを復元するには、{ $device }を接続してください。
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = このバックアップを復元するには、バックアップ元の{ $maker }を接続してください。
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = このバックアップを復元するには、{ $maker }を1台だけ接続してください。
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = { $device }は接続されていますが、{ -brand-name }は現在読み取れません。理由は同期画面で確認してください。
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = { $device }の{ $time }のバックアップを復元しますか？
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
settings-ereaders-restore-kobo-text = バックアップのデータベースが{ $device }上のデータベースを置き換えます。Koboからは、バックアップ後に追加された読書の進捗、ハイライト、メモが失われます。{ -brand-name }は先にKoboのデータベースを新しいバックアップとして、このリストの一番上に保存します。復元を取り消すには、そのバックアップを復元してください。
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = バックアップのファイルを{ $device }に戻します：{ $files }。{ $maker }からは、これらのファイルでバックアップ後に追加された読書の進捗、ハイライト、メモが失われます。{ -brand-name }は、復元で置き換えられるファイルを先に新しいバックアップとして、このリストの一番上に保存します。復元を取り消すには、そのバックアップを復元してください。
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = { -brand-name }に読書の記録を残すには、先にデバイス → { -brand-name }の同期を実行してください。
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = 先に同期してから復元
settings-ereaders-restore-now = 同期せずに復元
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = 復元
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = { $device }に{ $time }のバックアップを復元しました。復元で置き換えられた内容は{ $new }のバックアップにあります。復元を取り消すには、そのバックアップを復元してください。
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = { $device }には{ $time }のバックアップのファイルがすでにありました。何も変更されていません。

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = { -brand-name }サーバー
settings-devices-show-libraries-from = ライブラリの表示元
settings-devices-your-access = 自分のアクセスレベル
settings-devices-offline-books = オフラインの本
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] このMacがほかのデバイスのライブラリを表示している間はオフです。
   *[other] このコンピューターがほかのデバイスのライブラリを表示している間はオフです。
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] サーバーはこのMacのライブラリを共有します。サーバーをオンにしてデバイスをペアリングするには、上で「このMac」を選択してください。
   *[other] サーバーはこのコンピューターのライブラリを共有します。サーバーをオンにしてデバイスをペアリングするには、上で「このコンピューター」を選択してください。
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] オン。ほかのデバイスは引き続きこのMacのライブラリを開けます。
   *[other] オン。ほかのデバイスは引き続きこのコンピューターのライブラリを開けます。
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] サーバーはこのMacのライブラリを共有します。サーバーをオフにするか、デバイスをペアリングするには、上で「このMac」を選択してください。
   *[other] サーバーはこのコンピューターのライブラリを共有します。サーバーをオフにするか、デバイスをペアリングするには、上で「このコンピューター」を選択してください。
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = ネットワーク
settings-devices-paired-devices = ペアリング済みのデバイス
settings-devices-reader-apps = リーダーアプリ
settings-devices-while-server-shows-who-connected = サーバーがオンの間だけ表示されます。接続中の相手を確認でき、デバイスをペアリングできます。
settings-devices-loading = 読み込み中…
settings-devices-on = オン
settings-devices-off = オフ
settings-devices-no-other-device-can-open = { $system ->
    [mac] ほかのデバイスはこのMacのライブラリを開けません。オンにすると、ペアリングしたデバイスとライブラリを共有できます。
   *[other] ほかのデバイスはこのコンピューターのライブラリを開けません。オンにすると、ペアリングしたデバイスとライブラリを共有できます。
}
settings-devices-this-mac = { $system ->
    [mac] このMac
   *[other] このコンピューター
}
settings-devices-another-device = 別のデバイス
settings-devices-address = アドレス
settings-devices-connect = 接続
settings-devices-pair = ペアリング
settings-devices-choose-allow-there-notification-settings = 相手のデバイスの通知、または設定 › ほかのデバイスで「許可」を選択してください。
settings-devices-pairing-number = ペアリング番号
settings-devices-cancel = キャンセル
settings-devices-try-again = 再試行
settings-devices-disconnect = 接続解除…
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = すべて削除…
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = デバイス用ポート
settings-devices-turn-app-server-let-other = ほかのデバイスが接続できるようにするには、{ -brand-name }サーバーをオンにしてください。
settings-devices-devices-below-connect-again-when = オンにすると、下のデバイスが再び接続します。
settings-devices-turn-on = オンにする
settings-devices-deny = 拒否
settings-devices-allow = 許可
settings-devices-no-device-paired-yet = ペアリング済みのデバイスはまだありません。
settings-devices-pair-a-device = デバイスをペアリング…
settings-devices-remove = 取り除く…
settings-devices-copy = コピー
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] このMacは自分自身からの接続だけを待ち受けています。先に「ネットワーク」でネットワークを選択してください。
   *[other] このコンピューターは自分自身からの接続だけを待ち受けています。先に「ネットワーク」でネットワークを選択してください。
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = 1回だけ、今から10分間有効です。「完了」をクリックした後も使えます。
settings-devices-new-code = 新しいコード
settings-devices-pair-a-device-2 = デバイスをペアリング
settings-devices-other-device-connect-then-code = 相手のデバイスで{ -brand-name } › 設定 › ほかのデバイスを開き、「別のデバイス」を選択して、アドレスを入力し、「接続」をクリックしてください。次に、コードを入力してください。
settings-devices-code = コード
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = アクセスレベル
settings-devices-done = 完了

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = 読み込み中…
settings-reader-apps-share-reader-apps-opds = リーダーアプリと共有（OPDS）
settings-reader-apps-address = アドレス
settings-reader-apps-copy = コピー
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = カタログのポート
settings-reader-apps-other-names = ほかの名前
settings-reader-apps-other-names-example = 例：nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] 別の名前でこのMacに接続するリーダーアプリ用です（ルーターが付けた名前など）。名前はコンマで区切ってください。このMacのアドレスと.localの名前は常に使えます。
   *[other] 別の名前でこのコンピューターに接続するリーダーアプリ用です（ルーターが付けた名前など）。名前はコンマで区切ってください。このコンピューターのアドレスと.localの名前は常に使えます。
}
settings-reader-apps-no-reader-apps-yet-add = リーダーアプリはまだありません。追加すると、そのアプリ用のユーザー名とパスワードが作成されます。
settings-reader-apps-add-a-reader-app = リーダーアプリを追加…
settings-reader-apps-currently-reading = 読書中の本
settings-reader-apps-remove = 取り除く…
settings-reader-apps-name = 名前
settings-reader-apps-name-helps-you-tell-reader = 名前でリーダーアプリを区別できます。
settings-reader-apps-show-currently-reading = 「読書中の本」を表示
settings-reader-apps-reader-app-also-lists-books = リーダーアプリには、今読んでいる本も一覧表示されます。進捗、評価、レビューがリーダーアプリに渡されることはありません。
settings-reader-apps-add = 追加
settings-reader-apps-cancel = キャンセル
settings-reader-apps-add-a-reader-app-2 = リーダーアプリを追加
settings-reader-apps-app-makes-user-name-password = { -brand-name }は、1つのリーダーアプリ用にユーザー名とパスワードを作成します。ここでアプリを取り除くと、すぐに利用を停止できます。
settings-reader-apps-catalogue-off-turn-share-reader = カタログはオフです。先に「リーダーアプリと共有」をオンにしてください。
settings-reader-apps-user-name = ユーザー名
settings-reader-apps-password = パスワード
settings-reader-apps-shows-only-now-if-you = 表示されるのは今だけです。わからなくなった場合は、リーダーアプリを取り除いてから、もう一度追加してください。
settings-reader-apps-done = 完了
settings-reader-apps-reader-app-add-opds-catalogue = リーダーアプリでOPDSカタログを追加し、次のように入力してください：

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = 外観
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = アプリの言語と、本の言語用のフォント。
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = テーマ、アクセントカラー、ライブラリ（表紙の下の進捗、サイドバーの件数、大きい表紙）。
settings-state-reading = 読書
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = テキスト、ページ、ページめくり、単語の検索、本を読み上げる音声がある「聴く」。別のページの色にするには、本を開いて「テキスト」で選択してください。
settings-state-accessibility = アクセシビリティ
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = 「大きい文字」、「読みやすい本」、「コントラストを強める」、「色だけでなく形でも表示」、「動きを減らす」、「3Dライブラリの効果音」。
settings-state-libraries = ライブラリ
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = ライブラリの名前の変更、ライブラリを開く、ディスク容量の解放、ライブラリの作成と削除、フォルダーの表示、calibreからのインポート。
settings-state-3d-library = 3Dライブラリ
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = 各ライブラリのスペース、視点の速度、移動、素材。効果音は「アクセシビリティ」にあります。
settings-state-e-readers = 電子書籍リーダー
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = 電子書籍リーダーの名前の変更と登録の解除、電子書籍リーダーの接続時の動作、本の送信、同期のデフォルト値、バックアップ。
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = 読書サービス
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = Goodreadsの接続と接続解除、およびその開発者キー。同期は「同期」画面から行います。
settings-state-other-devices = ほかのデバイス
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = 別のコンピューターのライブラリ、ペアリング、このコンピューターの{ -brand-name }サーバー、リーダーアプリ。
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] メニューバー
    [windows] 通知領域
   *[other] システムトレイ
}
settings-state-tray-option = { $system ->
    [mac] メニューバーに{ -brand-name }のアイコンを表示
    [windows] 通知領域に{ -brand-name }のアイコンを表示
   *[other] システムトレイに{ -brand-name }のアイコンを表示
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] メニューバーのアイコンは非表示です。もう一度表示するには、「メニューバーに{ -brand-name }のアイコンを表示」をオンにしてください。
    [windows] 通知領域のアイコンは非表示です。もう一度表示するには、「通知領域に{ -brand-name }のアイコンを表示」をオンにしてください。
   *[other] システムトレイのアイコンは非表示です。もう一度表示するには、「システムトレイに{ -brand-name }のアイコンを表示」をオンにしてください。
}
settings-state-colours-main-button-current-place = メインのボタン、現在の場所、進捗に色を付けます。
settings-state-colours-main-button-current-place-progress-app-icon-dock = メインのボタン、現在の場所、進捗、Dockのアプリアイコンに色を付けます。
settings-state-how-far-view-turns-when = ポインターがロックされているときに、マウスまたはタッチパッド上の1本指を動かすと視点がどれだけ回転するかを設定します。
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = ポインターがロックされているときに、マウスまたはトラックパッド上の1本指を動かすと視点がどれだけ回転するかを設定します。
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] システム設定 › アクセシビリティ › ディスプレイで「視差効果を減らす」がオンのときは、本への滑らかな移動が短いフェードになります。
    [windows] 設定で「アニメーション効果」がオフのときは、本への滑らかな移動が短いフェードになります。
   *[other] デスクトップの設定でアニメーションがオフのときは、本への滑らかな移動が短いフェードになります。
}
settings-state-nothing-to-free = 解放できる容量なし
settings-state-never-compacted = 未解放
settings-state-on-this-mac-2 = { $system ->
    [mac] このMac上
   *[other] このコンピューター上
}
settings-state-not-on-this-mac = { $system ->
    [mac] このMacにはありません
   *[other] このコンピューターにはありません
}
settings-state-off = オフ
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] ほかのデバイスがこのMacのライブラリを開けます。サーバーは{ -brand-name }を終了しても動作し続け、ログイン時に起動します。
   *[other] ほかのデバイスがこのコンピューターのライブラリを開けます。サーバーは{ -brand-name }を終了しても動作し続け、ログイン時に起動します。
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] { -brand-name }が開いている間は、ほかのデバイスがこのMacのライブラリを開けます。終了後も動作し続けるようにするには、{ -brand-name }サーバーを一度オフにしてから、もう一度オンにしてください。
   *[other] { -brand-name }が開いている間は、ほかのデバイスがこのコンピューターのライブラリを開けます。終了後も動作し続けるようにするには、{ -brand-name }サーバーを一度オフにしてから、もう一度オンにしてください。
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] 現在、このMacだけがサーバーに接続できます。ほかのデバイスとライブラリを共有するには、「ネットワーク」でこのMacのネットワークを選択してください。
   *[other] 現在、このコンピューターだけがサーバーに接続できます。ほかのデバイスとライブラリを共有するには、「ネットワーク」でこのコンピューターのネットワークを選択してください。
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] 共有は一時停止中です：このMacは、共有を設定していないネットワークに接続しています。このネットワーク上のほかのデバイスからは接続できません。
   *[other] 共有は一時停止中です：このコンピューターは、共有を設定していないネットワークに接続しています。このネットワーク上のほかのデバイスからは接続できません。
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = このネットワークで共有
settings-state-connected = 接続済み
settings-state-never-connected = 接続履歴なし
settings-state-1-week-ago = 1週間前
settings-state-just-now = たった今
settings-state-no-code-is-open = 有効なコードはありません。
settings-state-waiting-other-device = 相手のデバイスを待機中…
settings-state-no-libraries-yet = ライブラリはまだありません
settings-state-shelves-ratings-reviews-progress-dates = 本棚、評価、レビュー、読んだ日付
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = もう一度ペアリングするまで、このデバイスはこれらのライブラリを開けません。このデバイスが保存した内容はここに残ります。
settings-state-remove-device = デバイスを取り除く
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = このリーダーアプリはカタログを開けなくなります。ダウンロードした本はデバイスに残ります。
settings-state-remove-reader-app = リーダーアプリを取り除く
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = 同期の記録とオプションは消去されます。本、ハイライト、読書データはライブラリに残ります。次に同期すると、再び追加されます。
settings-state-forget-e-reader = 電子書籍リーダーの登録を解除
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] このMacから削除されます。もう一度ダウンロードできます。
   *[other] このコンピューターから削除されます。もう一度ダウンロードできます。
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = 削除
settings-state-disconnect = 接続解除
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] このMacは再び自分のライブラリを表示します。もう一度接続するには、デバイスのアドレスを入力してください。
   *[other] このコンピューターは再び自分のライブラリを表示します。もう一度接続するには、デバイスのアドレスを入力してください。
}
settings-state-forget = 登録を解除
settings-state-remove-all-offline-books = すべてのオフラインの本を削除しますか？
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = すべて削除
settings-state-remove-materials-3d-library = 3Dライブラリの素材を削除しますか？
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = ライブラリを削除
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = 本はありません。この操作は元に戻せません。
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = ライブラリが1つしかないため、削除できません。先に別のライブラリを作成してください。
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = このライブラリのジョブが終わるまでお待ちください。
settings-state-this-mac = { $system ->
    [mac] このMac
   *[other] このコンピューター
}
settings-state-wood-plaster-furniture-3d-libraries = 3Dライブラリの木材、しっくい、家具です。より大きいライブラリでは、追加分だけをダウンロードします。
settings-state-not-downloaded-3d-library-asks = ダウンロードされていません。3Dライブラリを開いたときに、ダウンロードするかどうか確認します。

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] このMacのみ
   *[other] このコンピューターのみ
}
settings-devices-all-networks = すべてのネットワーク
settings-devices-port-number-from-1-65535 = ポートは1～65535の数値です。
settings-devices-read-from-device-that-keeps = ライブラリを保管しているデバイスから読みます。ここにあるライブラリはそのまま残ります。
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = ライブラリを保管しているデバイスから読みます。{ -brand-name }サーバーをオンにする必要はありません。
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = 起動中…
settings-devices-stopping = 停止中…

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] KOReader、Thorium、Moon+ Readerなどのリーダーアプリで、このMacのライブラリを閲覧して本をダウンロードできます。リーダーアプリが何かを変更することはありません。
   *[other] KOReader、Thorium、Moon+ Readerなどのリーダーアプリで、このコンピューターのライブラリを閲覧して本をダウンロードできます。リーダーアプリが何かを変更することはありません。
}
settings-reader-apps-turn-app-server-share-reader = リーダーアプリと共有するには、{ -brand-name }サーバーをオンにしてください。

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = ダウンロード
settings-reading-try-again = 再試行

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = { $name }を移動

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = フォント：{ $font }
settings-reading-page-turn-spoken = ページめくりのアニメーション：{ $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = ページめくりのアニメーションと、ページの端をクリックしてめくる操作です。
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = すべての電子書籍リーダーのデフォルトです。電子書籍リーダーの「同期」ページにある「このデバイスのオプション」で、その電子書籍リーダーの設定を変更できます。
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first }{ $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = { $count }件中{ $index }件目
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = { $count }件中{ $index }件目。{ $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = スクロールする1段組みにするには、本を開いて、「テキスト」、「カスタマイズ」、「レイアウト」で「スクロール」を選択してください。
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = 開いた本のように左右に並べます。
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = 言語ごとに1つの音声です。
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = { -brand-name }は、リストの中で単語が載っている最初の辞書で単語を調べます。
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }。{ $compact }。
settings-state-library-lines-open-spoken = 使用中。{ $size }。{ $compact }。
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }。
settings-state-library-lines-open-short-spoken = 使用中。{ $size }。
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }。{ $line }。
settings-state-ereader-row-connected-spoken = { $name }、接続済み。{ $line }。
settings-reading-remove-spoken = { $name }を削除…
settings-reading-stop-spoken = { $name }のダウンロードを停止
settings-reading-download-spoken = { $name }をダウンロード
settings-reading-try-again-spoken = { $name }のダウンロードを再試行
settings-speak-change-spoken = { $language }の音声を変更…
settings-speak-play-sample = { $language }の音声のサンプルを再生
settings-speak-stop-sample = { $language }の音声のサンプルを停止
# What a screen reader hears of a language of Speak, as a sentence: the language and its
# line, for example "English: Natural, 330 MB.".
settings-speak-row-spoken = { $language }：{ $line }。
# The same for a line that names its language already: "No voices for Tamil yet."
settings-speak-line-spoken = { $line }。
# What a screen reader hears of a language of Speak with its chosen voice: the language,
# the voice, its accent as the voice picker names it, and its quality. "English: George,
# British, Natural."
settings-speak-voice-spoken = { $language }：{ $voice }、{ $accent }、{ $quality }。
# The name of "Open" for a screen reader: "Open Fiction archive".
settings-libraries-open-spoken = { $name }を開く
settings-libraries-rename-spoken = { $name }の名前を変更…
settings-libraries-compact-spoken = { $name }の容量を解放
settings-libraries-delete-spoken = { $name }を削除…
settings-libraries-stop-spoken = { $name }の容量の解放を停止
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] { $name }をFinderで表示
   *[other] { $name }のフォルダーを表示
}
settings-libraries-disconnect-spoken = { $name }との接続を解除…
settings-libraries-connect-spoken = { $name }に接続…
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = { $name }の3Dスペース：{ $tier }
settings-ereaders-rename-spoken = { $name }の名前を変更…
settings-ereaders-forget-spoken = { $name }の登録を解除…
settings-devices-listen-on-spoken = ネットワーク：{ $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = { $name }のアクセスレベル：{ $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = { $name }のアクセスレベル
settings-devices-deny-spoken = { $name }を拒否
settings-devices-allow-spoken = { $name }を許可
settings-devices-remove-spoken = { $name }を取り除く…
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = { $name }との接続を解除…
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = ペアリングコード
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = 6桁の数字。6桁目を入力すると、ペアリングが始まります。
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = 空欄。例：{ $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = 相手のデバイスが求める場合は、次にペアリングコードを入力します。
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = 接続済み
settings-devices-unreachable-spoken = 接続できません

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] このMac：
   *[other] このコンピューター：
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = が接続をリクエストしています

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
   *[other] { $shown }個のライブラリ
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · 「{ $volume }」上
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = { $size }を解放可能
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = 最終解放：{ $date }
settings-state-compacting = 容量を解放中 · { $percent }%
# A day in a line, in lower case.
settings-state-today = 今日
settings-state-yesterday = 昨日
settings-state-days-ago = { $days }日前
settings-state-weeks-ago = { $weeks }週間前
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = 最終接続：{ $when }
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · 最終同期：{ $date }
settings-state-ereader-since = { $books } · { $date }から同期
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] このMac上に{ $size }
   *[other] このコンピューター上に{ $size }
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = 更新：{ $date }
settings-state-kept = { $size }を保持しています。ダウンロードはそこから続きます。
settings-state-offline-size = オフライン用に約{ $size }
settings-state-getting-ready = 準備中 · { $percent }%
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = 再試行中…
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason }ここまでの{ $size }は保持されています。
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $done } / { $total }
# The state of the server: "Running · 2 devices connected".
settings-state-running = 実行中 · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = 実行中。{ $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = { $name }上
settings-state-connected-scope = 接続済み · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = 「{ $name }」を取り除きますか？
settings-state-forget-quoted-title = 「{ $name }」の登録を解除しますか？
settings-state-remove-title = { $name }を削除しますか？
settings-state-dictionary-leaves = { $system ->
    [mac] { $size }がこのMacから削除されます。もう一度ダウンロードできます。
   *[other] { $size }がこのコンピューターから削除されます。もう一度ダウンロードできます。
}
settings-state-voices-leave = { $system ->
    [mac] { $size }がこのMacから削除されます。もう一度ダウンロードできます。
   *[other] { $size }がこのコンピューターから削除されます。もう一度ダウンロードできます。
}
settings-state-disconnect-service-title = { $name }との接続を解除しますか？
settings-state-disconnect-service = { -brand-name }は{ $name }との同期を停止します。本とその読書データは残ります。
settings-state-disconnect-title = 「{ $name }」との接続を解除しますか？
settings-state-forget-server = { $system ->
    [mac] このMacは{ $name }のキーを消去します。そのライブラリを使うには、もう一度ペアリングしてください。この操作は、再インストールの後など、{ $name }のキーが新しくなった場合にだけ行ってください。
   *[other] このコンピューターは{ $name }のキーを消去します。そのライブラリを使うには、もう一度ペアリングしてください。この操作は、再インストールの後など、{ $name }のキーが新しくなった場合にだけ行ってください。
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }。オフライン中の変更は、{ $name }に再び接続できたときに送信されます。
settings-state-materials-leave = { $system ->
    [mac] { $size }がこのMacから削除されます。3Dライブラリは、必要になったときに、ダウンロードするかどうかもう一度確認します。
   *[other] { $size }がこのコンピューターから削除されます。3Dライブラリは、必要になったときに、ダウンロードするかどうかもう一度確認します。
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server under the line "Network" (SettingsMacsDamaged.dc.html,
# SettingsMacsKeyDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = リセット…
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = リセット
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = { -brand-name }サーバーの設定をリセットしますか？
settings-state-reset-server-settings = { -brand-name }サーバーは初期設定に戻ります。サーバーはオフになり、オンにするまでほかのデバイスは接続できません。ペアリング済みのデバイスとリーダーアプリはそのまま残ります。{ -brand-name }は古いファイルを新しい名前で同じフォルダーに残します。
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = このサーバーのキーをリセットしますか？
settings-state-reset-server-key = { $system ->
    [mac] { -brand-name }はこのMacの新しいキーを作成します。その後、ペアリング済みの各デバイスはこのMacを拒否します。各デバイスで「登録を解除」を選んで、もう一度ペアリングしてください。リーダーアプリはそのまま残ります。{ -brand-name }は古いキーを新しい名前で残します。
   *[other] { -brand-name }はこのコンピューターの新しいキーを作成します。その後、ペアリング済みの各デバイスはこのコンピューターを拒否します。各デバイスで「登録を解除」を選んで、もう一度ペアリングしてください。リーダーアプリはそのまま残ります。{ -brand-name }は古いキーを新しい名前で残します。
}
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = フォルダーへのアクセスをリセットしますか？
settings-state-reset-folder-access = { -brand-name }は、許可したフォルダー、calibreライブラリ、電子書籍リーダーへのアクセスをすべて解除します。{ -brand-name }が求めたときに、それぞれをもう一度選択してください。{ -brand-name }は古いファイルを新しい名前で同じフォルダーに残します。
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = 「{ $name }」を削除しますか？
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
   *[other] { $books }の本が、ハイライト、メモ、進捗とともに、すべてのデバイスから完全に削除されます。{ $size }が解放されます。この操作は元に戻せません。
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = { $name }を移動

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = { $name }で設定
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] { $name }が見つかりました。先に相手がこのMacを認識する必要があります。
   *[other] { $name }が見つかりました。先に相手がこのコンピューターを認識する必要があります。
}
settings-devices-forget-device = { $name }の登録を解除…
settings-devices-ask-to-pair = { $system ->
    [mac] 代わりにこのMacの許可を{ $name }にリクエスト
   *[other] 代わりにこのコンピューターの許可を{ $name }にリクエスト
}
settings-devices-waiting-for = { $name }を待機中
settings-devices-unreachable-at = 接続できません · { $address }
settings-devices-connected-at = 接続済み · { $address }
settings-devices-asked = { $name }に{ $access }をリクエストしました。相手のデバイスで回答されます。
settings-devices-offline-note = 本の「…」メニューで「オフラインで利用可能」をオンにしてください。オフライン中の進捗、ハイライト、メモは、{ $name }に再び接続できたときに送信されます。
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { " " }が{ $access }をリクエストしています
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = 現在は{ $level } · { $when }
settings-devices-paired = { $name }はペアリング済みです。
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = { $name }が接続をリクエストしています。{ $when }。
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = ペアリング番号{ $number }。{ $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = { $name }が{ $access }をリクエストしています。{ $when }。現在のアクセスレベル：{ $level }。
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync a Kobo." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = 自分のアクセスレベル：{ $level }。{ $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = { $name }は{ $access }でペアリング済みです。
settings-devices-answer-not-paired-spoken = { $name }はペアリングされていません。
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = { $name }は{ $access }になりました。
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = { $name }は{ $access }のままです。
