## Smart shelves: crates/ryn-ui/src/smart/, crates/ryn-view/src/smart/, the words of the
## rules of crates/ryn-api/src/smart.rs, and the boards LibrarySmartShelf*.dc.html of
## design/quire/.

### The fields and the conditions of a rule (crates/ryn-api/src/smart.rs).

smart-field-status = Stato
smart-field-pages = Pagine
smart-field-language = Lingua
smart-field-author = Autore
smart-field-genre = Genere
smart-field-rating = Valutazione
smart-field-last-read = Ultima lettura
smart-field-date-added = Data di aggiunta
smart-field-tag = Tag
smart-field-shelf = Scaffale
smart-field-series = Serie
smart-field-format = Formato
# The conditions follow the field: "Rating is over 3".
smart-condition-is = è
smart-condition-is-not = non è
smart-condition-contains = contiene
smart-condition-is-under = è inferiore a
smart-condition-is-over = è superiore a
smart-condition-in-last-days = negli ultimi
smart-condition-not-in-last-days = non negli ultimi
smart-condition-not-rated = è assente
smart-condition-never = mai

### The sheet of a smart shelf (crates/ryn-view/src/smart/, crates/ryn-ui/src/smart/).

smart-title-new = Nuovo scaffale smart
smart-title-edit = Modifica scaffale smart
# The line under the title.
smart-sheet-line = I libri entrano in questo scaffale e ne escono da soli.
# The title of the sheet of a shelf by hand, which the pencil of the shelf in the Filter
# menu opens (LibraryShelfEdit.dc.html). The sheet has only the name.
smart-title-shelf = Modifica scaffale
# The line under the title of the sheet of a shelf by hand: the user put each book on it.
smart-sheet-line-hand = Hai messo tu i libri in questo scaffale.
smart-name = Nome
smart-name-placeholder = Dai un nome a questo scaffale
smart-name-taken = Esiste già uno scaffale con questo nome. Scegli un altro nome.
# The match line: "Books that match [all] of these rules". The menu of all and any is
# between the two texts.
smart-matching-before = Libri che soddisfano
smart-matching-after = queste regole
# The match line for a screen reader, in the name of its choice: "Books that match all of
# these rules". The choice is "all" or "any".
smart-matching-spoken = Libri che soddisfano { $matching } queste regole
# The parts of a rule for a screen reader: "Rule 1, field: Status", "Rule 1, condition:
# is", "Rule 1, value: Choose a status". The value is the chosen value or the placeholder.
smart-rule-field-spoken = Regola { $number }, campo: { $value }
smart-rule-condition-spoken = Regola { $number }, condizione: { $value }
smart-rule-value-spoken = Regola { $number }, valore: { $value }
# What a choice of a rule does, for a screen reader: it read as a plain push button with no
# hint of its other values.
smart-choice-description = Apre un menu di scelte
# The field of a value that the reader types, for a screen reader: "Rule 2, value".
smart-rule-value-field-spoken = Regola { $number }, valore
# The button that removes a rule, for a screen reader: "Remove rule 2".
smart-remove-rule-spoken = Rimuovi la regola { $number }
smart-add-rule = Aggiungi una regola
# A rule that this version cannot read.
smart-rule-unknown = Una versione più recente di { -brand-name } ha creato questa regola. Qui non corrisponde a nessun libro.
# The menu of the values of a rule without a value.
smart-value-none = Ancora nessuno
# The status "none" in the values of a Status rule.
smart-no-status = Nessuno stato
# The placeholders of the value of a rule.
smart-placeholder-days = Numero
smart-placeholder-pages = Numero di pagine
smart-placeholder-status = Scegli uno stato
smart-placeholder-language = Scegli una lingua
smart-placeholder-genre = Scegli un genere
smart-placeholder-rating = Scegli una valutazione
smart-placeholder-shelf = Scegli uno scaffale
smart-placeholder-format = Scegli un formato
smart-placeholder-author = Nome
smart-placeholder-tag = Tag
smart-placeholder-series = Serie
# A value of the menu of the Rating rule, for whole stars: "1 star", "3 stars". "stars" and
# "count" are the number of stars.
smart-rating-stars = { $count ->
    [one] { $stars } stella
    [many] { $stars } stelle
   *[other] { $stars } stelle
}
# A value of the menu of the Rating rule with a half star: "½ star", "1½ stars", "3½ stars".
# "stars" is the number with "½". "whole" is the number of whole stars (0 for "½"), for the
# plural: French writes "1½ étoile", Polish "4½ gwiazdki".
smart-rating-stars-half = { $whole ->
    [0] { $stars } stella
    [one] { $stars } stelle
    [many] { $stars } stelle
   *[other] { $stars } stelle
}
smart-save = Salva
smart-create = Crea scaffale
smart-cancel = Annulla
smart-delete = Elimina scaffale…

