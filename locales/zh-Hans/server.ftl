## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = 访客
server-level-read = 阅读
server-level-admin = 管理员
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = 阅读图书。不会保存任何内容；每本书都以私密方式打开。
server-level-read-summary = 还可以保存进度、高亮、笔记和我的生词，离线保留图书，并同步 Kobo。
server-level-admin-summary = 全部权限，包括添加和移除图书，以及编辑详细信息、书库和这些设置。
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = 阅读图书，保存进度、高亮、笔记和我的生词，离线保留图书，并同步 Kobo。
# The warning under the level Admin in the level menu.
server-level-admin-caution = 仅限你自己的设备。它可以删除图书和书库，影响所有设备。
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = { $level }访问权限
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = 请求{ $access }…
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = 向 { $name } 请求{ $access }…
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = 以私密方式阅读所有图书。不会保存任何内容。
server-your-access-read = 阅读、保存阅读位置、高亮、离线保留图书，并同步 Kobo。
server-your-access-admin = 全部权限，包括添加和移除图书，以及编辑详细信息、书库和服务器设置。

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = { -brand-name } 无法读取此服务器存储的密钥，因此其他设备无法连接。该密钥可能由更新版本的 { -brand-name } 存储，也可能已损坏。{ -brand-name } 会原样保留该密钥。
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = { -brand-name } 现在可以读取此服务器存储的密钥，因此不会创建新密钥。
server-devices-connected = { $count ->
    [0] 没有已连接的设备
   *[other] 已连接 { $count } 台设备
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
server-requests = { $count ->
   *[other] { $count } 台设备请求连接
}
server-access-requests = { $count ->
   *[other] { $count } 台设备请求更多访问权限
}
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
server-requests-spoken = { $count ->
   *[other] { $count } 台设备请求连接
}
server-access-requests-spoken = { $count ->
   *[other] { $count } 台设备请求更多访问权限
}
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }。
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] 仅这台 Mac
   *[other] 仅这台电脑
}
server-listen-all = 所有网络
# The warning under "Network" while other computers can reach the server.
server-listen-warning-all = { $system ->
    [mac] 你的网络上的任何设备都可以连接到这台 Mac。只有已配对的设备可以打开书库。
   *[other] 你的网络上的任何设备都可以连接到这台电脑。只有已配对的设备可以打开书库。
}
server-listen-warning-network = { $system ->
    [mac] 你的 { $network } 上的任何设备都可以连接到这台 Mac。只有已配对的设备可以打开书库。
   *[other] 你的 { $network } 上的任何设备都可以连接到这台电脑。只有已配对的设备可以打开书库。
}
server-listen-warning-address = { $system ->
    [mac] { $address } 所在网络上的任何设备都可以连接到这台 Mac。只有已配对的设备可以打开书库。
   *[other] { $address } 所在网络上的任何设备都可以连接到这台电脑。只有已配对的设备可以打开书库。
}

### Pairing.

server-too-many-wrong-codes = 输错配对码的次数过多。请生成新配对码。
# The check of a pairing number before Allow.
server-same-number = 仅当 { $name } 显示相同的配对编号时才允许。
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = { -brand-name } 关闭了连接，没有向它发送任何内容。
# The heading of the code entry.
server-pair-title-headless = 输入 { $name } 给出的配对码
server-pair-title = 输入 { $name } 显示的配对码
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = 在 { $name } 上运行
server-pair-hint = 在 { $name } 上：设置 › 其他设备 › 配对设备…

### The books and the changes on this computer.

