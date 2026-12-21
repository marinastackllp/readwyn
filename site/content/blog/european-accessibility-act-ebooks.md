+++
title = "What the European Accessibility Act means for ebooks"
description = "Since 28 June 2025, ebooks, reading apps and e-readers sold in the EU must meet accessibility rules. What the Act asks of a book, and who is exempt."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["accessibility", "law", "epub"]
topic = "accessibility"
order = 2
share = "mac-settings"
share_alt = "Settings › Appearance in Readwyn, with the themes Light, Dark, and Match the Mac, and the accent colours"
reviewed = 2026-11-02
review_rounds = 5
+++

If an ebook's page in the Kobo Store has a section on accessibility, covering things such as navigation, hazards and visual adjustments, that section is there because of the European Accessibility Act. Since 28 June 2025 the Act has covered ebooks sold to consumers in the EU, the apps made for reading them, and e-readers: the book files must work with assistive technology, and an e-reader put on sale since that date has to [offer text-to-speech](https://eur-lex.europa.eu/eli/dir/2019/882/oj) (what Kindles and Kobos actually do with that is in [text-to-speech on e-readers](/blog/text-to-speech-on-e-readers/)). Kobo told publishers in its [accessibility FAQ](https://kobocontentoperations.zendesk.com/hc/en-us/articles/22730102538395-Accessibility-FAQs), last updated in July 2025, that it shows publishers' accessibility metadata on product pages, sorted under W3C headings like those, and offers a search filter for accessible books.

The Act is [Directive (EU) 2019/882](https://eur-lex.europa.eu/eli/dir/2019/882/oj), adopted on 17 April 2019. A directive binds governments rather than shops, and the [European Commission](https://commission.europa.eu/strategy-and-policy/policies/justice-and-fundamental-rights/disability/union-equality-strategy-rights-persons-disabilities-2021-2030/european-accessibility-act_en) says member states had until June 2022 to write it into national law. Ireland's version, [S.I. No. 636 of 2023](https://www.irishstatutebook.ie/eli/2023/si/636/made/en/print), shows how far it reaches. The service it regulates is the book files together with any software, phone apps included, that exists to open and read them, and any publisher or other business that distributes ebooks counts as a provider of that service.

For the books themselves, Annex I of the directive lists six requirements, which a [W3C note quotes in full](https://www.w3.org/TR/epub-a11y-eaa-mapping/#x2-1-2-1-f-e-books). If a book has audio as well as text, the two must be synchronised. The files can't get in the way of assistive technology. You have to be able to reach the content, move around it and change how it's presented, and use it with a range of assistive tools. Those features must be described in metadata, and DRM can't switch any of this off.

That note, dated 28 August 2025, shows which standard answers each line. The metadata and the DRM lines fall to [EPUB Accessibility 1.1](https://www.w3.org/TR/epub-a11y-11/), a W3C Recommendation of 17 October 2024. WCAG 2 covers the two lines about assistive technology, and EPUB 3.3 handles the synchronised audio, which it calls media overlays. Under EPUB Accessibility 1.1 every EPUB must carry the schema.org fields `accessMode`, `accessibilityFeature` and `accessibilityHazard`, and should add an `accessibilitySummary` in plain words that also admits gaps, such as missing extended descriptions. The note concedes that [fixed-layout](/blog/fixed-layout-vs-reflowable/) books (comics, art books, illustrated children's books) can't meet every requirement, because their text can't be restyled.

How a shop should show those fields is set out in a W3C community group's [display guide](https://www.w3.org/publishing/a11y/metadata-display-guide/guidelines/) (version 2.1, December 2025). It groups the answers under “Ways of reading”, with lines such as “Appearance can be modified”, or “No information about appearance modifiability is available” when the publisher sent nothing.

A business with fewer than 10 staff and turnover or a balance sheet of no more than €2 million is a microenterprise, and [the Irish regulations](https://www.irishstatutebook.ie/eli/2023/si/636/made/en/print) exempt the services it provides. A larger one can argue that compliance would fundamentally alter its product or be a disproportionate burden, but only after a written assessment, which it keeps for five years. A [W3C note](https://www.w3.org/TR/epub-a11y-exemption/), in its version of 4 February 2026, gives publishers a property, `a11y:exemption`, to record such a claim inside the EPUB, with the values `eaa-microenterprise`, `eaa-disproportionate-burden` and `eaa-fundamental-alteration`. The display guide's suggested wording for readers is “Claims an accessibility exemption in some jurisdictions”, though it advises shops that this line needn't appear on public pages.
