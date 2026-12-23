## The messages of the core of the app: crates/ryn-core. A toast, a sheet, a report, or the
## state of a download shows each message.

### The downloads of the dictionaries, the voices, the 3D materials, and the accent icons.

# The state of a download that failed: "The download stopped: the connection was lost." The
# row of the download shows "Try again" beside it. $reason is one of the clauses
# core-download-* below, or core-icon-stopped.
core-download-stopped = 下載已停止：{ $reason }。
core-download-unreachable = { $system ->
    [mac] 這台 Mac 無法連線到伺服器
   *[other] 這台電腦無法連線到伺服器
}
core-download-busy = 伺服器忙碌。請在一分鐘後再試一次
core-download-server-answered = 伺服器沒有提供檔案。請稍後再試一次
core-download-not-written = 無法在這台電腦上寫入檔案
core-download-not-read = 無法讀取下載的檔案
core-download-not-kept = 無法保留下載的檔案
core-download-lost = 連線已中斷
core-download-too-large = { $what ->
    [icon] 伺服器傳送的資料超過圖示的大小
    [materials] 伺服器傳送的資料超過素材的大小
    [font] 伺服器傳送的資料超過字體的大小
    [voice] 伺服器傳送的資料超過語音的大小
   *[dictionary] 伺服器傳送的資料超過辭典的大小
}
core-download-not-expected = 下載的檔案不是預期的檔案。請再試一次，重新下載。
core-download-cannot-start = 下載無法開始。請結束其他應用程式，然後再試一次。
core-icon-gone = 伺服器上已沒有這個圖示。請更新 { -brand-name }，然後再試一次。
core-materials-gone = 伺服器上已沒有這些素材。請更新 { -brand-name }，然後再試一次。
core-script-font-gone = 伺服器上已沒有這個字體。請更新 { -brand-name }，然後再試一次。
core-voice-gone = 伺服器上已沒有這個語音。請更新 { -brand-name }，然後再試一次。
core-dictionary-gone = 伺服器上已沒有這個辭典。請更新 { -brand-name }，然後再試一次。

### The accent icons of the Dock.

# The icon helper is the small app that gives the Dock the icon of an accent.
core-icon-helper-not-made = 無法設定這個強調色的圖示。請再試一次。
core-icon-no-program = { -brand-name } 缺少一個部分，因此無法設定這個強調色的圖示。請重新安裝 { -brand-name }。
# The detail of core-download-stopped when the user stopped the download.
core-icon-stopped = 已被停止
core-icon-of-the-app = { $accent }沒有可下載的圖示：它是應用程式的圖示。

### The dictionaries.

core-dictionary-not-found = { $system ->
    [mac] 這台 Mac 上沒有辭典「{ $name }」。請選擇其他辭典。
   *[other] 這台電腦上沒有辭典「{ $name }」。請選擇其他辭典。
}
core-dictionary-no-download = { $system ->
    [mac] { $name } 已在這台 Mac 上，不需要下載。
   *[other] { $name } 已在這台電腦上，不需要下載。
}
core-dictionary-not-removed = { $name } 未移除。請再試一次。

### The 3D materials.

# A "tier" is a size of the 3D library (library3d-tier-*). $id is the id of the size, for
# example "nook".
core-materials-no-tier = 沒有「{ $id }」這個大小。
core-materials-not-removed = 素材未移除。請再試一次。
core-script-font-not-removed = 字體未移除。請再試一次。

### The voices and Listen.

core-voice-not-found = 沒有語音「{ $voice }」。請選擇其他語音。
core-voice-language-needed = 需要語言。
core-voice-other-language = { $voice } 無法朗讀這種語言。
core-voices-not-removed = 語音未移除。請再試一次。
core-voice-did-not-load = 語音沒有載入。請選擇其他語音。
core-voice-no-sample = { $voice } 還沒有試聽。
core-voice-none-for-book = 這台電腦上沒有這本書的語言的語音。
core-audiobook-cannot-start = 「建立有聲書」無法開始。請結束其他應用程式，然後再試一次。
core-audiobook-not-removed = 有聲書未移除。請再試一次。

