+++
title = "How to find an ebook's word count and page count"
description = "What Kindle, Kobo and Apple Books show of a book's length, how to count an EPUB's words yourself, and how to turn words into pages at 250 or 280 a page."
date = 2026-10-31
authors = ["Siddharth Venu"]
updated = 2026-12-05
draft = false

[extra]
tags = ["metadata", "reading-stats", "kindle", "kobo"]
topic = "formats"
order = 21
share = "mac-stats"
share_alt = "Reading stats for October 2026, with 1,286 pages of finished books and 391,000 words in 3 of 4 books"
reviewed = 2026-12-05
review_rounds = 5
+++

For a book you haven't bought, look at the store: Kobo's listings give a word count for many books, while Amazon and Apple Books give only a length in pages. For an EPUB you already have, convert it to plain text and count the words, which takes one command with free tools. To turn words into pages, divide by 250 for a typed manuscript page or by about 280 for a printed novel. The ebook itself has no fixed pages, because its text reflows to fit your screen and your font.

## What the stores show

Amazon's Kindle store gives no word count. The product details give a “Print length” in pages, and [BGR explained in May 2026](https://www.bgr.com/2158105/why-kindle-books-have-less-pages-than-physical/) that the figure is one of two things. Either the ebook contains real page numbers based on a print edition, or the length is an estimate, “calculated using the number of page turns on a Kindle” with settings chosen to resemble a physical book. Real page numbers are the publisher's work: Amazon's [Kindle publishing guidelines](https://kdp.amazon.com/en_US/help/topic/GH4DRT75GWWAGBTU) ask the publisher to map them to the print edition closest to the ebook and to give that edition's ISBN, and they're mentioned on the detail page once the book is on sale.

