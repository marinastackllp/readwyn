## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = 訪客
server-level-read = 閱讀
server-level-admin = 管理者
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = 閱讀書籍。不會儲存任何內容；每本書都以私密方式打開。
server-level-read-summary = 另可保留進度、螢光標記、筆記和我的字詞，將書籍保留供離線使用，並同步 Kobo。
server-level-admin-summary = 全部權限，另可加入和移除書籍，以及編輯詳細資訊、書庫和這些設定。
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = 閱讀書籍，並保留進度、螢光標記、筆記和我的字詞，將書籍保留供離線使用，以及同步 Kobo。
# The warning under the level Admin in the level menu.
server-level-admin-caution = 僅限你自己的裝置。它可以刪除書籍和書庫，每台裝置都會受到影響。
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = { $level }存取權
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = 要求{ $access }⋯
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = 向 { $name } 要求{ $access }⋯
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = 以私密方式閱讀每本書。不會儲存任何內容。
server-your-access-read = 閱讀、保留閱讀位置、標記、將書籍保留供離線使用，並同步 Kobo。
server-your-access-admin = 全部權限，另可加入和移除書籍，以及編輯詳細資訊、書庫和伺服器的設定。

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = { -brand-name } 無法讀取這台伺服器儲存的金鑰，所以其他裝置無法連線。該金鑰可能是由較新版本的 { -brand-name } 儲存，也可能已損毀。{ -brand-name } 會保留該金鑰的原樣。
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = { -brand-name } 現在可以讀取這台伺服器儲存的金鑰，因此不會建立新金鑰。
server-devices-connected = { $count ->
    [0] 沒有已連線的裝置
   *[other] 已連線 { $count } 台裝置
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
server-requests = { $count ->
   *[other] { $count } 台要求連線
}
server-access-requests = { $count ->
   *[other] { $count } 台要求更多存取權
}
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
server-requests-spoken = { $count ->
   *[other] { $count } 台裝置要求連線
}
server-access-requests-spoken = { $count ->
   *[other] { $count } 台裝置要求更多存取權
}
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }。
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] 僅限這台 Mac
   *[other] 僅限這台電腦
}
server-listen-all = 所有網路
# The warning under "Network" while other computers can reach the server.
server-listen-warning-all = { $system ->
    [mac] 你網路上的任何裝置都能連線到這台 Mac。只有已配對的裝置才能打開書庫。
   *[other] 你網路上的任何裝置都能連線到這台電腦。只有已配對的裝置才能打開書庫。
}
server-listen-warning-network = { $system ->
    [mac] 你的 { $network } 上的任何裝置都能連線到這台 Mac。只有已配對的裝置才能打開書庫。
   *[other] 你的 { $network } 上的任何裝置都能連線到這台電腦。只有已配對的裝置才能打開書庫。
}
server-listen-warning-address = { $system ->
    [mac] { $address } 所在網路上的任何裝置都能連線到這台 Mac。只有已配對的裝置才能打開書庫。
   *[other] { $address } 所在網路上的任何裝置都能連線到這台電腦。只有已配對的裝置才能打開書庫。
}

### Pairing.

server-too-many-wrong-codes = 輸入錯誤配對碼的次數過多。請產生新的配對碼。
# The check of a pairing number before Allow.
server-same-number = 只有在 { $name } 顯示相同的編號時才允許。
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = { -brand-name } 已關閉連線，未傳送任何內容給它。
# The heading of the code entry.
server-pair-title-headless = 輸入 { $name } 提供的配對碼
server-pair-title = 輸入 { $name } 顯示的配對碼
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = 在 { $name } 上執行
server-pair-hint = 在 { $name } 上：設定 › 其他裝置 › 配對裝置⋯

### The books and the changes on this computer.

