+++
title = "How does an E Ink screen work?"
description = "How an E Ink screen makes text from charged black-and-white pigment in tiny capsules, why it needs no power to hold a page, and who invented it."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["e-ink", "hardware"]
topic = "screens"
order = 1
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-11-02
review_rounds = 5
+++

An E Ink screen is a thin film holding millions of capsules, each about as wide as a human hair, filled with clear fluid and with white and black pigment particles that carry opposite electric charges. A field applied under a spot of the screen pulls one colour to the top of the capsules there and sends the other down, and the particles stay where they were put after the field is gone. E Ink calls the screen [bistable](https://www.eink.com/tech/detail/How_it_works): the page stays visible, and the ink [draws no power](https://blog.eink.com/e-ink-wins-2025-retailtech-breakthrough-award), until something changes it.

## Particles where an LCD has molecules

An E Ink screen moves solid particles around, where a liquid-crystal display works on molecules. The 1998 paper in Nature that introduced the ink gave the particles of such displays a size of 0.1 to 5 micrometres and contrasted them with the "molecular-scale properties" that govern liquid crystals ([Comiskey, Albert, Yoshizawa and Jacobson, Nature 394](https://www.nature.com/articles/28349)). In the version that [Science Friday described](https://www.sciencefriday.com/articles/how-electronic-ink-was-invented/), the white particles are titanium dioxide and the black ones carbon black, suspended in oil.

Which colour carries which charge is less settled than you'd think. [E Ink's own page](https://www.eink.com/tech/detail/How_it_works) gives the white particles a negative charge when it describes its Carta ink, and a positive one in the FAQ further down. What matters is that the two charges are opposite, so one field moves the colours in opposite directions.

Because you're looking at pigment, the screen is lit by the room, as paper is. Joseph Jacobson, who set the project going, wanted a screen that gave off no light and could be read at a tilt, according to Science Friday. The glow of a modern e-reader comes from a separate [front light](/blog/front-light-and-warm-light/).

## When the screen uses power

An E Ink screen takes no power while a page sits still. The Nature paper called particle displays intrinsically bistable: black and white are both stable states, with no voltage needed to hold either. An [E Ink blog post on its 2025 RetailTech award](https://blog.eink.com/e-ink-wins-2025-retailtech-breakthrough-award) says the ink consumes power only while the image is changing, and that the shelf labels made with it run for years without new batteries.

So an e-reader's battery pays for page turns and for the parts around the screen, such as the light, rather than for the page in front of you. Amazon's [announcement of its new Kindles on 16 October 2024](https://www.aboutamazon.com/news/devices/new-kindle-color-scribe-paperwhite-entry) promised up to three months on one charge for the Paperwhite and up to eight weeks for the colour Colorsoft.

## Where the pixels are

E Ink [laminates the ink to a plastic film and sticks the film to electronics](https://www.eink.com/tech/detail/How_it_works). A capsule isn't a pixel: the pixel grid belongs to those electronics, the backplane, which [MIT Technology Review described in 2002](https://www.technologyreview.com/2002/01/22/235273/flexible-displays-gain-momentum/) as the sheet that "controls display pixels".

## How fast it changes

E Ink's [FAQ](https://www.eink.com/tech/detail/How_it_works) says a full-screen update can take as little as 120 milliseconds, and that only the regions that change need updating. Its faster modes can reach animation, but constant updates cost power, and the company says its production modules don't support video rates. The quick partial updates also leave faint traces behind, which is [why an e-reader flashes black](/blog/why-e-ink-flashes/) every few pages.

## Who invented it

The ink is a decade older than the Kindle. Jacobson, a professor at the MIT Media Lab, recruited two undergraduates, Barrett Comiskey and JD Albert. Science Friday reports that in a windowless basement lab, at two or three in the morning on 23 January 1997, they moved a particle inside a capsule with an outside field, after experts had told them two oppositely charged pigments couldn't share one capsule. E Ink Corporation was spun out of the Media Lab that year ([E Ink, "What's in a name"](https://blog.eink.com/whats-in-a-name-the-history-behind-e-ink)).

The capsule was what made the July 1998 Nature paper matter. Earlier particle displays had short lives and were hard to manufacture; sealing the fluid into microcapsules solved the lifetime problem and meant a display could be made by printing alone. The first e-reader with the ink was Sony's Librié, [due on sale in Japan in late April 2004](https://phys.org/news/2004-04-first-generation-electronic-paper-philips-sony.html), and [the Kindle followed in 2007](/blog/first-kindle-2007/).

The company changed hands in 2009. Prime View International, founded in 1992 as Taiwan's first maker of TFT LCDs, bought E Ink Corporation and took its name for the combined company. "E Ink" is a registered trademark, and the company calls the technology itself [electrophoretic ink](https://blog.eink.com/whats-in-a-name-the-history-behind-e-ink).