### The books and their files.

# The reason of a file that "Add books" skipped.
core-not-a-book-file = 不是 EPUB、MOBI、PDF、OEB 或漫畫檔案
core-file-does-not-read = 檔案已損毀，或不是完整的書籍
# The reason of a book file that "Add books" refused, after its name.
core-file-protected = 檔案有防拷保護，{ -brand-name } 不會開啟它
core-file-changed-while-added = 檔案在加入時已變更；請重新加入檔案
# "The reader" is the part of the app that reads the file, not the reader view of a book.
core-reader-failed = 無法讀取檔案：讀取程式無法處理這個檔案
# The book has a file of this format: "The book has a PDF file already."
core-format-already = 這本書已有 { $format } 檔案。
core-no-book-file = 《{ $title }》沒有書籍檔案
# The toast after "Count words" on a scanned PDF or a book of pictures only.
core-no-text-to-count = 這本書沒有可計算的文字。它的字數和頁數維持不變。
# A book that another window or another copy of the app removed while this one showed it.
core-book-gone = 這本書已不在書庫中。請選擇其他書籍。
core-page-too-large = 頁面太大，無法顯示：{ $width } x { $height } 像素。請翻頁繼續閱讀。
# The placeholder of a comic page whose bytes are no picture that the reader shows.
core-page-damaged = 此頁面已損毀，或不是影像。請翻頁繼續閱讀。
# The placeholder of a comic page in SVG whose drawing takes too much work or memory.
core-page-too-complex = 此頁面太複雜，無法顯示。請翻頁繼續閱讀。
# The placeholder of a comic page in SVG that names a picture or another file outside the
# page: the reader does not read files that a page names.
core-page-names-files = 此頁面使用漫畫以外的檔案，因此不會顯示。請翻頁繼續閱讀。
core-book-needs-title = 書籍需要書名。
core-cover-not-image = 封面不是 JPEG、PNG 或 GIF 影像。請選擇其他影像。
core-file-has-no-cover = 書籍檔案沒有封面。
core-bookmark-too-long = 書籤的文字太長。請使用較短的文字。

### Find better covers and Fetch missing details.

core-covers-select-books = 請選取要尋找封面的書籍。
core-covers-wait = 請等到封面尋找完成。
core-no-metadata-source = 沒有中繼資料來源。
core-details-wait = 請等到詳細資訊尋找完成。

### The access of the app to a folder.

core-no-access = macOS 沒有授予 { -brand-name } { $folder } 的存取權。請再次選擇該資料夾。
# The command-line program in the App Sandbox: the folder of a file of a command is not a folder
# that the user allowed (SettingsLibrariesCommandLineFolders.dc.html). $folder is the path of the folder.
core-command-line-no-access = { -brand-name } 沒有 { $folder } 的存取權。請在設定 › 書庫 › 命令列中允許該資料夾，然後再試一次。

### The devices and the sync with a Kobo or a Kindle.

