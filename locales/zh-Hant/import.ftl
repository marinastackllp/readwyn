import-add-prompt = 加入
import-adding-books = 正在加入書籍
import-adding-progress = 正在加入第 { $current } 本書，共 { $total } 本
import-converting-progress = 正在將第 { $current } 本書轉換為 EPUB 3，共 { $total } 本
import-uploading-progress = 正在上傳第 { $current } 本書，共 { $total } 本
import-added = { $count ->
    [0] 沒有加入書籍。
   *[other] 已加入 { $count } 本書。
}
import-added-to = { $count ->
    [0] 沒有加入書籍。
   *[other] 已將 { $count } 本書加入 { $library }。
}
import-files-skipped = { $count ->
   *[other] 已略過 { $count } 個檔案。
}
import-already = { $count } 本已在書庫中。
import-no-pages = 已略過「{ $name }」：其中沒有頁面影像。
import-failed = { $name } 失敗：{ $reason }
import-more-failed = 另有 { $count } 個失敗。
import-not-reviewed = { $count ->
   *[other] { $count } 個檔案看似你已有的書籍，因此未加入。
}
import-the-library = 書庫

import-drop-accepted = { -brand-name } 可加入 EPUB、MOBI、AZW3、PDF 和 OEB 檔案，以及 CBZ、CB7 和 CBT 漫畫，並將 MOBI、AZW3、PDF 和 OEB 轉換為 EPUB 3。
import-drop-unsaved = 請先儲存或取消你的變更
import-drop-no-library = 請打開書庫以加入書籍
import-drop-no-library-note = 請先建立書庫，或從 calibre 匯入書庫。
import-drop-cant-add = { -brand-name } 無法加入這些檔案
import-drop-cant-add-books = { $system ->
    [mac] 這台 Mac 無法加入書籍
   *[other] 這台電腦無法加入書籍
}
import-drop-needs-admin = 在 { $name } 上加入書籍需要管理者權限等級。
import-drop-add = 拖放到這裡以將 { $count ->
   *[other] { $count } 本書加入
} { $library }
import-drop-skipped = { $count ->
   *[other] 將略過 { $count } 個檔案。
}
import-drop-details = { $files ->
   *[other] { -brand-name } 會讀取書籍的詳細資訊。
}
import-drop-details-converts = { $files ->
   *[other] { -brand-name } 會讀取書籍的詳細資訊，並將 { $formats } 轉換為 EPUB 3。
}
import-drop-list-and = { $rest } 和 { $last }
import-drop-row-skipped = 已略過
import-drop-folder = 資料夾
import-drop-file = 檔案
import-drop-more = 以及另外 { $count } 個

import-title = 從 calibre 匯入
import-subtitle = { -brand-name } 會將你的 calibre 書庫複製一次。calibre 完全保持原樣。
import-field-source = calibre 書庫
import-field-into = 匯入到
import-field-keeps = 匯入的內容
import-keeps-spoken = 匯入的內容：{ $items }
import-keeps-and = { $all }，{ $item }
import-sheet-spoken = { $keeps }。{ $time }{ $using }
import-keep-details = 書名、作者、系列和標籤
import-keep-files = 書籍檔案和封面
import-keep-ids = 書籍 ID 和識別碼
import-keep-ratings = 評分和書評
import-keep-kobo = Kobo 閱讀資料
import-keep-goodreads = Goodreads 書架和日期
import-keep-converted = 轉換為 EPUB 3 的 MOBI、AZW3 和 PDF
import-choose = 選擇⋯
import-choose-name = 選擇其他 calibre 書庫⋯
import-choose-spoken = 目前的 calibre 書庫：{ $folder }
import-scan-spoken = { $line }，位於 { $folder }
import-scan-renamed-spoken = { $found }。新書庫現在名為 { $name }。
import-choose-prompt = 選擇
import-reading = 正在讀取書庫⋯
import-new-library = 新書庫
import-into-new-spoken = 匯入到新書庫
import-name-placeholder = 書庫名稱
import-empty = 空的
import-into-empty-spoken = { $name }，沒有書籍
import-into-library-spoken = { $name }，{ $books }
import-into-place-spoken = 第 { $index } 項，共 { $count } 項
import-keep-identifiers = 識別碼
import-field-books = 書籍
import-books-comparing = 正在尋找 { $library } 已有的書籍⋯
import-books-new = { $new ->
    [0] { $library } 已有此 calibre 書庫中的每本書。
   *[other] 有 { $new } 本書尚未在 { $library } 中。
}
import-books-have-note = 勾選列表末尾的書籍，即可再匯入一個副本。
import-books-have = 已在 { $library } 中 · { $count }
import-time-after-choose = 選擇書庫後會顯示所需時間。
import-keep-using = 匯入期間，你可以繼續使用 { -brand-name }。書籍會在匯入後陸續顯示。
import-cancel = 取消
import-starting = 正在開始匯入
import-window-shows-library = 視窗現在顯示書籍匯入的書庫。
import-sandbox-choose = 請選擇你的 calibre 書庫資料夾。
import-sandbox-note = { $system ->
    [mac] { -brand-name } 只能打開你選擇的資料夾。Finder 會在 { $default } 打開。
   *[other] { -brand-name } 只能打開你選擇的資料夾。選擇資料夾的視窗會在 { $default } 打開。
}
import-sandbox-button = 選擇 calibre 書庫⋯

