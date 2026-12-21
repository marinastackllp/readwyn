## The messages of a Kobo: crates/ryn-kobo. The sheet of a sync shows them, or the note of
## a highlight that stays in Readwyn: "Middlemarch: highlights cannot go to the device: …".

# The Kobo has book files that it has not added to its database yet. $files names the first
# files (device paths, "Books/Dune.epub, Books/Emma.kepub.epub"), and ends with "…" if there
# are more. $count is the number of all such files.
kobo-still-adding-files = { $count ->
   *[other] Koboはまだ{ $count }冊の本（{ $files }）を追加中です。Koboを取り出し、追加が終わるのを待ってから、もう一度接続してください
}
kobo-still-adding-highlights-files = { $count ->
   *[other] Koboはまだ{ $count }冊の本（{ $files }）を追加中です。ハイライトは次回の同期で書き込まれます
}
kobo-card-not-mounted = カードがマウントされていません
kobo-book-not-on-device = 本のファイルがデバイスにありません
kobo-not-opened = Koboでまだこの本が開かれていないため、章がデータベースにありません
# A file of the device that Readwyn refuses: "/Volumes/KOBOeReader/.kobo is not a folder; …".
kobo-not-a-folder-open = { $path }はフォルダーではありません。{ -brand-name }はこのデバイスのデータベースを開きません
kobo-not-a-file-open = { $path }はファイルではありません。{ -brand-name }はこのデバイスのデータベースを開きません
kobo-not-a-file-write = { $path }はファイルではありません。{ -brand-name }はこのデバイスに書き込みません
kobo-too-large-write = { $path }は{ $size } MBを超えています。{ -brand-name }はこのデバイスに書き込みません
# The device database does not read: it is damaged, it is not SQLite, or a read ran past
# its time limit.
kobo-database-unreadable = { -brand-name }はデバイスのデータベースを読み取れません
# The table of the books of the device database is a view, computes its values, or lacks
# columns.
kobo-database-unusable = デバイスのデータベースに、{ -brand-name }が読み取れる本のテーブルがありません。{ -brand-name }はこのデータベースを開きません
kobo-linked-file-open = { $path }は、デバイス上では別の名前になっています。{ -brand-name }はこのデバイスのデータベースを開きません
# The check of the pages of the device database fails before a write.
kobo-damaged-write = デバイスのデータベースが壊れています。{ -brand-name }はこのデバイスに書き込みません
# The restore of a Kobo backup (`readwyn-cli device restore`) whose database is damaged or
# is not the database of a Kobo.
kobo-damaged-backup = このバックアップのデータベースは壊れています。{ -brand-name }はこのバックアップをKoboに戻しません
# The check of the layout of the device database before a write (docs/devices/kobo.md, "Supported
# database versions"). The error of the write and the list "Not available on this Kobo" of
# the Sync screen show them. $version is the number of DbVersion; $table a table name.
kobo-layout-no-version = このKoboのデータベースにはデータベースのバージョンがないため、{ -brand-name }は何も書き込みません。
kobo-layout-too-old = このKoboのファームウェアは3.19より古いため（データベースのバージョン{ $version }）、{ -brand-name }はデータベースに何も書き込みません。Koboを更新してください。
kobo-layout-too-new = { -brand-name }はこのKoboのデータベース（データベースのバージョン{ $version }）を認識できないため、何も書き込みません。{ -brand-name }をアップデートしてください。
kobo-layout-table = { -brand-name }はこのKoboのデータベース（データベースのバージョン{ $version }）にあるテーブル{ $table }を認識できないため、何も書き込みません。{ -brand-name }をアップデートしてください。
# The parts that an older Kobo firmware lacks, in the list "Not available on this Kobo".
kobo-lacks-time = このKoboには読書時間が保存されません。データベースがファームウェア3.19のもので、その列がないためです。
kobo-lacks-colours = このKoboファームウェアは、ハイライトの色を保存しません。ハイライトは黄色として取り込まれ、{ -brand-name }で設定した色はそのまま残ります。
kobo-lacks-words = 4.3より古いKoboファームウェアには単語帳がありません。
kobo-lacks-collections = このKoboのデータベースにはコレクションがありません。
# A library shelf whose name the Kobo keeps for a collection of its own.
kobo-system-collection = Koboはコレクション「{ $name }」を自身用に使うため、{ -brand-name }はこのコレクションを書き込みません。