# The file .readwyn/device-id on the e-reader holds no ID that this version reads: a newer
# version wrote it, or it is damaged. The app does not write over it, so no sync or send writes
# to the e-reader.
core-device-id-unreadable = { -brand-name } 無法讀取這台電子書閱讀器上 .readwyn/device-id 檔案中的 ID。該檔案可能是由較新版本的 { -brand-name } 寫入，也可能已損毀。{ -brand-name } 會保留該檔案，且不會寫入這台電子書閱讀器。請更新 { -brand-name }，或移除該檔案，讓這台電子書閱讀器成為新的裝置。
# The state of a book on the device in the preview of a sync, for example "Unread → Reading".
core-sync-state-unread = 未讀
core-sync-state-reading = 閱讀中
core-sync-state-finished = 已讀完
# A time of reading in the preview of a sync: "45 min", "2 h", "2 h 5 min".
core-sync-minutes = { $minutes } 分鐘
core-sync-hours = { $hours } 小時
core-sync-hours-minutes = { $hours } 小時 { $minutes } 分鐘
# A time read with its seconds, when two times of a change are in the same minute:
# "35 h 26 min 40 s".
core-sync-time-and-seconds = { $time } { $seconds } 秒
# Progress with its last-read date, when two values of a change have the same percent:
# "100% · read 9 Oct 2026".
core-sync-progress-read-on = { $progress } · 於 { $date } 閱讀
# The name of a Kobo that the app does not know: "Kobo (product 387)".
core-sync-kobo-product = Kobo（產品 { $product }）
# Why the sync leaves out a highlight: the highlight has no position in the copy of the book
# on the device. "place" is the position of the highlight, not the reading position.
core-sync-no-place = 在裝置上的副本中沒有位置（{ $reason }）。
core-sync-progress-stays = 進度保留在 { -brand-name } 中。{ $reason }
core-sync-no-epub = 書庫中沒有這本書的 EPUB
core-sync-no-highlights-kindle = 螢光標記無法傳送到 Kindle
# A note of the sync: "Middlemarch: highlights cannot go to the device: …".
core-sync-highlights-cannot-go = { $title }：螢光標記無法傳送到裝置：{ $reason }
core-sync-out-of-date = 此預覽已過時。請重新打開同步。
core-sync-other-device = 現在連接的是另一台裝置。請重新打開同步。
# $files names the first book files that the Kobo has not added yet, and $count counts them
# all (kobo-still-adding-files).
core-sync-kobo-adding-files = { $count ->
   *[other] Kobo 仍在加入 { $count } 本書籍（{ $files }）。請退出 Kobo，讓它完成，然後重新連接。
}
# Why the sync leaves out a book of the library: the book is not on the device. "It" is the
# book, and the row of the preview shows its title.
core-sync-send-first = 不在裝置上。請先從書籍頁面傳送這本書。
core-sync-not-in-library = 不在此書庫中。
# A note of the review of a sync: the file of My Words on the device does not read.
core-sync-words-left-out = 無法讀取裝置上的我的字詞，因此此次同步會排除它們。同步的其他部分會繼續進行。
# A note of the review of a sync: a table of the device database does not read (a view, a
# table that computes its values or lacks columns).
core-sync-highlights-left-out = 無法讀取裝置上的螢光標記，因此此次同步會排除它們。同步的其他部分會繼續進行。
core-sync-ratings-left-out = 無法讀取裝置上的評分，因此此次同步會排除它們。同步的其他部分會繼續進行。
core-sync-collections-left-out = 無法讀取裝置上的收藏集，因此此次同步會排除它們。同步的其他部分會繼續進行。
# A note of the review of a sync to the device: a table of the device database reads, but
# a write into it is not safe (it runs code of the database, or it lacks columns).
core-sync-highlights-not-written = 無法安全地變更裝置上的螢光標記，因此此次同步會排除它們的變更。同步的其他部分會繼續進行。
core-sync-ratings-not-written = 無法安全地變更裝置上的評分，因此此次同步會排除它們的變更。同步的其他部分會繼續進行。
core-sync-reading-not-written = 無法安全地變更裝置上的閱讀進度，因此此次同步會排除它的變更。同步的其他部分會繼續進行。
core-sync-collections-not-written = 無法安全地變更裝置上的收藏集，因此此次同步會排除它們的變更。同步的其他部分會繼續進行。
core-sync-words-not-written = 無法安全地變更裝置上的我的字詞，因此此次同步會排除它們的變更。同步的其他部分會繼續進行。
# A note of the review of a sync: a highlight of the device is over the length that a sync takes.
core-sync-highlight-too-long = 裝置上有一個螢光標記或筆記太長，無法同步，因此此次同步會排除它。同步的其他部分會繼續進行。
core-device-not-ejected = 無法退出裝置。請稍候片刻，然後再試一次。
core-device-in-use = 無法退出裝置：另一個程式正在使用它。請關閉該程式，然後再試一次。
# An eject of the system did not end in time, and the app stopped it.
core-device-eject-timed-out = 未能及時退出裝置。請再試一次。
core-device-unknown = 沒有書庫認識此裝置。
# The name of a device that has no name.
core-device-name = 裝置
core-device-book-not-there = 這本書不在裝置上。請再次同步，以查看裝置上的書籍。
core-device-not-connected = 裝置未連接。請連接裝置，然後再試一次。
core-device-still-writing = { -brand-name } 仍在寫入裝置。請在同步結束後再試一次。
# The restore of a backup of an e-reader (`readwyn-cli device restore`).
core-backup-not-found = 沒有使用此名稱的備份。請選擇其他備份。
core-backup-other-kind = 此備份屬於另一種電子書閱讀器。請選擇這台電子書閱讀器的備份。
core-backup-other-device = 此備份屬於另一台電子書閱讀器。請選擇這台電子書閱讀器的備份。
core-kindle-converter-failed = 轉換器無法處理這本書
core-kindle-no-comics = Kindle 無法閱讀漫畫
core-book-no-epub = 這本書沒有 EPUB 檔案
core-kindle-link-out = 裝置上的書籍資料夾是指向裝置外部的連結
# The reasons of a send to an Android Tolino that skips a book.
core-tolino-no-comics = Tolino 無法閱讀漫畫
core-tolino-no-file = Tolino 可閱讀 EPUB、PDF 和 TXT，而這本書沒有 EPUB 或 PDF 檔案
# Notes of the review of a sync from an Android Tolino.
core-sync-tolino-no-place = { $count ->
   *[other] { $count } 個螢光標記的標記文字在書中並非剛好出現一次，因此這些螢光標記匯入後沒有書中的位置。
}
core-sync-tolino-unknown-entries = { $count ->
   *[other] notes.txt 中有 { $count } 個項目的格式是 { -brand-name } 無法辨識的，因此此次同步會排除它們。
}

