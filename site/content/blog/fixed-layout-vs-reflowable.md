+++
title = "Fixed layout or reflowable: why some ebooks won't let you change the font"
description = "A comic, a picture book or a PDF ignores your font settings because its pages are fixed in advance, while a reflowable ebook is re-set for each screen."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "pdf", "file-formats", "accessibility"]
topic = "format-guides"
order = 5
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-11-02
review_rounds = 5
+++

Open a PDF on a Kobo e-reader and you can't make the type any bigger. The help page Kobo keeps for PDFs (read in November 2026) lists what you [can't do with one](https://help.kobo.com/hc/en-us/articles/360017513414-Turn-pages-magnify-and-rotate-PDFs-using-your-Kobo-eReader): change the text size or style, select the text, look up a word. You zoom with a slider or a pinch and drag the page around instead. That's the mark of a fixed layout book. A reflowable ebook is a stream of text that the reader breaks into pages to fit your screen, font, and margins, so it can be re-set at any size. A fixed layout book (a PDF, or an EPUB marked as fixed) is a series of pages whose size and contents the publisher set in advance, and the reader can only scale the whole page.

## How an EPUB declares it

Every EPUB has a package file, the `.opf`, and one line in it decides the layout. Under the [EPUB 3.3 standard](https://www.w3.org/TR/epub-33/), the `rendition:layout` property is either `reflowable`, the default, or `pre-paginated`, which means each content file in the reading order becomes exactly one page. A fixed XHTML page must state its size in a viewport tag (the standard's own example is `width=1200, height=600`), and everything on the page is positioned on that canvas as on a printed sheet. A book can also mix the two: EPUB 3.3 lets a publisher mark single files with `rendition:layout-pre-paginated`, so a reflowable novel can carry a few fixed pages, such as a map or a full-page illustration. The rules are older than EPUB 3.3. The International Digital Publishing Forum approved [EPUB 3 Fixed-Layout Documents](https://idpf.org/epub/fxl/) on 13 March 2012. Its authors came from Sony, Adobe, Barnes & Noble, Google, Apple, Hachette and others, and the page now says the main EPUB specifications have taken its contents over.

The fixed layout section of EPUB 3.3 also explains why the font won't change. It notes that reading apps usually block or limit your own style settings on pre-paginated pages, because changing the type would break a design that was drawn around it, and it asks publishers to weigh what that costs in usability and accessibility before choosing fixed layout.

## Which books use it

The W3C note on [fixed layout accessibility](https://www.w3.org/TR/2025/NOTE-epub-fxl-a11y-20250925), edited by Wendy Reid (September 2025 version), lists children's picture books, comics, manga, and cookbooks as the usual cases. Amazon's KDP help tells publishers to make [comic ebooks in fixed layout](https://kdp.amazon.com/en_US/help/topic/GY6SCWBEHVEGCLCN), and it lists X-Ray, Word Wise, and text-to-speech among the features of reflowable books.

The cost falls hardest on readers who need larger or spaced text. The same W3C note says fixed layout automatically fails two WCAG success criteria, 1.4.4 Resize Text and 1.4.12 Text Spacing, and can't meet 1.4.10 Reflow. It also points out that where the lettering is hand-drawn or part of the image, the text has to stay a picture, and then there's no text to resize at all.

## On a 6-inch screen

The [Kobo Clara BW](https://ereader.kobo.com/en-us/products/kobo-clara-bw) has a 6-inch screen of 1448 by 1072 pixels, which works out to about 300 pixels per inch and an image area of roughly 9 by 12 cm. A fixed page has to shrink to fit that, whatever size it was designed at. If the book asks for two-page spreads in both orientations (`rendition:spread` set to `both`) and the reader honours that request, each page of the pair gets about 536 pixels of width in portrait, roughly 4.5 cm. With the screen turned sideways, each page of a spread gets up to 724 pixels, and Kobo lets you rotate a PDF by 90 degrees from its reading menu.

A PDF imported into Readwyn gets a reflowable EPUB 3 copy, with the running headers and page numbers removed, so it can be [read at any font size](/blog/convert-pdf-to-epub-without-calibre/). That needs a text layer and no encryption: a scanned or encrypted PDF stays as it is.

## How to check an EPUB yourself

An EPUB is a ZIP archive, so you can read its package file with any archive tool:

1. Make a copy of the `.epub` and change the copy's extension to `.zip`, then open it.
2. Open `META-INF/container.xml`. The `full-path` of its `rootfile` element names the package file, for example `OEBPS/content.opf`.
3. Open that `.opf` in a text editor and search for `rendition:layout`. If a `meta` element says `pre-paginated`, the book is fixed, apart from any `itemref` in the `spine` marked `rendition:layout-reflowable`. If the property is missing, the book is reflowable, apart from any pages that step 4 finds.
4. Search the `spine` for `rendition:layout-pre-paginated`. Each `itemref` that carries it is a fixed page inside an otherwise reflowable book.

The same archive holds the book's stylesheets and pages; [what is inside an EPUB file](/blog/what-is-an-epub-file/#what-is-inside-the-zip) goes through the rest of its folders.