### The panel of the books that match.

smart-panel-no-rules = Ancora nessuna regola
smart-panel-no-rules-line = Aggiungi una regola per vedere quali libri corrispondono.
smart-panel-none-complete = Nessuna regola è ancora completa
smart-panel-none-complete-line = Completa una regola per vedere quali libri corrispondono.
smart-panel-counting = Conteggio…
smart-panel-failed = Impossibile contare i libri ora.
smart-panel-failed-line = Riprova tra un momento.
smart-panel-no-match = Nessun libro corrisponde
smart-panel-match = { $count ->
    [one] 1 libro corrisponde
    [many] { $shown } di libri corrispondono
   *[other] { $shown } libri corrispondono
}
smart-panel-not-complete = { $count ->
    [one] Una regola non è completa. Non conta ancora.
    [many] { $count } di regole non sono complete. Non contano ancora.
   *[other] { $count } regole non sono complete. Non contano ancora.
}
# The line under "23 books match": a Status rule of this shelf leaves out the books with
# the status Read, so a book that the reader finishes reading leaves this shelf. "Finish
# one" means "finish reading one of these books".
smart-panel-finishing-leaves = Quando ne finisci uno, esce da questo scaffale.
# Why no book matches.
smart-no-match = Un libro entra in questo scaffale appena corrisponde.
smart-no-match-unknown = { $system ->
    [mac] Questo scaffale richiede tutte le regole, e questo Mac non riesce a leggerne una. Aggiorna { -brand-name } o modifica la regola.
   *[other] Questo scaffale richiede tutte le regole, e questo computer non riesce a leggerne una. Aggiorna { -brand-name } o modifica la regola.
}

### The alert of "Delete shelf…".

smart-delete-title = Vuoi eliminare “{ $name }”?
smart-delete-message = { $count ->
    [0] I libri restano nella biblioteca.
    [one] Il libro resta nella biblioteca.
    [many] I { $shown } di libri restano nella biblioteca.
   *[other] I { $shown } libri restano nella biblioteca.
} { $system ->
    [mac] Sparisce solo questo scaffale, su ogni Mac.
   *[other] Sparisce solo questo scaffale, su ogni computer.
} Questa azione non può essere annullata.
# The alert of "Delete shelf…" of a shelf by hand (LibraryShelfDelete.dc.html): every book
# goes off the shelf, and the shelf goes with the last one. $count is the number of books
# on the shelf, and $shown is that number as the app shows it ("1,200").
smart-delete-hand-message = { $count ->
    [0] I libri restano nella biblioteca ed escono da questo scaffale
    [one] Il libro resta nella biblioteca ed esce da questo scaffale
    [many] I { $shown } di libri restano nella biblioteca ed escono da questo scaffale
   *[other] I { $shown } libri restano nella biblioteca ed escono da questo scaffale
}, { $system ->
    [mac] su ogni Mac
   *[other] su ogni computer
}. Questa azione non può essere annullata.
smart-delete-confirm = Elimina scaffale
