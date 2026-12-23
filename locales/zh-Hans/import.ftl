## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = 添加
# The status while the app adds the books.
import-adding-books = 正在添加图书
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = 正在添加第 { $current } 本书，共 { $total } 本
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = 正在将第 { $current } 本书转换为 EPUB 3，共 { $total } 本
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = 正在上传第 { $current } 本书，共 { $total } 本
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
import-added = { $count ->
    [0] 未添加图书。
   *[other] 已添加 { $count } 本书。
}
import-added-to = { $count ->
    [0] 未添加图书。
   *[other] 已将 { $count } 本书添加到 { $library }。
}
import-files-skipped = { $count ->
   *[other] 已跳过 { $count } 个文件。
}
import-already = { $count } 本已在书库中。
# A comic archive without a page image.
import-no-pages = 已跳过“{ $name }”：它没有页面图像。
# The reason is a sentence of the importer.
import-failed = { $name } 失败：{ $reason }
import-more-failed = 另有 { $count } 个文件失败。
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = 书库

### The overlay of a drop.

import-drop-accepted = { -brand-name } 可添加 EPUB、MOBI、AZW3、PDF 和 OEB 文件以及 CBZ、CB7 和 CBT 漫画，并将 MOBI、AZW3、PDF 和 OEB 转换为 EPUB 3。
import-drop-unsaved = 请先保存或取消你的更改
import-drop-no-library = 打开书库以添加图书
import-drop-no-library-note = 请先创建书库，或从 calibre 导入书库。
import-drop-cant-add = { -brand-name } 无法添加这些文件
import-drop-cant-add-books = { $system ->
    [mac] 这台 Mac 无法添加图书
   *[other] 这台电脑无法添加图书
}
# The name is the name of the other device.
import-drop-needs-admin = 在 { $name } 上添加图书需要管理员权限级别。
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = 拖放到此处以将 { $count ->
   *[other] { $count } 本书
}添加到 { $library }
# Before import-drop-accepted.
import-drop-skipped = { $count ->
   *[other] 将跳过 { $count } 个文件。
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
   *[other] { -brand-name } 会读取图书的详细信息。
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
   *[other] { -brand-name } 会读取图书的详细信息，并将 { $formats } 转换为 EPUB 3。
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest } 和 { $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = 已跳过
import-drop-folder = 文件夹
import-drop-file = 文件
# The files after the first rows of the list: "and 7 more".
import-drop-more = 以及另外 { $count } 个

### Import from calibre.

import-title = 从 calibre 导入
import-subtitle = { -brand-name } 会将你的 calibre 书库复制一次。calibre 完全保持原样。
# The labels of the fields.
import-field-source = calibre 书库
import-field-into = 导入到
import-field-keeps = 导入的内容
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = 导入的内容：{ $items }
import-keeps-and = { $all }，{ $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }。{ $time }{ $using }
# What comes over from calibre.
import-keep-details = 书名、作者、系列和标签
import-keep-files = 图书文件和封面
import-keep-ids = 图书 ID 和标识符
import-keep-ratings = 评分和书评
import-keep-kobo = Kobo 阅读数据
import-keep-goodreads = Goodreads 书架和日期
import-keep-converted = MOBI、AZW3 和 PDF 转换为 EPUB 3
import-choose = 选择…
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = 选择其他 calibre 书库…
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = 当前的 calibre 书库：{ $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $line }，位于 { $folder }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }。新书库现在的名称是 { $name }。
# The button of the folder dialog.
import-choose-prompt = 选择
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = 正在读取书库…
import-new-library = 新书库
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = 导入到新书库
import-name-placeholder = 书库名称
# A library without books, in the list of the libraries.
import-empty = 空
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }，空
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }，{ $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = 第 { $index } 个，共 { $count } 个
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = 标识符
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = 图书
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = 正在查找 { $library } 已有的图书…
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] { $library } 已有此 calibre 书库中的所有图书。
   *[other] 有 { $new } 本书尚未加入 { $library }。
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = 勾选末尾的图书可再导入一个副本。
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = 已在 { $library } 中 · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = 选择书库后会显示所需时间。
import-keep-using = 导入期间你可以继续使用 { -brand-name }。图书导入后会陆续显示。
import-cancel = 取消
# The status while the app starts the import.
import-starting = 正在开始导入
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = 窗口现在显示图书将导入的书库。
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = 请选择你的 calibre 书库所在的文件夹。
import-sandbox-note = { $system ->
    [mac] { -brand-name } 只能打开你选择的文件夹。访达会在 { $default } 打开。
   *[other] { -brand-name } 只能打开你选择的文件夹。选择文件夹的窗口会在 { $default } 打开。
}
import-sandbox-button = 选择 calibre 书库…

