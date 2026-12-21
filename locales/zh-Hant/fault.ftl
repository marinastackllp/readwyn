## The faults of the computer: crates/ryn-api/src/fault.rs. A toast, a sheet, a report, or
## the state of a sync or a download shows each message (docs/storage.md, "Faults of the
## computer").

### A disk, a folder, or a file.

fault-disk-full = 磁碟已滿。請騰出磁碟空間，然後再試一次。
fault-disk-error = 磁碟無法讀取或寫入檔案。請檢查磁碟，然後再試一次。
fault-no-access = { -brand-name } 沒有權限變更它需要的檔案或資料夾。請授予 { -brand-name } 存取權，然後再試一次。
fault-read-only = 磁碟為唯讀，因此 { -brand-name } 無法在上面儲存。請讓磁碟可寫入，然後再試一次。
fault-folder-gone = { -brand-name } 需要的資料夾已不見。請重新連接它的磁碟，或將資料夾放回原處，然後再試一次。
fault-file-gone = { -brand-name } 需要的檔案已不見。請將檔案放回原處，然後再試一次。
fault-file-in-use = 另一個程式正在使用 { -brand-name } 需要的檔案。請關閉該程式，然後再試一次。
fault-low-memory = 記憶體不足。請結束其他應用程式，然後再試一次。

### The network.

fault-network-lost = 連線已中斷。請在連線恢復後再試一次。
fault-network-slow = 連線速度太慢。請稍後再試一次。
fault-network-offline = { $system ->
    [mac] 這台 Mac 未連線到網際網路。請連線到網際網路，然後再試一次。
   *[other] 這台電腦未連線到網際網路。請連線到網際網路，然後再試一次。
}
fault-network-portal = 網路要求登入。請在瀏覽器中登入網路，然後再試一次。

### An e-reader.

fault-device-gone = 電子書閱讀器已中斷連線。請重新連接，然後再試一次。
fault-device-read-only = 電子書閱讀器為唯讀，因此 { -brand-name } 無法在上面儲存。請讓電子書閱讀器可寫入，然後再試一次。
