## The messages of a Kobo: crates/ryn-kobo. The sheet of a sync shows them, or the note of
## a highlight that stays in Readwyn: "Middlemarch: highlights cannot go to the device: …".

# The Kobo has book files that it has not added to its database yet. $files names the first
# files (device paths, "Books/Dune.epub, Books/Emma.kepub.epub"), and ends with "…" if there
# are more. $count is the number of all such files.
kobo-still-adding-files = { $count ->
   *[other] Kobo 仍在添加 { $count } 本图书（{ $files }）；请弹出它，等待添加完成，然后重新连接
}
kobo-still-adding-highlights-files = { $count ->
   *[other] Kobo 仍在添加 { $count } 本图书（{ $files }）；高亮将在下次同步时写入
}
kobo-card-not-mounted = 存储卡未装载
kobo-book-not-on-device = 图书文件不在设备上
kobo-not-opened = Kobo 尚未打开这本书，因此其数据库中还没有这本书的章节
# A file of the device that Readwyn refuses: "/Volumes/KOBOeReader/.kobo is not a folder; …".
kobo-not-a-folder-open = { $path } 不是文件夹；{ -brand-name } 不会打开此设备数据库
kobo-not-a-file-open = { $path } 不是文件；{ -brand-name } 不会打开此设备数据库
kobo-not-a-file-write = { $path } 不是文件；{ -brand-name } 不会写入此设备
kobo-too-large-write = { $path } 大于 { $size } MB；{ -brand-name } 不会写入此设备
# The device database does not read: it is damaged, it is not SQLite, or a read ran past
# its time limit.
kobo-database-unreadable = { -brand-name } 无法读取设备数据库
# The table of the books of the device database is a view, computes its values, or lacks
# columns.
kobo-database-unusable = 设备数据库中没有 { -brand-name } 可以读取的图书表；{ -brand-name } 不会打开它
kobo-linked-file-open = { $path } 在设备上有另一个名称；{ -brand-name } 不会打开此设备数据库
# The check of the pages of the device database fails before a write.
kobo-damaged-write = 设备数据库已损坏；{ -brand-name } 不会写入此设备
# The restore of a Kobo backup (`readwyn-cli device restore`) whose database is damaged or
# is not the database of a Kobo.
kobo-damaged-backup = 此备份的数据库已损坏；{ -brand-name } 不会将其恢复到 Kobo
# The check of the layout of the device database before a write (docs/devices/kobo.md, "Supported
# database versions"). The error of the write and the list "Not available on this Kobo" of
# the Sync screen show them. $version is the number of DbVersion; $table a table name.
kobo-layout-no-version = 这台 Kobo 的数据库没有数据库版本，因此 { -brand-name } 不会向其写入任何内容。
kobo-layout-too-old = 这台 Kobo 的固件早于 3.19（数据库版本 { $version }），因此 { -brand-name } 不会向其数据库写入任何内容。请更新 Kobo。
kobo-layout-too-new = { -brand-name } 无法识别这台 Kobo 的数据库（数据库版本 { $version }），因此不会向其写入任何内容。请更新 { -brand-name }。
kobo-layout-table = { -brand-name } 无法识别这台 Kobo 数据库中的表 { $table }（数据库版本 { $version }），因此不会向其写入任何内容。请更新 { -brand-name }。
# The parts that an older Kobo firmware lacks, in the list "Not available on this Kobo".
kobo-lacks-time = 这台 Kobo 不保存阅读时长：它的数据库来自固件 3.19，该版本没有这一列。
kobo-lacks-colours = 此 Kobo 固件不保存高亮颜色。高亮以黄色导入，在 { -brand-name } 中设置的颜色会保留。
kobo-lacks-words = 早于 4.3 的 Kobo 固件没有我的生词功能。
kobo-lacks-collections = 这台 Kobo 的数据库没有收藏夹。
# A library shelf whose name the Kobo keeps for a collection of its own.
kobo-system-collection = Kobo 将收藏夹“{ $name }”保留给自己使用，因此 { -brand-name } 不会写入它。
