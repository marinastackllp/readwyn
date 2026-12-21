## The messages of a Kindle: crates/ryn-kindle. The sheet of a sync, the facts of the
## device in Settings › Devices, and a toast show them (the boards Device*.dc.html and
## Sync*.dc.html of design/quire/).

### Collections of a classic Kindle.

# The title of the notice of a review with collection changes.
kindle-restart-title = 重新启动 Kindle 以查看收藏夹
kindle-restart-steps = 应用后，请弹出 Kindle 并拔下它。在 Kindle 上，按 Home，然后按 Menu，选择 Settings，再按一次 Menu，然后选择 Restart。按电源按钮不会加载收藏夹。{ -brand-name } 会先备份旧的收藏夹文件。
# The toast after a sync that wrote collections.
kindle-restart-toast = 请重新启动 Kindle 以查看收藏夹。
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collection-form = Kindle 文件中的一个收藏夹采用了 { -brand-name } 不会更改的格式。
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collections-form = Kindle 的收藏夹文件采用了 { -brand-name } 不会更改的格式。
kindle-collections-classic-only = 只有 Kindle 固件 1 到 4 将收藏夹保存在文件中。
kindle-collections-unreadable = 无法读取 Kindle 的收藏夹文件：它不是常规文件，或者太大。{ -brand-name } 会保持收藏夹原样。
kindle-collections-book-missing = { $path }：图书文件不在 Kindle 上
# After the write, the app reads the collections file again, and the file does not show
# the new collections. The app puts the old file back.
kindle-collections-not-back = 重新读取时未找到新的收藏夹，因此已恢复旧文件。请重新同步。

### What a Kindle lacks: the reason of each part of e-reader support.

kindle-lacks-model = Kindle 只在序列号中标明其型号，而 { -brand-name } 不读取序列号。
kindle-lacks-firmware = 这台 Kindle 不会将其固件版本写入存储空间。
kindle-lacks-status = 在 { -brand-name } 可以通过 USB 访问的文件中，Kindle 不保存阅读状态。
kindle-lacks-rating = Kindle 不在其存储空间中保存评分。
kindle-lacks-time = Kindle 不在其存储空间中保存阅读时长。
kindle-lacks-colours = Kindle 高亮没有 { -brand-name } 可以读取的颜色。它们以黄色导入，在 { -brand-name } 中设置的颜色会保留。
kindle-lacks-modern-colours = Kindle 从软件 5.18.1 起保存高亮的颜色。黄色、粉色、蓝色和绿色高亮导入时保留其颜色。其他高亮以黄色导入，在 { -brand-name } 中设置的颜色会保留，且不会有颜色发送到 Kindle。
kindle-lacks-classic-highlights = Kindle 固件 1 到 4 的批注文件没有公开的说明介绍如何添加记录，而文件一旦损坏，Kindle 自己的笔记就会丢失。
kindle-lacks-classic-words = Kindle 固件 1 到 4 没有 Vocabulary Builder。
kindle-lacks-unknown = 这台 Kindle 还没有打开过图书，因此 { -brand-name } 无法判断它保存哪些文件。
kindle-lacks-modern-highlights = Kindle 固件 5 在 MOBI 图书中的位置没有公开的说明，而且 Kindle 会将它自己的批注发送到 Amazon。
kindle-lacks-modern-words = Kindle 的 Vocabulary Builder 没有公开的说明介绍如何添加词。
kindle-lacks-modern-collections = Kindle 固件 5 及更高版本将收藏夹保存在自己的数据库中，USB 模式不会显示该数据库。
kindle-lacks-modern-progress = Kindle 固件 5 在 MOBI 图书中的上次阅读位置没有公开的说明。
# A Kindle that connects over MTP (USB on Kindles of 2024 and later) and hides the folder
# system/ from the computer: firmware 5.16.3 and 5.17.1 and later.
kindle-mtp-lacks-firmware = 这台 Kindle 通过 USB（MTP）连接时会隐藏其 system 文件夹，而固件版本就在该文件夹中。
kindle-mtp-lacks-words = 这台 Kindle 通过 USB（MTP）连接时会隐藏其 system 文件夹，而 Vocabulary Builder 就在该文件夹中。

### The reading position of a book on a classic Kindle.

kindle-book-not-there = 图书文件不在 Kindle 上。请重新发送这本书。
kindle-no-position = 对于这种格式的图书，Kindle 不保存阅读位置。
kindle-not-opened = Kindle 还没有打开过这本书。请在 Kindle 上打开它一次。
kindle-file-unreadable = 无法读取 Kindle 为这本书保存的文件。{ -brand-name } 会保持其原样。
# "form" is the layout of the data in the file, not a form to fill in.
kindle-file-form = Kindle 为这本书保存的文件采用了 { -brand-name } 不会更改的格式。
kindle-position-unreadable = { $path }：无法读取 Kindle 为这本书保存的文件
# After the write, the app reads the file again, and the file does not show the new
# position. The app puts the old file back.
kindle-position-not-back = { $path }：重新读取时未找到新的阅读位置；已恢复旧文件
