## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = ゲスト
server-level-read = 閲覧
server-level-admin = 管理者
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = 本を読めます。何も保存されず、すべての本がプライベートで開きます。
server-level-read-summary = さらに、進捗、ハイライト、メモ、単語帳の保存、本のオフライン保存、Koboの同期ができます。
server-level-admin-summary = すべての操作ができます。本を追加したり取り除いたりすることや、詳細、ライブラリ、これらの設定を編集することもできます。
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = 本を読み、進捗、ハイライト、メモ、単語帳を保存し、本をオフラインで保存し、Koboを同期できます。
# The warning under the level Admin in the level menu.
server-level-admin-caution = 自分が所有するデバイスにのみ設定してください。このデバイスは、すべてのデバイスの本とライブラリを削除できます。
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = { $level }アクセス
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = { $access }をリクエスト…
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = { $name }に{ $access }をリクエスト…
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = すべての本をプライベートで読めます。何も保存されません。
server-your-access-read = 本の閲覧、読んだ位置の記録、ハイライト、本のオフライン保存、Koboの同期ができます。
server-your-access-admin = すべての操作ができます。本を追加したり取り除いたりすることや、詳細、ライブラリ、サーバーの設定を編集することもできます。

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = { -brand-name }は、このサーバーに保存されたキーを読み取れないため、ほかのデバイスは接続できません。新しいバージョンの{ -brand-name }が保存したか、キーが壊れている可能性があります。{ -brand-name }はキーをそのまま残します。
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = { -brand-name }はこのサーバーに保存されたキーを読み取れるようになったため、新しいキーを作成しません。
server-devices-connected = { $count ->
    [0] 接続済みのデバイスはありません
   *[other] { $count }台のデバイスが接続済み
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
server-requests = { $count ->
   *[other] { $count }件の接続リクエスト
}
server-access-requests = { $count ->
   *[other] { $count }件のアクセス拡大リクエスト
}
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
server-requests-spoken = { $count ->
   *[other] { $count }台のデバイスが接続をリクエストしています
}
server-access-requests-spoken = { $count ->
   *[other] { $count }台のデバイスがアクセスの拡大をリクエストしています
}
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }。
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] このMacのみ
   *[other] このコンピューターのみ
}
server-listen-all = すべてのネットワーク
# The warning under "Network" while other computers can reach the server.
server-listen-warning-all = { $system ->
    [mac] ネットワーク上のどの機器からもこのMacに接続できます。ライブラリを開けるのは、ペアリング済みのデバイスだけです。
   *[other] ネットワーク上のどの機器からもこのコンピューターに接続できます。ライブラリを開けるのは、ペアリング済みのデバイスだけです。
}
server-listen-warning-network = { $system ->
    [mac] お使いの{ $network }上のどの機器からもこのMacに接続できます。ライブラリを開けるのは、ペアリング済みのデバイスだけです。
   *[other] お使いの{ $network }上のどの機器からもこのコンピューターに接続できます。ライブラリを開けるのは、ペアリング済みのデバイスだけです。
}
server-listen-warning-address = { $system ->
    [mac] { $address }のネットワーク上のどの機器からもこのMacに接続できます。ライブラリを開けるのは、ペアリング済みのデバイスだけです。
   *[other] { $address }のネットワーク上のどの機器からもこのコンピューターに接続できます。ライブラリを開けるのは、ペアリング済みのデバイスだけです。
}

### Pairing.

server-too-many-wrong-codes = 間違ったコードが多すぎます。新しいコードを作成してください。
# The check of a pairing number before Allow.
server-same-number = { $name }に同じ番号が表示されている場合にのみ許可してください。
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = { -brand-name }は接続を閉じ、相手に何も送信しませんでした。
# The heading of the code entry.
server-pair-title-headless = { $name }が提供するコードを入力
server-pair-title = { $name }に表示されたコードを入力
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = { $name }で次のコマンドを実行：
server-pair-hint = { $name }で：設定 › ほかのデバイス › デバイスをペアリング…

### The books and the changes on this computer.

