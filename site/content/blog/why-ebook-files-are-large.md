+++
title = "Why is this ebook file so large, and how can I make it smaller?"
description = "Big ebooks carry pictures, fonts, sound or extra copies of the book, not words. How to see which, the Send to Kindle limits, and safe ways to shrink the file."
date = 2026-11-03T04:32:13+05:30
updated = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "file-formats", "kindle", "mobi-azw3"]
topic = "format-guides"
order = 10
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-12-05
review_rounds = 8
+++

Text takes very little room, so a large ebook file is nearly always carrying something besides the words: pictures most often, then embedded fonts, sound or video, a Kindle file that holds the book two or three times, or a PDF whose every page is a picture. Project Gutenberg's [Pride and Prejudice](https://www.gutenberg.org/ebooks/1342) shows the scale. Its EPUB without images is 595 kB, and its illustrated EPUB3 is 23.7 MB, with the same words in both. Find out which of these fills your file, and the fix follows.

Length has little to do with it. Gutenberg's [War and Peace](https://www.gutenberg.org/ebooks/2600) is a 1.7 MB EPUB, smaller than its 3.2 MB plain text file, because prose compresses well. My measurements below count a megabyte as a million bytes, as the Finder does. Gutenberg's pages count 1,048,576, so they show London Town's 12.4 MB EPUB3 as 11.9 MB.

## Pictures

Gutenberg's EPUB 3 of [London Town](https://www.gutenberg.org/ebooks/21650), a picture book, is 12.4 MB. Its 73 JPEG files make up 12.3 MB of that, while its text and style sheets take 73 kB inside the archive.

