import-add-prompt = 添加
import-adding-books = 正在添加图书
import-adding-progress = 正在添加第 { $current } 本书，共 { $total } 本
import-converting-progress = 正在将第 { $current } 本书转换为 EPUB 3，共 { $total } 本
import-uploading-progress = 正在上传第 { $current } 本书，共 { $total } 本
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
import-no-pages = 已跳过“{ $name }”：它没有页面图像。
import-failed = { $name } 失败：{ $reason }
import-more-failed = 另有 { $count } 个文件失败。
import-not-reviewed = { $count ->
   *[other] { $count } 个文件看起来与你已有的图书相同，因此未添加。
}
import-the-library = 书库

import-drop-accepted = { -brand-name } 可添加 EPUB、MOBI、AZW3、PDF 和 OEB 文件以及 CBZ、CB7 和 CBT 漫画，并将 MOBI、AZW3、PDF 和 OEB 转换为 EPUB 3。
import-drop-unsaved = 请先保存或取消你的更改
import-drop-no-library = 打开书库以添加图书
import-drop-no-library-note = 请先创建书库，或从 calibre 导入书库。
import-drop-cant-add = { -brand-name } 无法添加这些文件
import-drop-cant-add-books = { $system ->
    [mac] 这台 Mac 无法添加图书
   *[other] 这台电脑无法添加图书
}
import-drop-needs-admin = 在 { $name } 上添加图书需要管理员权限级别。
import-drop-add = 拖放到此处以将 { $count ->
   *[other] { $count } 本书
}添加到 { $library }
import-drop-skipped = { $count ->
   *[other] 将跳过 { $count } 个文件。
}
import-drop-details = { $files ->
   *[other] { -brand-name } 会读取图书的详细信息。
}
import-drop-details-converts = { $files ->
   *[other] { -brand-name } 会读取图书的详细信息，并将 { $formats } 转换为 EPUB 3。
}
import-drop-list-and = { $rest } 和 { $last }
import-drop-row-skipped = 已跳过
import-drop-folder = 文件夹
import-drop-file = 文件
import-drop-more = 以及另外 { $count } 个

import-title = 从 calibre 导入
import-subtitle = { -brand-name } 会将你的 calibre 书库复制一次。calibre 完全保持原样。
import-field-source = calibre 书库
import-field-into = 导入到
import-field-keeps = 导入的内容
import-keeps-spoken = 导入的内容：{ $items }
import-keeps-and = { $all }，{ $item }
import-sheet-spoken = { $keeps }。{ $time }{ $using }
import-keep-details = 书名、作者、系列和标签
import-keep-files = 图书文件和封面
import-keep-ids = 图书 ID 和标识符
import-keep-ratings = 评分和书评
import-keep-kobo = Kobo 阅读数据
import-keep-goodreads = Goodreads 书架和日期
import-keep-converted = MOBI、AZW3 和 PDF 转换为 EPUB 3
import-choose = 选择…
import-choose-name = 选择其他 calibre 书库…
import-choose-spoken = 当前的 calibre 书库：{ $folder }
import-scan-spoken = { $line }，位于 { $folder }
import-scan-renamed-spoken = { $found }。新书库现在的名称是 { $name }。
import-choose-prompt = 选择
import-reading = 正在读取书库…
import-new-library = 新书库
import-into-new-spoken = 导入到新书库
import-name-placeholder = 书库名称
import-empty = 空
import-into-empty-spoken = { $name }，空
import-into-library-spoken = { $name }，{ $books }
import-into-place-spoken = 第 { $index } 个，共 { $count } 个
import-keep-identifiers = 标识符
import-field-books = 图书
import-books-comparing = 正在查找 { $library } 已有的图书…
import-books-new = { $new ->
    [0] { $library } 已有此 calibre 书库中的所有图书。
   *[other] 有 { $new } 本书尚未加入 { $library }。
}
import-books-have-note = 勾选末尾的图书可再导入一个副本。
import-books-have = 已在 { $library } 中 · { $count }
import-time-after-choose = 选择书库后会显示所需时间。
import-keep-using = 导入期间你可以继续使用 { -brand-name }。图书导入后会陆续显示。
import-cancel = 取消
import-starting = 正在开始导入
import-window-shows-library = 窗口现在显示图书将导入的书库。
import-sandbox-choose = 请选择你的 calibre 书库所在的文件夹。
import-sandbox-note = { $system ->
    [mac] { -brand-name } 只能打开你选择的文件夹。访达会在 { $default } 打开。
   *[other] { -brand-name } 只能打开你选择的文件夹。选择文件夹的窗口会在 { $default } 打开。
}
import-sandbox-button = 选择 calibre 书库…