### What an Android Tolino lacks: the reasons of "Not available on this Tolino"
### (SyncAndroidTolino.dc.html).

core-tolino-lacks-model = Tolino 的儲存空間不會標示它的型號。
core-tolino-lacks-firmware = 這台 Tolino 不會將韌體版本寫入它的儲存空間。
core-tolino-lacks-progress = Tolino 將進度保留在裝置內部的資料庫中，電腦無法存取。
core-tolino-lacks-status = Tolino 將閱讀狀態保留在裝置內部，電腦無法存取。
core-tolino-lacks-rating = Tolino 不會保留電腦能存取的評分。
core-tolino-lacks-time = Tolino 不會保留電腦能存取的閱讀時間。
core-tolino-lacks-colours = Tolino 的 notes.txt 檔案沒有顏色。螢光標記匯入後為黃色，而在 { -brand-name } 中設定的顏色會保留。
core-tolino-lacks-deletions = notes.txt 檔案的內容只增不減：你在 Tolino 上刪除的螢光標記仍會留在檔案中，所以也會留在 { -brand-name } 中。
core-tolino-lacks-highlights-to-device = Tolino 將螢光標記保留在裝置內部。電腦只能讀取它們在 notes.txt 中的副本。
core-tolino-lacks-words = Tolino 不會保留電腦能存取的已儲存字詞清單。
core-tolino-lacks-collections = Tolino 將收藏集保留在裝置內部。當你傳送某個書架中的書籍時，書籍會放進該書架的資料夾，而 Tolino 會根據該資料夾建立收藏集。
core-tolino-lacks-collections-old = Tolino 將收藏集保留在裝置內部，而此韌體不會根據資料夾建立收藏集。你傳送的書籍會放進 Books 資料夾。
core-tolino-lacks-collections-unknown = Tolino 將收藏集保留在裝置內部。這台 Tolino 不會提供它的韌體版本，所以你傳送的書籍會放進 Books 資料夾，每種韌體都能在那裡找到它。

### My Words on a device.

core-word-not-in-library = 所屬的書籍《{ $title }》不在此書庫中。
core-word-book-not-on-device = 所屬的書籍不在裝置上。
core-word-other-library = 所屬的書籍在另一個書庫中。
core-word-title-not-on-device = 所屬的書籍《{ $title }》不在裝置上。
core-word-no-book = 它在 { -brand-name } 中沒有所屬的書籍。

### Clean up: the findings of the checks. The panel of a check shows them (the boards
### Health*.dc.html of design/quire/).