server-offline-books = { $count ->
    [0] { $system ->
        [mac] 这台 Mac 上没有保留的图书
       *[other] 这台电脑上没有保留的图书
    }
   *[other] { $system ->
        [mac] 已在这台 Mac 上保留 { $count } 本书 · { $size }
       *[other] 已在这台电脑上保留 { $count } 本书 · { $size }
    }
}
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
server-pending-books = { $count ->
   *[other] { $count } 本书的进度
}
server-pending-highlights = { $count ->
   *[other] { $count } 条高亮
}
server-pending-bookmarks = { $count ->
   *[other] { $count } 个书签
}
server-pending-words = { $count ->
   *[other] { $count } 个已保存的词
}
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest }和 { $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = { $name } 恢复连接后，{ $list }将发送给它。
server-pending-many = { $name } 恢复连接后，{ $list }将发送给它。
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] { $name } 没有接受你对《{ $title }》的离线更改。这本书现在显示 { $name } 上的内容。
   *[other] { $name } 没有接受你对《{ $title }》和另外 { $more } 本书的离线更改。这些书现在显示 { $name } 上的内容。
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
   *[other] { $name } 没有接受你对 { $count } 本书的离线更改。现在显示的是 { $name } 上的内容。
}

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] 这台 Mac
   *[other] 这台电脑
}
# The toast of a book that is not available offline.
server-not-offline = 《{ $title }》不可离线使用。它的书库恢复连接后即可打开。
# The same toast for a book without a known title.
server-not-offline-untitled = 这本书不可离线使用。它的书库恢复连接后即可打开。
# The button of a request to the other Mac while the request waits.
server-waiting-for = 正在等待 { $name }…
# The error of Try Again.
server-cant-reach = 无法连接到 { $name }。请检查 { $name } 是否已开机，然后重试。
# The status while the app connects again.
server-connecting = 正在连接

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] 这台 Mac
   *[other] 这台电脑
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = Wi-Fi
server-network-ethernet = 以太网
server-libraries-held = { $system ->
    [mac] 另一个进程正在占用这台 Mac 的书库。
   *[other] 另一个进程正在占用这台电脑的书库。
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = { -brand-name } 服务器无法使用端口 { $port }。请关闭正在使用该端口的程序，或选择其他端口。
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = 书目无法使用端口 { $port }。请关闭正在使用该端口的程序，或选择其他端口。
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = { -brand-name } 需要的一个文件夹对这台电脑的其他用户开放。请重新启动这台电脑。
server-turn-on-to-connect = 请开启 { -brand-name } 服务器，以便其他设备连接。
server-not-the-command-host = 此进程不是 readwyn-cli 的命令主机。请重新启动 readwyn-cli，然后重试。
server-command-host-no-network = readwyn-cli 的命令主机现在持有书库：它不会打开任何网络端口。请打开 { -brand-name } 以开启 { -brand-name } 服务器。
server-port-range = 端口必须介于 1 和 65535 之间。
server-not-an-ip = { $ip } 不是 IP 地址。请输入类似 192.168.1.20 的地址。
server-upload-interrupted = 上传已中断。请重新开始。
server-too-many-uploads = 这台 Mac 有 { $count } 个上传正在进行。请等待它们添加完成，然后再发送更多。
server-answer-not-sent = { -brand-name } 服务器未能发送响应。请重试。
server-almost-out-of-space = { $name } 的存储空间即将用尽。
server-removed-this-mac = { $name } 已移除这台 Mac。
server-stopped-sharing = { $name } 已停止共享它的书库。请在 { $name } 上开启 { -brand-name } 服务器，然后重试。
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = 只有 { $name } 上的应用可以执行此操作。
server-app-has-every-level = 这台 Mac 上的应用拥有所有权限级别。
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = 这台 Mac 在 { $name } 上拥有{ $level }权限级别。此操作需要{ $needed }权限级别。请向 { $name } 申请{ $needed }权限级别。
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = 这台 Mac 在 { $name } 上拥有{ $level }权限级别。此级别的单次调用最多为 { $size } MiB。请减少每次发送的内容。
server-call-too-many-values = 此调用对 { $name } 来说包含的值过多。单次调用最多包含 { $count } 个值。请减少每次发送的内容。
server-other-version = 这台 Mac 上的 { -brand-name } 是另一个版本。
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = { $name } 上的 { -brand-name } 版本较旧，无法执行此操作。请在 { $name } 上更新 { -brand-name }。
server-device-name-too-long = 此设备的名称太长。请换一个较短的名称。
server-device-id-not-valid = 此设备的 ID 无效。请重新配对此设备。
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] 其他 macOS 用户无法使用这些书库。
    [windows] 其他 Windows 用户无法使用这些书库。
   *[other] 这台电脑的其他用户无法使用这些书库。
}
server-must-pair-first = 这台 Mac 必须先配对。
server-code-not-right-headless = 配对码不正确。请在 { $name } 上再次运行 ryn-server code。
server-code-not-right = 配对码不正确。请在 { $name } 上检查。
server-no-code-headless = { $name } 没有配对码。请先在那里运行 ryn-server code。
server-no-code = { $name } 没有显示配对码。请先在那里选择“配对设备”。
server-blocked-headless = 这台 Mac 输错配对码的次数过多。请在 { $name } 上再次运行 ryn-server code。
server-blocked = 这台 Mac 输错配对码的次数过多。请在 { $name } 上生成新配对码。
server-key-did-not-match = 这台 Mac 的密钥与配对码不匹配。请生成新的配对码，然后重新配对。
server-key-not-valid = 这台 Mac 的密钥无效。请重新配对这台 Mac。
server-too-many-requests = { $name } 收到的配对请求过多。请改用配对码配对。
server-request-waits = 这台 Mac 的另一条请求正在 { $name } 上等待。请先在那里处理它。
server-request-not-open = 此请求已不再有效。请重新请求。
server-request-changed = 此请求已更改。
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = { $system ->
    [mac] 该 Mac 尚未配对。请先进行配对。
   *[other] 该电脑尚未配对。请先进行配对。
}
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = 这台 Mac 已拥有{ $access }。
server-sync-not-previewed = 这台 Mac 没有预览此同步。请重新打开同步。
server-only-files-it-sends = 这台 Mac 只能使用它发送的文件。它不能使用 { $name } 的文件。
server-device-of-another-mac = 设备只与它所连接的电脑配合使用。这台 Mac 无法使用 { $name } 的设备。
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = 此设备副本未知。
server-file-does-not-exist = 此文件已不在书库中。请重新同步，然后重试。
server-not-a-file-of-libraries = 此文件不是书库中的文件，因此 { -brand-name } 服务器不会发送它。
server-not-a-plain-file-name = “{ $name }”不是纯文件名。请使用不含文件夹的名称。
server-upload-folder-not-valid = 此请求的上传文件夹无效。请重试。

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = 请为阅读器应用命名。
server-reader-app-removed = 此阅读器应用已被移除。
server-catalogue-not-found = 书目中没有此页面。请返回书目的起始页。
server-catalogue-could-not-answer = 书目无法处理此请求。请重试。
server-catalogue-no-page = 书目中没有此页面。请返回书目的起始页。
server-catalogue-sign-in = 此书目需要阅读器应用的用户名和密码。可在 { -brand-name } › 设置 › 其他设备 › 阅读器应用中创建它们。
server-catalogue-too-many = 连接过多。请稍后重试。
server-catalogue-bad-request = 书目无法识别此请求。请返回书目的起始页。
server-catalogue-moved = 书目已移动。请重新连接。
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
server-catalogue-other-name = { $system ->
    [mac] 这台 Mac 不会以此名称响应书目请求。请使用它的地址，或在 { -brand-name } › 设置 › 其他设备 › 阅读器应用 › 其他名称中添加此名称。
   *[other] 这台电脑不会以此名称响应书目请求。请使用它的地址，或在 { -brand-name } › 设置 › 其他设备 › 阅读器应用 › 其他名称中添加此名称。
}
server-catalogue-name-bad = “{ $name }”不是电脑的名称。名称由字母、数字和连字符组成，各部分之间用点分隔，例如 mac.home。
server-catalogue-names-too-many = 此列表最多可包含 { $count } 个名称。
server-catalogue-off = 书目已关闭。
server-catalogue-read-only = 书目为只读。
server-catalogue-other-site = 书目响应的是阅读器应用，而不是网站的页面。
server-catalogue-books = { $count ->
   *[other] { $shown } 本书
}
server-catalogue-recent = 最近添加
server-catalogue-recent-summary = 最新添加的图书。
server-catalogue-reading = 正在阅读
server-catalogue-all = 所有图书
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }，按书名排序。
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = 搜索：{ $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = 搜索 { $name } 上的 { $library }
server-catalogue-by-author = 按作者
server-catalogue-by-author-summary = 每位作者的图书。
server-catalogue-by-series = 按系列
server-catalogue-by-series-summary = 每个系列的图书，按系列顺序排列。
server-catalogue-by-shelf = 按书架
server-catalogue-by-shelf-summary = 每个书架的图书。
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }，第 { $number } 本
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format }（原始文件）
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] 正在显示这台 Mac 上的书库。
   *[other] 正在显示这台电脑上的书库。
}
