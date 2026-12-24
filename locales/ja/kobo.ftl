kobo-still-adding-files = { $count ->
   *[other] Koboはまだ{ $count }冊の本（{ $files }）を追加中です。Koboを取り出し、追加が終わるのを待ってから、もう一度接続してください
}
kobo-still-adding-highlights-files = { $count ->
   *[other] Koboはまだ{ $count }冊の本（{ $files }）を追加中です。ハイライトは次回の同期で書き込まれます
}
kobo-card-not-mounted = カードがマウントされていません
kobo-book-not-on-device = 本のファイルがデバイスにありません
kobo-not-opened = Koboでまだこの本が開かれていないため、章がデータベースにありません
kobo-not-a-folder-open = { $path }はフォルダーではありません。{ -brand-name }はこのデバイスのデータベースを開きません
kobo-not-a-file-open = { $path }はファイルではありません。{ -brand-name }はこのデバイスのデータベースを開きません
kobo-not-a-file-write = { $path }はファイルではありません。{ -brand-name }はこのデバイスに書き込みません
kobo-too-large-write = { $path }は{ $size } MBを超えています。{ -brand-name }はこのデバイスに書き込みません
kobo-database-unreadable = { -brand-name }はデバイスのデータベースを読み取れません
kobo-database-unusable = デバイスのデータベースに、{ -brand-name }が読み取れる本のテーブルがありません。{ -brand-name }はこのデータベースを開きません
kobo-linked-file-open = { $path }は、デバイス上では別の名前になっています。{ -brand-name }はこのデバイスのデータベースを開きません
kobo-damaged-write = デバイスのデータベースが壊れています。{ -brand-name }はこのデバイスに書き込みません
kobo-damaged-backup = このバックアップのデータベースは壊れています。{ -brand-name }はこのバックアップをKoboに戻しません
kobo-layout-no-version = このKoboのデータベースにはデータベースのバージョンがないため、{ -brand-name }は何も書き込みません。
kobo-layout-too-old = このKoboのファームウェアは3.19より古いため（データベースのバージョン{ $version }）、{ -brand-name }はデータベースに何も書き込みません。Koboを更新してください。
kobo-layout-too-new = { -brand-name }はこのKoboのデータベース（データベースのバージョン{ $version }）を認識できないため、何も書き込みません。{ -brand-name }をアップデートしてください。
kobo-layout-table = { -brand-name }はこのKoboのデータベース（データベースのバージョン{ $version }）にあるテーブル{ $table }を認識できないため、何も書き込みません。{ -brand-name }をアップデートしてください。
kobo-lacks-time = このKoboには読書時間が保存されません。データベースがファームウェア3.19のもので、その列がないためです。
kobo-lacks-time-old-firmware = 4.0より古いKoboファームウェアでは読書時間が保存されません。
kobo-lacks-colours = このKoboファームウェアは、ハイライトの色を保存しません。ハイライトは黄色として取り込まれ、{ -brand-name }で設定した色はそのまま残ります。
kobo-lacks-words = 4.3より古いKoboファームウェアには単語帳がありません。
kobo-lacks-collections = このKoboのデータベースにはコレクションがありません。
kobo-system-collection = Koboはコレクション「{ $name }」を自身用に使うため、{ -brand-name }はこのコレクションを書き込みません。
