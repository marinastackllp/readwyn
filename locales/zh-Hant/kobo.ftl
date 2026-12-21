## The messages of a Kobo: crates/ryn-kobo. The sheet of a sync shows them, or the note of
## a highlight that stays in Readwyn: "Middlemarch: highlights cannot go to the device: …".

# The Kobo has book files that it has not added to its database yet. $files names the first
# files (device paths, "Books/Dune.epub, Books/Emma.kepub.epub"), and ends with "…" if there
# are more. $count is the number of all such files.
kobo-still-adding-files = { $count ->
   *[other] Kobo 仍在加入 { $count } 本書籍（{ $files }）；請退出 Kobo，等它完成後再重新連接
}
kobo-still-adding-highlights-files = { $count ->
   *[other] Kobo 仍在加入 { $count } 本書籍（{ $files }）；螢光標記將在下次同步時寫入
}
kobo-card-not-mounted = 記憶卡尚未掛載
kobo-book-not-on-device = 書籍檔案不在裝置上
kobo-not-opened = Kobo 尚未打開這本書，因此它的資料庫中還沒有這本書的章節
# A file of the device that Readwyn refuses: "/Volumes/KOBOeReader/.kobo is not a folder; …".
kobo-not-a-folder-open = { $path } 不是資料夾；{ -brand-name } 不會打開此裝置資料庫
kobo-not-a-file-open = { $path } 不是檔案；{ -brand-name } 不會打開此裝置資料庫
kobo-not-a-file-write = { $path } 不是檔案；{ -brand-name } 不會寫入此裝置
kobo-too-large-write = { $path } 大於 { $size } MB；{ -brand-name } 不會寫入此裝置
# The device database does not read: it is damaged, it is not SQLite, or a read ran past
# its time limit.
kobo-database-unreadable = { -brand-name } 無法讀取裝置資料庫
# The table of the books of the device database is a view, computes its values, or lacks
# columns.
kobo-database-unusable = 裝置資料庫中沒有 { -brand-name } 能讀取的書籍資料表；{ -brand-name } 不會打開它
kobo-linked-file-open = { $path } 在裝置上有另一個名稱；{ -brand-name } 不會打開此裝置資料庫
# The check of the pages of the device database fails before a write.
kobo-damaged-write = 裝置資料庫已損毀；{ -brand-name } 不會寫入此裝置
# The restore of a Kobo backup (`readwyn-cli device restore`) whose database is damaged or
# is not the database of a Kobo.
kobo-damaged-backup = 此備份的資料庫已損毀；{ -brand-name } 不會將它還原到 Kobo
# The check of the layout of the device database before a write (docs/devices/kobo.md, "Supported
# database versions"). The error of the write and the list "Not available on this Kobo" of
# the Sync screen show them. $version is the number of DbVersion; $table a table name.
kobo-layout-no-version = 這台 Kobo 的資料庫沒有資料庫版本，因此 { -brand-name } 不會寫入任何內容。
kobo-layout-too-old = 這台 Kobo 的韌體早於 3.19（資料庫版本 { $version }），因此 { -brand-name } 不會寫入它的資料庫。請更新 Kobo。
kobo-layout-too-new = { -brand-name } 無法辨識這台 Kobo 的資料庫（資料庫版本 { $version }），因此不會寫入任何內容。請更新 { -brand-name }。
kobo-layout-table = { -brand-name } 無法辨識這台 Kobo 資料庫中的資料表 { $table }（資料庫版本 { $version }），因此不會寫入任何內容。請更新 { -brand-name }。
# The parts that an older Kobo firmware lacks, in the list "Not available on this Kobo".
kobo-lacks-time = 這台 Kobo 不會保留閱讀時間：它的資料庫來自韌體 3.19，該版本沒有這一欄。
kobo-lacks-colours = 此 Kobo 韌體不會保留螢光標記的顏色。螢光標記匯入後為黃色，而在 { -brand-name } 中設定的顏色會保留。
kobo-lacks-words = 早於 4.3 的 Kobo 韌體沒有我的字詞。
kobo-lacks-collections = 這台 Kobo 的資料庫沒有收藏集。
# A library shelf whose name the Kobo keeps for a collection of its own.
kobo-system-collection = Kobo 將收藏集「{ $name }」保留給自己使用，因此 { -brand-name } 不會寫入它。
