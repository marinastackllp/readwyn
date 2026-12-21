## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = { $device } 正忙，没有响应。请稍等片刻，然后重试。
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = 另一个程序正在使用 { $device }：图像捕捉、照片或 Android File Transfer。请退出该程序。如果 { $device } 仍然忙碌，请拔下它再重新插上，然后重试。
mtp-held-linux = 另一个程序正在使用 { $device }：你桌面的文件管理器打开了它。请在文件管理器中卸载 { $device }，然后重试。
mtp-held-windows = 另一个程序正在使用 { $device }。请关闭显示 { $device } 的其他程序，然后重试。
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = 此用户无法打开 { $device }。请安装 { -brand-name } 软件包，它会添加允许你打开设备的规则；然后拔下 { $device } 再重新插上。
mtp-refused = { $device } 拒绝了对 { $file } 的更改。请拔下 { $device } 再重新插上，然后重试。
mtp-full = { $device } 的存储空间已满。请从 { $device } 中移除图书，然后重试。
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = { $device } 没有按预期响应。请拔下 { $device } 再重新插上，然后重试。
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = { -brand-name } 读取 { $file } 之后，该文件在 { $device } 上发生了更改。{ -brand-name } 没有更改它。请再次同步以读取新文件。
# A write-back leaves a file out: the file left the device after Readwyn read it.
mtp-gone-file = { $file } 已不在 { $device } 上。{ -brand-name } 没有写入它。请重新同步。
