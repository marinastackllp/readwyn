## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = { $device }はビジー状態で応答しません。しばらく待ってから、もう一度お試しください。
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = 別のプログラムが{ $device }を使用しています：イメージキャプチャ、写真、またはAndroid File Transfer。そのプログラムを終了してください。{ $device }がビジー状態のままの場合は、取り外して接続し直してから、もう一度お試しください。
mtp-held-linux = 別のプログラムが{ $device }を使用しています：デスクトップのファイルマネージャーが開いています。ファイルマネージャーで{ $device }をアンマウントしてから、もう一度お試しください。
mtp-held-windows = 別のプログラムが{ $device }を使用しています。{ $device }を表示しているほかのプログラムを閉じてから、もう一度お試しください。
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = このユーザーは{ $device }を開けません。開くためのルールを追加する{ -brand-name }パッケージをインストールしてから、{ $device }を取り外して接続し直してください。
mtp-refused = { $device }が{ $file }の変更を拒否しました。{ $device }を取り外して接続し直してから、もう一度お試しください。
mtp-full = { $device }のストレージがいっぱいです。{ $device }から本を削除してから、もう一度お試しください。
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = { $device }が想定どおりに応答しませんでした。{ $device }を取り外して接続し直してから、もう一度お試しください。
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = { -brand-name }が読み込んだ後に、{ $device }上の{ $file }が変更されました。{ -brand-name }はこのファイルを変更していません。新しいファイルを読み込むには、もう一度同期してください。
# A write-back leaves a file out: the file left the device after Readwyn read it.
mtp-gone-file = { $file }は{ $device }上にもうありません。{ -brand-name }はこのファイルを書き込んでいません。もう一度同期してください。
