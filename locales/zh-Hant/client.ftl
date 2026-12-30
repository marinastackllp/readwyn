client-server-needs-app = { -brand-name } 伺服器需要 { -brand-name }.app：macOS 會從應用程式套件啟動它。
client-server-did-not-start = { -brand-name } 伺服器沒有啟動。請再試一次。
client-server-stopped = { -brand-name } 伺服器已停止。請結束 { -brand-name } 並重新打開。
client-bad-answer = { $name } 傳送的回應無法由這個版本的 { -brand-name } 讀取。請在兩台裝置上更新 { -brand-name }。
client-server-did-not-stop = { -brand-name } 伺服器無法停止。請在活動監視器中結束它。
client-server-switch-in-the-app = 請在 { -brand-name } 中開啟或關閉 { -brand-name } 伺服器：readwyn-cli 不持有書庫。
client-choose-this-mac-for-server = { $system ->
    [mac] 請在書庫來源中選擇這台 Mac，以開啟 { -brand-name } 伺服器。
   *[other] 請在書庫來源中選擇這台電腦，以開啟 { -brand-name } 伺服器。
}
client-libraries-held = { $system ->
    [mac] 另一個 { -brand-name } 正在使用這台 Mac 的書庫。
   *[other] 另一個 { -brand-name } 正在使用這台電腦的書庫。
}
client-this-mac = { $system ->
    [mac] 這台 Mac
   *[other] 這台電腦
}

client-enter-address = 請輸入另一台裝置的位址。
client-cant-reach = 無法連線到 { $name }。請確認 { $name } 已開啟，然後再試一次。
client-cant-reach-address = 無法連線到 { $address }。請確認兩台裝置都在同一個網路上，且該裝置上的 { -brand-name } 伺服器已開啟。
client-not-readwyn = 位於 { $address } 的裝置沒有以 { -brand-name } 伺服器的方式回應。請檢查位址，然後再試一次。
client-socket-of-another-user = 這台電腦的另一位使用者正在執行 { -brand-name } 伺服器。
client-user-not-recognized = { -brand-name } 已在執行，但無法確認此程式的使用者。如果此程式以系統管理員身分執行，請在沒有系統管理員權限的情況下啟動它。
client-stopped-answering = 另一台裝置已停止回應
client-queue-newer = 一項等待傳送到另一台裝置的變更來自較新版本的 { -brand-name }。請更新 { -brand-name }，以傳送這項變更及其後的變更。
client-other-mac-unreachable = 無法連線到另一台裝置。請確認它已開啟，然後再試一次。
client-connect-first = 請先連線到另一台裝置。
client-not-here = { $system ->
    [mac] 這項請求由這台 Mac 處理，而不是存放書庫的裝置。請再試一次。
   *[other] 這項請求由這台電腦處理，而不是存放書庫的裝置。請再試一次。
}

client-waiting-to-allow = { $system ->
    [mac] 正在等待 { $name } 允許這台 Mac。
   *[other] 正在等待 { $name } 允許這台電腦。
}
client-needs-to-know = { $system ->
    [mac] 已找到 { $name }。它需要先認識這台 Mac。
   *[other] 已找到 { $name }。它需要先認識這台電腦。
}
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
client-mac-paired = 裝置已配對。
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

client-books-always-available = { $system ->
    [mac] 這台 Mac 的書籍一律可用。
   *[other] 這台電腦的書籍一律可用。
}
client-not-offline = 這本書無法離線使用。它的書庫恢復連線後，即可打開這本書。
client-book-not-open = 這本書未打開。請再次打開這本書。
client-highlight-cannot-come-back = 另一台裝置無法連線時，螢光標記無法還原。請在它恢復連線後再試一次。
client-choose-calibre-folder = 請選擇 calibre 書庫資料夾。
client-folder-empty = { $folder } 是空的
client-file-too-large = 「{ $name }」太大，無法傳送到另一台裝置：上限為 { $size } GB。
client-name-not-readable = 某個檔案或資料夾的名稱含有 { -brand-name } 伺服器無法讀取的字元。請重新命名，然後再試一次。
client-no-device = 沒有連接任何裝置。
client-preview-out-of-date = 此預覽已過時。請重新打開同步。
client-copy-not-uploaded = 裝置的副本未上傳。
client-device-changed = 裝置在同步期間已變更。請重新打開同步。
client-device-link = 裝置上的檔案或資料夾是指向其他位置的連結。{ -brand-name } 不會透過連結寫入。請移除連結，然後再試一次。
client-device-copy-gone = 另一台電腦上已沒有這台電子書閱讀器的副本。請再試一次。
client-connect-page-not-web = 另一台裝置沒有提供用於允許存取的網頁。
client-device-name-too-long = 它在裝置上的檔名太長，另一台電腦上的副本無法容納，因此 { -brand-name } 會保持該檔案不變。若要同步整本書，請將裝置連接到書庫所在的電腦。
