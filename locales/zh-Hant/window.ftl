## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = 書庫
window-place-notebook = 筆記本
window-place-stats = 統計資料
window-place-health = 整理
window-place-sync = 同步
window-place-settings = 設定
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
window-place-library-spoken = { $count ->
   *[other] 書庫，{ $shown } 本書
}
window-place-notebook-spoken = { $count ->
   *[other] 筆記本，{ $shown } 個螢光標記
}
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }，{ $count ->
   *[other] { $shown } 個字詞
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = 我的字詞，以及你對書籍寫下的筆記
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = 以一張張卡片呈現你這一年的簡短故事。每一年都在統計資料中。
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
   *[other] 已讀完 { $count } 本書。以一張張卡片呈現你這一年的簡短故事。每一年都在統計資料中。
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
   *[other] { $count } 本書 · 查看你的這一年
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = 查看你的這一年
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device }：退出裝置、此裝置的選項，以及檢閱它的變更。
window-place-health-spoken = { $count ->
   *[other] 整理，{ $shown } 項檢查結果
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = 顯示側邊欄
window-sidebar = 側邊欄
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = 搜尋書名、作者、系列
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = 搜尋書名、作者、系列
window-shelf-name-placeholder = 新書架
window-find-author-placeholder = 尋找作者
window-find-tag-placeholder = 尋找標籤
window-review-placeholder = 你覺得這本書如何？
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = F1 會說出此視窗的按鍵。

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = 沒有書庫
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }，{ $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }，{ $device } 的書庫，存取權：{ $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = 切換到另一個，或新建一個
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync a Kobo." The name said only "access: Read", which sounded
# like read-only.
window-switcher-description-remote = 選擇書庫。你的存取權：{ $access }
window-libraries-here = { $system ->
    [mac] 這台 Mac 上的書庫
   *[other] 這台電腦上的書庫
}
window-create-library = 建立書庫⋯
window-import-calibre = 從 calibre 匯入⋯
window-use-libraries-here = { $system ->
    [mac] 使用這台 Mac 上的書庫
   *[other] 使用這台電腦上的書庫
}
window-use-libraries-other = 使用其他電腦上的書庫⋯
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = 管理書庫⋯
# The title of the device card without a device.
window-no-device = 沒有裝置
# The buttons of a request to pair.
window-pair-deny = 拒絕
window-pair-allow = 允許
window-device-access = 授予存取權⋯
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = 打開同步
window-device-review = 檢閱變更
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = 此裝置的更多選項
window-device-more-spoken = { $device } 的更多選項
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = 同步
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = 退出 { $name }
window-importing-calibre = 正在從 calibre 匯入
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = 要停止從 calibre 匯入並結束嗎？
# The same question for an import from an e-reader.
window-quit-importing-device-title = 要停止從 { $device } 匯入並結束嗎？
window-quit-importing-text = { $count ->
   *[other] 匯入會在目前這本書完成後停止。已匯入的 { $count } 本書會保留在「{ $library }」中。
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = 要停止所有匯入並結束嗎？
window-quit-imports-text = 每項匯入會在其目前這本書完成後停止。已匯入的書會保留在各自的書庫中。
window-quit-importing-keep = 繼續匯入
window-quit-importing-quit = 停止並結束
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = 正在停止匯入⋯
window-waiting-to-send = 正在等待傳送

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = 私密閱讀
# The badge of the card. It shows in capitals.
window-guest-badge = 訪客
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = 已連線到 { $name }
window-guest-unreachable-line = 無法連線到 { $name }
window-guest-open = 打開並閱讀每本書
window-guest-nothing-saved = 不會儲存任何內容：沒有進度、螢光標記或評分

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = 錯誤
window-toast-dismiss = 關閉
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = 還原
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text }可在提示訊息中還原。
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = 正在打開檔案選擇器⋯
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }，{ $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }，{ $name } 上的書庫
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = 選擇書庫。閱讀權限可讓你設定書籍的閱讀狀態、保留閱讀位置、標記、將書籍保留供離線使用，並同步 Kobo。
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = 打開設定中的其他裝置：連線、你的存取權和中斷連線按鈕。
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }，{ $line }。{ $action }在側邊欄中：從搜尋欄按三次 { $back }。
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = { $name } 要求連線，配對編號為 { $number }。允許和拒絕按鈕在側邊欄中：從搜尋欄按 { $back } 即可前往。你也可以在設定中的其他裝置選擇它的存取權。
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = 正在顯示 { $name } 上的書庫。
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = 視窗現在顯示 { $place }。
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Tab 會從側邊欄前往搜尋欄和書籍，{ $back } 會返回。側邊欄包含書庫、含有螢光標記和我的字詞的筆記本、統計資料，以及同步（含電子書閱讀器的檢閱和退出裝置）。方向鍵可在書與書之間移動，Return 會打開書籍頁面。{ $menu } 會打開書籍的選單。{ $search } 會前往搜尋欄。{ $add } 會加入書籍。{ $settings } 會打開設定，其中有語音、電子書閱讀器和其他裝置。Escape 會返回書庫。按 F1 可再次聽到這些按鍵。
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = 在標籤頁上按左右方向鍵可顯示螢光標記或我的字詞。Tab 會前往搜尋欄、書籍和列表。在列表中，上下方向鍵可在項目之間移動。在螢光標記上，Return 會前往它的動作。在字詞上，Return 會顯示它的完整項目，Tab 會前往移除按鈕。Escape 會返回書庫。按 F1 可再次聽到這些按鍵。
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Tab 會依序經過書籍的動作並前往它的標籤頁，{ $back } 會返回。在標籤頁上按左右方向鍵可顯示概覽、螢光標記、書評和詳細資訊。概覽包含書籍所在的書架。Escape 會返回書庫。按 F1 可再次聽到這些按鍵。
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Tab 會前往下一個核取方塊或區塊，{ $back } 會返回。空白鍵可勾選核取方塊或選擇選項。在選項區塊中，左右方向鍵可在選項之間移動。Escape 會關閉篩選。按 F1 可再次聽到這些按鍵。
# What a screen reader hears after F1 on Stats, Clean up, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Tab 會依序經過此頁面，然後前往側邊欄，{ $back } 會返回。Escape 會返回書庫。{ $search } 會前往搜尋欄。{ $settings } 會打開設定。按 F1 可再次聽到這些按鍵。
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = { -brand-name } 無法啟動
window-start-failed-text = { $reason }請結束 { -brand-name } 並重新打開。
window-start-failed-quit = 結束
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = 系統沒有為 { -brand-name } 打開視窗。
