+++
title = "Make a shelf that fills itself · Readwyn Help"
description = "Make a smart shelf from rules, for example short books that you have not read, so that books join and leave the shelf by themselves."
weight = 60
[extra]
heading = "Make a shelf that fills itself"
area = "finding"
+++

A smart shelf holds every book that matches your rules, for example the books under 300 pages with the status To read. A book joins and leaves the shelf by itself, so you never put a book on it by hand.

1. In the library, click "Filter", then "New smart shelf" next to "Shelf".
2. Type a name for the shelf in "Name".
3. Click "Add a rule". Choose the field (for example "Pages"), the condition ("is under"), and the value ("300").
4. Add more rules with "Add a rule". In "Books that match all of these rules", keep "all" if a book must match every rule, or choose "any" if one rule is enough.
5. Look at the panel under the rules: it counts the books that match ("23 books match") and shows some of their covers. It changes with each rule.
6. Click "Create shelf". The library shows the books of the new shelf, in the tab "All".

{{<plate screen="smart-shelf" alt="The sheet New smart shelf with the name Short unread books, three rules, and the panel 23 books match." caption="Three rules, and the books that match them." system="help" w={1280} h={800} />}}

## The rules

A rule has a field, a condition, and a value. The fields are "Status", "Pages", "Language", "Author", "Genre", "Rating", "Last read", "Date added", "Tag", "Shelf", "Series", and "Format".

- A date counts back from now: "Date added in the last 30 days". As the days go by, books leave and join.
- "Last read not in the last 30 days" leaves out the books that you never read. To have them too, add the rule "Last read never" and choose "any".
- For "Author", "Tag", and "Series", "is" needs the whole name, and "contains" a part of it. Capital letters and accents do not matter, as in the search: "Author contains bronte" finds Charlotte Brontë.
- A rule "Shelf" names a shelf that you fill by hand. It cannot name another smart shelf.

## What the panel tells you

- "Finish one, and it leaves this shelf." means that a book leaves the shelf when you finish reading it.
- "One rule is not complete. It does not count yet." means that a rule has no value. "Create shelf" stays off until each rule is complete.
- "No books match" is not an error: "A book joins this shelf as soon as it matches."
- "A shelf has this name. Choose another name." means that a shelf or a smart shelf already has that name.

## Where the smart shelf is

The smart shelf is in the "Shelf" section of Filter, with its own mark. Tick it as you tick a shelf: its chip says, for example, "Shelf: Short unread books". It belongs to the library, so every computer that opens the library shows it.

A smart shelf is not in "Add to shelf", and it never goes to a Kobo, a Kindle, or Goodreads. To change or delete it, see [Change or delete a smart shelf](@/help/change-or-delete-a-smart-shelf.md).
