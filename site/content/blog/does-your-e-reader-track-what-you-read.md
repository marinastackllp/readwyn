+++
title = "Does your e-reader track what you read?"
description = "What Kindle, Kobo and Libby record about your reading, from the furthest page read to session times, and which settings turn some of it off."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["privacy", "kindle", "kobo"]
topic = "ownership"
order = 12
share = "mac-reader-private"
share_alt = "The Readwyn reader in private reading, with the pill Private reading · nothing is saved"
reviewed = 2026-11-02
review_rounds = 5
+++

Yes. Amazon's [user guide for the Kindle Colorsoft](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_colorsoft/v1/en-US/html/kug.html) names four things that its Whispersync for Books setting backs up to Amazon's servers: your annotations, the most recent page you read, the furthest page you read, and your collections. The switch is under All Settings, then Device Options, then Whispersync, and the guide describes it as turning that automatic backup on or off. Your highlights land in a file on the device called My Clippings either way.

Pages are also counted for money. Amazon's [KDP help page](https://kdp.amazon.com/en_US/help/topic/G201541130) says authors in Kindle+ (the subscription [renamed from Kindle Unlimited](https://www.aboutamazon.com/news/devices/what-is-kindle-plus) in October 2026) are paid from a shared fund the first time a subscriber reads a given page of their book, measured in Kindle Edition Normalized Pages. A return to a page already read counts as rereading and earns nothing extra. Paying that way needs a record of which pages of which book each subscriber has reached; [how Kindle+ pays authors](/blog/how-kindle-unlimited-pays-authors/) goes through the sums.

When several Kindle users have highlighted the same passage, your Kindle underlines it, so other people's reading reaches your screen too. You can hide the underlines under Aa, More, Popular Highlights. The guide doesn't say whether hiding them keeps your own highlights out of the count. Time to Read, the estimate of how long a chapter or book will take, works from your past and current reading speed, and that speed, the guide says, is kept only on the Kindle and never reaches Amazon's servers. For your own files, notes, highlights, bookmarks and the last page read sync only for personal documents archived in Kindle format, which the guide ties to Send to Kindle and its Personal Document Archiving setting.

Kobo's [help page on privacy](https://help.kobo.com/hc/en-us/articles/13058637908631-Adjust-your-privacy-settings-on-Kobo-com) opens by saying that Kobo tracks "your data, activity, and preferences". If you live in Canada, the United States, the United Kingdom, Europe or Brazil, the controls are on the website at kobo.com/privacy. Everywhere else they're on the device: More, Settings, Energy saving and privacy, and at the very bottom a checkbox labelled "Automatically share data about the features you use". It covers that one eReader only, so a second device needs its own, and a reset or a sign-out means setting it again. A Wi-Fi sync also [updates your bookmarks and annotations](https://help.kobo.com/hc/en-us/articles/360017513334-Sync-your-Kobo-eReader-over-Wi-Fi) with your account.

Kobo's link to StoryGraph shows how fine the record is. The [help page on that integration](https://help.kobo.com/hc/en-us/articles/41397329904919-About-Storygraph) lists what Kobo passes on: the books you're reading, your percentage, session timestamps and finish dates. If you mark a book finished at under 90 percent, StoryGraph files it as Did Not Finish. Sideloaded books aren't included; the sync covers books bought from the Kobo store or read through Kobo Plus.

OverDrive, which makes the Libby app for library ebooks, lists lending history, holds, reading progress, bookmarks, highlights and notes among what it may collect, next to your device ID and library card number, in its [privacy policy](https://www.overdrive.com/policies/privacy-policy.htm/) (last updated November 2025). The same policy says OverDrive doesn't sell your information, that you can hide your lending history in the app, and that it keeps data for as long as it considers necessary to run the service.

One case of an app overreaching is on record in detail: Adobe Digital Editions 4, the desktop app that libraries encouraged their patrons to use. On 7 October 2014 the EFF [wrote about reports](https://www.eff.org/deeplinks/2014/10/adobe-spyware-reveals-again-price-drm-your-privacy-and-security) that it was sending reading logs back to Adobe in the clear. Adobe's answer was that it collected data only on the book currently open, including how long you'd been reading and how much you'd read, and it didn't deny the lack of encryption. When the EFF's Cooper Quintin [watched the traffic](https://www.eff.org/deeplinks/2014/10/what-we-can-learn-adobe-e-reader-mess), version 4.0.0 sent the titles, the pages read and the time spent reading at every start, and it also reported books added to an attached Sony Reader PRS-600 that had never been opened in the app. Version 4.0.1, released later that month, moved to HTTPS. In the EFF's tests it no longer sent anything about what was read; data went to Adobe only the first time a book with DRM was opened.

Readwyn has "Read privately" (⌥⌘R on a Mac) in the "…" menu of a book's screen. It opens the book with nothing saved: no progress, no dates, no time read, no change of status and no sync to a reading service, and the top bar shows "Private reading · nothing is saved" the whole time.
