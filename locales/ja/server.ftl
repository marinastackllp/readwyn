server-level-guest = ゲスト
server-level-read = 閲覧
server-level-admin = 管理者
server-level-guest-summary = 本を読めます。何も保存されず、すべての本がプライベートで開きます。
server-level-read-summary = さらに、進捗、ハイライト、メモ、単語帳の保存、本のオフライン保存、電子書籍リーダーの同期ができます。
server-level-admin-summary = すべての操作ができます。本を追加したり取り除いたりすることや、詳細、ライブラリ、これらの設定を編集することもできます。
server-level-read-summary-spoken = 本を読み、進捗、ハイライト、メモ、単語帳を保存し、本をオフラインで保存し、電子書籍リーダーを同期できます。
server-level-admin-caution = 自分が所有するデバイスにのみ設定してください。このデバイスは、すべてのデバイスの本とライブラリを削除できます。
server-access = { $level }アクセス
server-ask-for = { $access }をリクエスト…
server-ask-name-for = { $name }に{ $access }をリクエスト…
server-your-access-guest = すべての本をプライベートで読めます。何も保存されません。
server-your-access-read = 本の閲覧、読んだ位置の記録、ハイライト、本のオフライン保存、電子書籍リーダーの同期ができます。
server-your-access-admin = すべての操作ができます。本を追加したり取り除いたりすることや、詳細、ライブラリ、サーバーの設定を編集することもできます。

server-key-unreadable = { -brand-name }は、このサーバーに保存されたキーを読み取れないため、ほかのデバイスは接続できません。新しいバージョンの{ -brand-name }が保存したか、キーが壊れている可能性があります。{ -brand-name }はキーをそのまま残します。
server-key-not-stored = { -brand-name }は、このサーバーのキーの読み取りまたは保存ができないため、ほかのデバイスは接続できません。{ $reason }
server-key-reset-reads = { -brand-name }はこのサーバーに保存されたキーを読み取れるようになったため、新しいキーを作成しません。
server-devices-connected = { $count ->
    [0] 接続済みのデバイスはありません
   *[other] { $count }台のデバイスが接続済み
}
server-requests = { $count ->
   *[other] { $count }件の接続リクエスト
}
server-access-requests = { $count ->
   *[other] { $count }件のアクセス拡大リクエスト
}
server-requests-spoken = { $count ->
   *[other] { $count }台のデバイスが接続をリクエストしています
}
server-access-requests-spoken = { $count ->
   *[other] { $count }台のデバイスがアクセスの拡大をリクエストしています
}
server-part-spoken = { $part }。
server-listen-this-mac = { $system ->
    [mac] このMacのみ
   *[other] このコンピューターのみ
}
server-listen-all = すべてのネットワーク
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

server-too-many-wrong-codes = 間違ったコードが多すぎます。新しいコードを作成してください。
server-same-number = { $name }に同じ番号が表示されている場合にのみ許可してください。
server-sent-nothing = { -brand-name }は接続を閉じ、相手に何も送信しませんでした。
server-pair-title-headless = { $name }が提供するコードを入力
server-pair-title = { $name }に表示されたコードを入力
server-pair-hint-headless = { $name }で次のコマンドを実行：
server-pair-hint = { $name }で：設定 › ほかのデバイス › デバイスをペアリング…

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
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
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
server-list-and = { $rest }と{ $last }
server-pending-one = { $list }は、再び接続できたときに{ $name }へ送信されます。
server-pending-many = { $list }は、再び接続できたときに{ $name }へ送信されます。
server-offline-refused = { $more ->
    [0] { $name }は、{ $title }へのオフライン中の変更を受け付けませんでした。この本には{ $name }にある内容が表示されます。
   *[other] { $name }は、{ $title }とほか{ $more }冊へのオフライン中の変更を受け付けませんでした。これらの本には{ $name }にある内容が表示されます。
}
server-offline-refused-untitled = { $count ->
   *[other] { $name }は、{ $count }冊の本へのオフライン中の変更を受け付けませんでした。これらの本には{ $name }にある内容が表示されます。
}
server-note-refused = { $name }は、「{ $title }」にオフライン中に書いたメモを受け付けませんでした。メモは、コピーするか閉じるまでここに残ります。
server-notes-refused = { $count ->
   *[other] { $name }は、オフライン中に書いた{ $count }件のメモを受け付けませんでした。メモは、コピーするか閉じるまでここに残ります。
}
server-note-refused-copy = コピー

