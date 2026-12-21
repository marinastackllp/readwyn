+++
title = "What is the best line length for reading?"
description = "Typographers advise 45 to 75 characters per line, with 66 as the ideal, though screen studies found people read long lines faster even when they liked them less."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["typography", "reader-settings"]
topic = "typography"
order = 5
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-11-02
review_rounds = 5
+++

For a single column of continuous text, aim for 45 to 75 characters per line, counting the spaces. Robert Bringhurst, in *The Elements of Typographic Style*, writes that the 66-character line is widely regarded as ideal. Richard Rutter quotes those figures on [webtypography.net](http://webtypography.net/2.1.2), a site that applies Bringhurst's rules to text on the web.

The measure is counted in characters rather than centimetres because the same width holds a different number of letters at each type size. Rutter works it through: a box 400 pixels wide holds about 66 characters of 12 px text, but only about 50 at 16 px. Since an average character is roughly half an em wide, a column 33 em across stays near 66 characters whatever the size. Matthew Butterick's [*Practical Typography*](https://practicaltypography.com/line-length.html) allows a slightly wider band, 45 to 90 characters, and has a test that needs no counting: a comfortable line holds two to three lowercase alphabets.

Other guidance lands close by. A [2022 article by the Baymard Institute](https://baymard.com/blog/line-length-readability) cites the Swiss typographer Emil Ruder, who preferred 50 to 60 characters, and settles on 50 to 75 for body text. Baymard also reports that people in its usability testing grew tired once lines reached 100 characters or more. The W3C's accessibility guidelines set a ceiling instead of a target. [Success criterion 1.4.8](https://www.w3.org/WAI/WCAG22/Understanding/visual-presentation.html) says a reader must be able to get lines of no more than 80 characters, or 40 in Chinese, Japanese and Korean, whose characters are about twice as wide. It also asks for line spacing of at least one and a half.

The reasons are mechanical. At the end of a long line the eye has a long way back to the start of the next, and it can drop onto the wrong one. A very short line forces that return trip so often that the reading turns jerky ([Baymard](https://baymard.com/blog/line-length-readability) gives both reasons), and if the text is justified, a narrow measure opens wide gaps between words (the trade-off is covered in [justified or ragged right](/blog/justified-or-ragged-right/)).

On an e-reader you set the line length indirectly. A larger font puts fewer characters on each line, and so do wider margins, so the settings that make the text easier to see also shorten the measure. On a [small screen](/blog/e-reader-screen-size/) at a large size, lines can end up shorter than typographers like; on a tablet held sideways or a laptop, they can run far past 75. Splitting a wide area into columns shortens each line, and for work set in several columns Bringhurst gives a lower range, 40 to 50 characters.

To check a book on your own device, pick an ordinary line in the middle of a paragraph and count every letter, space and punctuation mark. If the count falls well under 45, a smaller font or narrower margins will lengthen it; if it passes 75, the opposite applies. On a wide screen the fix can be the layout rather than the type. In a window at least 1,000 px wide, the Readwyn reader on a Mac shows two pages side by side (unless you've set it to always show one page), so a line runs across one page rather than the whole window.

On screens, some experiments favoured long lines. Mary Dyson's [2004 review in *Behaviour & Information Technology*](https://doi.org/10.1080/01449290410001715714) went through the experiments on line length, columns, window size and line spacing, and concluded that characters per line, not the physical width of the line, is the variable that counts. [Dyson and Kipping found in 1998](https://journals.uc.edu/index.php/vl/article/view/5671) that people read text at 100 characters per line faster than text at 25, with the same comprehension, though the readers judged the long lines the hardest and lines of 55 characters the easiest. Later, [Dyson and Haselgrove proposed in 2001](https://doi.org/10.1006/ijhc.2001.0458) that about 55 characters gives the best balance of speed and comprehension on screen.