# The missing details of a book: "No cover, ISBN".
core-health-missing = 缺少：{ $fields }
core-health-small-cover = 封面高度為 { $height } 像素
core-health-isbn = { $why ->
    [digit] ISBN { $isbn } 的檢查碼錯誤
   *[length] ISBN { $isbn } 的長度錯誤
}
core-health-series-in-title = 書名中有「{ $part }」
core-health-title-case = { $case ->
    [upper] 書名全為大寫
   *[lower] 書名全為小寫
}
core-health-author-case = { $case ->
    [upper] 作者全為大寫：{ $author }
   *[lower] 作者全為小寫：{ $author }
}
# The first problem of a broken EPUB and the count of the others.
core-health-more-problems = { $more ->
   *[other] { $first } 另外還有 { $more } 個問題。
}
core-health-drm = EPUB 中有一個不是字體的加密檔案
# The toast after "Fetch missing details…" of the selection bar if no selected book misses a
# field that "Fields that count" of Missing details names: nothing starts.
core-selection-nothing-missing = 選取的書籍已具備「整理」計入的每項詳細資訊。
core-health-series-gap-one = { $series }：沒有第 { $number } 本
core-health-series-gap = { $series }：沒有第 { $first }–{ $last } 本
# Another book has the same number in the series: "Book 3 of The Expanse, as “Caliban’s War”"
# means that “Caliban’s War” is book 3 too.
core-health-series-same = { $series } 第 { $number } 本，與《{ $title }》相同
core-health-series-order = 第 { $number } 本在 { $year }年出版，早於第 { $before } 本（{ $before_year }年）
core-health-spelling = 「{ $name }」，也寫作「{ $main }」
core-health-epub-not-open = EPUB 無法打開：檔案已損毀。
# A file of the library folder that is a link, a pipe, or a device under the name of a
# book file, for example from a folder that another device synced.
core-blob-not-a-file = 此書籍檔案是連結、管道或裝置，而不是檔案。{ -brand-name } 不會讀取它。請從書籍的檔案重新加入這本書。
# The reason of a pair of duplicates.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Open Library 版本 { $id }
core-health-same-text = 書籍的文字相符
# The reason of a pair of duplicate comics: the same series, the same issue number, and the
# same volume (the fields Series, Number, and Volume of ComicInfo).
core-health-same-volume = 系列、序號和冊次相同
core-health-same-work = Open Library 作品 { $id }
core-health-same-title = 書名和作者相同
core-health-same-file = 檔案相同
# The series of a book in the preview of a fix: "The Expanse, book 3".
core-health-series-book = { $series }，第 { $number } 本
core-health-changed-since-preview = 《{ $title }》在預覽後已變更。請重新打開檢查。
core-health-title-needed = 書籍需要書名

### The libraries and the jobs.

