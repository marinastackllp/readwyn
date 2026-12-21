+++
title = "Can you use a Kindle or a Kobo without Wi-Fi?"
description = "Yes for reading: both read their books with Wi-Fi off and take files over USB. Setting one up is the catch, because Amazon and Kobo both expect an account and the internet."
date = 2026-11-13
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "kobo", "hardware"]
topic = "using-e-readers"
order = 10
share = "mac-sync"
share_alt = "The Sync screen of a Kobo Clara 2E in Readwyn, with the two directions and their changes"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-13T13:00:00Z"
+++

You can read on either one without Wi-Fi, once it's set up. The books already on a Kindle or a Kobo open with the radio switched off, and both take new files from a computer over a USB cable. The first start is the hard part. Amazon's own article on [setting up a Kindle](https://www.aboutamazon.com/news/devices/register-kindle-account) says "Before you can register your Kindle, you need to be connected to the internet", and Kobo's help page [Set up your eReader with Wi Fi or your computer](https://help.kobo.com/hc/articles/360045168633) says that to sign in "you'll need a Kobo account". Neither maker describes a setup that never touches the internet.

## The first start of a Kindle

The [user guide of the 11th-generation Kindle](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_11th/v1/en-US/html/kug.html) lists registration to your Amazon account as a step of setup. With the Kindle app on your phone, or another Amazon device on your network, it can pick up a Wi-Fi password that you saved to Amazon. Without those, "the device will ask you to connect to a wireless network." If you bought the Kindle online with your Amazon account, it arrives registered to you.

The newest models make the point bluntly. According to [The eBook Reader](https://blog.the-ebook-reader.com/2026/10/04/how-to-bypass-registration-on-new-kindles-for-use-without-amazon-account/), the product pages of the 2026 Kindles say "Wi-Fi and an Amazon account are required to set up your Kindle". The same site found a way past the sign-in screen in October 2026: hold the power button there and choose Restart, and the Kindle boots to its home screen unregistered. It isn't an offline setup, though. In that test the Kindle had already joined Wi-Fi and downloaded a software update before the sign-in screen appeared. An unregistered Kindle still takes sideloaded books, dictionaries and fonts, the article says, but a sign-in prompt pops up each time you open the library, and online features such as Wikipedia lookup don't work. Amazon doesn't document any of this.

## The first start of a Kobo

A Kobo gives you a second route. After you choose a language, tap "Don't have a Wi Fi network?" and connect the Kobo to a computer that runs the Kobo Desktop app. Kobo's page [Set up your Kobo eReader for the first time using a computer](https://help.kobo.com/hc/en-us/articles/360017598633) has the steps, and three conditions:

- The computer must be connected to the internet, and you still sign in with a Kobo account.
- Kobo Desktop "does not work for customers in Europe."
- Kobo Desktop is not compatible with the Kobo Libra Colour, the Kobo Clara Colour or the Kobo Clara BW.

So the Kobo itself can be set up without Wi-Fi, but not without an internet connection somewhere, and with those three models (or in Europe) Wi-Fi is the only route on Kobo's pages.

There's also a mode that Kobo's help centre doesn't describe. In 2022 The eBook Reader reported that firmware 4.31.19086 added a [Sideloaded Mode](https://blog.the-ebook-reader.com/2022/02/10/how-to-use-kobos-new-sideloaded-mode/), which lets you use a Kobo without a Kobo account: you sign out of the account in Settings. The article says the mode is meant for use during the first setup by people who don't have an internet connection, but it doesn't give the steps for a new Kobo. In that mode there's no syncing and no link to the store. Be careful with the sign-out itself. Kobo's page [Sign out of your Kobo eReader](https://help.kobo.com/hc/en-us/articles/360017605094-Sign-out-of-your-Kobo-eReader) says your books and bookmarks are kept, but you "will lose highlight, notes, and annotations".

## What works with Wi-Fi off

On a Kindle, Airplane Mode "disables wireless connectivity, including Wi-Fi and Bluetooth", the user guide says. Before you go offline, it tells you to download to the Kindle anything that you want to have with you. The store needs a connection ("Your Kindle must have an active Wi-Fi connection to use this feature"), and so does Amazon's sync. Whispernet "delivers and syncs content to your Kindle whenever you have a Wi-Fi connection", and Sync is what keeps track of "your last page read, notes, highlights, and bookmarks", so those reach your other devices only after the Kindle is online again.

New books can still arrive by cable. A Kindle takes files in its `documents` folder, and Amazon's help page [Connect, Browse, and Transfer Files on E-Reader](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) says that on a Mac the models released before 2024, apart from the Kindle Scribe, need no extra app for that. The Scribe and the Kindles released in 2024 need a separate app, such as Amazon's Send to Kindle for Mac. The page doesn't say which group the later models are in. Two warnings from the user guide: the Kindle can't be used for reading while it's in USB drive mode, and a file that you copied over USB is "permanently deleted" when you remove it. A Kindle won't open an EPUB copied over the cable, so [pick the format first](/blog/put-epub-on-kindle-from-mac-usb/#azw3-or-mobi). If the Kindle doesn't appear on the Mac at all, see [why a Kindle doesn't show up on a Mac](/blog/kindle-not-showing-up-on-mac/).

A Kobo is simpler over a cable. Kobo's page [Add non-protected PDF and ePub files to your Kobo eReader](https://help.kobo.com/hc/en-us/articles/360024775093-Add-non-protected-PDF-and-ePub-files-to-your-Kobo-eReader-using-your-computer) has you tap Connect on the Kobo, drag the files onto the drive named KOBOeReader, and eject it. The page doesn't mention Wi-Fi at all. Books with DRM are the exception: the page covers non-protected files only. If the drive doesn't show up, see [why a Kobo doesn't show up on a Mac](/blog/kobo-not-showing-up-on-mac/).

## Your reading, without the cloud

What an offline e-reader loses is the copy of your progress and highlights on its maker's servers. For a Kobo, Readwyn keeps a copy on your Mac instead, over the same USB cable: the Sync screen says “Connected over USB”, and “Device → Readwyn” brings the Kobo's progress, highlights, notes and time read into the library on your Mac. [How to sync a Kobo with a Mac without calibre](/blog/sync-kobo-with-mac-without-calibre/) shows the steps, and [sending books to a Kobo](/blog/send-books-to-kobo-from-mac/) covers the other direction.
