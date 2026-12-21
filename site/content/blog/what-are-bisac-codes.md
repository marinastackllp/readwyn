+++
title = "What are BISAC codes, and how do stores sort books by genre?"
description = "BISAC subject codes such as FIC009000 tell US retailers where a book belongs. How the codes are built, who picks them, how stores use them, and Thema."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["metadata", "organizing", "publishing"]
topic = "collections"
order = 2
share = "mac-library-filter"
share_alt = "The Filter menu of the Readwyn library, with shelves, authors, and languages"
reviewed = 2026-11-02
review_rounds = 5
+++

When the subjects of an ebook read like FICTION / Fantasy / General, or its record carries a string such as FIC009000, you're looking at a BISAC subject heading. BISAC (Book Industry Standards and Communications) subject headings are the subject list of the US book trade, kept by the Book Industry Study Group. BISG asks publishers to give each title no more than three of them ([BISAC FAQ](https://www.bisg.org/BISAC-FAQ)), and [a heading can decide](https://www.bisg.org/BISAC-Subject-Codes-main) where a shop shelves the book and which genres it's found under in a search.

## How a code is built

Every heading has a text part of two to four levels, separated by slashes, and a nine-character code: three letters, then six digits. The list has 54 major sections, from ANTIQUES & COLLECTIBLES to YOUNG ADULT NONFICTION, and the example in [BISG's FAQ](https://www.bisg.org/BISAC-FAQ) is TRV025070, "TRAVEL / United States / South / General". The letters are usually a mnemonic, so FIC is fiction and TRV is travel.

The digits no longer mean anything. The FAQ says the codes of the first version were hierarchical and today's should be treated as plain identifiers, and the [Fiction section](https://www.bisg.org/fiction) shows why. FICTION / Thrillers / General is FIC031000, yet Thrillers / Espionage is FIC006000. FICTION / Time Travel is FIC028080, in the FIC028 run that otherwise belongs to Science Fiction. In 2025 the section BODY, MIND & SPIRIT was renamed MIND, BODY, SPIRIT, and its codes kept the prefix OCC ([changes in the 2025 edition](https://www.bisg.org/changed-from-the-previous-edition)).

Books for children and teenagers have sections of their own. A fantasy novel is FIC009000 for adults, JUV037000 under [JUVENILE FICTION](https://www.bisg.org/juvenile-fiction) and YAF019000 under [YOUNG ADULT FICTION](https://www.bisg.org/young-adult-fiction). Juvenile headings cover ages 0 to 11 and young adult headings ages 12 to 18. BISG's FAQ asks publishers not to combine the two, or either of them with an adult section.

## Who picks the codes, and how many

BISG doesn't assign codes. The author or publisher does, usually an editor or someone in marketing, with the main subject first. [BISG's worked example](https://www.bisg.org/BISAC-FAQ) is a biography of Charles Lindbergh: BIO034000 (aviation and nautical biography) as the main code, plus a code for the history of aviation and TRU006000 for kidnappings. If the book is mainly about the kidnapping, the true crime code moves to the front.

BISG also wants the most specific heading rather than a General one, fiction and nonfiction headings kept apart in all but rare cases, and the same headings on every format of a book, print or digital. Anything with an ISBN should have a code, so a blank notebook gets NON000000, Non-Classifiable. The codes travel in ONIX, the XML feed that publishers send to their trading partners. The nine characters shouldn't be printed on the book, the FAQ says; the words of the heading can go on the back cover, bottom left. Anyone can look up the whole list on BISG's site for free. A company that loads it into a database [needs a licence](https://www.bisg.org/BISAC-Subject-Codes-main), and non-members pay according to their annual book revenue.

## How a shop turns codes into shelves

A code is the publisher's suggestion, and what a shop does with it is up to the shop. Some retailers have mapped the headings to their own store sections, [BISG's FAQ](https://www.bisg.org/BISAC-FAQ) says, and others use the terms as they are: as search terms, on browsable subject pages, for discounts on a subject, and for bestseller lists by heading. The FAQ names Amazon, Barnes & Noble, Indigo, Baker & Taylor, and NPD BookScan among the users of the list.

Amazon's self-publishing service asks for something else. In November 2026, the [KDP help page on categories](https://kdp.amazon.com/en_US/help/topic/G200652170) asks for three categories from Amazon's own store tree, written as paths such as "Fiction > Historical Fiction", and never mentions BISAC. Amazon may change a category that doesn't fit the book, and a change can take up to 72 hours to show.

## A new edition every year

The Subject Codes Committee meets monthly, and new headings take effect only in the yearly edition. The 2025 edition came out in December 2025, and it was still the current list on BISG's site in November 2026. Its [summary of changes](https://www.bisg.org/changed-from-the-previous-edition) lists FICTION / Cozy (FIC155000) and four seasonal romance headings, Winter, Spring, Summer, and Autumn. Codes that are retired are never given to a new heading: a [cumulative appendix](https://bisg.org/page/InactivatedCodes) keeps every inactivated code with a replacement, or the section to choose one from, so an old record can still be read. A receiver on an older edition has to update or ignore the headings it doesn't know.

## Thema, the international scheme

The international counterpart is Thema, which EDItEUR manages and anyone may use free of charge. The project started at the Frankfurt Book Fair in 2012, version 1.0 was presented at the 2013 fair, and from 31 December 2013 publishers could put Thema codes in their ONIX feeds ([About Thema](https://www.editeur.org/206/About-Thema/)). The UK dropped its own BIC scheme for it: BIC froze its development in February 2017 and set its retirement for the end of February 2024 ([BIC press release, via ALPSP](https://www.alpsp.org/news-publications/industry-news/bic-reminds-industry-date-bic-standard-february2023/)).

Thema is built differently. A subject is a short letter code, and [qualifiers that start with a digit](https://ns.editeur.org/thema/en) add the place (1), language (2), time period (3), educational purpose (4), interest such as reading age (5), or style (6). A police procedural is [FFP](https://ns.editeur.org/thema/en/FFP), and its note suggests adding 1DDU for one set in Britain. In BISAC the book is FICTION / Mystery & Detective / Police Procedural (FIC022020), and its setting can take a second heading, such as FICTION / Places / United States (FIC152000). Version 1.7 came out on 28 October 2026 with 44 new subject categories and 217 new qualifiers ([EDItEUR](https://www.editeur.org/151/Thema/)), and a count of its [English file](https://www.editeur.org/files/Thema/1.7/en/20261020_Thema_v1.7_en.json) gives 3,466 categories and 5,982 qualifiers. EDItEUR's [online browser](https://ns.editeur.org/thema/en) offers Thema in English and 27 other languages and regional variants, some only partly translated. The official BISAC list is English only. Its licensed download includes a map from BISAC to Thema, according to the FAQ.

## Why the genres in your own library are a mix

Inside an EPUB, subjects go in `dc:subject`. [EPUB 3.3](https://www.w3.org/TR/epub-33/#sec-opf-dcsubject) lets the file name the scheme with an `authority` property and the code with `term`, and its own example is FICTION / Occult & Supernatural with the authority BISAC and the term FIC024000. Without an authority, the subject is free text. So one book can carry BISAC headings, another Thema labels, and a third the publisher's own words, all in the same field (see [what metadata is inside an EPUB](/blog/epub-metadata-dublin-core/)). That's how a shelf of fantasy ends up split between books tagged plain "Fantasy" and books tagged FICTION / Fantasy / Epic, BISAC's FIC009020.
