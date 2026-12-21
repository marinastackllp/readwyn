+++
title = "How to turn a web page into an EPUB"
description = "Use a browser extension such as EpubPress, give pandoc the address, or build a calibre news recipe. For a Kindle, Amazon's Send to Kindle extension skips the EPUB."
date = 2126-01-01
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "conversion", "calibre", "publishing"]
topic = "format-guides"
order = 17
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2126-01-01T00:00:00Z"
+++

The quickest way is a browser extension: [EpubPress](https://epub.press/), for Chrome and Firefox, turns the articles open in your tabs into one EPUB and strips the ads on the way. If you'd rather not install anything in the browser, the command-line converter pandoc fetches a page from its address and writes an EPUB, and calibre can build a book from a site's feed with a news recipe. A Kindle owner may not need an EPUB at all, because Amazon's own extension sends the page straight to the Kindle library.

## EpubPress: tabs in, book out

EpubPress works on whatever you have open. Open each article in its own tab and drag the tabs into the order you want them in the book. Then click the EpubPress icon, give the book a title and a description if you like, tick the articles, and click Download. The site says the selected articles "will be published together and downloaded as an ebook".

There are two formats to choose from: EPUB, and MOBI for a Kindle. A book holds at most 50 articles. In the settings you can give an email address, and EpubPress mails the book from `noreply@epub.press` instead of downloading it, as long as the book is 10 MB or smaller. EpubPress's page warns that a Kindle only accepts mail from senders on its approved list, so that address has to go on the list first. One trap there: Amazon's Send to Kindle email stopped taking .mobi files at the end of 2023 (the dates are in [how to send an EPUB to a Kindle](/blog/send-epub-to-kindle/)), so pick EPUB even when the book is going to a Kindle. Safari isn't covered yet; the site says an extension for it "will be available in the future".

## Pandoc: one command

[Pandoc's manual](https://pandoc.org/MANUAL.html) says that "instead of an input file, an absolute URI may be given", and pandoc then fetches the page itself. Its own example of a web address names the input format, so do the same:

```
pandoc -f html -o article.epub -M title="The article's title" https://example.com/some-article
```

`-f html` reads the page as HTML, `-o` names the file to write, and `-M` sets a metadata field, here the title. With an `.epub` name, pandoc writes EPUB 3 (`epub2` is there for the older version). Images come along: by default pandoc downloads the media that the page's `<img>`, `<audio>`, `<video>` and `<source>` elements point to and puts them inside the EPUB. `--epub-cover-image=cover.jpg` adds a cover, and the manual suggests an image under 1,000 pixels on each side.

Pandoc converts the HTML it's given, and its manual describes no step that picks the article out of the menus, sidebars and footers around it. Expect to find them in the book. If a site refuses the request, `--request-header` lets you send another User-Agent.

## Calibre: a recipe for a whole site

Calibre comes at the problem from the other side. Its [news feature](https://manual.calibre-ebook.com/news.html) downloads a site's articles from its RSS feed and makes them into a book. Right-click “Fetch news”, choose “Add a custom news source”, then “New Recipe”. Fill in a “Recipe title”, set “Oldest article” and “Max. number of articles”, add the feed's address with “Add feed”, and click “Save”. Your recipe then sits under “Custom news sources” in the “Fetch news” menu, and the finished book lands in the library.

A feed that carries the full text of each article converts with little trouble. Where the feed only links to the pages, the manual says calibre extracts the article from each one, and that the result may not be perfect. The recipe's advanced mode is Python code: there you can switch to a site's print version, drop its stylesheets, or remove parts of the page. It suits a blog or a magazine you read every week more than a single page.

Calibre also converts a single page that you saved from the browser as an HTML file: add the file to the library and use the Convert button, the route that its [FAQ](https://manual.calibre-ebook.com/faq.html) gives for HTML files. When it adds an HTML file, calibre follows the links in it by default, so check the converted book for pages that you did not expect.

## Sending a page to an e-reader

Amazon's [Send to Kindle extension for Google Chrome](https://chromewebstore.google.com/detail/send-to-kindle-for-google/cgdjpilhipecahhcilnafpblkieebhea), listed as an official Amazon extension, sends "articles, blog posts, and more" to your Kindle library. It shows a preview first, can send the whole page at once with its quick send, and can send only the text that you selected. What reaches the Kindle is a document in Amazon's library rather than an EPUB that you keep, so if you want a file on your own disk, make the EPUB with one of the tools above and [send that](/blog/send-epub-to-kindle/).

A Kobo has its own route for articles: [Instapaper](/blog/instapaper-on-kobo/) delivers what you save to the Kobo over Wi-Fi. An EPUB made with EpubPress or pandoc is an ordinary book file, so it goes onto a Kobo or into a library app such as Readwyn like any other; if one misbehaves, [EPUBCheck](/blog/check-epub-with-epubcheck/) names what's wrong with it.