### Import from an e-reader: crates/ryn-view/src/import/device.rs, and the boards
### ImportDevice*.dc.html and WelcomeDevice.dc.html. "device" is the name of the e-reader:
### "Kobo Clara 2E".

# The title of the sheet, and the way on the welcome page.
import-device-title = 从 { $device } 导入
# The item of the menu of "Add books".
import-device-menu = 从 { $device } 导入…
# The line under import-device-title on the welcome page.
import-device-welcome-line = 将其中的图书复制到此书库。电子阅读器保持原样。
import-device-subtitle = { -brand-name } 会复制图书。电子阅读器保持原样。
# The label of the list.
import-device-books = 图书
# While the app reads the list of the books from the e-reader.
import-device-reading = 正在读取电子阅读器…
# Under the label "Books": the count of the books that the library does not have.
import-device-new = { $count ->
   *[other] 电子阅读器上有 { $count } 本书不在 { $library } 中。
}
# After import-device-new, if the library has some of the books.
import-device-have = { $count ->
   *[other] 另有 { $count } 本已在其中。
}
# The check box that ticks every book, or none.
import-device-all = 所有图书
# At the right of import-device-all: "3 of 4 chosen".
import-device-chosen = 已选择 { $chosen } 本，共 { $total } 本
# The heading over the books that cannot come in, with their count.
import-device-cannot = 这些图书无法导入 · { $count }
# Why a book cannot come in, at the right of its row.
import-device-protected = 有复制保护
import-device-cloud = 只在云端，不在电子阅读器上
# "format" is the extension of the file: "TXT".
import-device-format = { -brand-name } 不能读取 { $format } 文件
import-device-gone = 它的文件已不在电子阅读器上
import-device-damaged = 它的文件已损坏
# How far the user read a book on the e-reader, after its size: "1.1 MB · 62% read".
import-device-read = 已读 { $percent }
import-device-finished = 已读完
import-device-not-opened = 未打开
# A row for a screen reader, after its title: "by Jane Austen. 1.1 MB, 62% read". "facts"
# also holds a reason: "by Andy Weir. Has copy protection".
import-device-row-spoken = { $author } 著。{ $facts }
# The notice under the list, and under it, when the sheet offers books.
import-device-sync = 你的进度、高亮和笔记会随同步一起导入。
import-device-sync-offer = 图书导入后，{ -brand-name } 会提供同步。
# The sheet when the library has every book of the e-reader.
import-device-none = { $device } 上的每本书都已在 { $library } 中。
# The sheet when the e-reader has no book.
import-device-no-books = { $device } 上没有图书。
import-device-cancel = 取消
import-device-done = 完成
# The title of the import in the sidebar while it runs.
import-device-running = 正在从 { $device } 导入
# The notice in the library while the import runs, under its bar.
import-device-note = 请保持 { $device } 的连接。导入期间你可以阅读。
# The notice after the import. "books" is a count: "10 books".
import-device-imported = 已从 { $device } 将 { $books }导入 { $library }。
import-device-imported-none = 没有从 { $device } 导入新图书。
import-device-left-out = { $count ->
   *[other] { $count } 本书未能导入。
}
# A book that did not come in, and why, under import-device-left-out.
import-device-why-protected = { $title }：有复制保护
import-device-why-cloud = { $title }：只在云端，不在电子阅读器上
import-device-why-format = { $title }：{ -brand-name } 不能读取 { $format } 文件
import-device-why-gone = { $title }：它的文件已不在电子阅读器上
import-device-why-damaged = { $title }：文件已损坏
import-device-more = { $count ->
   *[other] 另有 { $count } 本书未能导入。
}
# The buttons of the notice.
import-device-show = 显示新图书
import-device-bring = 导入进度和高亮…
# The notice after a fault. The message of the fault follows import-device-stopped, for
# example "The disk is full. Make space on the disk, then try again."
import-device-unplugged = 导入已停止：电子阅读器已断开连接。
import-device-stopped = 导入已停止。
import-device-connect-again = { $books }中已有 { $done } 本导入 { $library }。请连接电子阅读器并重新导入，以导入其余图书。
import-device-again = { $books }中已有 { $done } 本导入 { $library }。请重新导入，以导入其余图书。

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = 从 Goodreads 导入
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = 从 Goodreads 导出文件导入你的书架、评分、书评和阅读日期。
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = 在 goodreads.com 上打开 { $books }，然后打开 { $export }。
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = 点击 { $button }。导出文件准备好后，将其下载。
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = 在此处选择该文件。文件名为 { $file }。
# The notice under the steps: the import adds no book.
import-goodreads-notice = 只会更改 { $library } 中已有的图书。
import-goodreads-notice-note = 你会先看到每处更改。书评会完整导入，长书评也一样。
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = 选择文件…
import-goodreads-prompt = 选择
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = { -brand-name } 无法读取此文件。请选择“Export Library”生成的文件。
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = 此文件太大，无法导入：{ -brand-name } 最多读取 { $size } MB。未导入任何内容。请拆分该文件，然后分别导入每个部分。
# The chosen file is not text.
import-goodreads-not-text = 此文件不是 Goodreads 书库导出文件：它不是文本文件。请选择“Export Library”生成的文件。
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = 正在读取导出文件…
import-goodreads-reading-note = { -brand-name } 会在 { $library } 中查找导出文件中的每本书。
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · 勾选要导入的更改。在你导入之前，不会更改任何内容。
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = 按 Goodreads ID 找到
import-goodreads-found-by-isbn = 按 ISBN 找到
import-goodreads-found-by-title = 按书名和作者找到
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
import-goodreads-whole-review = 完整书评共 { $length } 个字符。{ $library } 中只有前 { $start } 个：与 Goodreads 同步只能获取这么多。
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = 这些会一起导入。
# The button of the review.
import-goodreads-import-changes = { $count ->
   *[other] 导入 { $count } 处更改
}
# The button of the review while the app reads the export.
import-goodreads-import = 导入
# The button of the review while the import runs.
import-goodreads-importing = 正在导入…
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = 未导入
import-goodreads-not-imported-tail = { " " }· { $count ->
   *[other] 导出文件中的 { $count } 本书
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = 不在 { $library } 中
import-goodreads-several-books = 与 { $library } 中的 { $count } 本书匹配
import-goodreads-another-edition = 导出文件中的另一版本已匹配这本书
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
   *[other] 导出文件中另有 { $count } 本书与 { $library } 中相同。
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = 没有需要导入的内容
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
   *[other] 导出文件中的其他 { $count } 本书与 { $library } 中相同。
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
    [1] 导出文件中的这本书与 { $library } 中相同。
   *[other] 导出文件中的 { $count } 本书都与 { $library } 中相同。
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = 导出文件中没有任何图书在 { $library } 中。
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = 已从 Goodreads 导入
import-goodreads-done-changed = { $count ->
   *[other] 已更改 { $library } 中的 { $count } 本书
}
import-goodreads-done-nothing = { $library } 中没有任何更改。
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· 这些未导入
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = 未勾选。
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
   *[other] 已从 Goodreads 导入 { $count } 本书的更改。
}
