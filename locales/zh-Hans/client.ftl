## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = { -brand-name } 服务器需要 { -brand-name }.app：macOS 从应用包启动它。
client-server-did-not-start = { -brand-name } 服务器未能启动。请重试。
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
client-bad-answer = { $name } 发送的回应无法被此版本的 { -brand-name } 读取。请在两台设备上更新 { -brand-name }。
client-server-did-not-stop = { -brand-name } 服务器无法停止。请在活动监视器中退出它。
client-server-switch-in-the-app = 请在 { -brand-name } 中开启或关闭 { -brand-name } 服务器：readwyn-cli 不持有书库。
client-choose-this-mac-for-server = { $system ->
    [mac] 请在“显示来自以下设备的书库”中选择“这台 Mac”，以开启 { -brand-name } 服务器。
   *[other] 请在“显示来自以下设备的书库”中选择“这台电脑”，以开启 { -brand-name } 服务器。
}
client-libraries-held = { $system ->
    [mac] 另一个进程正在占用这台 Mac 的书库。
   *[other] 另一个进程正在占用这台电脑的书库。
}
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] 这台 Mac
   *[other] 这台电脑
}

### The connection to another Mac.

client-enter-address = { $system ->
    [mac] 请输入另一台 Mac 的地址。
   *[other] 请输入另一台电脑的地址。
}
client-cant-reach = 无法连接到 { $name }。请检查 { $name } 是否已开机，然后重试。
client-cant-reach-address = 无法连接到 { $address }。请检查两台设备是否在同一网络中，以及那台设备上的 { -brand-name } 服务器是否已开启。
client-not-readwyn = 位于 { $address } 的设备没有像 { -brand-name } 服务器那样响应。请检查地址，然后重试。
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = { $path }：此套接字属于另一个用户
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = 另一台设备已停止响应
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = 一项等待发送到另一台设备的更改来自更新版本的 { -brand-name }。请更新 { -brand-name }，以发送这项更改及其后的更改。
client-other-mac-unreachable = { $system ->
    [mac] 无法连接到另一台 Mac。请检查它是否已开机，然后重试。
   *[other] 无法连接到另一台电脑。请检查它是否已开机，然后重试。
}
client-connect-first = { $system ->
    [mac] 请先连接到另一台 Mac。
   *[other] 请先连接到另一台电脑。
}
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] 此操作由这台 Mac 处理，而不是由存有书库的 Mac 处理。请重试。
   *[other] 此操作由这台电脑处理，而不是由存有书库的电脑处理。请重试。
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] 正在等待 { $name } 允许这台 Mac。
   *[other] 正在等待 { $name } 允许这台电脑。
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] 已找到 { $name }。它需要先与这台 Mac 配对。
   *[other] 已找到 { $name }。它需要先与这台电脑配对。
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
client-did-not-allow = { $name } 未允许{ $access }。
client-did-not-allow-this-mac = { $system ->
    [mac] { $name } 未允许这台 Mac。
   *[other] { $name } 未允许这台电脑。
}
client-removed-this-mac = { $system ->
    [mac] { $name } 已移除这台 Mac。请重新配对。
   *[other] { $name } 已移除这台电脑。请重新配对。
}
client-not-the-paired = { $system ->
    [mac] 这不是这台 Mac 配对过的 { $name }。
   *[other] 这不是这台电脑配对过的 { $name }。
}
client-not-the-asked = { $system ->
    [mac] 这不是这台 Mac 请求配对的 { $name }。请检查地址，然后重新配对。
   *[other] 这不是这台电脑请求配对的 { $name }。请检查地址，然后重新配对。
}
client-code-not-right = 配对码不正确。请在 { $name } 上检查。
client-mac-paired = Mac 已配对。
client-forget-only-another-key = { $system ->
    [mac] 这台 Mac 只能忘记显示了其他密钥的设备。
   *[other] 这台电脑只能忘记显示了其他密钥的设备。
}
client-no-access-request-here = { $system ->
    [mac] 这台 Mac 的书库无需请求访问权限：这台 Mac 拥有所有权限级别。
   *[other] 这台电脑的书库无需请求访问权限：这台电脑拥有所有权限级别。
}
client-guest-needs-read = { $system ->
    [mac] 这台 Mac 在 { $name } 上拥有访客权限级别。此操作需要阅读权限级别。
   *[other] 这台电脑在 { $name } 上拥有访客权限级别。此操作需要阅读权限级别。
}

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] 这台 Mac 的图书始终可用。
   *[other] 这台电脑的图书始终可用。
}
client-not-offline = 这本书不可离线使用。它的书库恢复连接后即可打开。
client-book-not-open = 图书未打开。请重新打开这本书。
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = { $system ->
    [mac] 另一台 Mac 无法连接时，无法恢复高亮。请在它恢复连接后重试。
   *[other] 另一台电脑无法连接时，无法恢复高亮。请在它恢复连接后重试。
}
client-choose-calibre-folder = 请选择 calibre 书库文件夹。
# The folder of an import from calibre has no file.
client-folder-empty = { $folder } 为空
client-no-device = 没有已连接的设备。
client-preview-out-of-date = 此预览已过期。请重新打开同步。
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = 设备文件的副本未上传。
client-device-changed = 设备在同步期间已更改。请重新打开同步。
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it (`docs/security.md`).
client-device-link = 设备上的某个文件或文件夹是指向其他位置的链接。{ -brand-name } 不会通过链接写入。请移除该链接，然后重试。
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = { $system ->
    [mac] 另一台 Mac 上已没有该电子阅读器的副本。请重试。
   *[other] 另一台电脑上已没有该电子阅读器的副本。请重试。
}
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = 另一台设备没有提供用于允许访问的网页。
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title.
client-device-name-too-long = { $system ->
    [mac] 它在设备上的文件名太长，另一台 Mac 上的副本无法容纳，因此 { -brand-name } 保持该文件不变。要同步整本书，请将设备连接到存有书库的 Mac。
   *[other] 它在设备上的文件名太长，另一台电脑上的副本无法容纳，因此 { -brand-name } 保持该文件不变。要同步整本书，请将设备连接到存有书库的电脑。
}
