## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
   *[other] { $shown } 本书
}

### The selection bar.

many-selected = 已选择 { $books }
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = 所选 { $books }的操作
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] ⌘-点击更多图书，然后选择 … › 合并为一本书…
   *[other] Ctrl+点击更多图书，然后选择 … › 合并为一本书…
}
many-bar-edit = 编辑详细信息…
many-bar-shelf = 添加到书架
many-bar-status = 状态
many-bar-remove = 移除…
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = 取消选择
# The key cap after "Clear".
many-key-esc = Esc
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = 已取消选择
many-status-heading = { $books }的状态
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = 已将 { $books }的状态设为{ $status }
many-no-status = 无状态
many-no-status-line = 这些图书将不在任何状态标签页中显示。进度会保留。
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = 进度为 100% 的图书将从 0% 开始新一次阅读
many-shelves-heading = 将 { $books }添加到书架
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = 这 { $count } 本书中的 { $on } 本
many-shelf-add = 添加
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = 书架之后：新书架（用于输入新书架名称的字段），然后是添加。在最后一个书架上，下方向键可转到该字段。
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = 这 { $count } 本书中的 { $on } 本。书架之后：新书架（用于输入新书架名称的字段），然后是添加。在最后一个书架上，下方向键可转到该字段。
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = 已将 { $books }添加到 { $shelf }
many-cancel = 取消

### The alert of "Remove…".

many-remove-title = 要从 { $library } 中移除 { $books }吗？
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = 书库
# A title of a book in the text of the alert.
many-quoted-title = 《{ $title }》
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
many-remove-others = { $named }和另外 { $others ->
   *[other] { $others } 本书
}
many-remove-go = { $subject }及其文件将被移除。
many-remove-go-highlights = { $subject }及其文件和 { $highlights ->
   *[other] { $highlights } 条高亮
}将被移除。
many-remove-go-reviews = { $subject }及其文件和{ $reviews ->
   *[other] 你的书评
}将被移除。
many-remove-go-highlights-reviews = { $subject }及其文件、{ $highlights ->
   *[other] { $highlights } 条高亮
}和{ $reviews ->
   *[other] 你的书评
}将被移除。
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = 你的 { $kind } 上的副本会保留。
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = 移除后出现的提示会在几秒钟内提供“撤销”。之后你将无法恢复它们。释放书库的空间时，它们的数据会从磁盘上清除。
many-remove-button = 移除 { $books }
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = 已移除 { $count ->
   *[other] { $shown } 本书
}。

### The sheet "Edit details of many books".

many-title = 编辑 { $books }的详细信息
# The books after the first covers: "and 7 more".
many-more = 还有 { $count } 本
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }、{ $second } 和另外 { $others ->
   *[other] { $others } 位作者
}
# The status while the app reads the details.
many-reading = 正在读取详细信息
many-authors = 作者
many-genres = 类型
many-tags = 标签
many-series = 系列
many-number = 系列序号
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = 按顺序编号
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = 起始序号
many-publisher = 出版社
many-published = 出版日期
many-language = 语言
many-section = 3D 书库分区
# The modes of a list field.
many-mode-replace = 替换为
many-mode-add = 添加
many-mode-remove = 移除
# The placeholders of the fields.
many-mixed = 多个值
many-add-author = 添加作者
many-add-genre = 添加类型
many-add-tag = 添加标签
many-not-set = 未设置
many-automatic = 自动
# The second line of Automatic in the section menu.
many-automatic-line = 根据类型和标签
# The line under a changed field: "Was Mixed values · Undo".
many-was = 原为
many-undo = 撤销
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] 每本书都会保留它的其他作者。
    [genres] 每本书都会保留它的其他类型。
   *[tags] 每本书都会保留它的其他标签。
}
many-was-remove = 已有此项的每本书都会移除此项。
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = { $from } 到 { $last }，按书库的顺序：{ $order }
many-changes = { $count ->
    [0] 没有更改。
   *[other] { $count } 处更改。
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
   *[other] 这些图书中有 { $count } 本在你的 { $kind } 上。在你再次发送之前，设备上的图书会保留旧的详细信息。
}
many-save = 保存 { $books }
# The status while the app saves.
many-saving = 正在保存详细信息
many-nothing-changed = 没有任何更改。
many-saved = 已保存 { $count ->
   *[other] { $shown } 本书
}。

### The alert of Cancel with changes.

many-discard-title = { $count ->
   *[other] 要放弃 { $count } 处更改吗？
}
# The fields in the text of the alert.
many-field-authors = 作者
many-field-series = 系列
many-field-number = 系列序号
many-field-publisher = 出版社
many-field-published = 出版日期
many-field-language = 语言
many-field-genres = 类型
many-field-tags = 标签
many-field-section = 3D 书库分区
many-fields-others = { $first }、{ $second }和另外 { $others ->
   *[other] { $others } 个字段
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields }{ $number ->
   *[other] 将恢复原样。
}
many-keep-editing = 继续编辑
many-discard = 放弃更改

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }，多个值
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = 起始序号（留空则为 1）
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = 撤销对{ $field }的更改
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }、{ $title }
many-titles-more = { $all }，{ $more }
