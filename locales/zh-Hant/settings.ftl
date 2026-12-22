## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = 文字
settings-accessibility-seeing = 視覺
settings-accessibility-motion = 動態效果
settings-accessibility-sound = 聲音
settings-larger-text = 較大的文字
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] 放大應用程式和書籍中的文字。也可在顯示方式選單中設定。
   *[other] 放大應用程式和書籍中的文字。也可以用 { $larger } 和 { $smaller } 變更。
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = 關閉
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent }%
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = 第 { $index } 項，共 { $count } 項
settings-easy-books = 易讀的書籍
settings-easy-books-explanation = 書籍以閱讀器的易讀樣式打開：清晰的字體和更多間距。更換字體、間距或邊界會關閉此樣式。
settings-stronger-contrast = 更強的對比
settings-stronger-contrast-explanation = 更強的邊緣和線條，以及閱讀器中的高對比頁面。
settings-shapes = 形狀，不只是顏色
settings-shapes-explanation = 閱讀狀態和錯誤會顯示形狀或文字。
settings-less-motion = 較少動態效果
settings-less-motion-explanation = 沒有捲頁和滑動效果。3D 書庫以淡出取代滑行。
settings-sound-cues = 3D 書庫中的聲音提示
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = 聽見層板的邊緣、一排的盡頭和門，聲音來自它們所在的位置。
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] 起始值跟隨這台 Mac 上的「增加對比」設定。
    [windows] 起始值跟隨這台電腦上的「對比佈景主題」設定。
   *[other] 起始值跟隨這台電腦上的「高對比」設定。
}
settings-motion-system = { $system ->
    [mac] 起始值跟隨這台 Mac 上的「減少動態效果」設定。
    [windows] 起始值跟隨這台電腦上的「動畫效果」設定。
   *[other] 起始值跟隨桌面的動畫設定。
}
# macOS only: the other systems have no such setting.
settings-shapes-system = 起始值跟隨這台 Mac 上的「不以顏色區分」設定。
# The line at the foot of the tab.
settings-accessibility-foot = 變更會立即生效。

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = 自然
settings-voice-standard = 標準

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = 名稱
settings-mod-save = 儲存
settings-mod-cancel = 取消
settings-mod-settings = 設定
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = 打開選項選單。
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = 已儲存。設定中的變更會立即生效。

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = 主題
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = 視窗的顏色。書籍也會使用這些顏色，除非你打開書籍並在文字面板中選擇其他頁面顏色。
settings-appearance-accent-colour = 強調色
settings-appearance-show-progress-under-covers = 在封面下方顯示進度
settings-appearance-bar-under-each-book-you = 在你正在閱讀的每本書下方顯示一條進度列。
settings-appearance-show-counts-sidebar = 在側邊欄中顯示數量
settings-appearance-show-covers-larger = 顯示較大的封面
settings-appearance-fewer-books-row-more-each = 每列的書較少，每張封面顯示得更大。
settings-appearance-library = 書庫
settings-appearance-changes-apply-right-away = 變更會立即生效。
settings-appearance-about-app = 關於 { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = 鍵盤快速鍵
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = { -brand-name } 輔助說明
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = { -brand-name } 導覽
# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = 目前已打開

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = 打開
settings-libraries-rename = 重新命名⋯
settings-libraries-stop = 停止
settings-libraries-compact = 釋放空間
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = 刪除⋯
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] 在 Finder 中顯示
    [windows] 在檔案總管中顯示
   *[other] 在資料夾中顯示
}
settings-libraries-create = 建立
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = 新書庫的名稱
settings-libraries-new-name-hint-spoken = 請輸入名稱，然後按 Return 鍵建立書庫。
settings-libraries-cancel = 取消
settings-libraries-create-library = 建立書庫⋯
settings-libraries-import-from-calibre = 從 calibre 匯入⋯
settings-libraries-libraries = 書庫
settings-libraries-storage = 儲存空間
settings-libraries-app-keeps-every-change-log = { -brand-name } 會將每項變更保留在記錄中，讓其他裝置也能跟上。已移除的書籍會連同其檔案保留在記錄中，直到你釋放它所在書庫的空間。
settings-libraries-compact-deletes-removed-books = 在上方書庫所在的列中按一下「釋放空間」。這會永久刪除已移除的書籍。其他書籍、螢光標記和筆記都會保留。

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = 閱讀服務
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = 與閱讀服務的同步會從同步畫面的閱讀服務中執行。
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = 命令列
settings-command-line-intro = 透過 readwyn-cli，在「終端機」中使用你的書庫，或讓 AI 代理程式使用它們。
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = 安裝⋯
# The spoken name of the button "Install…".
settings-command-line-install-spoken = 安裝 readwyn-cli⋯
# The button while the password dialog of macOS is open.
settings-command-line-installing = 正在安裝⋯
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = 「安裝」會將 readwyn-cli 放進 { $folder }，讓「終端機」能依名稱找到它。macOS 會要求你輸入密碼。
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link } 是另一個程式。「安裝」會取代它。
# The line of the group when the link leads to this app.
settings-command-line-installed = 已安裝。在「終端機」中輸入 readwyn-cli help 即可查看指令。
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = 拷貝指令
settings-command-line-copied = 已拷貝
settings-command-line-copy-note = 在「終端機」中執行這個指令，讓「終端機」能依名稱找到 readwyn-cli。
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = readwyn-cli 可以讀取你「下載項目」資料夾中的書籍。加入資料夾，即可讓它讀寫其中的檔案。
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = 加入資料夾⋯
settings-command-line-allow-folder = 允許
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = 移除
settings-command-line-remove-folder-spoken = 移除 { $folder }
settings-libraries-disconnect = 取消連結⋯
settings-libraries-allow-access-browser-then-click = 請在瀏覽器中允許存取，然後按一下完成連結按鈕。
settings-libraries-finish-connecting = 完成連結
settings-libraries-not-connected = 未連結
settings-libraries-connect = 連結⋯
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = 需要開發者金鑰
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = 加入金鑰⋯
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = 開發者金鑰⋯

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = { $service } 開發者金鑰
settings-service-key-intro = { $service } 不再發放新的開發者金鑰。如果你有金鑰和它的密鑰，{ -brand-name } 會用它們同步你的 { $service } 帳號。
# The label of the field of the key.
settings-service-key-key = 金鑰
# The label of the field of the secret of the key.
settings-service-key-secret = 密鑰
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] { -brand-name } 會向 { $service } 檢查金鑰，並將它保留在這台 Mac 的鑰匙圈中。
   *[other] { -brand-name } 會向 { $service } 檢查金鑰，並將它保留在這台電腦的安全儲存區中。
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = { -brand-name } 會向 { $service } 檢查金鑰，並將它保留在 { $name } 上。
# The note of a connected account.
settings-service-key-disconnects = 你的 { $service } 帳號已使用目前的金鑰連結。使用其他金鑰會取消連結：儲存後請重新連結。
settings-service-key-remove = 移除金鑰
settings-service-key-cancel = 取消
settings-service-key-save = 儲存
# The button Save while the app checks the key with the service.
settings-service-key-checking = 正在檢查⋯

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = 空間
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = 每個書庫的空間
settings-library3d-look-speed = 視角速度
settings-library3d-slower = 較慢
settings-library3d-faster = 較快
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = 移動
settings-library3d-materials = 素材
settings-library3d-changes-apply-right-away = 變更會立即生效。
settings-library3d-remove = 移除⋯
settings-library3d-stop = 停止
settings-library3d-automatic-chooses-space-from-number = 選擇自動時，會依書籍數量選擇空間。你可以選擇較大的空間，但不能選擇較小的：每本書都一定有自己的位置。

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = ⋯因為世間日益增長的善，部分取決於那些不載入史冊的行為；而你我的境遇之所以不像原本可能的那樣糟，有一半要歸功於那許多忠實地度過隱密的一生、安息在無人探訪的墳墓中的人。
settings-reading-text = 文字
settings-reading-two-pages-when-window-wide = 視窗夠寬時顯示兩頁
settings-reading-side-by-side-from-1000 = 寬度達 1000 px 時並排顯示，就像打開的書。
settings-reading-always-one-page = 一律顯示一頁
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = 頁面
settings-reading-turning-pages = 翻頁
settings-reading-animation = 翻頁效果
settings-reading-slide-cover-fade-curl-flip = 滑動、覆蓋、淡出、捲頁、翻轉或無
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = 較少動態效果已開啟：頁面會淡出。
settings-reading-turn-page-click-its-left = 按一下頁面的左側或右側以翻頁
settings-reading-look-up = 查詢
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = 使用第一個含有此字詞的辭典
settings-reading-speak = 聆聽
settings-reading-one-voice-each-language = 每種語言一個語音
settings-reading-font = 字體
settings-reading-size = 大小
settings-reading-line-spacing = 行距
settings-reading-margins = 邊界
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = 以點為單位的文字大小
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }，第 { $stop } 級，共 { $count } 級
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = 頁面顏色
settings-reading-look-speed = 視角速度
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = 第 { $stop } 級，共 { $count } 級，由較慢到較快
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }。已就緒
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = 上下方向鍵可在列表中移動此辭典
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = 已就緒
settings-reading-remove = 移除⋯
settings-reading-stop = 停止

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = 變更⋯
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = 語音⋯
settings-speak-another-language = 其他語言⋯
settings-speak-open-spoken-content-settings = 打開朗讀內容設定
settings-speak-stop = 停止
settings-speak-remove = 移除⋯
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = 自然語音

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = 還沒有電子書閱讀器同步過。請用 USB 線連接 Kobo 或 Kindle 以進行同步。
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = { $name } 已連線。它會在第一次同步或傳送後顯示在這裡。
settings-ereaders-connected = ● 已連線
settings-ereaders-rename = 重新命名⋯
settings-ereaders-forget = 忘記⋯
settings-ereaders-your-e-readers = 你的電子書閱讀器
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = 顯示同步畫面和變更數量
settings-ereaders-stay-where-i-am = 停留在目前的位置
settings-ereaders-sidebar-still-shows-device-its = 側邊欄仍會顯示該裝置及其變更。
settings-ereaders-when-e-reader-connects = 電子書閱讀器連接時
settings-ereaders-sending-books = 傳送書籍
settings-ereaders-convert-epub-kepub-kobo-e = 傳送時將 EPUB 轉換為 KEPUB
settings-ereaders-same-text-kobos-page-numbers = 文字相同，並帶有 Kobo 的頁碼和閱讀統計資料。
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = 將 Kindle 書籍傳送為
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = 書籍
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = Kindle 會將它們列在「書籍」中。
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = Kindle 會顯示書籍檔案中的封面。
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = 個人文件
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = Kindle 會將它們列在「文件」中。
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = Kindle 會顯示書籍檔案中的封面。
settings-ereaders-syncing = 同步
settings-ereaders-defaults-each-review-can-change = 預設值；每次檢閱時都可以變更
settings-ereaders-merge-highlights-notes-words-instead = 合併螢光標記、筆記和字詞
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = 關閉時會取代它們，讓目標端的每本書與來源端完全相同。
settings-ereaders-keep-finished-books = 保留已讀完的書籍
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = 對於在 { -brand-name } 中已讀 100% 的書籍，裝置 → { -brand-name } 不會變更其狀態、進度或閱讀時間。
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = 關閉時會取代它們，讓目標端的每本書與來源端完全相同。
settings-ereaders-backups = 備份
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] 在同步寫入電子書閱讀器之前，或在傳送變更 Kobo 的資料庫之前，{ -brand-name } 都會在這台 Mac 上儲存此次寫入所變更的每個檔案的副本。
   *[other] 在同步寫入電子書閱讀器之前，或在傳送變更 Kobo 的資料庫之前，{ -brand-name } 都會在這台電腦上儲存此次寫入所變更的每個檔案的副本。
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] 在 Finder 中顯示備份
    [windows] 在檔案總管中顯示備份
   *[other] 顯示備份資料夾
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = 未連線。連線後才能回復備份。
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = 其他 { $maker } 備份
# What a backup of a Kobo holds.
settings-ereaders-backup-kobo-database = Kobo 資料庫
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
   *[other] { $count } 個檔案：{ $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names }，以及另外 { $more } 個
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = 顯示全部 { $count } 個備份
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = 回復⋯
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = 將 { $time } 的備份回復到 { $device }⋯
# The button while its restore runs.
settings-ereaders-restoring = 正在回復⋯
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = 連接 { $device } 後才能回復此備份。
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = 連接此備份所屬的 { $maker } 後才能回復它。
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = 只連接一台 { $maker } 時才能回復此備份。
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = { $device } 已連線，但 { -brand-name } 目前無法讀取它。打開「同步」查看原因。
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = 要將 { $time } 的備份回復到 { $device } 嗎？
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
settings-ereaders-restore-kobo-text = 備份中的資料庫會取代 { $device } 上的資料庫：Kobo 會遺失備份之後取得的進度、螢光標記和筆記。{ -brand-name } 會先將 Kobo 的資料庫儲存為新的備份，位於此列表頂端。若要撤銷這次回復，請回復該備份。
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = 備份會將其檔案放回 { $device }：{ $files }。{ $maker } 會遺失這些檔案中備份之後取得的進度、螢光標記和筆記。{ -brand-name } 會先將回復要取代的檔案儲存為新的備份，位於此列表頂端。若要撤銷這次回復，請回復該備份。
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = 若要在 { -brand-name } 中保留閱讀記錄，請先同步「裝置 → { -brand-name }」。
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = 先同步，再回復
settings-ereaders-restore-now = 不同步，直接回復
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = 回復
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = 已將 { $time } 的備份回復到 { $device }。{ $new } 的備份保存了回復所取代的內容：回復該備份即可撤銷這次回復。
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = { $device } 已有 { $time } 的備份中的檔案。沒有任何變更。

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = { -brand-name } 伺服器
settings-devices-show-libraries-from = 書庫來源
settings-devices-your-access = 你的存取權
settings-devices-offline-books = 離線書籍
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] 這台 Mac 顯示其他裝置的書庫時會關閉。
   *[other] 這台電腦顯示其他裝置的書庫時會關閉。
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] 伺服器會分享這台 Mac 的書庫。在上方選擇這台 Mac，即可開啟伺服器並配對裝置。
   *[other] 伺服器會分享這台電腦的書庫。在上方選擇這台電腦，即可開啟伺服器並配對裝置。
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] 開啟。其他裝置仍可打開這台 Mac 的書庫。
   *[other] 開啟。其他裝置仍可打開這台電腦的書庫。
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] 伺服器會分享這台 Mac 的書庫。在上方選擇這台 Mac，即可關閉伺服器或配對裝置。
   *[other] 伺服器會分享這台電腦的書庫。在上方選擇這台電腦，即可關閉伺服器或配對裝置。
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = 網路
settings-devices-paired-devices = 已配對的裝置
settings-devices-reader-apps = 閱讀器應用程式
settings-devices-while-server-shows-who-connected = 在伺服器開啟期間。它會顯示誰已連線，並讓你配對裝置。
settings-devices-loading = 正在載入⋯
settings-devices-on = 開啟
settings-devices-off = 關閉
settings-devices-no-other-device-can-open = { $system ->
    [mac] 沒有其他裝置可以打開這台 Mac 的書庫。開啟後即可與你配對的裝置分享。
   *[other] 沒有其他裝置可以打開這台電腦的書庫。開啟後即可與你配對的裝置分享。
}
settings-devices-this-mac = { $system ->
    [mac] 這台 Mac
   *[other] 這台電腦
}
settings-devices-another-device = 另一台裝置
settings-devices-address = 位址
settings-devices-connect = 連線
settings-devices-pair = 配對
settings-devices-choose-allow-there-notification-settings = 請在該裝置的通知中，或在設定 › 其他裝置中選擇允許。
settings-devices-pairing-number = 配對編號
settings-devices-cancel = 取消
settings-devices-try-again = 重試
settings-devices-disconnect = 中斷連線⋯
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = 全部移除⋯
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = 裝置連接埠
settings-devices-turn-app-server-let-other = 請開啟 { -brand-name } 伺服器，讓其他裝置可以連線。
settings-devices-devices-below-connect-again-when = 伺服器開啟時，下方的裝置會重新連線。
settings-devices-turn-on = 開啟
settings-devices-deny = 拒絕
settings-devices-allow = 允許
settings-devices-no-device-paired-yet = 尚未配對任何裝置。
settings-devices-pair-a-device = 配對裝置⋯
settings-devices-remove = 移除⋯
settings-devices-copy = 拷貝
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] 伺服器目前僅限這台 Mac 連線。請先在「網路」中選擇一個網路。
   *[other] 伺服器目前僅限這台電腦連線。請先在「網路」中選擇一個網路。
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = 只能使用一次，在接下來的 10 分鐘內有效，按一下「完成」後也有效。
settings-devices-new-code = 新配對碼
settings-devices-pair-a-device-2 = 配對裝置
settings-devices-other-device-connect-then-code = 請在另一台裝置上打開 { -brand-name } › 設定 › 其他裝置，選擇「另一台裝置」，輸入位址，然後按一下「連線」。接著輸入配對碼。
settings-devices-code = 配對碼
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = 存取權
settings-devices-done = 完成

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = 正在載入⋯
settings-reader-apps-share-reader-apps-opds = 與閱讀器應用程式分享（OPDS）
settings-reader-apps-address = 位址
settings-reader-apps-copy = 拷貝
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = 書目連接埠
settings-reader-apps-other-names = 其他名稱
settings-reader-apps-other-names-example = 例如：nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] 供以其他名稱連線到這台 Mac 的閱讀器應用程式使用，例如來自你的路由器的名稱。請以逗號分隔名稱。這台 Mac 的位址和 .local 名稱一律可用。
   *[other] 供以其他名稱連線到這台電腦的閱讀器應用程式使用，例如來自你的路由器的名稱。請以逗號分隔名稱。這台電腦的位址和 .local 名稱一律可用。
}
settings-reader-apps-no-reader-apps-yet-add = 還沒有閱讀器應用程式。加入一個即可取得它的使用者名稱和密碼。
settings-reader-apps-add-a-reader-app = 加入閱讀器應用程式⋯
settings-reader-apps-currently-reading = 正在閱讀
settings-reader-apps-remove = 移除⋯
settings-reader-apps-name = 名稱
settings-reader-apps-name-helps-you-tell-reader = 名稱可以幫助你區分各個閱讀器應用程式。
settings-reader-apps-show-currently-reading = 顯示正在閱讀
settings-reader-apps-reader-app-also-lists-books = 閱讀器應用程式也會列出你正在閱讀的書籍。它永遠不會取得你的進度、評分或書評。
settings-reader-apps-add = 加入
settings-reader-apps-cancel = 取消
settings-reader-apps-add-a-reader-app-2 = 加入閱讀器應用程式
settings-reader-apps-app-makes-user-name-password = { -brand-name } 會為一個閱讀器應用程式建立使用者名稱和密碼。在這裡移除該應用程式，即可立即讓它停止存取。
settings-reader-apps-catalogue-off-turn-share-reader = 書目已關閉。請先開啟與閱讀器應用程式分享的功能。
settings-reader-apps-user-name = 使用者名稱
settings-reader-apps-password = 密碼
settings-reader-apps-shows-only-now-if-you = 只會在此時顯示。如果遺失，請移除該閱讀器應用程式，然後重新加入。
settings-reader-apps-done = 完成
settings-reader-apps-reader-app-add-opds-catalogue = 請在閱讀器應用程式中加入 OPDS 書目，然後輸入：

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = 外觀
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = 應用程式的語言，以及你的書籍所用語言的字體。
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = 主題、強調色和書庫：封面下方的進度、側邊欄中的數量，以及較大的封面。
settings-state-reading = 閱讀
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = 文字、頁面、翻頁、查詢，以及聆聽，其中有朗讀書籍的語音。若要使用其他頁面顏色，請打開書籍並在文字面板中選擇。
settings-state-accessibility = 輔助使用
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = 較大的文字、易讀的書籍、更強的對比、形狀、較少動態效果，以及 3D 書庫中的聲音提示。
settings-state-libraries = 書庫
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = 重新命名和打開書庫、釋放它們的磁碟空間、建立和刪除書庫、顯示它們的資料夾，以及從 calibre 匯入。
settings-state-3d-library = 3D 書庫
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = 每個書庫的空間、視角速度、移動和素材。聲音提示位於輔助使用中。
settings-state-e-readers = 電子書閱讀器
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = 重新命名或忘記電子書閱讀器、電子書閱讀器連接時的動作、傳送書籍、同步的預設值，以及備份。
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = 閱讀服務
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = 連結或取消連結 Goodreads，以及它的開發者金鑰。同步會從同步畫面執行。
settings-state-other-devices = 其他裝置
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = 其他電腦的書庫、配對、這台電腦的 { -brand-name } 伺服器，以及閱讀器應用程式。
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] 選單列
    [windows] 通知區域
   *[other] 系統匣
}
settings-state-tray-option = { $system ->
    [mac] 在選單列中顯示 { -brand-name } 圖示
    [windows] 在通知區域中顯示 { -brand-name } 圖示
   *[other] 在系統匣中顯示 { -brand-name } 圖示
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] 選單列圖示已隱藏。若要再次顯示，請開啟「在選單列中顯示 { -brand-name } 圖示」。
    [windows] 通知區域圖示已隱藏。若要再次顯示，請開啟「在通知區域中顯示 { -brand-name } 圖示」。
   *[other] 系統匣圖示已隱藏。若要再次顯示，請開啟「在系統匣中顯示 { -brand-name } 圖示」。
}
settings-state-colours-main-button-current-place = 為主要按鈕、目前位置和進度上色。
settings-state-colours-main-button-current-place-progress-app-icon-dock = 為主要按鈕、目前位置、進度和 Dock 中的應用程式圖示上色。
settings-state-how-far-view-turns-when = 指標鎖定時，移動滑鼠或在觸控板上移動一根手指，視角轉動的幅度。
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = 指標鎖定時，移動滑鼠或在觸控式軌跡板上移動一根手指，視角轉動的幅度。
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] 在系統設定 › 輔助使用 › 顯示器中開啟減少動態效果時，滑行到書籍會變成短暫的淡出。
    [windows] 在設定中關閉動畫效果時，滑行到書籍會變成短暫的淡出。
   *[other] 在桌面的設定中關閉動畫時，滑行到書籍會變成短暫的淡出。
}
settings-state-nothing-to-free = 沒有可釋放的空間
settings-state-never-compacted = 從未釋放
settings-state-on-this-mac-2 = { $system ->
    [mac] 這台 Mac 上
   *[other] 這台電腦上
}
settings-state-not-on-this-mac = { $system ->
    [mac] 不在這台 Mac 上
   *[other] 不在這台電腦上
}
settings-state-off = 關閉
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] 其他裝置可以打開這台 Mac 的書庫。結束 { -brand-name } 後，它仍會繼續執行，並在登入時啟動。
   *[other] 其他裝置可以打開這台電腦的書庫。結束 { -brand-name } 後，它仍會繼續執行，並在登入時啟動。
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] { -brand-name } 打開時，其他裝置可以打開這台 Mac 的書庫。將 { -brand-name } 伺服器關閉後再重新開啟，即可在結束時讓它繼續執行。
   *[other] { -brand-name } 打開時，其他裝置可以打開這台電腦的書庫。將 { -brand-name } 伺服器關閉後再重新開啟，即可在結束時讓它繼續執行。
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] 目前只有這台 Mac 可以連線到伺服器。若要與其他裝置分享書庫，請在「網路」中選擇這台 Mac 的網路。
   *[other] 目前只有這台電腦可以連線到伺服器。若要與其他裝置分享書庫，請在「網路」中選擇這台電腦的網路。
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] 分享已暫停：這台 Mac 所在的網路不是你選擇分享的網路。這個網路上的其他裝置無法連線到它。
   *[other] 分享已暫停：這台電腦所在的網路不是你選擇分享的網路。這個網路上的其他裝置無法連線到它。
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = 在這個網路上分享
settings-state-connected = 已連線
settings-state-never-connected = 從未連線
settings-state-1-week-ago = 1 週前
settings-state-just-now = 剛剛
settings-state-no-code-is-open = 目前沒有開放的配對碼。
settings-state-waiting-other-device = 正在等待另一台裝置⋯
settings-state-no-libraries-yet = 還沒有書庫
settings-state-shelves-ratings-reviews-progress-dates = 書架、評分、書評和閱讀日期
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = 在重新配對之前，它無法打開這些書庫。它已儲存的內容會保留在這裡。
settings-state-remove-device = 移除裝置
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = 它將無法再打開書目。它已下載的書籍會保留在該裝置上。
settings-state-remove-reader-app = 移除閱讀器應用程式
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = 它的同步記錄和選項會被移除。它的書籍、螢光標記和閱讀資料會保留在你的書庫中。下次同步時會再次加入它。
settings-state-forget-e-reader = 忘記電子書閱讀器
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] 它會從這台 Mac 移除。你可以再次下載。
   *[other] 它會從這台電腦移除。你可以再次下載。
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = 移除
settings-state-disconnect = 中斷連線
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] 這台 Mac 會再次顯示自己的書庫。若要重新連線，請輸入該裝置的位址。
   *[other] 這台電腦會再次顯示自己的書庫。若要重新連線，請輸入該裝置的位址。
}
settings-state-forget = 忘記
settings-state-remove-all-offline-books = 要移除所有離線書籍嗎？
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = 全部移除
settings-state-remove-materials-3d-library = 要移除 3D 書庫的素材嗎？
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = 刪除書庫
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = 它沒有任何書籍。此動作無法還原。
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = 無法刪除唯一的書庫。請先建立另一個書庫。
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = 請等到此書庫的工作結束。
settings-state-this-mac = { $system ->
    [mac] 這台 Mac
   *[other] 這台電腦
}
settings-state-wood-plaster-furniture-3d-libraries = 你的 3D 書庫的木材、灰泥和家具。較大的書庫只會下載它新增的部分。
settings-state-not-downloaded-3d-library-asks = 尚未下載。打開 3D 書庫時會詢問你。

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] 僅限這台 Mac
   *[other] 僅限這台電腦
}
settings-devices-all-networks = 所有網路
settings-devices-port-number-from-1-65535 = 連接埠必須是 1 到 65535 之間的數字。
settings-devices-read-from-device-that-keeps = 從保留你書庫的裝置讀取。這裡的書庫會保持原樣。
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = 從保留你書庫的裝置讀取。{ -brand-name } 伺服器不必開啟。
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = 正在啟動⋯
settings-devices-stopping = 正在停止⋯

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] KOReader、Thorium 或 Moon+ Reader 等閱讀器應用程式可以瀏覽這台 Mac 的書庫並下載書籍。它們不會變更任何內容。
   *[other] KOReader、Thorium 或 Moon+ Reader 等閱讀器應用程式可以瀏覽這台電腦的書庫並下載書籍。它們不會變更任何內容。
}
settings-reader-apps-turn-app-server-share-reader = 請開啟 { -brand-name } 伺服器，以與閱讀器應用程式分享。

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = 下載
settings-reading-try-again = 重試

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = 移動 { $name }

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = 字體：{ $font }
settings-reading-page-turn-spoken = 翻頁效果：{ $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = 翻頁的動畫，以及按一下頁面側邊來翻頁。
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = 每台電子書閱讀器的預設值。電子書閱讀器同步頁面上的「此裝置的選項」可為該電子書閱讀器變更此設定。
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first }{ $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = 第 { $index } 項，共 { $count } 項
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = 第 { $index } 項，共 { $count } 項。{ $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = 若要以單欄捲動顯示，請打開書籍，依序選擇文字、自訂、版面配置，然後選擇捲動。
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = 並排顯示，就像打開的書。
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = 每種語言一個語音。
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = { -brand-name } 會在列表中第一個含有該字詞的辭典中查詢。
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }。{ $compact }。
settings-state-library-lines-open-spoken = 目前已打開。{ $size }。{ $compact }。
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }。
settings-state-library-lines-open-short-spoken = 目前已打開。{ $size }。
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }。{ $line }。
settings-state-ereader-row-connected-spoken = { $name }，已連線。{ $line }。
settings-reading-remove-spoken = 移除 { $name }⋯
settings-reading-stop-spoken = 停止下載 { $name }
settings-reading-download-spoken = 下載 { $name }
settings-reading-try-again-spoken = 重試下載 { $name }
settings-speak-change-spoken = 變更{ $language }語音⋯
settings-speak-play-sample = 播放{ $language }語音的試聽
settings-speak-stop-sample = 停止{ $language }語音的試聽
# What a screen reader hears of a language of Speak, as a sentence: the language and its
# line, for example "English: Natural, 330 MB.".
settings-speak-row-spoken = { $language }：{ $line }。
# The same for a line that names its language already: "No voices for Tamil yet."
settings-speak-line-spoken = { $line }。
# What a screen reader hears of a language of Speak with its chosen voice: the language,
# the voice, its accent as the voice picker names it, and its quality. "English: George,
# British, Natural."
settings-speak-voice-spoken = { $language }：{ $voice }，{ $accent }，{ $quality }。
# The name of "Open" for a screen reader: "Open Fiction archive".
settings-libraries-open-spoken = 打開 { $name }
settings-libraries-rename-spoken = 重新命名 { $name }⋯
settings-libraries-compact-spoken = 釋放 { $name } 的空間
settings-libraries-delete-spoken = 刪除 { $name }⋯
settings-libraries-stop-spoken = 停止釋放 { $name } 的空間
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] 在 Finder 中顯示 { $name }
   *[other] 顯示 { $name } 的資料夾
}
settings-libraries-disconnect-spoken = 取消連結 { $name }⋯
settings-libraries-connect-spoken = 連結 { $name }⋯
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = { $name } 的 3D 空間：{ $tier }
settings-ereaders-rename-spoken = 重新命名 { $name }⋯
settings-ereaders-forget-spoken = 忘記 { $name }⋯
settings-devices-listen-on-spoken = 網路：{ $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = { $name } 的存取權：{ $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = { $name } 的存取權
settings-devices-deny-spoken = 拒絕 { $name }
settings-devices-allow-spoken = 允許 { $name }
settings-devices-remove-spoken = 移除 { $name }⋯
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = 中斷與 { $name } 的連線⋯
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = 配對碼
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = 六位數字。輸入第六位數字後會開始配對。
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = 空白。例如：{ $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = 如果另一台裝置要求，接下來會輸入配對碼。
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = 已連線
settings-devices-unreachable-spoken = 無法連線

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] 這台 Mac：
   *[other] 這台電腦：
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = { "\u00A0" }要求連線

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
   *[other] { $shown } 個書庫
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · 在「{ $volume }」上
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = 可釋放 { $size }
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = 上次釋放：{ $date }
settings-state-compacting = 正在釋放空間 · { $percent }%
# A day in a line, in lower case.
settings-state-today = 今天
settings-state-yesterday = 昨天
settings-state-days-ago = { $days } 天前
settings-state-weeks-ago = { $weeks } 週前
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = 上次連線：{ $when }
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · 上次同步：{ $date }
settings-state-ereader-since = { $books } · 自 { $date } 起同步
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] 在這台 Mac 上佔用 { $size }
   *[other] 在這台電腦上佔用 { $size }
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = 上次更新：{ $date }
settings-state-kept = 已保留 { $size }。下載會從該處繼續。
settings-state-offline-size = 離線使用約需 { $size }
settings-state-getting-ready = 正在準備 · { $percent }%
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = 正在重試⋯
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason }目前已下載的 { $size } 會保留。
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $done } / { $total }
# The state of the server: "Running · 2 devices connected".
settings-state-running = 正在執行 · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = 正在執行。{ $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = { $name } 上
settings-state-connected-scope = 已連結 · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = 要移除「{ $name }」嗎？
settings-state-forget-quoted-title = 要忘記「{ $name }」嗎？
settings-state-remove-title = 要移除 { $name } 嗎？
settings-state-dictionary-leaves = { $system ->
    [mac] 它的 { $size } 會從這台 Mac 移除。你可以再次下載。
   *[other] 它的 { $size } 會從這台電腦移除。你可以再次下載。
}
settings-state-voices-leave = { $system ->
    [mac] 它們的 { $size } 會從這台 Mac 移除。你可以再次下載。
   *[other] 它們的 { $size } 會從這台電腦移除。你可以再次下載。
}
settings-state-disconnect-service-title = 要取消連結 { $name } 嗎？
settings-state-disconnect-service = { -brand-name } 會停止與 { $name } 同步。你的書籍及其閱讀資料會保留。
settings-state-disconnect-title = 要中斷與「{ $name }」的連線嗎？
settings-state-forget-server = { $system ->
    [mac] 這台 Mac 會忘記 { $name } 的金鑰。請重新配對以使用它的書庫。只有在 { $name } 取得新金鑰時才這麼做，例如重新安裝之後。
   *[other] 這台電腦會忘記 { $name } 的金鑰。請重新配對以使用它的書庫。只有在 { $name } 取得新金鑰時才這麼做，例如重新安裝之後。
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }。離線時所做的變更仍會在 { $name } 恢復連線時傳送過去。
settings-state-materials-leave = { $system ->
    [mac] 它們的 { $size } 會從這台 Mac 移除。3D 書庫需要時會再次詢問。
   *[other] 它們的 { $size } 會從這台電腦移除。3D 書庫需要時會再次詢問。
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server under the line "Network" (SettingsMacsDamaged.dc.html,
# SettingsMacsKeyDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = 重設⋯
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = 重設
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = 要重設 { -brand-name } 伺服器的設定嗎？
settings-state-reset-server-settings = { -brand-name } 伺服器會恢復預設設定：伺服器會關閉，在你開啟之前，其他裝置無法連線。已配對的裝置和閱讀器應用程式會保留。{ -brand-name } 會以新名稱將舊檔案保留在同一個資料夾中。
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = 要重設這台伺服器的金鑰嗎？
settings-state-reset-server-key = { $system ->
    [mac] { -brand-name } 會為這台 Mac 建立新金鑰。之後，每台已配對的裝置都會拒絕這台 Mac：請在每台裝置上選擇「忘記」，然後重新配對。閱讀器應用程式會保留。{ -brand-name } 會以新名稱保留舊金鑰。
   *[other] { -brand-name } 會為這台電腦建立新金鑰。之後，每台已配對的裝置都會拒絕這台電腦：請在每台裝置上選擇「忘記」，然後重新配對。閱讀器應用程式會保留。{ -brand-name } 會以新名稱保留舊金鑰。
}
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = 要重設資料夾的存取權嗎？
settings-state-reset-folder-access = { -brand-name } 會忘記你允許的資料夾、calibre 書庫和電子書閱讀器。{ -brand-name } 要求時，請重新選擇每一項。{ -brand-name } 會以新名稱將舊檔案保留在同一個資料夾中。
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = 要刪除「{ $name }」嗎？
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
   *[other] 它的 { $books }會連同螢光標記、筆記和進度，在每台裝置上永久刪除。這會釋放 { $size }。此動作無法還原。
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = 移動 { $name }

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = 在 { $name } 上設定
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] 已找到 { $name }。它需要先認識這台 Mac。
   *[other] 已找到 { $name }。它需要先認識這台電腦。
}
settings-devices-forget-device = 忘記 { $name }⋯
settings-devices-ask-to-pair = { $system ->
    [mac] 改為請 { $name } 允許這台 Mac
   *[other] 改為請 { $name } 允許這台電腦
}
settings-devices-waiting-for = 正在等待 { $name }
settings-devices-unreachable-at = 無法連線 · { $address }
settings-devices-connected-at = 已連線 · { $address }
settings-devices-asked = 你已向 { $name } 要求{ $access }。回覆會在那裡出現。
settings-devices-offline-note = 請在書籍的 ⋯ 選單中開啟「可離線使用」。離線時所做的進度、螢光標記和筆記會在 { $name } 恢復連線時傳送過去。
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { "\u00A0" }要求{ $access }
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = 目前：{ $level } · { $when }
settings-devices-paired = { $name } 已配對。
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = { $name } 要求連線。{ $when }。
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = 配對編號 { $number }。{ $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = { $name } 要求{ $access }。{ $when }。它目前的存取權：{ $level }。
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync a Kobo." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = 你的存取權：{ $level }。{ $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = { $name } 已配對，擁有{ $access }。
settings-devices-answer-not-paired-spoken = { $name } 未配對。
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = { $name } 現在擁有{ $access }。
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = { $name } 保留{ $access }。