import-device-title = 从 { $device } 导入
import-device-menu = 从 { $device } 导入…
import-device-welcome-line = 将其中的图书复制到此书库。电子阅读器保持原样。
import-device-subtitle = { -brand-name } 会复制图书。电子阅读器保持原样。
import-device-books = 图书
import-device-reading = 正在读取电子阅读器…
import-device-new = { $count ->
   *[other] 电子阅读器上有 { $count } 本书不在 { $library } 中。
}
import-device-have = { $count ->
   *[other] 另有 { $count } 本已在其中。
}
import-device-all = 所有图书
import-device-chosen = 已选择 { $chosen } 本，共 { $total } 本
import-device-cannot = 这些图书无法导入 · { $count }
import-device-protected = 有复制保护
import-device-needs-password = 需要密码
import-device-cloud = 只在云端，不在电子阅读器上
import-device-format = { -brand-name } 不能读取 { $format } 文件
import-device-gone = 它的文件已不在电子阅读器上
import-device-damaged = 它的文件已损坏
import-device-read = 已读 { $percent }
import-device-finished = 已读完
import-device-not-opened = 未打开
import-device-row-spoken = { $author } 著。{ $facts }
import-device-sync = 你的进度、高亮和笔记会随同步一起导入。
import-device-sync-offer = 图书导入后，{ -brand-name } 会提供同步。
import-device-none = { $device } 上的每本书都已在 { $library } 中。
import-device-no-books = { $device } 上没有图书。
import-device-cancel = 取消
import-device-done = 完成
import-device-running = 正在从 { $device } 导入
import-device-note = 请保持 { $device } 的连接。导入期间你可以阅读。
import-device-imported = 已从 { $device } 将 { $books }导入 { $library }。
import-device-imported-none = 没有从 { $device } 导入新图书。
import-device-left-out = { $count ->
   *[other] { $count } 本书未能导入。
}
import-device-why-protected = { $title }：有复制保护
import-device-why-needs-password = { $title }：需要密码
import-device-why-cloud = { $title }：只在云端，不在电子阅读器上
import-device-why-format = { $title }：{ -brand-name } 不能读取 { $format } 文件
import-device-why-gone = { $title }：它的文件已不在电子阅读器上
import-device-why-damaged = { $title }：文件已损坏
import-device-more = { $count ->
   *[other] 另有 { $count } 本书未能导入。
}
import-device-show = 显示新图书
import-device-bring = 导入进度和高亮…
import-device-unplugged = 导入已停止：电子阅读器已断开连接。
import-device-stopped = 导入已停止。
import-device-connect-again = { $books }中已有 { $done } 本导入 { $library }。请连接电子阅读器并重新导入，以导入其余图书。
import-device-again = { $books }中已有 { $done } 本导入 { $library }。请重新导入，以导入其余图书。

import-goodreads-title = 从 Goodreads 导入
import-goodreads-subtitle = 从 Goodreads 导出文件导入你的书架、评分、书评和阅读日期。
import-goodreads-step-open = 在 goodreads.com 上打开 { $books }，然后打开 { $export }。
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = 点击 { $button }。导出文件准备好后，将其下载。
import-goodreads-export-library = Export Library
import-goodreads-step-choose = 在此处选择该文件。文件名为 { $file }。
import-goodreads-notice = 只会更改 { $library } 中已有的图书。
import-goodreads-notice-note = 你会先看到每处更改。书评会完整导入，长书评也一样。
import-goodreads-choose = 选择文件…
import-goodreads-prompt = 选择
import-goodreads-not-read = { -brand-name } 无法读取此文件。请选择“Export Library”生成的文件。
import-goodreads-too-large = 此文件太大，无法导入：{ -brand-name } 最多读取 { $size } MB。未导入任何内容。请拆分该文件，然后分别导入每个部分。
import-goodreads-not-text = 此文件不是 Goodreads 书库导出文件：它不是文本文件。请选择“Export Library”生成的文件。
import-goodreads-reading = 正在读取导出文件…
import-goodreads-reading-note = { -brand-name } 会在 { $library } 中查找导出文件中的每本书。
import-goodreads-review-subtitle = { $file } · 勾选要导入的更改。在你导入之前，不会更改任何内容。
import-goodreads-found-by-id = 按 Goodreads ID 找到
import-goodreads-found-by-isbn = 按 ISBN 找到
import-goodreads-found-by-title = 按书名和作者找到
import-goodreads-whole-review = 完整书评共 { $length } 个字符。{ $library } 中只有前 { $start } 个：与 Goodreads 同步只能获取这么多。
import-goodreads-linked = 这些会一起导入。
import-goodreads-import-changes = { $count ->
   *[other] 导入 { $count } 处更改
}
import-goodreads-import = 导入
import-goodreads-importing = 正在导入…
import-goodreads-not-imported = 未导入
import-goodreads-not-imported-tail = { " " }· { $count ->
   *[other] 导出文件中的 { $count } 本书
}
import-goodreads-not-in-library = 不在 { $library } 中
import-goodreads-several-books = 与 { $library } 中的 { $count } 本书匹配
import-goodreads-another-edition = 导出文件中的另一版本已匹配这本书
import-goodreads-same = { $count ->
   *[other] 导出文件中另有 { $count } 本书与 { $library } 中相同。
}
import-goodreads-nothing = 没有需要导入的内容
import-goodreads-nothing-other-same = { $count ->
   *[other] 导出文件中的其他 { $count } 本书与 { $library } 中相同。
}
import-goodreads-nothing-all-same = { $count ->
    [1] 导出文件中的这本书与 { $library } 中相同。
   *[other] 导出文件中的 { $count } 本书都与 { $library } 中相同。
}
import-goodreads-nothing-none = 导出文件中没有任何图书在 { $library } 中。
import-goodreads-nothing-reasons = 导出文件中没有任何图书可以导入 { $library }。列表中说明了原因。
import-goodreads-done-title = 已从 Goodreads 导入
import-goodreads-done-changed = { $count ->
   *[other] 已更改 { $library } 中的 { $count } 本书
}
import-goodreads-done-nothing = { $library } 中没有任何更改。
import-goodreads-done-didnt-come = { " " }· 这些未导入
import-goodreads-left-unticked = 未勾选。
import-goodreads-state-imported = { $count ->
   *[other] 已从 Goodreads 导入 { $count } 本书的更改。
}
import-device-not-loaded = 无法加载设备上的图书。{ $reason }
import-goodreads-not-complete = 从 Goodreads 导入未完成。{ $reason }
import-library-not-read = 未能读取 calibre 书库。{ $reason }
import-not-compared = 未能将图书与书库比较。{ $reason }
import-not-started = 导入未开始。{ $reason }
import-not-stopped = 导入未停止。{ $reason }