server-this-mac = { $system ->
    [mac] このMac
   *[other] このコンピューター
}
server-not-offline = 「{ $title }」はオフラインで利用できません。ライブラリが利用できるようになると開きます。
server-not-offline-untitled = この本はオフラインで利用できません。ライブラリが利用できるようになると開きます。
server-waiting-for = { $name }を待機中…
server-cant-reach = { $name }に接続できません。{ $name }の電源が入っていることを確認してから、もう一度お試しください。
server-connecting = 接続中

server-fallback-name = { $system ->
    [mac] このMac
   *[other] このコンピューター
}
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] 別の{ -brand-name }がこのMacのライブラリを使用しています。
   *[other] 別の{ -brand-name }がこのコンピューターのライブラリを使用しています。
}
server-cannot-listen = { -brand-name }サーバーはポート{ $port }を使用できません。そのポートを使用しているプログラムを閉じるか、別のポートを選択してください。
server-catalogue-cannot-listen = カタログはポート{ $port }を使用できません。そのポートを使用しているプログラムを閉じるか、別のポートを選択してください。
server-socket-folder-not-private = { -brand-name }に必要なフォルダーが、このコンピューターのほかのユーザーにも開かれています。このコンピューターを再起動してください。
server-turn-on-to-connect = ほかのデバイスが接続できるようにするには、{ -brand-name }サーバーをオンにしてください。
server-sharing-paused = { $system ->
    [mac] 共有は一時停止中です：このMacは、共有を設定していないネットワークに接続しています。デバイスをペアリングするには、先に設定 › ほかのデバイスで「このネットワークで共有」をクリックしてください。
   *[other] 共有は一時停止中です：このコンピューターは、共有を設定していないネットワークに接続しています。デバイスをペアリングするには、先に設定 › ほかのデバイスで「このネットワークで共有」をクリックしてください。
}
server-not-the-command-host = このプロセスはreadwyn-cliのコマンドホストではありません。readwyn-cliを起動し直してから、もう一度お試しください。
server-command-host-no-network = 現在、readwyn-cliのコマンドホストがライブラリを保持しています：ネットワークポートは開きません。{ -brand-name }サーバーをオンにするには、{ -brand-name }を開いてください。
server-port-range = ポートは1～65535の範囲で指定してください。
server-not-an-ip = { $ip }はIPアドレスではありません。192.168.1.20のようなアドレスを入力してください。
server-upload-interrupted = アップロードが中断されました。もう一度開始してください。
server-too-many-uploads = このデバイスでは{ $count }件のアップロードが進行中です。追加が終わるまで待ってから、さらに送信してください。
server-answer-not-sent = { -brand-name }サーバーは応答を送信できませんでした。もう一度お試しください。
server-almost-out-of-space = { $name }の空き容量がほとんどありません。
server-removed-this-mac = { $name }がこのデバイスを取り除きました。
server-stopped-sharing = { $name }がライブラリの共有を停止しました。{ $name }で{ -brand-name }サーバーをオンにしてから、もう一度お試しください。
server-only-the-app = この操作ができるのは、{ $name }上のアプリだけです。
server-app-has-every-level = このデバイスのアプリは、すべてのアクセスレベルを持っています。
server-level-too-low = このデバイスの{ $name }でのアクセスレベルは{ $level }です。この操作には{ $needed }のアクセスレベルが必要です。{ $name }に{ $needed }のアクセスレベルを依頼してください。
server-call-too-large = このデバイスの{ $name }でのアクセスレベルは{ $level }です。このレベルでは、1回のリクエストは最大{ $size } MiBです。一度に送信する量を減らしてください。
server-call-too-many-values = このリクエストには、{ $name }に対する値が多すぎます。1回のリクエストに含められる値は最大{ $count }個です。一度に送信する量を減らしてください。
server-other-version = このデバイスの{ -brand-name }は、バージョンが異なります。
server-call-unknown = { $name }の{ -brand-name }は古いバージョンのため、この操作を実行できません。{ $name }で{ -brand-name }をアップデートしてください。
server-device-name-too-long = このデバイスの名前が長すぎます。短い名前を付けてください。
server-device-id-not-valid = このデバイスのIDは無効です。このデバイスをもう一度ペアリングしてください。
server-other-macos-user = { $system ->
    [mac] 別のmacOSユーザーは、これらのライブラリを使用できません。
    [windows] 別のWindowsユーザーは、これらのライブラリを使用できません。
   *[other] このコンピューターの別のユーザーは、これらのライブラリを使用できません。
}
server-must-pair-first = このデバイスは、先にペアリングする必要があります。
server-code-not-right-headless = コードが正しくありません。{ $name }でもう一度ryn-server codeを実行してください。
server-code-not-right = コードが正しくありません。{ $name }で確認してください。
server-no-code-headless = { $name }にはペアリングコードがありません。先にそちらでryn-server codeを実行してください。
server-no-code = { $name }にペアリングコードが表示されていません。先にそちらで「デバイスをペアリング」を選択してください。
server-blocked-headless = このデバイスから送られた間違ったコードが多すぎます。{ $name }でもう一度ryn-server codeを実行してください。
server-blocked = このデバイスから送られた間違ったコードが多すぎます。{ $name }で新しいコードを作成してください。
server-key-did-not-match = このデバイスのキーがコードと一致しませんでした。新しいコードを作成してから、もう一度ペアリングしてください。
server-key-not-valid = このデバイスのキーは無効です。このデバイスをもう一度ペアリングしてください。
server-too-many-requests = { $name }へのペアリングのリクエストが多すぎます。代わりにコードでペアリングしてください。
server-request-waits = このデバイスの別のリクエストが{ $name }で応答を待っています。先にそちらで応答してください。
server-request-not-open = このリクエストはもう有効ではありません。もう一度リクエストしてください。
server-request-changed = リクエストが変更されました。
server-mac-not-paired = デバイスがペアリングされていません。先にペアリングしてください。
server-has-access-already = このデバイスにはすでに{ $access }があります。
server-sync-not-previewed = このデバイスはこの同期をプレビューしていません。もう一度同期を開いてください。
server-only-files-it-sends = このデバイスが使用できるのは、このデバイスが送信したファイルだけです。{ $name }のファイルは使用できません。
server-device-of-another-mac = デバイスは、接続しているコンピューターでのみ使用できます。このコンピューターは{ $name }のデバイスを使用できません。
server-device-copy-unknown = デバイスのこのコピーは不明です。
server-file-does-not-exist = このファイルはもうライブラリにありません。再度同期してから、もう一度お試しください。
server-not-a-file-of-libraries = このファイルはライブラリのファイルではないため、{ -brand-name }サーバーは送信しません。
server-not-a-plain-file-name = 「{ $name }」は単純なファイル名ではありません。フォルダーを含まない名前を使用してください。
server-file-name-too-long = ファイル名「{ $name }」が長すぎます。ファイルに短い名前を付けてから、もう一度お試しください。
server-upload-folder-not-valid = このリクエストのアップロードフォルダーが無効です。もう一度お試しください。

