## The merge of books into one book and the split of a book: crates/ryn-view/src/omnibus/,
## crates/ryn-ui/src/omnibus/, and the boards EpubMerge.dc.html and EpubSplit.dc.html of
## design/quire/. "shown" is a count with a group separator.

# A count of books and a count of pages, in the other texts.
omnibus-books = { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}
omnibus-pages = { $count ->
    [one] 1 pagina
    [many] { $shown } di pagine
   *[other] { $shown } pagine
}
omnibus-more-actions = Altre azioni
omnibus-cancel = Annulla

### The merge sheet.

# The item of the "…" menu of the selection bar, and its second line.
omnibus-merge-menu = Unisci in un libro…
omnibus-merge-line = Un nuovo libro che unisce { $books }
omnibus-merge-needs-epub = Ogni libro richiede un EPUB
# The second line of the item while fewer than two books of the selection show.
omnibus-merge-needs-two = Seleziona due o più libri
# The status while the app reads the books.
omnibus-reading-books = Lettura dei libri
omnibus-merge-title = Unisci in un libro
# The heading with more than two authors: "4 books · Ann, Bo and 2 other authors".
omnibus-heading-many-authors = { $books } · { $first }, { $second } e { $others ->
    [one] 1 altro autore
    [many] altri { $others } di autori
   *[other] altri { $others } autori
}
omnibus-books-in-order = Libri, in ordine
omnibus-move-up = Sposta su
omnibus-move-down = Sposta giù
omnibus-title = Titolo
omnibus-authors = Autori
omnibus-add-author = Aggiungi autore
omnibus-series = Serie
# The placeholder of the series.
omnibus-series-none = Nessuna
omnibus-number = Numero nella serie
omnibus-change-cover = Cambia copertina
omnibus-no-cover = Nessuna copertina
omnibus-cover-of = La copertina di { $title }
omnibus-cover-pages = Inizia ogni libro con la sua copertina
omnibus-cover-pages-line = Ogni libro si apre sulla propria pagina di copertina.
omnibus-remove-books = Rimuovi i libri uniti
# The line under the switch. "go" means that the books leave the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-books-on = Attivo: questi { $count } libri escono dalla biblioteca, con le loro evidenziazioni, l’avanzamento e le letture.
omnibus-remove-books-off = Disattivo: questi { $count } libri restano, con le loro evidenziazioni, l’avanzamento e le letture.
omnibus-summary = Il nuovo libro riceve un unico EPUB con una voce dell’indice per ogni libro.
omnibus-summary-pages = Il nuovo libro riceve un unico EPUB con una voce dell’indice per ogni libro. Circa { $pages }.
# The button: "Merge 3 books".
omnibus-merge = Unisci { $books }
omnibus-title-needed = Dai un titolo al nuovo libro.
omnibus-number-invalid = Il numero nella serie non è un numero. Inserisci un numero, per esempio 2 o 2.5.
# The status while the app merges.
omnibus-merging = Unione dei libri
omnibus-merged = Hai unito { $books } in “{ $title }”.

### The split sheet.

# The status while the app reads the contents.
omnibus-reading-contents = Lettura dell’indice
omnibus-no-entry-to-split = Questo libro non ha voci dell’indice in cui dividerlo.
omnibus-split-title = Dividi in più libri
# "Check" means: tick the box of an entry in the contents.
omnibus-split-help = Spunta ogni voce che inizia un nuovo libro. Un libro arriva fino alla voce spuntata successiva. Ogni nuovo libro riceve gli autori di questo libro e nessuna copertina.
# The placeholder of the title of a new book.
omnibus-part-title = Titolo del nuovo libro
# The count of a checked entry: "Book 2 · ~120 pages".
omnibus-split-count = Libro { $number } · ~{ $pages }
omnibus-before-entry = { $entry } viene prima della prima voce spuntata: non è in nessun nuovo libro.
omnibus-before-text = Il testo prima della prima voce spuntata non è in nessun nuovo libro.
omnibus-before-entries = Le voci prima della prima voce spuntata non sono in nessun nuovo libro.
omnibus-remove-source = Rimuovi il libro di origine
# The line under the switch. "goes" means that the book leaves the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-source-on = Attivo: { $title } esce dalla biblioteca, con le sue evidenziazioni, l’avanzamento e le letture.
omnibus-remove-source-off = Disattivo: { $title } resta, con le sue evidenziazioni, l’avanzamento e le letture.
omnibus-new-books = { $count ->
    [one] 1 nuovo libro.
    [many] { $shown } di nuovi libri.
   *[other] { $shown } nuovi libri.
}
omnibus-note-source-goes = Il libro di origine esce dalla biblioteca.
omnibus-note-source-stays = Il libro di origine non cambia.
# The button: "Split into 3 books".
omnibus-split = Dividi in { $books }
# The error if no entry is ticked. "Check" means: tick the box of an entry.
omnibus-check-an-entry = Spunta una voce per iniziare un nuovo libro.
omnibus-part-title-needed = Dai un titolo al libro di “{ $entry }”.
# The status while the app splits.
omnibus-splitting = Divisione del libro
omnibus-made = Hai creato { $books } da “{ $title }”.