server-offline-books = { $count ->
    [0] { $system ->
        [mac] 這台 Mac 上沒有保留的書籍
       *[other] 這台電腦上沒有保留的書籍
    }
   *[other] { $system ->
        [mac] { $count } 本書已保留在這台 Mac 上 · { $size }
       *[other] { $count } 本書已保留在這台電腦上 · { $size }
    }
}
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
server-pending-books = { $count ->
   *[other] { $count } 本書的進度
}
server-pending-highlights = { $count ->
   *[other] { $count } 個螢光標記
}
server-pending-bookmarks = { $count ->
   *[other] { $count } 個書籤
}
server-pending-words = { $count ->
   *[other] { $count } 個已儲存的字詞
}
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest }和 { $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = { $list }會在 { $name } 恢復連線後傳送給它。
server-pending-many = { $list }會在 { $name } 恢復連線後傳送給它。
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] { $name } 沒有接受你對《{ $title }》的離線變更。這本書會改為顯示 { $name } 上的內容。
   *[other] { $name } 沒有接受你對《{ $title }》和另外 { $more } 本書的離線變更。這些書籍會改為顯示 { $name } 上的內容。
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
   *[other] { $name } 沒有接受你對 { $count } 本書的離線變更。書籍會改為顯示 { $name } 上的內容。
}

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] 這台 Mac
   *[other] 這台電腦
}
# The toast of a book that is not available offline.
server-not-offline = { $title } 無法離線使用。它的書庫恢復連線後，即可打開這本書。
# The same toast for a book without a known title.
server-not-offline-untitled = 這本書無法離線使用。它的書庫恢復連線後，即可打開這本書。
# The button of a request to the other Mac while the request waits.
server-waiting-for = 正在等待 { $name }⋯
# The error of Try Again.
server-cant-reach = 無法連線到 { $name }。請確認 { $name } 已開啟，然後再試一次。
# The status while the app connects again.
server-connecting = 正在連線

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] 這台 Mac
   *[other] 這台電腦
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = Wi-Fi
server-network-ethernet = 乙太網路
server-libraries-held = { $system ->
    [mac] 另一個處理程序正在使用這台 Mac 的書庫。
   *[other] 另一個處理程序正在使用這台電腦的書庫。
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = { -brand-name } 伺服器無法使用連接埠 { $port }。請關閉使用該連接埠的程式，或選擇其他連接埠。
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = 書目無法使用連接埠 { $port }。請關閉使用該連接埠的程式，或選擇其他連接埠。
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = { -brand-name } 需要的一個資料夾對這台電腦的另一位使用者開放。請重新啟動這台電腦。
server-turn-on-to-connect = 請開啟 { -brand-name } 伺服器，讓其他裝置可以連線。
server-not-the-command-host = 此處理程序不是 readwyn-cli 的指令主機。請重新啟動 readwyn-cli，然後再試一次。
server-command-host-no-network = readwyn-cli 的指令主機現在持有書庫：它不會開啟任何網路連接埠。請打開 { -brand-name } 以開啟 { -brand-name } 伺服器。
server-port-range = 連接埠必須介於 1 到 65535 之間。
server-not-an-ip = { $ip } 不是 IP 位址。請輸入像 192.168.1.20 這樣的位址。
server-upload-interrupted = 上傳已中斷。請重新開始上傳。
server-too-many-uploads = 這台 Mac 有 { $count } 個上傳正在進行。請等它們加入後再傳送更多。
server-answer-not-sent = { -brand-name } 伺服器無法傳送回應。請再試一次。
server-almost-out-of-space = { $name } 的儲存空間即將用完。
server-removed-this-mac = { $name } 已移除這台 Mac。
server-stopped-sharing = { $name } 已停止分享它的書庫。請在 { $name } 上開啟 { -brand-name } 伺服器，然後再試一次。
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = 只有 { $name } 上的應用程式可以執行此動作。
server-app-has-every-level = 這台 Mac 的應用程式擁有所有權限等級。
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = 這台 Mac 在 { $name } 上的權限等級為{ $level }。此動作需要{ $needed }權限等級。請向 { $name } 要求{ $needed }權限等級。
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = 這台 Mac 在 { $name } 上的權限等級為{ $level }。此等級的單一請求最多為 { $size } MiB。請一次傳送較少的內容。
server-call-too-many-values = 此請求包含太多 { $name } 的值。單一請求最多包含 { $count } 個值。請一次傳送較少的內容。
server-other-version = 這台 Mac 使用其他版本的 { -brand-name }。
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = { $name } 上的 { -brand-name } 是較舊的版本，無法執行此動作。請在 { $name } 上更新 { -brand-name }。
server-device-name-too-long = 此裝置的名稱太長。請改用較短的名稱。
server-device-id-not-valid = 此裝置的 ID 無效。請重新配對此裝置。
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] 其他 macOS 使用者無法使用這些書庫。
    [windows] 其他 Windows 使用者無法使用這些書庫。
   *[other] 這台電腦的其他使用者無法使用這些書庫。
}
server-must-pair-first = 這台 Mac 必須先配對。
server-code-not-right-headless = 配對碼不正確。請在 { $name } 上再次執行 ryn-server code。
server-code-not-right = 配對碼不正確。請在 { $name } 上檢查。
server-no-code-headless = { $name } 沒有配對碼。請先在該處執行 ryn-server code。
server-no-code = { $name } 未顯示配對碼。請先在該處選擇配對裝置。
server-blocked-headless = 這台 Mac 輸入錯誤配對碼的次數過多。請在 { $name } 上再次執行 ryn-server code。
server-blocked = 這台 Mac 輸入錯誤配對碼的次數過多。請在 { $name } 上產生新的配對碼。
server-key-did-not-match = 這台 Mac 的金鑰與配對碼不符。請產生新的配對碼，然後重新配對。
server-key-not-valid = 這台 Mac 的金鑰無效。請重新配對這台 Mac。
server-too-many-requests = { $name } 的配對請求太多。請改用配對碼配對。
server-request-waits = 這台 Mac 的另一個請求正在 { $name } 上等待。請先在該處處理。
server-request-not-open = 此請求已結束。請重新提出請求。
server-request-changed = 此請求已變更。
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = { $system ->
    [mac] 該台 Mac 尚未配對。請先將它配對。
   *[other] 該台電腦尚未配對。請先將它配對。
}
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = 這台 Mac 已有{ $access }。
server-sync-not-previewed = 這台 Mac 未預覽此同步。請再次打開此同步。
server-only-files-it-sends = 這台 Mac 只能使用它傳送的檔案。它無法使用 { $name } 的檔案。
server-device-of-another-mac = 裝置只能搭配它所連接的電腦使用。這台 Mac 無法使用 { $name } 的裝置。
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = 此裝置副本不明。
server-file-does-not-exist = 這個檔案已不在書庫中。請再次同步，然後再試一次。
server-not-a-file-of-libraries = 這個檔案不是書庫中的檔案，因此 { -brand-name } 伺服器不會傳送它。
server-not-a-plain-file-name = 「{ $name }」不是單純的檔案名稱。請使用不含資料夾的名稱。
server-upload-folder-not-valid = 此請求的上傳資料夾無效。請再試一次。

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = 請為閱讀器應用程式命名。
server-reader-app-removed = 已移除此閱讀器應用程式。
server-catalogue-not-found = 書目中沒有此頁面。請回到書目的開頭。
server-catalogue-could-not-answer = 書目無法回應此請求。請再試一次。
server-catalogue-no-page = 書目中沒有此頁面。請回到書目的開頭。
server-catalogue-sign-in = 此書目需要閱讀器應用程式的使用者名稱和密碼。可在 { -brand-name } › 設定 › 其他裝置 › 閱讀器應用程式中建立。
server-catalogue-too-many = 連線太多。請稍後再試一次。
server-catalogue-bad-request = 書目無法辨識此請求。請回到書目的開頭。
server-catalogue-moved = 書目已移動。請重新連線。
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
server-catalogue-other-name = { $system ->
    [mac] 這台 Mac 不以此名稱回應書目。請使用它的位址，或在 { -brand-name } › 設定 › 其他裝置 › 閱讀器應用程式 › 其他名稱中加入此名稱。
   *[other] 這台電腦不以此名稱回應書目。請使用它的位址，或在 { -brand-name } › 設定 › 其他裝置 › 閱讀器應用程式 › 其他名稱中加入此名稱。
}
server-catalogue-name-bad = 「{ $name }」不是電腦的名稱。名稱由字母、數字和連字號組成，各部分之間以點分隔，例如 mac.home。
server-catalogue-names-too-many = 此列表最多可容納 { $count } 個名稱。
server-catalogue-off = 書目已關閉。
server-catalogue-read-only = 書目為唯讀。
server-catalogue-other-site = 書目只回應閱讀器應用程式，不回應網站的頁面。
server-catalogue-books = { $count ->
   *[other] { $shown } 本書
}
server-catalogue-recent = 最近加入
server-catalogue-recent-summary = 最近加入的書籍。
server-catalogue-reading = 正在閱讀
server-catalogue-all = 所有書籍
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }，依書名排列。
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = 搜尋：{ $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = 搜尋 { $name } 上的 { $library }
server-catalogue-by-author = 依作者
server-catalogue-by-author-summary = 每位作者的書籍。
server-catalogue-by-series = 依系列
server-catalogue-by-series-summary = 每個系列的書籍，依系列順序排列。
server-catalogue-by-shelf = 依書架
server-catalogue-by-shelf-summary = 每個書架的書籍。
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }，第 { $number } 本
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format }（原始檔案）
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] 正在顯示這台 Mac 上的書庫。
   *[other] 正在顯示這台電腦上的書庫。
}
