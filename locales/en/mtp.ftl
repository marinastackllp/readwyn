## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = The { $device } is busy and does not answer. Wait a moment, then try again.
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = Another program uses the { $device }: Image Capture, Photos, or Android File Transfer. Quit that program. If the { $device } stays busy, unplug it and plug it in again, then try again.
mtp-held-linux = Another program uses the { $device }: the file manager of your desktop opened it. Unmount the { $device } in the file manager, then try again.
mtp-held-windows = Another program uses the { $device }. Close the other programs that show the { $device }, then try again.
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = This user cannot open the { $device }. Install the { -brand-name } package, which adds the rule that lets you open it, then unplug the { $device } and plug it in again.
# The device answers but shows no storage: its screen is locked, or the user did not allow the
# file transfer yet (SyncMtpNoStorage.dc.html).
mtp-no-storage = Unlock the e-reader and allow file transfer on its screen.
mtp-refused = The { $device } refused the change of { $file }. Unplug the { $device }, plug it in again, then try again.
# A refresh reads the files of the device. $file is the name of a file or a folder.
mtp-read-refused = The e-reader did not let { -brand-name } read { $file }.
mtp-full = The storage of the { $device } is full. Remove books from the { $device }, then try again.
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = The { $device } did not answer as expected. Unplug the { $device }, plug it in again, then try again.
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = { $file } changed on the { $device } after { -brand-name } read it. { -brand-name } did not change it. Sync again to read the new file.
# The file left the device after Readwyn listed or read it: a refresh stops, or a write-back
# leaves the file out.
mtp-gone-file = { $file } is no longer on the { $device }. { -brand-name } did not write it. Sync again.
