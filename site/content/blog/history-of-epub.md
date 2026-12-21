+++
title = "Was EPUB created in 2007, and who looks after it now?"
description = "EPUB got its name in 2007, but it grew out of Open eBook from 1999. The W3C has maintained it since the IDPF combined with it in 2017."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "history"]
topic = "format-guides"
order = 2
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-11-02
review_rounds = 5
+++

Partly. The name EPUB dates from October 2007, but the format under it is eight years older: it grew out of the Open eBook Publication Structure (OEBPS), approved in 1999. The body behind both, the Open eBook Forum (renamed the International Digital Publishing Forum, or IDPF, in 2005), combined with the W3C in January 2017. The W3C has looked after EPUB since then, and its current version, EPUB 3.3, became a W3C Recommendation in 2023.

## The 2007 date

The [revision history](https://www.w3.org/publishing/epub32/epub-overview.html#sec-revision-history) in the EPUB 3.2 overview puts OEBPS 1.0 in 1999, approved by the Open eBook Forum, with revisions in 2001 and 2002. According to the Library of Congress, [version 1.0 was written](https://www.loc.gov/preservation/digital/formats/fdd/fdd000171.shtml) during 1999 by an authoring group of more than 25 people, and the forum behind it was [incorporated in January 2000](https://www.loc.gov/preservation/digital/formats/fdd/fdd000278.shtml). The forum took the name IDPF in mid 2005. OEBPS was an interchange format, and it had no single-file form for delivering a book to a reader.

That single file came next. Work on a container started in late 2005, and the IDPF approved it as the OEBPS Container Format (OCF) in 2006. A 2.0 revision of OEBPS was written alongside it and approved in October 2007 under a new name, EPUB 2.0, as the [same revision history](https://www.w3.org/publishing/epub32/epub-overview.html#sec-revision-history) records: three specifications, one for the package, one for the content, and OCF for the container. EPUB 2.0.1, a round of corrections, followed in September 2010.

The old name hasn't gone away. The media type of an EPUB's package file is `application/oebps-package+xml`, [registered in April 2007](https://www.rfc-editor.org/rfc/rfc4839.txt) for OEBPS package files and still defined in [EPUB 3.3](https://www.w3.org/TR/epub-33/). Readwyn still opens a zipped OEB 1.x package today; [a separate post](/blog/read-palmdoc-ebooks/) explains what one is and how to open it.

## The IDPF

The IDPF wrote EPUB 2 and EPUB 3. Its own site says the [combination with the W3C was completed](https://idpf.org/node/3449) on 30 January 2017, that the IDPF ceased operating as a membership organisation, and that idpf.org is now an archive. The W3C announced the merger on 1 February 2017 in a [press release](https://www.w3.org/press-releases/2017/idpf-w3c-combination) that also set up an EPUB 3.1 Community Group, free for anyone to join.

## EPUB 3 since 2011

EPUB 3.0 [took effect on 11 October 2011](https://idpf.org/epub/30). It [brought EPUB closer to HTML](https://www.w3.org/publishing/epub32/epub-overview.html#sec-revision-history) and added [Media Overlays](https://www.w3.org/TR/epub-33/#sec-media-overlays), markup that syncs the text with recorded audio. EPUB 3 has been revised several times since:

- EPUB 3.0.1 (2014) was mostly fixes, plus fixed-layout books. ISO [republished the 3.0 specifications](https://idpf.org/epub/30) word for word that year as ISO/IEC TS 30135, parts 1 to 7.
- EPUB 3.1 (2017) removed features such as content switching, triggers and bindings, and changed the version number in the package file.
- EPUB 3.2 (begun in 2018, [final in May 2019](https://www.w3.org/publishing/epub32/epub-spec.html)), from the EPUB 3 Community Group, put those features back as deprecated. Its [history section](https://www.w3.org/publishing/epub32/epub-overview.html#sec-revision-history) says that making everyone produce and read two versions of EPUB content would have cost more than 3.1 gained.

By September 2014, [the Library of Congress says](https://www.loc.gov/preservation/digital/formats/fdd/fdd000278.shtml), EPUB 2 was considered obsolete, though [EPUB 3.3](https://www.w3.org/TR/epub-33/) still keeps a few EPUB 2 features, labelled legacy, so that a book can work to some degree in a reading system that only knows EPUB 2 ([what changes between the two inside a book](/blog/what-is-an-epub-file/#epub-2-or-epub-3)).

A book made to EPUB 3.3 still says `version="3.0"` in its package file: [the specification](https://www.w3.org/TR/epub-33/#attrdef-package-version) requires that value and treats each 3.x update as a continuation of the same EPUB 3 format.

## Who maintains it now

EPUB 3.3 became a [W3C Recommendation on 25 May 2023](https://www.w3.org/standards/history/epub-33/) and has been republished as a Recommendation four times since, most recently on 13 January 2026. The Publishing Maintenance Working Group publishes it.

The same group is working on [EPUB 3.4](https://www.w3.org/TR/epub-34/), edited by Matt Garrish of the DAISY Consortium and Ivan Herman of the W3C. Its [publication history](https://www.w3.org/standards/history/epub-34/) starts with a First Public Working Draft on 27 March 2025 and reaches a Candidate Recommendation Snapshot on 21 July 2026. Since then it has come out again and again as a Candidate Recommendation Draft, six times in October 2026 alone, so the date at the top of the page moves from week to week. Comments on the draft go to the `w3c/epub-specs` repository on GitHub.