Zipping doesn't help with pictures. An EPUB may only store a file as it is or compress it with Deflate ([EPUB 3.3](https://www.w3.org/TR/epub-33/#sec-zip-container-zipreqs)), which shrinks text because text repeats itself: London Town's XHTML goes down to a third. A JPEG is already compressed. gzip at its highest setting took 1.1 percent off London Town's JPEGs, and Gutenberg stores them uncompressed. So the ZIP that Amazon's [Send to Kindle email page](https://www.amazon.com/gp/help/customer/display.html?nodeId=G7NECT4B4ZWHQ8WV) suggests for more than 50 MB never helps an EPUB, which is a ZIP already, or a PDF of pictures. It can help a PDF set from text: zipped, Henry Esmond's 6.7 MB PDF came to 3.0 MB.

Check the kind of picture too. PNG keeps every pixel exactly, which suits line drawings but not photographs: in a 22 MB book that Terence Eden [measured](https://shkspr.mobi/blog/?p=62085), the text took under 1 MB and the PNG pictures about 20 MB. Photographs saved as JPEG come out much smaller, but each new file name must also change in the manifest and the pages.

## Embedded fonts

A publisher can put fonts inside an EPUB, and fonts for Chinese, Japanese and Korean can outweigh the book. The [regular weight of Google's Noto Serif JP](https://github.com/notofonts/noto-cjk/blob/main/Serif/SubsetOTF/JP/NotoSerifJP-Regular.otf), cut down to the characters used in Japan, is an OpenType file of 6.2 MB, and the bold is as large, so a book that embeds both carries over 12 MB of font.

## Sound and video

An EPUB 3 can hold sound and video. Sound adds up quickly: MP3 at 128 kbit/s is 16,000 bytes a second, so an hour of narration is about 58 MB. In a large EPUB that isn't a picture book, look for `.mp3`, `.m4a` or `.mp4` files.

## Kindle files with the book in them three times

Amazon's old converter, KindleGen, wrote a book into one file twice, as a KF8 book and as an old MOBI book for older Kindles, and then added the [source files](https://wiki.mobileread.com/wiki/KindleGen) it was made from.

Gutenberg's Kindle file of [Little Women](https://www.gutenberg.org/ebooks/514), as archived in March 2022, was made that way. Of its 2.0 MB, the KF8 text takes 679 kB, the old MOBI text 649 kB, and the source record 528 kB, which is a complete EPUB of the book in ZIP form. Today Gutenberg's "Kindles (kf8)" file of Little Women is 978 kB, and its EPUB3 726 kB. [Opening a MOBI file](/blog/open-mobi-file-on-mac/#what-is-inside-a-mobi-file) explains the three kinds of `.mobi` file.

## PDFs full of pictures

A PDF set from text stores its words as characters: Gutenberg's PDF of [Henry Esmond](https://www.gutenberg.org/ebooks/29363) is 950 pages in 6.7 MB, about 7 kB a page. Its PDF of London Town puts an illustration 600 pixels wide on each of its 57 pages, beside the text, and comes to 4.0 MB, about 70 kB a page. In a scanned book, every page is a picture, even a page of plain text, which is why many scans are kept as [DjVu files](/blog/what-is-djvu/) instead.

## How to see what is inside a file

An EPUB is a ZIP archive. On a Mac or Linux, `zipinfo` lists every file in it with its size before and after compression and the method used (`stor` for stored, `defN` for Deflate). Sorted by the compressed size, the largest files come last, followed by a line with the totals:

```
zipinfo -l book.epub | sort -n -k6 | tail -n 6
```

On Windows, open a copy renamed to `.zip` in File Explorer ([what each part is](/blog/what-is-an-epub-file/#what-is-inside-the-zip)).

A Kindle file (`.mobi`, `.azw3`) is not a ZIP: convert it to EPUB to look inside. For a PDF, the free Poppler utilities (`brew install poppler` with Homebrew) include `pdfimages -list book.pdf`, which lists every image with its pixel size and bytes, and `pdffonts book.pdf`, which lists the fonts and whether each one is embedded. In Readwyn, the Details tab of a book lists each of its files with its format and size, so the original file and the EPUB 3 converted from it sit side by side.

## The limits that matter

- **Send to Kindle on the web**: [200 MB a file](https://www.amazon.com/gp/help/customer/display.html?nodeId=G5WYD9SAF7PGXRNA). It takes EPUB and PDF, not MOBI or AZW3.
- **Send to Kindle by email**: [50 MB in all, and up to 25 attachments](https://www.amazon.com/gp/help/customer/display.html?nodeId=G7NECT4B4ZWHQ8WV) in one message. Your mail service can stop you sooner. [Gmail's limit is 25 MB](https://support.google.com/mail/answer/6584), and it turns a larger attachment into a Google Drive link, so Amazon receives a link and no book. If the email route refuses a file, upload the same file on the web page instead.
- **A USB cable**: no limit but the free space on the device ([how many books fit](/blog/how-many-books-fit-on-an-e-reader/)).
- **Kobo**: a Kobo Stack subscriber can [email a book to a Kobo Stack address](https://help.kobo.com/hc/en-us/articles/38802863972503-About-Kobo-Stack-features-supported-devices-and-how-to-sign-up): EPUB, LCP EPUB and PDF only, up to 200 MB a file, on the three models that run the [6.0 beta](https://help.kobo.com/hc/en-us/articles/44033559633175-Learn-more-about-the-Kobo-eReader-beta-software-6-0). Kobo's pages for [Dropbox](https://help.kobo.com/hc/en-us/articles/360033830114) and [Google Drive](https://help.kobo.com/hc/en-us/articles/15335985512983-Add-books-to-your-eReader-using-Google-Drive) give no limit.

For a large PDF, [sending a PDF to a Kindle](/blog/send-pdf-to-kindle/) goes through each route in more detail.

## Making a file smaller

Authors selling on Amazon pay for megabytes. Under the 70% royalty, KDP's [pricing page](https://kdp.amazon.com/en_US/help/topic/G200634500) takes $0.15 per megabyte on Amazon.com (£0.10 on Amazon.co.uk, €0.12 on the main euro stores) before it works out the royalty, so a 20 MB book earns $2.10 less on each US sale. The 35% option has no delivery cost. According to [Vellum's help](https://help.vellum.pub/uploading/kdp/delivery-costs/), the megabytes counted are those of the file that Amazon converts from yours, and embedded fonts don't count.

If you made the book yourself, fix the pictures in your writing tool before you export it: scale each picture to the size it will be shown at, and use one picture for all chapter heads and scene breaks instead of one for each chapter, as [Atticus's help](https://intercom.help/atticus-5877e36564df/en/articles/12733256-how-do-i-reduce-the-epub-file-size-to-lower-delivery-fees) suggests. Otherwise, work on a copy and keep the original.

**Get a lighter edition.** If you don't need the pictures, Gutenberg often offers an edition without them, labelled "EPUB (older e-readers, no images)", like the 595 kB Pride and Prejudice.

**Convert an old Kindle file to EPUB.** The EPUB keeps one copy of the book and drops the second copy and the source record. [Opening a MOBI file](/blog/open-mobi-file-on-mac/#converting-a-mobi-to-epub) gives the ways to convert it.

**Make the pictures smaller.** Lossless compression changes no pixel and takes off little: calibre's [`ebook-polish -i -f`](https://manual.calibre-ebook.com/generated/en/ebook-polish.html) recompresses the pictures and subsets the fonts of an EPUB or AZW3, and took London Town from 12.4 MB to 11.2 MB. Most of London Town's illustrations (57 of 73) are about 830 by 1,000 pixels at JPEG quality 70. Scaled down to 600 pixels on the long side, at a cost in detail, all 73 went from 12.3 MB to 4.8 MB. Resaved at their own size, they reached only 10.2 MB at quality 60, and at quality 80 they grew to 13.4 MB: a higher quality than the picture had only adds bytes. With [ImageMagick](https://imagemagick.org/command-line-processing/#geometry), `magick identify -format "%f %w x %h, quality %Q\n" *.jpg` lists each picture with its pixel size and estimated quality. In the unpacked copy, `magick mogrify -resize "1448x1448>" -quality 70 large.jpg` overwrites the file, scaled down to fit 1,448 pixels (the long side of a [Kobo Clara BW](https://ereader.kobo.com/en-us/products/kobo-clara-bw)) if it is larger. `mogrify` saves every file you name again, scaled or not, so name only the larger ones. Repack with `mimetype` first and stored ([the steps](/blog/what-is-an-epub-file/#what-is-inside-the-zip)), and [check it with EPUBCheck](/blog/check-epub-with-epubcheck/).

**Remove or cut down the fonts.** This doesn't lower a KDP delivery cost. A font file that you delete must also go from the manifest in the `.opf` file, and its `@font-face` rule from the CSS, or EPUBCheck reports a missing file. The reader then uses its own fonts. If the book needs its font, subset it with calibre's book editor (Tools > Subset embedded fonts) or `ebook-polish -f`, which, as [its manual](https://manual.calibre-ebook.com/edit.html) says, commonly halves the font files. Run it last, because text added afterwards can't use characters that the font no longer has.

**Take out sound and video** only if you don't need them. Remove each file from the manifest and from the pages that play it, and in a read-aloud book the `.smil` files and the `media-overlay` attributes that point to them ([EPUB 3.3](https://www.w3.org/TR/epub-33/#attrdef-item-media-overlay)). Run EPUBCheck again.

**For a PDF**, Preview on a Mac can [reduce the file size](https://support.apple.com/en-gb/guide/preview/prvw1509/mac): File > Export, then Reduce File Size in the Quartz Filter menu. Apple warns that the quality can drop, so compare a few pages first. If the PDF holds real text rather than pictures of pages, [turning it into an EPUB](/blog/convert-pdf-to-epub-without-calibre/) usually gives a much smaller file that also reflows on a small screen.
