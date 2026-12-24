kobo-still-adding-files = { $count ->
   *[other] { $maker } 仍在添加 { $count } 本图书（{ $files }）；请弹出它，等待添加完成，然后重新连接
}
kobo-still-adding-highlights-files = { $count ->
   *[other] { $maker } 仍在添加 { $count } 本图书（{ $files }）；高亮将在下次同步时写入
}
kobo-card-not-mounted = 存储卡未装载
kobo-book-not-on-device = 图书文件不在设备上
kobo-not-opened = { $maker } 尚未打开这本书，因此其数据库中还没有这本书的章节
kobo-not-a-folder-open = { $path } 不是文件夹；{ -brand-name } 不会打开此设备数据库
kobo-not-a-file-open = { $path } 不是文件；{ -brand-name } 不会打开此设备数据库
kobo-not-a-file-write = { $path } 不是文件；{ -brand-name } 不会写入此设备
kobo-too-large-write = { $path } 大于 { $size } MB；{ -brand-name } 不会写入此设备
kobo-database-unreadable = { -brand-name } 无法读取设备数据库
kobo-database-unusable = 设备数据库中没有 { -brand-name } 可以读取的图书表；{ -brand-name } 不会打开它
kobo-linked-file-open = { $path } 在设备上有另一个名称；{ -brand-name } 不会打开此设备数据库
kobo-damaged-write = 设备数据库已损坏；{ -brand-name } 不会写入此设备
kobo-damaged-backup = 此备份的数据库已损坏；{ -brand-name } 不会将其恢复到 { $maker }
kobo-layout-no-version = 这台 { $maker } 的数据库没有数据库版本，因此 { -brand-name } 不会向其写入任何内容。
kobo-layout-too-old = 这台 { $maker } 的固件早于 3.19（数据库版本 { $version }），因此 { -brand-name } 不会向其数据库写入任何内容。请更新 { $maker }。
kobo-layout-too-new = { -brand-name } 无法识别这台 { $maker } 的数据库（数据库版本 { $version }），因此不会向其写入任何内容。请更新 { -brand-name }。
kobo-layout-table = { -brand-name } 无法识别这台 { $maker } 数据库中的表 { $table }（数据库版本 { $version }），因此不会向其写入任何内容。请更新 { -brand-name }。
kobo-lacks-time = 这台 { $maker } 不保存阅读时长：它的数据库来自固件 3.19，该版本没有这一列。
kobo-lacks-time-old-firmware = 早于 4.0 的 Kobo 固件不保存阅读时长。
kobo-lacks-colours = 此 { $maker } 固件不保存高亮颜色。高亮以黄色导入，在 { -brand-name } 中设置的颜色会保留。
kobo-lacks-words = 早于 4.3 的 Kobo 固件没有我的生词功能。
kobo-lacks-collections = 这台 { $maker } 的数据库没有收藏夹。
kobo-system-collection = { $maker } 将收藏夹“{ $name }”保留给自己使用，因此 { -brand-name } 不会写入它。