server-reader-app-needs-name = リーダーアプリに名前を付けてください。
server-reader-app-removed = このリーダーアプリは取り除かれました。
server-catalogue-not-found = このページはカタログにありません。カタログの最初に戻ってください。
server-catalogue-could-not-answer = カタログはこのリクエストに応答できませんでした。もう一度お試しください。
server-catalogue-no-page = このページはカタログにありません。カタログの最初に戻ってください。
server-catalogue-sign-in = このカタログには、リーダーアプリのユーザー名とパスワードが必要です。{ -brand-name } › 設定 › ほかのデバイス › リーダーアプリで作成できます。
server-catalogue-too-many = 接続が多すぎます。後でもう一度お試しください。
server-catalogue-bad-request = カタログはこのリクエストを認識できません。カタログの最初に戻ってください。
server-catalogue-moved = カタログが移動しました。もう一度接続してください。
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
server-catalogue-all-summary = { $books }、タイトル順。
server-catalogue-search = 検索：{ $words }
server-catalogue-search-library = { $name }の{ $library }を検索
server-catalogue-by-author = 著者別
server-catalogue-by-author-summary = 著者ごとの本。
server-catalogue-by-series = シリーズ別
server-catalogue-by-series-summary = シリーズごとの本（シリーズ内の順）。
server-catalogue-by-shelf = 本棚別
server-catalogue-by-shelf-summary = 本棚ごとの本。
server-catalogue-series-book = { $series }、{ $number }作目
server-catalogue-epub3 = EPUB 3
server-catalogue-original = { $format }（オリジナル）
server-showing-this-device-libraries = { $system ->
    [mac] このMacのライブラリを表示しています。
   *[other] このコンピューターのライブラリを表示しています。
}
server-code-not-made = コードは作成されませんでした。{ $reason }
server-connection-not-changed = 接続は変更されませんでした。{ $reason }
server-not-connected = { -brand-name }は接続できませんでした。{ $reason }
server-not-loaded = { -brand-name }は接続を確認できませんでした。{ $reason }
server-request-not-answered = リクエストへの回答は送信されませんでした。{ $reason }
server-request-not-sent = リクエストは送信されませんでした。{ $reason }
