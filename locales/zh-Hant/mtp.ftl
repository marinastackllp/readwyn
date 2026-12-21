## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = { $device } 正在忙碌，沒有回應。請稍候片刻，然後再試一次。
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = 另一個程式正在使用 { $device }：影像擷取、照片或 Android File Transfer。請結束該程式。如果 { $device } 仍然忙碌，請拔除它再重新接上，然後再試一次。
mtp-held-linux = 另一個程式正在使用 { $device }：你桌面環境的檔案管理員打開了它。請在檔案管理員中卸載 { $device }，然後再試一次。
mtp-held-windows = 另一個程式正在使用 { $device }。請關閉顯示 { $device } 的其他程式，然後再試一次。
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = 這位使用者無法打開 { $device }。請安裝 { -brand-name } 套件，它會加入讓你打開裝置的規則；然後拔除 { $device } 再重新接上。
mtp-refused = { $device } 拒絕了 { $file } 的變更。請拔下 { $device }，重新插上，然後再試一次。
mtp-full = { $device } 的儲存空間已滿。請從 { $device } 移除書籍，然後再試一次。
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = { $device } 沒有如預期回應。請拔下 { $device }，重新插上，然後再試一次。
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = { -brand-name } 讀取 { $file } 之後，該檔案在 { $device } 上有了變更。{ -brand-name } 沒有變更它。請再次同步以讀取新的檔案。
# A write-back leaves a file out: the file left the device after Readwyn read it.
mtp-gone-file = { $file } 已不在 { $device } 上。{ -brand-name } 沒有寫入它。請再次同步。
