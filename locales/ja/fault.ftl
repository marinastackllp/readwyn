## The faults of the computer: crates/ryn-api/src/fault.rs. A toast, a sheet, a report, or
## the state of a sync or a download shows each message (docs/storage.md, "Faults of the
## computer").

### A disk, a folder, or a file.

fault-disk-full = ディスクがいっぱいです。ディスクの空き容量を増やしてから、もう一度お試しください。
fault-disk-error = ディスクでファイルを読み書きできませんでした。ディスクを確認してから、もう一度お試しください。
fault-no-access = { -brand-name }には、必要なファイルまたはフォルダーを変更する権限がありません。{ -brand-name }にアクセスを許可してから、もう一度お試しください。
fault-read-only = ディスクは読み取り専用のため、{ -brand-name }はこのディスクに保存できません。ディスクを書き込み可能にしてから、もう一度お試しください。
fault-folder-gone = { -brand-name }に必要なフォルダーが見つかりません。そのディスクを接続し直すか、フォルダーを元の場所に戻してから、もう一度お試しください。
fault-file-gone = { -brand-name }に必要なファイルが見つかりません。ファイルを元の場所に戻してから、もう一度お試しください。
fault-file-in-use = { -brand-name }に必要なファイルを、別のプログラムが使用しています。そのプログラムを閉じてから、もう一度お試しください。
fault-low-memory = メモリが不足しています。ほかのアプリを終了してから、もう一度お試しください。

### The network.

fault-network-lost = 接続が切断されました。接続が回復してから、もう一度お試しください。
fault-network-slow = 接続が遅すぎます。後でもう一度お試しください。
fault-network-offline = { $system ->
    [mac] このMacはインターネットに接続されていません。インターネットに接続してから、もう一度お試しください。
   *[other] このコンピューターはインターネットに接続されていません。インターネットに接続してから、もう一度お試しください。
}
fault-network-portal = このネットワークにはサインインが必要です。ブラウザーでネットワークにサインインしてから、もう一度お試しください。

### An e-reader.

fault-device-gone = 電子書籍リーダーの接続が解除されました。接続し直してから、もう一度お試しください。
fault-device-read-only = 電子書籍リーダーは読み取り専用のため、{ -brand-name }は電子書籍リーダーに保存できません。電子書籍リーダーを書き込み可能にしてから、もう一度お試しください。
