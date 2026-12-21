## The messages of a Kindle: crates/ryn-kindle. The sheet of a sync, the facts of the
## device in Settings › Devices, and a toast show them (the boards Device*.dc.html and
## Sync*.dc.html of design/quire/).

### Collections of a classic Kindle.

# The title of the notice of a review with collection changes.
kindle-restart-title = コレクションを表示するには、Kindleを再起動してください
kindle-restart-steps = 適用した後、Kindleを取り出してケーブルを抜いてください。Kindleで、Homeを押してからMenuを押し、Settingsを選択して、もう一度Menuを押し、Restartを選択してください。電源ボタンではコレクションは読み込まれません。{ -brand-name }は古いコレクションファイルを先にバックアップします。
# The toast after a sync that wrote collections.
kindle-restart-toast = コレクションを表示するには、Kindleを再起動してください。
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collection-form = Kindleのファイルに、{ -brand-name }が変更しない形式のコレクションがあります。
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collections-form = Kindleのコレクションファイルは、{ -brand-name }が変更しない形式です。
kindle-collections-classic-only = コレクションをファイルに保存するのは、Kindleファームウェア1～4だけです。
kindle-collections-unreadable = Kindleのコレクションファイルを読み込めません：通常のファイルではないか、サイズが大きすぎます。{ -brand-name }はコレクションをそのまま残します。
kindle-collections-book-missing = { $path }：本のファイルがKindleにありません
# After the write, the app reads the collections file again, and the file does not show
# the new collections. The app puts the old file back.
kindle-collections-not-back = 書き込んだコレクションを読み戻せなかったため、古いファイルに戻しました。もう一度同期してください。

### What a Kindle lacks: the reason of each part of e-reader support.

kindle-lacks-model = Kindleはモデルをシリアル番号でしか示しません。{ -brand-name }はシリアル番号を読み取りません。
kindle-lacks-firmware = このKindleは、ファームウェアのバージョンをストレージに書き込みません。
kindle-lacks-status = Kindleは、{ -brand-name }がUSB経由でアクセスできるファイルに読書ステータスを保存しません。
kindle-lacks-rating = Kindleのストレージには評価が保存されません。
kindle-lacks-time = Kindleのストレージには読書時間が保存されません。
kindle-lacks-colours = Kindleのハイライトには、{ -brand-name }が読み取れる色がありません。ハイライトは黄色として取り込まれ、{ -brand-name }で設定した色はそのまま残ります。
kindle-lacks-modern-colours = Kindleは、ソフトウェア5.18.1以降でハイライトの色を保存します。黄色、ピンク、青、緑のハイライトは、その色のまま取り込まれます。ほかのハイライトは黄色として取り込まれ、{ -brand-name }で設定した色はそのまま残り、Kindleには色が送られません。
kindle-lacks-classic-highlights = Kindleファームウェア1～4の注釈ファイルには、記録を追加する方法の公開された説明がありません。また、ファイルが壊れるとKindle自身のメモが失われます。
kindle-lacks-classic-words = Kindleファームウェア1～4には単語帳機能がありません。
kindle-lacks-unknown = このKindleではまだ本が開かれていないため、{ -brand-name }はKindleがどのファイルを保存するかを判断できません。
kindle-lacks-modern-highlights = Kindleファームウェア5がMOBIの本で使う位置には、公開された説明がありません。また、Kindleは自身の注釈をAmazonに送信します。
kindle-lacks-modern-words = Kindleの単語帳には、単語を追加する方法の公開された説明がありません。
kindle-lacks-modern-collections = Kindleファームウェア5以降は、コレクションを独自のデータベースに保存します。このデータベースはUSBモードでは表示されません。
kindle-lacks-modern-progress = Kindleファームウェア5がMOBIの本で最後に読んだ位置には、公開された説明がありません。
# A Kindle that connects over MTP (USB on Kindles of 2024 and later) and hides the folder
# system/ from the computer: firmware 5.16.3 and 5.17.1 and later.
kindle-mtp-lacks-firmware = このKindleはUSB（MTP）接続ではシステムフォルダーを隠します。ファームウェアのバージョンはそのフォルダーにあります。
kindle-mtp-lacks-words = このKindleはUSB（MTP）接続ではシステムフォルダーを隠します。単語帳はそのフォルダーにあります。

### The reading position of a book on a classic Kindle.

kindle-book-not-there = 本のファイルがKindleにありません。もう一度本を送信してください。
kindle-no-position = Kindleは、この形式の本の読んだ位置を保存しません。
kindle-not-opened = Kindleではまだこの本が開かれていません。Kindleで一度開いてください。
kindle-file-unreadable = Kindleがこの本について保存しているファイルを読み込めません。{ -brand-name }はファイルをそのまま残します。
# "form" is the layout of the data in the file, not a form to fill in.
kindle-file-form = Kindleがこの本について保存しているファイルは、{ -brand-name }が変更しない形式です。
kindle-position-unreadable = { $path }：Kindleがこの本について保存しているファイルを読み込めません
# After the write, the app reads the file again, and the file does not show the new
# position. The app puts the old file back.
kindle-position-not-back = { $path }：書き込んだ位置を読み戻せません。古いファイルに戻しました