# The name of the first library of the app.
core-first-library = 我的書庫
core-library-exists = 已有名為「{ $name }」的書庫。
# A library whose library.json has a higher format than this version knows: a newer
# version of the app made it. The library does not open.
core-library-newer = 這個書庫是由較新版本的 { -brand-name } 建立的。請更新 { -brand-name } 以打開它。
# A file of the app that does not parse: a newer version wrote it, or it is damaged. The app
# does not write over the file. $what says what the file holds (`app_file` of
# crates/ryn-host/src/config.rs): the message names no path of the app folder.
core-file-unreadable = { -brand-name } 無法讀取{ $what ->
    [server] { " " }{ -brand-name } 伺服器的設定
    [access] { " " }readwyn-cli 可使用的資料夾清單
    [tasks] { " " }{ -brand-name } 會繼續執行的工作清單
    [connection] 與另一台裝置連線的檔案
   *[other] 它的一個設定檔
}。它可能是由較新版本的 { -brand-name } 寫入，也可能已損毀。{ -brand-name } 會保留它的原樣。
# The error of "Reset" of a file that the app can read again (another process changed it, or
# it is not there): the reset changes nothing. $what is the key of core-file-unreadable.
core-reset-file-reads = { -brand-name } 現在可以讀取{ $what ->
    [server] { " " }{ -brand-name } 伺服器的設定
    [access] { " " }readwyn-cli 可使用的資料夾清單
    [tasks] { " " }{ -brand-name } 會繼續執行的工作清單
    [connection] 與另一台裝置連線的檔案
   *[other] 這個檔案
}，因此不會重設它。
# The error of "Delete library" for the only library of the server. Settings › Libraries
# dims "Delete…" for it, so the user sees the error only after a change on another device.
core-library-last = 無法刪除唯一的書庫。請先建立另一個書庫。
# The error of "Delete library" when a folder of the deleted library could not be
# deleted: $folder is its path. The reason of the system goes to the log.
core-library-folder-stays = 書庫已刪除，但它的資料夾仍保留：{ $folder }。請自行刪除該資料夾。
core-jobs-busy = 書庫正在執行匯入、釋放空間，或正在尋找封面或詳細資訊。請等到工作結束。
# The reason of a step of the background that stopped on a fault of the app (library-job-failed).
core-job-stopped-unexpectedly = { -brand-name } 遇到了未預期的問題。請重新開始。
# A warning of an import: "book 12: the original stays without a converted EPUB 3: …".
# $book is the id number of the book in the library, not its place in the import.
core-job-no-converted-epub = 書籍 { $book }：保留原始檔案，沒有轉換後的 EPUB 3：{ $reason }
# The last warning of a job with more warnings than the report shows.
core-job-more-warnings = { $count ->
   *[other] 還有 { $count } 個警告未顯示
}
core-calibre-choose-folder = 請選擇 calibre 書庫資料夾。
core-calibre-not-a-library = { $folder } 不是 calibre 書庫：它沒有 metadata.db 檔案。請選擇你的 calibre 書庫的資料夾。
# The name of a new library of an import from calibre: the name field of the import sheet
# starts with it, and the import gives it if the folder has no name.
core-calibre-library-name = calibre 書庫
core-import-stopped = 匯入在完成前停止了。請重新開始。
# A call that a process refused before it ran, because it gives the libraries to another
# process.
core-call-not-run = 在呼叫執行之前，書庫已移交給另一個處理程序。請稍後再試一次。
# A call that reaches the libraries while the switch "Readwyn server" moves them between
# the app and the background server.
core-libraries-moving = 書庫正在移入或移出 { -brand-name } 伺服器。請稍後再試一次。
# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-image-not-image = { $what ->
    [spine] 書脊不是 JPEG、PNG 或 GIF 影像。請選擇其他影像。
   *[cover] 封面不是 JPEG、PNG 或 GIF 影像。請選擇其他影像。
}
core-image-too-large = { $what ->
    [spine] 書脊影像大於 { $size } MB。請選擇較小的影像。
   *[cover] 封面影像大於 { $size } MB。請選擇較小的影像。
}
core-no-device = 沒有連接任何裝置。
core-no-source-cover = 沒有任何來源提供這本書的封面。
core-source-no-cover = { $source } 沒有這本書的封面。
# A fetch of the metadata sources that failed (Fetch details, Fetch a cover, Fetch missing
# details, Find better covers): one sentence for each source, by its name.
# The source answered that it gets too many requests (HTTP 429).
core-source-busy = { $source } 目前忙碌。請過幾分鐘再試一次。
# The request did not reach the source.
core-source-unreachable = { -brand-name } 無法連線到 { $source }。請檢查網際網路連線。
# The source answered with an error of its own.
core-source-failed = { $source } 目前無法回應。請稍後再試一次。
# The source answered with a text that is not what it gives.
core-source-unreadable = { $source } 傳回了 { -brand-name } 無法讀取的回應。請稍後再試一次。
# The source gave a cover that is not an image, or a placeholder.
core-source-cover-unreadable = { $source } 的封面不是 { -brand-name } 可使用的影像。請選擇其他來源的封面。
# No source had the book, and this source answered that it does not know it.
core-source-not-found = { $source } 沒有收錄這本書。請檢查書名和作者，或試試其他來源。
core-connect-account-first = 請先連結你的 { $service } 帳號。
# The request did not reach the service.
core-service-unreachable = { -brand-name } 無法連線到 { $service }。請檢查網際網路連線。
# The service answered that it gets too many requests (HTTP 429).
core-service-busy = { $service } 目前忙碌。請過幾分鐘再試一次。
# The service answered with an error of its own.
core-service-failed = { $service } 目前無法回應。請稍後再試一次。
# The service answered with a text that is not what it gives.
core-service-unreadable = { $service } 傳回了 { -brand-name } 無法讀取的回應。請稍後再試一次。
core-service-another-book = 此書庫中的另一本書已與 { $service } 上的這本書同步。
# A reading service refused the access (an answer 401 or 403). The message takes no text of
# the answer: `$service` is the name that the app gives the service, for example "Goodreads".
core-service-access-refused = { $service } 拒絕了存取。請重新連結你的 { $service } 帳號。
# The service needs a developer key, and the app has none: Connect asks for one
# (`SettingsLibrariesServiceKey.dc.html`).
core-service-needs-key = 請先在設定 › 閱讀服務中為 { $service } 加入開發者金鑰。
# The sheet "Goodreads developer key": the key or the secret is empty.
core-service-key-blank = 請輸入金鑰和密鑰。
# The sheet "Goodreads developer key": a key or a secret longer than the app takes.
core-service-key-too-long = 此金鑰或密鑰對 { $service } 而言太長。請檢查兩者，然後再次儲存。
# The sheet "Goodreads developer key": the service refused the key (an answer 401 or 403)
# (`SettingsServiceKeyRefused.dc.html`).
core-service-key-refused = { $service } 不接受此金鑰和密鑰。請檢查兩者，然後再次儲存。
# The sheet "Import from Goodreads": the chosen file has no column that a library export of
# Goodreads has (`ImportGoodreadsNotExport.dc.html`). $column is the name of the column.
core-goodreads-export-no-column = 這個檔案不是 Goodreads 書庫匯出檔：其中沒有「{ $column }」欄。請選擇 Export Library 產生的檔案。
# The sheet "Import from Goodreads": the chosen file is not a CSV file (a quote that does not
# close, text after a quote).
core-goodreads-export-not-csv = 這個檔案不是 Goodreads 書庫匯出檔：它不是 CSV 檔案。請選擇 Export Library 產生的檔案。
# The sheet "Import from Goodreads": the file is larger than the app reads, or has more books.
# $size is the limit in MB.
core-goodreads-export-too-large = 這個檔案太大，無法匯入：{ -brand-name } 最多可讀取 { $size } MB 和 100,000 本書。沒有匯入任何內容。請分割檔案，然後分別匯入每個部分。
# "Send progress to Goodreads": the book was not on currently-reading on the service at the
# last sync, or has no id there.
core-service-progress-not-reading = 上次同步時，這本書不在 { $service } 的「currently-reading」書架上。請先與 { $service } 同步它的狀態。
# A key or a sign-in of a reading service: the secret store of the system did not read or
# save it (a locked Keychain of macOS, no Secret Service on Linux).
core-secret-store-failed = { $system ->
    [mac] { -brand-name } 無法使用這台 Mac 的鑰匙圈。請解鎖鑰匙圈，然後再試一次。
   *[other] { -brand-name } 無法使用這台電腦的安全儲存區。請將它解鎖，然後再試一次。
}
# The name of this device in the switcher of the libraries.
core-this-mac = { $system ->
    [mac] 這台 Mac
   *[other] 這台電腦
}