import-device-title = 從 { $device } 匯入
import-device-menu = 從 { $device } 匯入⋯
import-device-welcome-line = 將其中的書籍複製到這個書庫。電子書閱讀器保持原樣。
import-device-subtitle = { -brand-name } 會複製書籍。電子書閱讀器保持原樣。
import-device-books = 書籍
import-device-reading = 正在讀取電子書閱讀器⋯
import-device-new = { $count ->
   *[other] 電子書閱讀器上有 { $count } 本書不在 { $library } 中。
}
import-device-have = { $count ->
   *[other] 另有 { $count } 本已在其中。
}
import-device-all = 所有書籍
import-device-chosen = 已選擇 { $chosen } 本，共 { $total } 本
import-device-cannot = 這些書籍無法匯入 · { $count }
import-device-protected = 有防拷保護
import-device-needs-password = 需要密碼
import-device-cloud = 只在雲端，不在電子書閱讀器上
import-device-format = { -brand-name } 無法讀取 { $format } 檔案
import-device-gone = 它的檔案已不在電子書閱讀器上
import-device-damaged = 它的檔案已損壞
import-device-read = 已讀 { $percent }
import-device-finished = 已讀完
import-device-not-opened = 尚未打開
import-device-row-spoken = { $author } 著。{ $facts }
import-device-sync = 你的進度、螢光標記和備註會隨同步一起匯入。
import-device-sync-offer = 書籍匯入後，{ -brand-name } 會提供同步。
import-device-none = { $device } 上的每本書都已在 { $library } 中。
import-device-no-books = { $device } 上沒有書籍。
import-device-cancel = 取消
import-device-done = 完成
import-device-running = 正在從 { $device } 匯入
import-device-note = 請讓 { $device } 保持連接。匯入期間你可以閱讀。
import-device-imported = 已從 { $device } 將 { $books }匯入 { $library }。
import-device-imported-none = 沒有從 { $device } 匯入新書籍。
import-device-left-out = { $count ->
   *[other] 有 { $count } 本書未能匯入。
}
import-device-why-protected = { $title }：有防拷保護
import-device-why-needs-password = { $title }：需要密碼
import-device-why-cloud = { $title }：只在雲端，不在電子書閱讀器上
import-device-why-format = { $title }：{ -brand-name } 無法讀取 { $format } 檔案
import-device-why-gone = { $title }：它的檔案已不在電子書閱讀器上
import-device-why-damaged = { $title }：檔案已損壞
import-device-more = { $count ->
   *[other] 另有 { $count } 本書未能匯入。
}
import-device-show = 顯示新書籍
import-device-bring = 匯入進度和螢光標記⋯
import-device-unplugged = 匯入已停止：電子書閱讀器已中斷連線。
import-device-stopped = 匯入已停止。
import-device-connect-again = { $books }中已有 { $done } 本在 { $library } 中。請連接電子書閱讀器並重新匯入，以匯入其餘書籍。
import-device-again = { $books }中已有 { $done } 本在 { $library } 中。請重新匯入，以匯入其餘書籍。

