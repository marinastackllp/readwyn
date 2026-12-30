+++
title = "Why your Kindle does not show up on a Mac"
description = "A Kindle Scribe or a 2024 Kindle never mounts on a Mac: it needs an app such as Amazon's Send to Kindle. An older Kindle should mount. If not, check the cable, a macOS alert, and a Finder setting."
date = 2026-11-11
updated = 2026-12-30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "hardware"]
topic = "fixes"
order = 1
share = "mac-sync"
share_alt = "The Sync screen of a Kobo Clara 2E in Readwyn, with the two directions and their changes"
reviewed = 2026-11-10
review_rounds = 5
go_live_at = "2026-11-11T00:00:00Z"
+++

If it's a Kindle Scribe or a Kindle released in 2024, nothing is broken. These models don't appear in Finder at all: [Amazon's help page on USB transfers](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) says that on a Mac they “require a separate application”, such as its own Send to Kindle app. A Kindle released before 2024 (the Scribe aside) needs no app and should appear as a disk. When one of those stays out of sight, the things to check are the cable, a macOS alert, and a Finder setting. Readwyn works with both kinds: it reads the Kindles that Finder shows, and it reaches a Scribe or a 2024 model over MTP.

## Why a Scribe or a 2024 Kindle never mounts

A Kindle used to present itself to a computer as USB mass storage, which a Mac mounts as a disk. The Scribe stopped doing that with software update 5.16.3 in 2023, which [moved it to MTP](https://blog.the-ebook-reader.com/2023/09/01/kindle-scribe-now-supports-mtp-instead-of-usb-mass-storage-after-update/), the Media Transfer Protocol. In The eBook Reader's words, it now “basically works like an Android device”. The basic Kindle, the Paperwhite, and the Colorsoft of the line-up that Amazon [announced on 16 October 2024](https://press.aboutamazon.com/2024/10/amazon-launches-entirely-new-kindle-lineup-including-reimagined-kindle-scribe-and-first-ever-color-kindle) also use MTP, as [The eBook Reader reported](https://blog.the-ebook-reader.com/2024/11/01/how-to-connect-kindles-to-macs-to-transfer-connect-via-usb/) on 1 November 2024. Windows supports MTP natively and a Mac doesn't, the same article notes. That's why Finder shows nothing, and why replugging won't help. The fix is an app.

Amazon's page, as it stands in November 2026, names no model later than 2024. If a newer Kindle charges and never appears, try the app before you blame the cable. If you aren't sure which model you own, [Which Kindle do I have?](/blog/which-kindle-do-i-have/) tells them apart.

## Amazon's USB File Manager

The app that Amazon means is Send to Kindle for Mac, and the part of it that works over the cable is the USB File Manager. Amazon's steps are these:

1. Open [amazon.com/sendtokindle/mac](https://www.amazon.com/sendtokindle/mac). The page lists “Kindle app for Mac” first, but the USB File Manager is part of the other app: expand “Send to Kindle app for Mac” and click “Get Send to Kindle for Mac” to download the installer.
2. Connect the Kindle with the USB cable that came with it.
3. Open the app and choose Tools > USB File Manager. If you've signed in with your Amazon account, “Open USB File Manager” at the top right of the app's window does the same.
4. A separate window shows the Kindle's files and folders. Drag files between the Mac and the Kindle's “Documents” folder.

[Amazon's help page](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) sets the limits. Amazon lists Intel Macs and Macs with an M1 to M3 chip, with macOS 12 and above; the page names no later chip. Files move in and out by drag and drop only. To rename or delete a file on the Kindle, right-click it; Command + Delete also deletes the selected file. More than 2,000 files in one transfer aren't supported. If the window doesn't find the Kindle, Amazon's advice is to close other USB file transfer applications, click “Connect device” in the window, and unplug and replug the cable.

When you've finished, there's nothing to eject on the Mac: select “Disconnect” on the Kindle's screen, or pull the cable.

Two other routes skip Amazon's app. The help page says that third-party software can do the same job, and adds that Amazon can't vouch for any of it; The eBook Reader names OpenMTP as one such program. And a file of up to 200 MB can go without a cable from [Amazon's Send to Kindle web page](https://www.amazon.com/sendtokindle). Amazon [converts an EPUB on the way](/blog/send-epub-to-kindle/).

## An older Kindle that stays hidden

A Kindle from before 2024 that isn't a Scribe should show up with no app at all. Amazon's [user guide for the 10th-generation Paperwhite](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_all_new_paperwhite_v2/v1/en-US/html/kug.html) says it “will appear as an external storage drive or volume on the computer's desktop”, with a folder called “documents” in it. When it doesn't, check these in turn.

**The cable.** The guide says the light on the bottom edge turns amber while the battery charges and green when it's full. No light at all points to a cable that isn't fully in at one end, or to a port that gives too little power. An amber light proves only that power arrives. Some cables are charge-only: they “provide power but do not support USB data transfer”, as [Plugable's support page](https://kb.plugable.com/can-a-charge-only-cable-be-used-for-apple-carplay-or-android-auto) puts it. Amazon tells you to use the cable that came with the Kindle.

**The Kindle's screen.** A Kindle that has joined the computer is in what the guide calls USB drive mode, and it “is not usable as a reading device while in USB drive mode” until you [eject it](/blog/eject-kindle-or-kobo-from-mac/). So if you've only just plugged it in and you can still turn pages, no data connection exists, whatever the light says.

**The alert.** A Mac laptop with Apple silicon asks before a new USB accessory may connect, [Apple's support page says](https://support.apple.com/en-us/102282). Click “Don't Allow” and the Mac won't recognise the Kindle, though the Kindle still charges. The Mac asks again the next time you connect it, so unplug the Kindle, plug it back in, and click “Allow”. If the Mac is locked, the same page says, “you need to unlock it before you can allow an accessory to connect”. You'll find the setting in System Settings > Privacy & Security > Accessories, next to “Allow accessories to connect”, and its default is “Ask for new accessories”.

**Finder.** A mounted disk can still be out of sight. Choose Finder > Settings: the General pane picks the items that show on the desktop and the Sidebar pane those in the sidebar, and [external disks are one of the items](https://support.apple.com/guide/mac-help/mchlp1039/mac).

**The port.** [Apple's guide to a USB device that doesn't work](https://support.apple.com/guide/mac-help/if-a-usb-device-doesnt-work-mchlp1641/14.0/mac/14.0), in its edition for macOS 14, says to try another port and to connect the device directly to the Mac, with any hub or extension cable taken out. It also gives a test: hold the Option key, choose Apple menu > System Information, and see whether the device is listed below Hardware. If the Kindle isn't in that list, go back to the cable, the port, and the alert. If it is, the Mac can see it over the cable: check the Finder setting again, and whether your model is one that needs the app.
