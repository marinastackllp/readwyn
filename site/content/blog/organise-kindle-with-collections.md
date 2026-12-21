+++
title = "How to organise books on a Kindle with collections"
description = "On a Kindle, open the library, tap the Menu icon and choose Create New Collection. A book can be in several collections, and they sync through your Amazon account."
date = 2026-11-11
updated = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "organizing"]
topic = "using-e-readers"
order = 5
share = "mac-library-filter"
share_alt = "The Filter menu of the Readwyn library, with shelves, authors, and languages"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-11T00:00:00Z"
+++

Collections are how you group books on a Kindle: you make and name each one yourself, and one book can belong to several. On a current Kindle you open the library, tap the Menu icon, choose Create New Collection, type a name and tick the books that go in it. [Amazon's user guide for the Kindle Colorsoft](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_colorsoft/v1/en-US/html/kug.html) gives those steps, and says collections sync to the other devices and reading apps that are registered to the same Amazon account and support them. Readwyn, the ebook library app for Mac and Linux that this blog belongs to, reads a Kindle only when the computer mounts it as a drive: [Amazon's help page on USB transfers](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) says the Kindle Scribe and the Kindles released in 2024 need a separate application on a Mac, and that models released before 2024 (the Scribe excepted) don't. Of the Kindles that do mount, only an old one, on firmware 2.5 to 4, keeps its collections in a file on that drive, where Readwyn can read and write them.

## Making a collection on the Kindle

The Colorsoft guide lists five steps:

1. On the Home screen, tap Your Library at the bottom right.
2. On the library page, tap the Menu icon.
3. Select Create New Collection.
4. Type a name for the collection and tap OK.
5. Tick the checkbox beside each item that belongs in it, then tap Done.

You can change a collection afterwards. The Menu icon on its cover has Add/Remove Items, Rename and Delete. From the other side, the Menu icon on a single book's cover (or a press and hold on the cover) opens a list of options that, the guide says, may include Add to Collection.

A collection takes "as many items as you like", books and personal documents both, and the same item can sit in more than one. Audiobooks are the exception: "Audible content cannot be added to collections", although the Kindle book of the same title can.

Deleting a collection is safe for the books in it. The guide says it "does not remove the content stored on your device or in the Cloud". The grouping does go: a deleted collection also disappears from the Cloud and from your other devices and apps.

## Where collections show up

The icon at the top right of the library changes how it looks, with two choices to make: All or Collections, and Grid or List. All shows every item on its own, and Collections shows your content in the groups you made.

Whether collections also appear among the books in the ordinary views is a setting. The guide puts it at Settings, Home and Library, the Library tab, Collections, with three options: show collections only in Collections view, show your favourites in the library, or show all of them there. To make a collection a favourite, tap the Menu icon on its cover and choose "mark collection as favorite". The guide adds a note there: "this setting is device-specific", and it isn't saved when you deregister the Kindle.

The library's filter menu has a Collections entry too, next to Books, Comics, Samples, Periodicals and Docs.

## Collections made somewhere else

You don't have to type on the Kindle. Amazon's help page [What Are Collections?](https://www.amazon.com/gp/help/customer/display.html?nodeId=T4KX4ALDBNr9flMGqC) says you can create them in Kindle for Windows "and access them on other supported devices". For Amazon's website, [PCWorld's 2020 guide](https://www.pcworld.com/article/399037/how-to-organize-your-kindle-library.html) gives the route: Your Content and Devices in your account, the Show drop-down set to Collections, then "Create new collection".

A collection made elsewhere shows on the Kindle: the Colorsoft guide says collections on your cloud account "will always display in Collections view". Its books are a separate download. Amazon's page [Download Collections to Your Kindle E-Reader](https://www.amazon.com/gp/help/customer/display.html?nodeId=GQNG5LCNAE6JYM45) says collections created on another registered device or on the website "don't automatically download to your other devices". The page gives three steps: open the library; select what it calls the Sort By menu, in the upper right-hand corner, and choose Collections; then tap the Menu icon on the collection you want and choose Download all items. In the Colorsoft guide, the Collections choice is under the icon at the top right of the library, not among the sort options.

## Shelves from a library on your computer

If you keep your books in a library app, its shelves look like ready-made collections. Whether they can become collections depends on the age of the Kindle.

A Kindle with firmware 5 or later (the Kindle Touch, the Paperwhite, the Voyage and the Oasis among them) keeps its collections in a database of its own, outside the storage that a USB cable shows. Connect such a Kindle, and Readwyn's [Sync screen](/blog/sync-kindle-with-mac-without-calibre/) lists “Shelves as collections” under “Not available on this Kindle”, with the reason: “Kindle firmware 5 and later keeps collections in its own database, which USB mode does not show.”

Collections came to the Kindle 2 and the Kindle DX with [software 2.5 in June 2010](https://blog.the-ebook-reader.com/2010/06/19/kindle-2-and-dx-firmware-update-folders-finally/), and a Kindle on firmware 2.5 to 4 keeps them in one file on its drive, `system/collections.json`. Readwyn reads that file and brings the collections into the library as [shelves](/blog/reading-status-and-shelves/), for the books that are in both places. Writing shelves back as collections is tagged “Experimental”, and Readwyn tells you to restart the Kindle from its Settings menu to see them, [once you've ejected it](/blog/eject-kindle-or-kobo-from-mac/).

## Sorting, filters and series

Collections are the part you build by hand. Sorting and filtering need no preparation.

You can sort by Most recent, Title, Author or Publication date, and Most recent is the default: new items and the book you're reading sit at the top. The filter menu narrows the list to Read or Unread items (the guide says "Books you finish are automatically marked as read"), to one type of content, or to what's downloaded.

Series are grouped as well. The setting came with firmware 5.13.4 in December 2020, under the name Group Series in Library, and [The eBook Reader's report of the update](https://blog.the-ebook-reader.com/2020/12/16/kindles-now-have-group-series-in-library-option-in-settings) described a series as the cover of its first book with a number in the corner. In the Colorsoft guide it's Group series, on the Library tab of the Home and Library settings. That guide's section on comic books says a comics series is shown by "the cover of the book you most recently interacted with", with an icon in the lower left corner for how many of its books you own or have downloaded. The report also noted a limit that matters if you load your own files: at the time, the grouping "does not appear to work with sideloaded books, only books purchased from Amazon".