### A file that the app opens from the desktop, the reader, and the narration.

core-open-unreadable = { -brand-name } 無法打開「{ $name }」。檔案已損毀，或不是書籍。請打開這本書的另一個副本。
core-open-gone = 「{ $name }」已不在原處。請找到該檔案，然後再次打開。
core-open-no-access = { -brand-name } 沒有「{ $name }」的存取權。請再次選擇該檔案，以授予 { -brand-name } 存取權。
core-open-cannot-read = { -brand-name } 無法讀取「{ $name }」。請重新複製該檔案，然後打開新的副本。
core-open-folder = 「{ $name }」是資料夾，不是書籍檔案。請選擇書籍檔案。
core-open-not-a-book = 「{ $name }」不是書籍檔案。請選擇書籍檔案。
core-open-too-large = 「{ $name }」太大，無法打開：上限為 { $size } GB。
core-reader-no-epub = 《{ $title }》沒有 EPUB 檔案
core-narration-no-part = 書中沒有朗讀的這個部分。請從其他位置開始聆聽。
# The narration of the book (EPUB media overlays) does not read.
core-narration-audio = 這本書的音訊已損毀，因此無法播放。

### Merge and split of books.

core-omnibus-comic = 《{ $title }》是漫畫。漫畫無法合併或分割。
core-omnibus-no-epub = 《{ $title }》沒有 EPUB。
core-omnibus-two-books = 合併至少需要兩本書。
core-omnibus-check-entry = 請勾選一個項目以開始一本新書。

