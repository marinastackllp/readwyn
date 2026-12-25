+++
title = "Organise your TBR list with shelves that fill themselves"
description = "A Readwyn smart shelf fills itself from rules such as Status is To read and Pages is under 250, so a book joins the shelf and leaves it without a click."
date = 2026-11-24
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["organizing", "reading"]
topic = "library"
order = 86
share = "mac-library-filter"
share_alt = "The Filter menu of the library, with shelves, authors, and languages"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-24T13:00:00Z"
+++

A smart shelf in Readwyn keeps a to-be-read list for you. You give it rules, say “Status” “is” “To read” and “Pages” “is under” 250, and a book joins the shelf the moment it matches and leaves the moment it doesn't. Finish one of those short novels and it drops off. Mark a new short book “To read” and it turns up, with no shelf to tick.

## Make the first one

Open “Filter” above the library. The Shelf section has “New smart shelf” at its heading, even in a library that has no shelves yet. The sheet that opens says “Books join and leave this shelf by themselves.” under its title, and asks for three things:

1. A name, such as “Short unread books”.
2. Whether a book must match “all” or “any” of the rules, in the line “Books that match all of these rules”.
3. The rules. “Add a rule” adds one that starts as “Status” “is”, with no value yet. Each rule is a field, a condition and, for most conditions, a value.

Under the rules, a panel counts the books that match and shows up to six covers, books with a cover first and the most recently added first. It counts again a moment after each change, so you can see the shelf before it exists. With a rule such as “Status” “is” “To read” under “all”, it adds “Finish one, and it leaves this shelf.”, which is the point of a TBR shelf.

“Create shelf” stays off while the name is empty or belongs to another shelf, while there is no rule, and while any rule is not complete (no value yet, or a number out of range). Click it and the new shelf is chosen straight away: a chip such as “Shelf: Short unread books” sits over the books.

## Shelves that suit a TBR

The twelve fields are status, pages, language, author, genre, rating, last read, date added, tag, shelf, series and format. A handful of them do most of the work for a reading list:

| Shelf | Match | Rules |
|---|---|---|
| Short unread books | all | “Status” “is” “To read”; “Pages” “is under” 250 |
| New arrivals | all | “Status” “is” “To read”; “Date added” “in the last” 30 days |
| Gathering dust | all | “Status” “is” “To read”; “Date added” “not in the last” 365 days |
| Stalled | all | “Status” “is” “Reading”; “Last read” “not in the last” 60 days |
| Not sorted yet | all | “Status” “is” “No status”; “Last read” “never” |
| Book club picks | all | “Status” “is” “To read”; “Tag” “is” book club |

Date rules are relative. Readwyn counts the days back from the start of the current hour, so “Gathering dust” grows by itself as months pass, even if you change nothing in the library.

A few edge cases decide what lands where:

- A book with no page count meets neither “is under” nor “is over”, so it never shows on “Short unread books”. Give it a page count in Edit details if you want it there.
- “Last read” “not in the last” 60 days asks for a book that you did read, just not lately. A book that you never opened meets only “never”.
- Author, tag and series rules ignore case and the spaces around the value. “is” wants the whole name; “contains” takes part of one.
- A shelf is all or any, never a mix. For “To read and (short or new)”, put the status rule in both of two shelves, such as “Short unread books” and “New arrivals” above, and choose both in the Filter menu: a book on either one shows.

## Next to statuses and ordinary shelves

The status tabs already give you a “To read” tab with its count. A smart shelf is how you cut that pile into piles you can choose from on a given evening. It lives in the Shelf section of the Filter menu with a mark that tells it apart from a shelf you fill by hand, and it combines like one: choose it with another shelf and a book on either shows; add an author or a language and only those books remain. [How reading status and shelves differ](/blog/reading-status-and-shelves/) covers the hand-filled kind, and [the Filter menu post](/blog/filter-library-by-language-series-author-format/) covers the other sections.

You can't put a book on a smart shelf by hand, so the book screen's “Add to shelf” doesn't list one. A rule can name an ordinary shelf (“Shelf” “is” Book club 2026), but not another smart shelf, so rules never loop. No e-reader gets a smart shelf either: Kobo collections come from the shelves you fill by hand.

## Changing it later

The pencil next to a smart shelf in the Filter menu opens “Edit smart shelf”, with the name, the rules, “Delete shelf…” and “Save”. A rename keeps the shelf chosen. “Delete shelf…” asks first. Its message says that your books stay in your library, then warns: “Only this shelf goes, on every Mac. This can’t be undone.” The shelf belongs to the library, so it survives a restart and shows on each Mac of that library while that Mac can reach the library. A Mac with Guest access shows the smart shelves and their books, but it can’t make, change, or delete one. It doesn’t show a shelf whose rules use the status, the last read, or the rating, unless you let guests see that value.
