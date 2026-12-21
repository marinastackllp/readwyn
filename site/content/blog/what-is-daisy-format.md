+++
title = "What is a DAISY book?"
description = "DAISY is a standard for accessible books that hold narration, text, or both, with jumps by heading and page. What a DAISY book contains and how it relates to EPUB."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["accessibility", "file-formats"]
topic = "accessibility"
order = 3
share = "mac-settings"
share_alt = "Settings › Appearance in Readwyn, with the themes Light, Dark, and Match the Mac, and the accent colours"
reviewed = 2026-11-02
review_rounds = 5
+++

A DAISY book is a digital talking book whose text and narration are marked up by heading, page, and phrase, so a reader who can't use print can jump around it as a sighted reader flips pages. It grew out of a request that the Swedish Library of Talking Books and Braille (TPB) made to its government in 1991, for a three-year grant with two goals: fit more than 20 hours of continuous speech on one CD-ROM, and let a listener jump into the book from its table of contents. For an experienced listener, the consortium says, analogue talking books were very time-consuming to read ([DAISY Consortium history](https://daisy.org/about-us/history/)). The current version, DAISY 3, is the American standard ANSI/NISO Z39.86, [approved on 21 April 2005](https://daisy.org/z3986/2005/Z3986-2005.html).

## The A in DAISY

The A once stood for audio. The software TPB commissioned in July 1993, by the consortium's account, was built on the "Digital Audio-based Information System" concept, whose core was storing speech phrase by phrase. RNIB, one of the libraries that founded the DAISY Consortium in Stockholm in May 1996, now spells it out as Digital Accessible Information System in its [guide to DAISY](https://www.rnib.org.uk/living-with-sight-loss/independent-living/reading-and-books/daisy-guide).

## Audio is optional

The [DAISY 2.02 specification](https://daisy.org/activities/standards/daisy/daisy-2/daisy-format-2-02-specification/), dated 28 February 2001, names six kinds of book. At one end is narration with only the title as text, which plays straight through and offers no way to jump. At the other is structured text with no audio at all. Between them are full audio synchronised with full text, and a book of full text with a little audio, such as a dictionary that speaks only its pronunciations. The 2005 standard describes the same span, from XML text only to audio with little or no text.

Bookshare, Benetech's online library for people who are visually impaired, dyslexic, or otherwise [print-disabled](https://www.bookshare.org/cms/about), shows the text end in practice: its plain [DAISY downloads](https://bookshare.org/cms/help-center/which-formats-are-books-available) are text files for text-to-speech players, reading apps, and braille notetakers. Its two audio options, MP3 and DAISY Audio, are both MP3 files made by its own speech engine, and the second is meant for DAISY players.

## A folder of files

A DAISY book isn't a single file like an MP3. A DAISY 2.02 book has to contain exactly one navigation file named ncc.html (the Navigation Control Center) and at least one SMIL file. Audio files and XHTML text documents depend on the type: a text-only book has no audio, and a narrated book with only its headings as text needs no XHTML. The NCC lists every place a reader can jump to: headings from h1 to h6, and the page numbers of the printed edition. The SMIL files tie each stretch of text to a clip of audio by its start and end time in the recording.

In DAISY 3 the navigation file is the NCX, an XML file that also gives direct access to page numbers, notes, and figures. The [OPF 2.0.1 specification](https://idpf.org/epub/20/spec/OPF_2.0.1_draft.htm) requires every EPUB 2 book to include an NCX, and it takes the format from section 8 of Z39.86-2005 with no change to its DTD. EPUB 3 replaced it with an HTML navigation document, but the [EPUB 3.3 specification](https://www.w3.org/TR/epub-33/) still describes the NCX as the table of contents for EPUB 2 reading systems, so an EPUB 3 book can carry one for older devices alongside its [navigation document](/blog/what-is-an-epub-file/#what-is-inside-the-zip).

## No special player needed

You don't necessarily need a DAISY player. [RNIB's guide](https://www.rnib.org.uk/living-with-sight-loss/independent-living/reading-and-books/daisy-guide) says DAISY software on a computer will do, some CD players that handle MP3 files also understand DAISY, and a cheap USB player will play the sound but can't follow the structure. It still recommends a hardware player, and one of its DAISY CDs holds around 25 hours of audio. In the US, the National Library Service for the Blind and Print Disabled lets readers download its talking books to iOS and Android phones with [BARD Mobile](https://www.loc.gov/nls/about/eligibility-for-nls-services/).

## Not only for blind readers

DAISY started in libraries for the blind, but the Z39.86 abstract names its readers as people who are blind or otherwise print-disabled. The [NLS eligibility page](https://www.loc.gov/nls/about/eligibility-for-nls-services/) lists a perceptual or reading disability among its categories, and a certified reading specialist, a school psychologist, or a librarian can confirm it. Cross-border sharing of these books among such readers is the subject of the [Marrakesh Treaty](/blog/marrakesh-treaty/).

## DAISY and EPUB 3

The DAISY site calls [DAISY 3 the current version](https://daisy.org/activities/standards/daisy/) and keeps [DAISY 2](https://daisy.org/activities/standards/daisy/daisy-2/) only for reference, as superseded, together with its recommendation of June 2003 on skippable structures. Production is moving, though: in October 2019 the consortium's board approved [TIES](https://daisy.org/activities/projects/ties), a project to plan the move of its members from DAISY systems to EPUB 3.

EPUB 3 keeps the synchronised narration under the name media overlays. [EPUB 3.3](https://www.w3.org/TR/epub-33/#sec-media-overlays), republished as a W3C Recommendation on 13 January 2026 and co-edited by Matt Garrish of the DAISY Consortium, defines overlay files as a subset of SMIL 3.0 and says plainly that a book with overlays isn't an audiobook. In such a book a reader can switch off footnotes, endnotes, and page-number announcements (skippability) and leave a table, list, figure, or aside partway through (escapability). A reading system that doesn't support overlays shows the book as if they weren't there.