### The fonts of the reader.

core-font-unreadable = { -brand-name } 無法讀取這個檔案。請再次選擇字體檔案。
core-font-damaged = 此字體檔案已損毀。請選擇其他字體檔案。
core-font-exists = { -brand-name } 已有名為「{ $family }」的字體。
core-font-too-many = { -brand-name } 無法再保留更多字體。請先移除一個字體。
core-font-not-kept = { -brand-name } 無法保留字體。請再試一次。
core-font-not-removed = { -brand-name } 無法移除字體。請再試一次。

### Smart shelves.

core-smart-shelf-exists = 已有書架使用這個名稱。
core-smart-needs-name = 智慧型書架需要名稱。
core-smart-name-too-long = 書架名稱太長。請使用較短的名稱。
core-smart-rules-too-long = 這些規則太長。請移除一些規則。
core-smart-needs-rule = 智慧型書架至少需要一條規則，且每條規則都必須完整。
core-smart-gone = 這個智慧型書架已不存在。請建立新的智慧型書架。
core-smart-too-many = 這個書庫的智慧型書架太多。請先移除一個智慧型書架。
core-smart-name-taken = 已有智慧型書架使用這個名稱。

### Spines, My Words, the notebook, and the sync with reading services.

# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-spine-none = 書籍檔案沒有書脊影像。
core-spine-not-image = 書脊不是 JPEG、PNG、GIF、TIFF、WebP 或 BMP 影像。請選擇其他影像。
core-word-none = 沒有要儲存的字詞。
core-notebook-search-too-long = 搜尋內容太長：最多只能有 { $max } 個字元。
# An error of the sync of a book with a reading service: "book 12: …". $book is the id
# number of the book in the library.
# A book that a sync with a reading service left out, in the summary of the sync. $reason is
# the message of the error of the service, for example core-service-failed.
core-service-book-error = { $title }：{ $reason }

### The accents of the voices of Listen.

core-accent-american = 美式
core-accent-brazilian = 巴西
core-accent-british = 英式
core-accent-british-scottish = 英式 · 蘇格蘭
core-accent-chinese = 中國大陸
core-accent-czech = 捷克
core-accent-dutch = 荷蘭
core-accent-finnish = 芬蘭
core-accent-flemish = 法蘭德斯
core-accent-french = 法國
core-accent-german = 德國
core-accent-italian = 義大利
core-accent-polish = 波蘭
core-accent-russian = 俄羅斯
core-accent-spanish = 西班牙

# Settings › Libraries › Command line. "Install…" did not
# make the link /usr/local/bin/readwyn-cli: macOS refused it, or the program ran into an error.
core-command-line-install-failed = { -brand-name } 無法安裝 readwyn-cli。請再試一次，或拷貝指令並在「終端機」中執行。
# "Install…" of a copy of the app that is not an app bundle, for example a build for developers.
core-command-line-not-in-app = readwyn-cli 是 { -brand-name }.app 的一部分。請從 App 安裝它。
# "Install…" in the Mac App Store build: the App Sandbox does not let the app ask for the password.
core-command-line-sandboxed = { -brand-name } 無法自行安裝 readwyn-cli。請拷貝指令並在「終端機」中執行。
