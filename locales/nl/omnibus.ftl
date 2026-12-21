## The merge of books into one book and the split of a book: crates/ryn-view/src/omnibus/,
## crates/ryn-ui/src/omnibus/, and the boards EpubMerge.dc.html and EpubSplit.dc.html of
## design/quire/. "shown" is a count with a group separator.

# A count of books and a count of pages, in the other texts.
omnibus-books = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
}
omnibus-pages = { $count ->
    [one] 1 pagina
   *[other] { $shown } pagina’s
}
omnibus-more-actions = Meer acties
omnibus-cancel = Annuleer

### The merge sheet.

# The item of the "…" menu of the selection bar, and its second line.
omnibus-merge-menu = Voeg samen tot één boek…
omnibus-merge-line = Een nieuw boek uit de { $books }
omnibus-merge-needs-epub = Elk boek heeft een EPUB nodig
# The second line of the item while fewer than two books of the selection show.
omnibus-merge-needs-two = Selecteer twee of meer boeken
# The status while the app reads the books.
omnibus-reading-books = De boeken worden gelezen
omnibus-merge-title = Voeg samen tot één boek
# The heading with more than two authors: "4 books · Ann, Bo and 2 other authors".
omnibus-heading-many-authors = { $books } · { $first }, { $second } en { $others ->
    [one] 1 andere auteur
   *[other] { $others } andere auteurs
}
omnibus-books-in-order = Boeken, op volgorde
omnibus-move-up = Verplaats omhoog
omnibus-move-down = Verplaats omlaag
omnibus-title = Titel
omnibus-authors = Auteurs
omnibus-add-author = Voeg auteur toe
omnibus-series = Serie
# The placeholder of the series.
omnibus-series-none = Geen
omnibus-number = Nummer in serie
omnibus-change-cover = Wijzig omslag
omnibus-no-cover = Geen omslag
omnibus-cover-of = De omslag van { $title }
omnibus-cover-pages = Begin elk boek met zijn omslag
omnibus-cover-pages-line = Elk boek opent op zijn eigen omslagpagina.
omnibus-remove-books = Haal de samengevoegde boeken weg
# The line under the switch. "go" means that the books leave the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-books-on = Aan: de { $count } boeken verdwijnen, met hun markeringen, voortgang en leesbeurten.
omnibus-remove-books-off = Uit: de { $count } boeken blijven, met hun markeringen, voortgang en leesbeurten.
omnibus-summary = Het nieuwe boek krijgt één EPUB met een item in de inhoudsopgave voor elk boek.
omnibus-summary-pages = Het nieuwe boek krijgt één EPUB met een item in de inhoudsopgave voor elk boek. Ongeveer { $pages }.
# The button: "Merge 3 books".
omnibus-merge = Voeg { $books } samen
omnibus-title-needed = Geef het nieuwe boek een titel.
omnibus-number-invalid = Het nummer in de serie is geen getal. Voer een getal in, bijvoorbeeld 2 of 2.5.
# The status while the app merges.
omnibus-merging = De boeken worden samengevoegd
omnibus-merged = { $books } samengevoegd tot ‘{ $title }’.

### The split sheet.

# The status while the app reads the contents.
omnibus-reading-contents = De inhoudsopgave wordt gelezen
omnibus-no-entry-to-split = Dit boek heeft geen item in de inhoudsopgave waar het kan worden gesplitst.
omnibus-split-title = Splits in boeken
# "Check" means: tick the box of an entry in the contents.
omnibus-split-help = Vink elk item aan waarmee een nieuw boek begint. Een boek loopt tot het volgende aangevinkte item. Elk nieuw boek krijgt de auteurs van dit boek en geen omslag.
# The placeholder of the title of a new book.
omnibus-part-title = Titel van het nieuwe boek
# The count of a checked entry: "Book 2 · ~120 pages".
omnibus-split-count = Boek { $number } · ~{ $pages }
omnibus-before-entry = { $entry } staat vóór het eerste aangevinkte item en zit in geen enkel nieuw boek.
omnibus-before-text = De tekst vóór het eerste aangevinkte item zit in geen enkel nieuw boek.
omnibus-before-entries = De items vóór het eerste aangevinkte item zitten in geen enkel nieuw boek.
omnibus-remove-source = Haal het bronboek weg
# The line under the switch. "goes" means that the book leaves the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-source-on = Aan: { $title } verdwijnt, met de bijbehorende markeringen, voortgang en leesbeurten.
omnibus-remove-source-off = Uit: { $title } blijft, met de bijbehorende markeringen, voortgang en leesbeurten.
omnibus-new-books = { $count ->
    [one] 1 nieuw boek.
   *[other] { $shown } nieuwe boeken.
}
omnibus-note-source-goes = Het bronboek verdwijnt.
omnibus-note-source-stays = Het bronboek verandert niet.
# The button: "Split into 3 books".
omnibus-split = Splits in { $books }
# The error if no entry is ticked. "Check" means: tick the box of an entry.
omnibus-check-an-entry = Vink een item aan om een nieuw boek te beginnen.
omnibus-part-title-needed = Geef het boek van ‘{ $entry }’ een titel.
# The status while the app splits.
omnibus-splitting = Het boek wordt gesplitst
omnibus-made = { $books } gemaakt van ‘{ $title }’.