import-goodreads-title = 從 Goodreads 匯入
import-goodreads-subtitle = 從 Goodreads 匯出檔取得你的書架、評分、書評和閱讀日期。
import-goodreads-step-open = 在 goodreads.com 上打開 { $books }，然後打開 { $export }。
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = 按一下 { $button }。匯出檔準備好後，將它下載。
import-goodreads-export-library = Export Library
import-goodreads-step-choose = 在這裡選擇該檔案。檔名為 { $file }。
import-goodreads-notice = 只有 { $library } 已有的書籍會變更。
import-goodreads-notice-note = 你會先看到每項變更。書評會完整匯入，長篇書評也一樣。
import-goodreads-choose = 選擇檔案⋯
import-goodreads-prompt = 選擇
import-goodreads-not-read = { -brand-name } 無法讀取這個檔案。請選擇「Export Library」提供的檔案。
import-goodreads-too-large = 這個檔案太大，無法匯入：{ -brand-name } 最多可讀取 { $size } MB。沒有匯入任何內容。請分割檔案，然後分別匯入每個部分。
import-goodreads-not-text = 這個檔案不是 Goodreads 書庫匯出檔：它不是文字檔。請選擇 Export Library 產生的檔案。
import-goodreads-reading = 正在讀取匯出檔⋯
import-goodreads-reading-note = { -brand-name } 會在 { $library } 中尋找匯出檔的每本書。
import-goodreads-review-subtitle = { $file } · 勾選要匯入的變更。匯入之前不會變更任何內容。
import-goodreads-found-by-id = 依 Goodreads ID 找到
import-goodreads-found-by-isbn = 依 ISBN 找到
import-goodreads-found-by-title = 依書名和作者找到
import-goodreads-whole-review = 完整書評共 { $length } 個字元。{ $library } 只有前 { $start } 個：與 Goodreads 同步只會提供這些。
import-goodreads-linked = 這些會一起匯入。
import-goodreads-import-changes = { $count ->
   *[other] 匯入 { $count } 項變更
}
import-goodreads-import = 匯入
import-goodreads-importing = 正在匯入⋯
import-goodreads-not-imported = 未匯入
import-goodreads-not-imported-tail = { " " }· { $count ->
   *[other] 匯出檔中的 { $count } 本書
}
import-goodreads-not-in-library = 不在 { $library } 中
import-goodreads-several-books = 符合 { $library } 中的 { $count } 本書
import-goodreads-another-edition = 匯出檔中的另一個版本已對應到這本書
import-goodreads-same = { $count ->
   *[other] 匯出檔中另有 { $count } 本書與 { $library } 中的相同。
}
import-goodreads-nothing = 沒有要匯入的內容
import-goodreads-nothing-other-same = { $count ->
   *[other] 匯出檔中的其他 { $count } 本書與 { $library } 中的相同。
}
import-goodreads-nothing-all-same = { $count ->
   *[other] 匯出檔中的 { $count } 本書與 { $library } 中的相同。
}
import-goodreads-nothing-none = 匯出檔中沒有任何書籍在 { $library } 中。
import-goodreads-nothing-reasons = 匯出檔中沒有任何書籍可以匯入 { $library }。清單中說明了原因。
import-goodreads-done-title = 已從 Goodreads 匯入
import-goodreads-done-changed = { $count ->
   *[other] 已變更 { $library } 中的 { $count } 本書
}
import-goodreads-done-nothing = { $library } 中沒有任何變更。
import-goodreads-done-didnt-come = { " " }· 這些項目未匯入
import-goodreads-left-unticked = 未勾選。
import-goodreads-state-imported = { $count ->
   *[other] 已從 Goodreads 匯入 { $count } 本書的變更。
}
import-device-not-loaded = 無法載入裝置上的書籍。{ $reason }
import-goodreads-not-complete = 從 Goodreads 匯入未完成。{ $reason }
import-library-not-read = 未讀取 calibre 書庫。{ $reason }
import-not-compared = 未將書籍與書庫比較。{ $reason }
import-not-started = 匯入未開始。{ $reason }
import-not-stopped = 匯入未停止。{ $reason }
