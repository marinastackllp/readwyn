## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = ライブラリ
window-place-notebook = ノート
window-place-stats = 統計
window-place-health = クリーンアップ
window-place-sync = 同期
window-place-settings = 設定
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
window-place-library-spoken = { $count ->
   *[other] ライブラリ、{ $shown }冊
}
window-place-notebook-spoken = { $count ->
   *[other] ノート、{ $shown }件のハイライト
}
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }、{ $count ->
   *[other] { $shown }語
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = 単語帳と、本に付けたメモ
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = 1年の読書を、カードごとに短いストーリーで振り返ります。すべての年は統計にあります。
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
   *[other] { $count }冊を読了。1年の読書を、カードごとに短いストーリーで振り返ります。すべての年は統計にあります。
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
   *[other] { $count }冊 · 1年を振り返る
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = 1年を振り返る
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device }：「デバイスを取り出す」、このデバイスのオプション、変更の確認があります。
window-place-health-spoken = { $count ->
   *[other] クリーンアップ、{ $shown }件
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = サイドバーを表示
window-sidebar = サイドバー
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = タイトル、著者、シリーズを検索
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = タイトル、著者、シリーズを検索
window-shelf-name-placeholder = 新規本棚
window-find-author-placeholder = 著者を検索
window-find-tag-placeholder = タグを検索
window-review-placeholder = 本の感想を入力
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = F1キーで、ウィンドウのキー操作を読み上げます。

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = ライブラリなし
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }、{ $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }、{ $device }のライブラリ、アクセスレベル：{ $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = 別のものに切り替えるか、新規作成します
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync a Kobo." The name said only "access: Read", which sounded
# like read-only.
window-switcher-description-remote = ライブラリを選択。自分のアクセスレベル：{ $access }
window-libraries-here = { $system ->
    [mac] このMacのライブラリ
   *[other] このコンピューターのライブラリ
}
window-create-library = ライブラリを作成…
window-import-calibre = calibreからインポート…
window-use-libraries-here = { $system ->
    [mac] このMacのライブラリを使用
   *[other] このコンピューターのライブラリを使用
}
window-use-libraries-other = 別のコンピューターのライブラリを使用…
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = ライブラリを管理…
# The title of the device card without a device.
window-no-device = デバイスなし
# The buttons of a request to pair.
window-pair-deny = 拒否
window-pair-allow = 許可
window-device-access = アクセスを許可…
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = 同期を開く
window-device-review = 変更を確認
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = このデバイスのその他の操作
window-device-more-spoken = { $device }のその他の操作
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = 同期
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = { $name }を取り出す
window-importing-calibre = calibreからインポート中
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = calibreからのインポートを停止して終了しますか？
# The same question for an import from an e-reader.
window-quit-importing-device-title = { $device }からのインポートを停止して終了しますか？
window-quit-importing-text = { $count ->
   *[other] インポートは、処理中の本を取り込んだ後で停止します。届いた{ $count }冊の本は「{ $library }」に残ります。
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = インポートをすべて停止して終了しますか？
window-quit-imports-text = 各インポートは、処理中の本を取り込んだ後で停止します。届いた本はそれぞれのライブラリに残ります。
window-quit-importing-keep = インポートを続ける
window-quit-importing-quit = 停止して終了
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = インポートを停止中…
window-waiting-to-send = 送信待ち

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = プライベート読⁠書
# The badge of the card. It shows in capitals.
window-guest-badge = ゲスト
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = 接続先：{ $name }
window-guest-unreachable-line = 接続できません：{ $name }
window-guest-open = すべての本を開いて読めます
window-guest-nothing-saved = 何も保存されません（進捗、ハイライト、評価）

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = エラー
window-toast-dismiss = 閉じる
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = 元に戻す
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text } 通知に「元に戻す」があります。
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = ファイル選択ダイアログを開いています…
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }、{ $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }、{ $name }上のライブラリ
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = ライブラリを選択。閲覧では、本の読書ステータスの設定、読んだ位置の記録、ハイライト、本のオフライン保存、Koboの同期ができます。
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = 設定の「ほかのデバイス」を開きます。接続、自分のアクセスレベル、「接続解除」があります。
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }、{ $line }。「{ $action }」はサイドバーにあります。検索から{ $back }を3回押してください。
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = { $name }が、ペアリング番号{ $number }で接続をリクエストしています。「許可」と「拒否」はサイドバーにあります。検索から{ $back }で移動できます。設定の「ほかのデバイス」でも、そのデバイスのアクセスレベルを選択できます。
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = { $name }上のライブラリを表示しています。
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = ウィンドウに{ $place }が表示されました。
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Tabキーでサイドバーから検索と本へ移動し、{ $back }で戻ります。サイドバーには、ライブラリ、ハイライトと単語帳があるノート、統計、同期があります。同期には、電子書籍リーダーの変更の確認と「デバイスを取り出す」があります。矢印キーで本から本へ移動し、Returnキーで本のページを開きます。{ $menu }で本のメニューを開きます。{ $search }で検索へ移動します。{ $add }で本を追加します。{ $settings }で設定を開きます。設定には、音声、電子書籍リーダー、ほかのデバイスがあります。Escキーでライブラリに戻ります。F1キーで、これらのキーをもう一度読み上げます。
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = タブで左右の矢印キーを押すと、ハイライトまたは単語帳を表示します。Tabキーで検索、本、リストへ移動します。リストでは、上下の矢印キーで1件ずつ移動します。ハイライトでReturnキーを押すと、その操作へ移動します。単語でReturnキーを押すと辞書の項目全体を表示し、Tabキーで「取り除く」へ移動します。Escキーでライブラリに戻ります。F1キーで、これらのキーをもう一度読み上げます。
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Tabキーで本の操作とタブを順に移動し、{ $back }で戻ります。タブで左右の矢印キーを押すと、概要、ハイライト、レビュー、詳細を表示します。「概要」には、この本の本棚があります。Escキーでライブラリに戻ります。F1キーで、これらのキーをもう一度読み上げます。
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Tabキーで次のチェックボックスまたはセクションへ移動し、{ $back }で戻ります。Spaceキーでチェックボックスにチェックを入れるか、チップを選択します。チップのセクションでは、左右の矢印キーでチップからチップへ移動します。Escキーでフィルターを閉じます。F1キーで、これらのキーをもう一度読み上げます。
# What a screen reader hears after F1 on Stats, Clean up, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Tabキーでこのページを順に移動してからサイドバーへ移動し、{ $back }で戻ります。Escキーでライブラリに戻ります。{ $search }で検索へ移動します。{ $settings }で設定を開きます。F1キーで、これらのキーをもう一度読み上げます。
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = { -brand-name }を起動できませんでした
window-start-failed-text = { $reason } { -brand-name }を終了して、もう一度開いてください。
window-start-failed-quit = 終了
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = システムが{ -brand-name }のウィンドウを開きませんでした。
