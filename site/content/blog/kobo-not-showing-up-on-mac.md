+++
title = "Why your Kobo does not show up on a Mac"
description = "A Kobo joins the Mac only after you tap Connect. If “Computer detected” never appears, suspect the cable, a hub, or the port. If it does, check a macOS alert and Finder."
date = 2026-11-13
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "hardware"]
topic = "fixes"
order = 4
share = "mac-sync"
share_alt = "The Sync screen of a Kobo Clara 2E in Readwyn, with the two directions and their changes"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-13T13:00:00Z"
+++

A Kobo doesn't appear on a Mac the moment you plug it in. It first shows a window called “Computer detected” on its own screen, and only after you tap Connect there does the Mac get a drive named KOBOeReader, as Kobo's [guide to adding files](https://help.kobo.com/hc/en-us/articles/360024775093-Add-non-protected-PDF-and-ePub-files-to-your-Kobo-eReader-using-your-computer) describes. So the first question is what the Kobo's screen says. If that window never appears, the Kobo and the Mac haven't made a data connection, and the first things to check are the cable, a hub, and the port. If the window appears, you tap Connect, and Finder still shows nothing, the cause is on the Mac: an accessory alert you dismissed, or a Finder setting that hides external disks.

## No “Computer detected” window

[Kobo's troubleshooting page](https://help.kobo.com/hc/en-us/articles/1500005659942-Troubleshoot-issues-connecting-your-eReader-to-your-computer-with-a-USB-cable) treats the window as the sign that all is well: it means the eReader is charging and ready to connect. When it doesn't come up, work through these in order: the first ones are the cheapest to try.

**The cable.** Kobo's page warns that “some USB cables can only charge”. A charge-only cable fills the battery and carries no data, so the Kobo has nothing to detect. Try another cable, ideally one you know has moved files before. On an older model such as the Kobo Glo, the page suggests a micro USB-A cable.

**A hub.** Plug the Kobo straight into the Mac, with no hub or dock between them. Kobo adds a note for Mac owners: on macOS Sonoma 14.4, connecting directly “may solve connection issues”. That version did have a hub bug: Apple released macOS 14.4.1 on 25 March 2024 with a fix for “USB hubs connected to external displays may not be recognized”, as [MacRumors reported](https://www.macrumors.com/2024/03/25/apple-releases-macos-sonoma-14-4-1/). If your Mac is still on 14.4, update it.

**The port, on both ends.** Try another USB port on the Mac. Then look at the port on the Kobo itself: Kobo's page lists dust, a loose fit, and damage as things to check.

**The battery.** An eReader that hasn't been used for a while “may not detect the computer right away”, Kobo says. Leave it charging for at least an hour before you decide that the connection is broken.

**The Kobo's software.** Kobo's page says that “software updates may fix issues related to the eReader's USB port”, and the way to update is a sync over Wi-Fi, which needs no cable.

**Another computer.** Restart the Mac and try again. If you have another computer, try the Kobo there, plugged straight into a port. A Kobo that no computer detects points to the Kobo or its cable rather than to your Mac.

The last step on Kobo's list, before you contact its support, is a factory reset. Leave it for last, because it costs you something. Kobo's [page on resetting](https://help.kobo.com/hc/en-us/articles/360017605114-Reset-your-Kobo-eReader) says a reset will “remove books you've added to your eReader using your computer”, and you'll lose bookmarks and annotations made since the last sync. Books bought from Kobo can be downloaded again.

## The window appears, but Finder shows nothing

Once you've tapped Connect, the Kobo is in USB mode and the Mac should mount it. If it doesn't, the Kobo has done its part and the rest is on the Mac.

**An accessory alert.** A Mac laptop with Apple silicon asks before a new USB accessory may connect, [Apple's support page says](https://support.apple.com/en-us/102282). If you clicked “Don't Allow”, the Mac “won't recognize the accessory”, and yet the same page notes that an accessory can still charge, so the Kobo's battery icon tells you nothing. The Mac asks again the next time you connect it: unplug the Kobo, plug it back in, and click “Allow”. The Mac has to be past its lock screen before it can allow an accessory. The setting lives in System Settings > Privacy & Security > Accessories, under “Allow accessories to connect”, and its default is “Ask for new accessories”.

**Finder's settings.** The Kobo can be mounted and still hidden. Choose Finder > Settings: the General pane sets which items show on the desktop and the Sidebar pane which show in the sidebar, and [external disks are among those items](https://support.apple.com/guide/mac-help/mchlp1039/mac).

**An ejected volume.** If KOBOeReader was ejected without the cable coming out, open Disk Utility, select the volume, and click Mount. [Apple's guide](https://support.apple.com/guide/disk-utility/mount-a-volume-thats-been-ejected-dskutl1027/mac) also says that disconnecting the device and connecting it again makes the volume available.

**Whether the Mac sees it at all.** [Apple's guide to a USB device that doesn't work](https://support.apple.com/guide/mac-help/if-a-usb-device-doesnt-work-mchlp1641/14.0/mac/14.0), in its edition for macOS 14, gives a test: hold the Option key, choose Apple menu > System Information, and look for the device under Hardware in the list on the left. If the Kobo is listed there, the Mac sees it over USB, so the cable and the port carry data: look at Finder's settings and at an ejected volume. If it isn't, check the accessory alert above, then go back to the first section. The same guide suggests removing hubs and extension cables and disconnecting every other USB device except an Apple keyboard and mouse.

## When Finder shows it and an app doesn't

An app that reads a Kobo over USB reads that same KOBOeReader drive, so if the Mac hasn't mounted it, no app will find it either: Readwyn's Sync screen then says “No device connected” and reminds you to tap Connect on the Kobo. If Finder does show the drive, a sandboxed app may still need your permission. In the Mac App Store version of Readwyn, the Sync screen shows “Give Readwyn access to KOBOeReader”, and you [select the Kobo in a Finder dialog](/blog/kobo-access-mac-app-store/) once.

When you've finished, [eject the Kobo before you unplug it](/blog/eject-kindle-or-kobo-from-mac/). A Kindle has its own set of causes, starting with the models that never mount on a Mac at all: they're in [why your Kindle does not show up on a Mac](/blog/kindle-not-showing-up-on-mac/).