Authors meet one more page measure, the [Kindle Edition Normalized Page](https://kdp.amazon.com/en_US/help/topic/G5HHMLVVEW48MQYW) (KENP), which KDP uses to count the pages that subscribers read in Kindle+, called Kindle Unlimited until [October 2026](https://9to5mac.com/2026/10/22/amazon-unveils-kindle-subscription-a-rebrand-with-more-audiobooks/).

Kobo's store is the one that counts words. A Kobo [release note](https://api.kobobooks.com/1.0/ReleaseNotes/139) says the Details tab of a book in the store shows its word count, its number of pages and an estimate of how long it typically takes to read. When Kobo put these figures on its website in January 2016, [The eBook Reader blog noted](https://blog.the-ebook-reader.com/2016/01/26/kobo-adds-book-stats-to-website-with-estimated-reading-time/) that not every book had them. On kobo.com they sit under “About this book”, and Kobo's [help for authors](https://kobowritinglife.zendesk.com/hc/en-us/articles/360058975372-Navigating-your-Book-s-Product-Page) says the page count is an approximation of print pages, not an exact count, and that the reading time comes from the word count.

Apple Books gives a length in pages and nothing more. Penguin's edition of Emma has a length of “416 Pages” in the Information section of its [Apple Books page](https://books.apple.com/us/book/emma/id357996764), and the page doesn't say where the number comes from.

## What your e-reader shows

A Kindle doesn't show a word count either. The reading progress in the corner of the page can show “Location in book”, “Page in book”, “Time left in chapter”, “Time left in book” or nothing, according to Amazon's [user guide for the second Kindle Paperwhite](https://kindle.s3.amazonaws.com/UserGuide/Paperwhite_V2/Kindle_Paperwhite_V2_UserGuide_US.pdf). On newer Kindles, tap the top of the page, then Aa › More › Reading Progress ([Amazon's help](https://www.amazon.com/gp/help/customer/display.html?nodeId=T5Y94BzSCGwm0vd75W)). [Amazon's own how-to of 2023](https://www.aboutamazon.com/news/devices/how-to-use-kindle-paperwhite) adds that tapping the lower left corner repeatedly cycles through them. “Page in book” needs the real page numbers described above, and the Paperwhite guide warns that not all Kindle books include them. The two times, it says, come from your past and current reading speed. Why a Kindle counts in locations at all is the subject of [why ebooks have locations instead of page numbers](/blog/ebook-page-numbers-and-locations/).

On a Kobo, Reading settings › Reading progress chooses what the header and the footer show: page numbers, percent read or time remaining. Kobo's [release note](https://api.kobobooks.com/1.0/ReleaseNotes/121) says that both show the chapter's progress and the book's.

## Count the words of an EPUB yourself

An EPUB is a ZIP archive whose text sits in XHTML files, as the [EPUB 3.3 specification](https://www.w3.org/TR/epub-33/) sets out, so a counter first has to take the text out of the markup. Two free command-line tools do that. [Pandoc](https://pandoc.org/MANUAL.html) reads EPUB and writes plain text, and `wc -w`, which comes with macOS and Linux, counts the words:

```
pandoc -t plain book.epub | wc -w
```

On Windows, PowerShell has no `wc`, but its `Measure-Object` command [counts the words of text](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/measure-object) sent to it: `pandoc -t plain book.epub | Measure-Object -Word`.

For an AZW3, MOBI or PDF file, use calibre's [ebook-convert](https://manual.calibre-ebook.com/generated/en/ebook-convert.html). It picks the output format from the extension of the output file, so a name ending in `.txt` gives plain text:

```
ebook-convert book.azw3 book.txt
wc -w book.txt
```

Without a terminal, convert the book to TXT in calibre, [open the file in Pages](https://support.apple.com/guide/pages/open-or-close-a-document-tancdeedb11c/mac) and choose View › [Show Word Count](https://support.apple.com/guide/pages/tand47165437/mac), or convert it to DOCX and open it in Word, which [shows the count in the status bar](https://support.microsoft.com/en-us/office/show-word-count-3c9e6a11-a04d-43b4-977c-563a0e0d5da3).

All of these need a file without DRM: calibre's [FAQ](https://manual.calibre-ebook.com/faq.html) warns that most purchased EPUB books have it, and that it stops calibre opening them. `wc -w` counts whatever lies between spaces, so two words joined by an em dash with no spaces count as one, as “1801—I” does at the start of Wuthering Heights, and other counters split differently. Two counts of the same text can differ by one or two percent; [how many words are in a novel](/blog/how-many-words-in-a-novel/) measures the gap on real books.

If your books are in calibre, the third-party [Count Pages plugin](https://www.mobileread.com/forums/showthread.php?t=134000) counts inside the library. Its description says it writes a page count, a word count or both, and readability scores if you ask for them, into custom columns that you choose. It reads the real page count of a PDF, and can download a page count from Goodreads.

For a book you don't own, sites such as [Bookroo](https://bookroo.com/tools/book-word-count) look up a word count by title, author or ISBN, and mark their own estimates with a tilde. [Standard Ebooks](/blog/standard-ebooks/) puts a word count and a reading time on the page of each of its free books.

## What a word count includes

A count of a whole ebook counts everything in its files: the title page, the copyright page, the contents, a preface, the notes and the index, if the book has them. Project Gutenberg's [Don Quixote](https://www.gutenberg.org/ebooks/996), in John Ormsby's translation, comes to about 427,600 words, and that figure includes Ormsby's preface and his notes. Numbers count too. Every verse of Gutenberg's [King James Bible](https://www.gutenberg.org/ebooks/10) starts with a reference such as “1:1”, and a counter takes each of the 31,102 references for a word. Counted as in the table below, the file comes to 821,500 words with them and 790,400 without; [how long it takes to read the Bible](/blog/how-long-to-read-the-bible/) uses the second figure.

A publisher's figure, or an author's, may leave the front matter and the notes out, so two honest counts of one edition can differ. The traditional estimate for a typescript doesn't count words at all: [Wikipedia's article on standard manuscript format](https://en.wikipedia.org/wiki/Standard_manuscript_format) describes counting every character, spaces included, and dividing by 6.

## From words to pages

The 250-word page is a typed manuscript page. Standard manuscript format puts 25 lines of a monospaced font such as Courier on each page, and with about 60 characters to a line, Wikipedia's article says, an editor can assume 10 words a line and 250 a page.

A book page holds more. Kindlepreneur [surveyed more than 900 authors](https://kindlepreneur.com/words-per-page/) for their word counts and the page counts that Amazon listed for their books, which can be Amazon's own estimate, and found about 280 words a page for fiction and 233 for nonfiction, with answers from 100 to 400. Pictures and tables, dialogue and the density of the paragraphs move the figure. Harry Bingham of Jericho Writers [gives a printed example](https://jerichowriters.com/hub/average-novel-wordcount/): 180,000 words make about 650 paperback pages, which is about 277 words a page.

| Book | Words | Pages at 250 words | Pages at 280 words |
|---|---|---|---|
| [The Great Gatsby](https://www.gutenberg.org/ebooks/64317) | 48,600 | 195 | 174 |
| [Frankenstein](https://www.gutenberg.org/ebooks/84) | 75,200 | 301 | 269 |
| [Pride and Prejudice](https://www.gutenberg.org/ebooks/42671) | 122,500 | 490 | 438 |
| [Jane Eyre](https://www.gutenberg.org/ebooks/1260) | 187,200 | 749 | 669 |
| [War and Peace](https://www.gutenberg.org/ebooks/2600), translated by Louise and Aylmer Maude | 565,400 | 2,262 | 2,020 |

The word counts are those of Project Gutenberg's plain-text files, counted as [how many words are in a novel](/blog/how-many-words-in-a-novel/) describes and rounded to the nearest hundred. That count also splits at dashes, so `wc -w` on the same files gives a little less. The pages are rounded up. A printed edition has its own count, set by its type, its page size and whatever an editor added, so check the edition you mean to buy.

## How Readwyn counts

Readwyn counts the words of each book when you add it, on your computer, with no web service. Open the book's page, choose the Details tab, and look at the “Words” row under “About this edition”. It gives the count and when it was made, for example “counted 3 Oct 2026”, with “Count again” next to it. “Count words” in the book's “…” menu, or in the menu that opens when you right-click a book in the library, counts as well and reports the result: “219,880 words, about 880 pages.”

The text is split at spaces only. Chinese and Japanese don't put spaces between words, so each ideograph counts as one word, and so does each run of kana or Latin letters between ideographs. Every file of the book's reading order is counted, so a preface and notes add to the total, as they do in the Gutenberg figures above. For a MOBI, a PDF or another older format, Readwyn counts the EPUB 3 that it converted the book to, and a file with no text gets no count. A comic has no word count: its Details tab gives the reading direction instead, and its page count comes from the archive.

Books imported from calibre aren't counted on the way in. A custom column with the lookup name #word_count, for example one that Count Pages filled, comes along, dated to the import, and so does a column #page_count. An imported word count makes no page estimate, though: without a #page_count, the “Pages” row says “Not set” until you click “Count again” or type a page count. Without a #word_count, so does the “Words” row.

Divided by 250 and rounded up, the count becomes Readwyn's page estimate, which carries a tilde. Rounding up means one extra word can add a page, so 80,000 words is “~320 pages” but 80,001 is “~321 pages”.

{{<plate screen="book" alt="The book screen of a sample library, with a book titled Middlemarch and sample figures: 1871, about 880 pages, English, EPUB; the reading well shows 22 percent read, about page 196 of 880, 7 h 40 min read, and about 27 h left" caption="The estimate on the book screen, with sample figures: “~880 pages”, and your page as “~p. 196”" />}}

The estimate shows under the author's name, as your page in the reading well (“~p. 196”, with “of 880” under it), in the “Pages” row of the Details tab (“~880”, from the word count), and in the edit details sheet, where “Pages” has the note “From the word count”.

To store the page count of a printed edition instead, click “Edit details” or press ⌘E, type the number in “Pages” and click “Save 1 change”; the number then shows without the tilde, unless it happens to match the estimate exactly. “Fetch details” in the same sheet can fill a missing page count, or replace the estimate, from Open Library or Google Books. “Count again” puts the estimate back, so after a recount you'll need to type the printed page count again.

The page in the reader's footer belongs to the reader's own layout, and it moves when you change the font or resize the window. The estimate on the book screen depends on the word count alone.

The word count also gives the [time left in the book](/blog/how-long-to-read-a-book/): the words you haven't read yet, at your own [reading speed](/blog/reading-speed-words-per-minute/). A book with no word count shows your Kobo's estimate instead, if it has one. In Stats, the line under “Pages of finished books” gives the words of the finished books that have a count, for example “391,000 words in 3 of 4 books”; “Count again” on the uncounted book closes the gap.