server-offline-books = { $count ->
    [0] { $system ->
        [mac] このMacに保存済みの本はありません
       *[other] このコンピューターに保存済みの本はありません
    }
   *[other] { $system ->
        [mac] このMacに{ $count }冊を保存済み · { $size }
       *[other] このコンピューターに{ $count }冊を保存済み · { $size }
    }
}
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
server-pending-books = { $count ->
   *[other] { $count }冊の本の進捗
}
server-pending-highlights = { $count ->
   *[other] { $count }件のハイライト
}
server-pending-bookmarks = { $count ->
   *[other] { $count }件のブックマーク
}
server-pending-words = { $count ->
   *[other] 保存した単語{ $count }語
}
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest }と{ $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = { $list }は、再び接続できたときに{ $name }へ送信されます。
server-pending-many = { $list }は、再び接続できたときに{ $name }へ送信されます。
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] { $name }は、{ $title }へのオフライン中の変更を受け付けませんでした。この本には{ $name }にある内容が表示されます。
   *[other] { $name }は、{ $title }とほか{ $more }冊へのオフライン中の変更を受け付けませんでした。これらの本には{ $name }にある内容が表示されます。
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
   *[other] { $name }は、{ $count }冊の本へのオフライン中の変更を受け付けませんでした。これらの本には{ $name }にある内容が表示されます。
}

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] このMac
   *[other] このコンピューター
}
# The toast of a book that is not available offline.
server-not-offline = 「{ $title }」はオフラインで利用できません。ライブラリが利用できるようになると開きます。
# The same toast for a book without a known title.
server-not-offline-untitled = この本はオフラインで利用できません。ライブラリが利用できるようになると開きます。
# The button of a request to the other Mac while the request waits.
server-waiting-for = { $name }を待機中…
# The error of Try Again.
server-cant-reach = { $name }に接続できません。{ $name }の電源が入っていることを確認してから、もう一度お試しください。
# The status while the app connects again.
server-connecting = 接続中

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] このMac
   *[other] このコンピューター
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] 別のプロセスがこのMacのライブラリを使用しています。
   *[other] 別のプロセスがこのコンピューターのライブラリを使用しています。
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = { -brand-name }サーバーはポート{ $port }を使用できません。そのポートを使用しているプログラムを閉じるか、別のポートを選択してください。
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = カタログはポート{ $port }を使用できません。そのポートを使用しているプログラムを閉じるか、別のポートを選択してください。
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = { -brand-name }に必要なフォルダーが、このコンピューターのほかのユーザーにも開かれています。このコンピューターを再起動してください。
server-turn-on-to-connect = ほかのデバイスが接続できるようにするには、{ -brand-name }サーバーをオンにしてください。
server-not-the-command-host = このプロセスはreadwyn-cliのコマンドホストではありません。readwyn-cliを起動し直してから、もう一度お試しください。
server-command-host-no-network = 現在、readwyn-cliのコマンドホストがライブラリを保持しています：ネットワークポートは開きません。{ -brand-name }サーバーをオンにするには、{ -brand-name }を開いてください。
server-port-range = ポートは1～65535の範囲で指定してください。
server-not-an-ip = { $ip }はIPアドレスではありません。192.168.1.20のようなアドレスを入力してください。
server-upload-interrupted = アップロードが中断されました。もう一度開始してください。
server-too-many-uploads = このMacでは{ $count }件のアップロードが進行中です。追加が終わるまで待ってから、さらに送信してください。
server-answer-not-sent = { -brand-name }サーバーは応答を送信できませんでした。もう一度お試しください。
server-almost-out-of-space = { $name }の空き容量がほとんどありません。
server-removed-this-mac = { $name }がこのMacを取り除きました。
server-stopped-sharing = { $name }がライブラリの共有を停止しました。{ $name }で{ -brand-name }サーバーをオンにしてから、もう一度お試しください。
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = この操作ができるのは、{ $name }上のアプリだけです。
server-app-has-every-level = このMacのアプリは、すべてのアクセスレベルを持っています。
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = このMacの{ $name }でのアクセスレベルは{ $level }です。この操作には{ $needed }のアクセスレベルが必要です。{ $name }に{ $needed }のアクセスレベルを依頼してください。
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = このMacの{ $name }でのアクセスレベルは{ $level }です。このレベルでは、1回のリクエストは最大{ $size } MiBです。一度に送信する量を減らしてください。
server-call-too-many-values = このリクエストには、{ $name }に対する値が多すぎます。1回のリクエストに含められる値は最大{ $count }個です。一度に送信する量を減らしてください。
server-other-version = このMacの{ -brand-name }は、バージョンが異なります。
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = { $name }の{ -brand-name }は古いバージョンのため、この操作を実行できません。{ $name }で{ -brand-name }をアップデートしてください。
server-device-name-too-long = このデバイスの名前が長すぎます。短い名前を付けてください。
server-device-id-not-valid = このデバイスのIDは無効です。このデバイスをもう一度ペアリングしてください。
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] 別のmacOSユーザーは、これらのライブラリを使用できません。
    [windows] 別のWindowsユーザーは、これらのライブラリを使用できません。
   *[other] このコンピューターの別のユーザーは、これらのライブラリを使用できません。
}
server-must-pair-first = このMacは、先にペアリングする必要があります。
server-code-not-right-headless = コードが正しくありません。{ $name }でもう一度ryn-server codeを実行してください。
server-code-not-right = コードが正しくありません。{ $name }で確認してください。
server-no-code-headless = { $name }にはペアリングコードがありません。先にそちらでryn-server codeを実行してください。
server-no-code = { $name }にペアリングコードが表示されていません。先にそちらで「デバイスをペアリング」を選択してください。
server-blocked-headless = このMacから送られた間違ったコードが多すぎます。{ $name }でもう一度ryn-server codeを実行してください。
server-blocked = このMacから送られた間違ったコードが多すぎます。{ $name }で新しいコードを作成してください。
server-key-did-not-match = このMacのキーがコードと一致しませんでした。新しいコードを作成してから、もう一度ペアリングしてください。
server-key-not-valid = このMacのキーは無効です。このMacをもう一度ペアリングしてください。
server-too-many-requests = { $name }へのペアリングのリクエストが多すぎます。代わりにコードでペアリングしてください。
server-request-waits = このMacの別のリクエストが{ $name }で応答を待っています。先にそちらで応答してください。
server-request-not-open = このリクエストはもう有効ではありません。もう一度リクエストしてください。
server-request-changed = リクエストが変更されました。
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = { $system ->
    [mac] Macがペアリングされていません。先にペアリングしてください。
   *[other] コンピューターがペアリングされていません。先にペアリングしてください。
}
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = このMacにはすでに{ $access }があります。
server-sync-not-previewed = このMacはこの同期をプレビューしていません。もう一度同期を開いてください。
server-only-files-it-sends = このMacが使用できるのは、このMacが送信したファイルだけです。{ $name }のファイルは使用できません。
server-device-of-another-mac = デバイスは、接続しているコンピューターでのみ使用できます。このMacは{ $name }のデバイスを使用できません。
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = デバイスのこのコピーは不明です。
server-file-does-not-exist = このファイルはもうライブラリにありません。再度同期してから、もう一度お試しください。
server-not-a-file-of-libraries = このファイルはライブラリのファイルではないため、{ -brand-name }サーバーは送信しません。
server-not-a-plain-file-name = 「{ $name }」は単純なファイル名ではありません。フォルダーを含まない名前を使用してください。
server-upload-folder-not-valid = このリクエストのアップロードフォルダーが無効です。もう一度お試しください。

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = リーダーアプリに名前を付けてください。
server-reader-app-removed = このリーダーアプリは取り除かれました。
server-catalogue-not-found = このページはカタログにありません。カタログの最初に戻ってください。
server-catalogue-could-not-answer = カタログはこのリクエストに応答できませんでした。もう一度お試しください。
server-catalogue-no-page = このページはカタログにありません。カタログの最初に戻ってください。
server-catalogue-sign-in = このカタログには、リーダーアプリのユーザー名とパスワードが必要です。{ -brand-name } › 設定 › ほかのデバイス › リーダーアプリで作成できます。
server-catalogue-too-many = 接続が多すぎます。後でもう一度お試しください。
server-catalogue-bad-request = カタログはこのリクエストを認識できません。カタログの最初に戻ってください。
server-catalogue-moved = カタログが移動しました。もう一度接続してください。
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
server-catalogue-other-name = { $system ->
    [mac] このMacは、この名前ではカタログに応答しません。アドレスを使用するか、{ -brand-name } › 設定 › ほかのデバイス › リーダーアプリ › ほかの名前で名前を追加してください。
   *[other] このコンピューターは、この名前ではカタログに応答しません。アドレスを使用するか、{ -brand-name } › 設定 › ほかのデバイス › リーダーアプリ › ほかの名前で名前を追加してください。
}
server-catalogue-name-bad = 「{ $name }」はコンピューターの名前ではありません。名前は文字、数字、ハイフンで構成され、各部分の間にドットが入ります（例：mac.home）。
server-catalogue-names-too-many = リストに登録できる名前は最大{ $count }個です。
server-catalogue-off = カタログはオフです。
server-catalogue-read-only = カタログは読み取り専用です。
server-catalogue-other-site = カタログはリーダーアプリに応答します。Webサイトのページには応答しません。
server-catalogue-books = { $count ->
   *[other] { $shown }冊
}
server-catalogue-recent = 最近追加した本
server-catalogue-recent-summary = 最近追加された本。
server-catalogue-reading = 読書中の本
server-catalogue-all = すべての本
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }、タイトル順。
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = 検索：{ $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = { $name }の{ $library }を検索
server-catalogue-by-author = 著者別
server-catalogue-by-author-summary = 著者ごとの本。
server-catalogue-by-series = シリーズ別
server-catalogue-by-series-summary = シリーズごとの本（シリーズ内の順）。
server-catalogue-by-shelf = 本棚別
server-catalogue-by-shelf-summary = 本棚ごとの本。
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }、{ $number }作目
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format }（オリジナル）
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] このMacのライブラリを表示しています。
   *[other] このコンピューターのライブラリを表示しています。
}
