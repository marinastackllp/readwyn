## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = { -brand-name } 伺服器需要 { -brand-name }.app：macOS 會從應用程式套件啟動它。
client-server-did-not-start = { -brand-name } 伺服器沒有啟動。請再試一次。
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
client-bad-answer = { $name } 傳送的回應無法由這個版本的 { -brand-name } 讀取。請在兩台裝置上更新 { -brand-name }。
client-server-did-not-stop = { -brand-name } 伺服器無法停止。請在活動監視器中結束它。
client-server-switch-in-the-app = 請在 { -brand-name } 中開啟或關閉 { -brand-name } 伺服器：readwyn-cli 不持有書庫。
client-choose-this-mac-for-server = { $system ->
    [mac] 請在書庫來源中選擇這台 Mac，以開啟 { -brand-name } 伺服器。
   *[other] 請在書庫來源中選擇這台電腦，以開啟 { -brand-name } 伺服器。
}
client-libraries-held = { $system ->
    [mac] 另一個處理程序正在使用這台 Mac 的書庫。
   *[other] 另一個處理程序正在使用這台電腦的書庫。
}
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] 這台 Mac
   *[other] 這台電腦
}

### The connection to another Mac.

client-enter-address = { $system ->
    [mac] 請輸入另一台 Mac 的位址。
   *[other] 請輸入另一台電腦的位址。
}
client-cant-reach = 無法連線到 { $name }。請確認 { $name } 已開啟，然後再試一次。
client-cant-reach-address = 無法連線到 { $address }。請確認兩台裝置都在同一個網路上，且該裝置上的 { -brand-name } 伺服器已開啟。
client-not-readwyn = 位於 { $address } 的裝置沒有以 { -brand-name } 伺服器的方式回應。請檢查位址，然後再試一次。
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = { $path }：此通訊端屬於另一位使用者
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = 另一台裝置已停止回應
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = 一項等待傳送到另一台裝置的變更來自較新版本的 { -brand-name }。請更新 { -brand-name }，以傳送這項變更及其後的變更。
client-other-mac-unreachable = { $system ->
    [mac] 無法連線到另一台 Mac。請確認它已開啟，然後再試一次。
   *[other] 無法連線到另一台電腦。請確認它已開啟，然後再試一次。
}
client-connect-first = { $system ->
    [mac] 請先連線到另一台 Mac。
   *[other] 請先連線到另一台電腦。
}
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] 這項請求由這台 Mac 處理，而不是存放書庫的 Mac。請再試一次。
   *[other] 這項請求由這台電腦處理，而不是存放書庫的電腦。請再試一次。
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] 正在等待 { $name } 允許這台 Mac。
   *[other] 正在等待 { $name } 允許這台電腦。
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] 已找到 { $name }。它需要先認識這台 Mac。
   *[other] 已找到 { $name }。它需要先認識這台電腦。
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
client-did-not-allow = { $name } 未允許{ $access }。
client-did-not-allow-this-mac = { $system ->
    [mac] { $name } 未允許這台 Mac。
   *[other] { $name } 未允許這台電腦。
}
client-removed-this-mac = { $system ->
    [mac] { $name } 已移除這台 Mac。請重新配對。
   *[other] { $name } 已移除這台電腦。請重新配對。
}
client-not-the-paired = { $system ->
    [mac] 這不是這台 Mac 配對過的 { $name }。
   *[other] 這不是這台電腦配對過的 { $name }。
}
client-not-the-asked = { $system ->
    [mac] 這不是這台 Mac 要求配對的 { $name }。請檢查位址，然後重新配對。
   *[other] 這不是這台電腦要求配對的 { $name }。請檢查位址，然後重新配對。
}
client-code-not-right = 配對碼不正確。請在 { $name } 上檢查。
client-mac-paired = Mac 已配對。
client-forget-only-another-key = { $system ->
    [mac] 這台 Mac 只能忘記顯示了其他金鑰的裝置。
   *[other] 這台電腦只能忘記顯示了其他金鑰的裝置。
}
client-no-access-request-here = { $system ->
    [mac] 這台 Mac 的書庫不需要存取權請求：這台 Mac 擁有所有權限等級。
   *[other] 這台電腦的書庫不需要存取權請求：這台電腦擁有所有權限等級。
}
client-guest-needs-read = { $system ->
    [mac] 這台 Mac 在 { $name } 上的權限等級為訪客。此動作需要閱讀權限等級。
   *[other] 這台電腦在 { $name } 上的權限等級為訪客。此動作需要閱讀權限等級。
}

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] 這台 Mac 的書籍一律可用。
   *[other] 這台電腦的書籍一律可用。
}
client-not-offline = 這本書無法離線使用。它的書庫恢復連線後，即可打開這本書。
client-book-not-open = 這本書未打開。請再次打開這本書。
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = { $system ->
    [mac] 另一台 Mac 無法連線時，螢光標記無法還原。請在它恢復連線後再試一次。
   *[other] 另一台電腦無法連線時，螢光標記無法還原。請在它恢復連線後再試一次。
}
client-choose-calibre-folder = 請選擇 calibre 書庫資料夾。
# The folder of an import from calibre has no file.
client-folder-empty = { $folder } 是空的
client-no-device = 沒有連接任何裝置。
client-preview-out-of-date = 此預覽已過時。請重新打開同步。
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = 裝置的副本未上傳。
client-device-changed = 裝置在同步期間已變更。請重新打開同步。
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it (`docs/security.md`).
client-device-link = 裝置上的檔案或資料夾是指向其他位置的連結。{ -brand-name } 不會透過連結寫入。請移除連結，然後再試一次。
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = { $system ->
    [mac] 另一台 Mac 上已沒有這台電子書閱讀器的副本。請再試一次。
   *[other] 另一台電腦上已沒有這台電子書閱讀器的副本。請再試一次。
}
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = 另一台裝置沒有提供用於允許存取的網頁。
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title.
client-device-name-too-long = { $system ->
    [mac] 它在裝置上的檔名太長，另一台 Mac 上的副本無法容納，因此 { -brand-name } 會保持該檔案不變。若要同步整本書，請將裝置連接到書庫所在的 Mac。
   *[other] 它在裝置上的檔名太長，另一台電腦上的副本無法容納，因此 { -brand-name } 會保持該檔案不變。若要同步整本書，請將裝置連接到書庫所在的電腦。
}
