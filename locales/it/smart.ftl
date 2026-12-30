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
smart-condition-is = è
smart-condition-is-not = non è
smart-condition-contains = contiene
smart-condition-is-under = è inferiore a
smart-condition-is-over = è superiore a
smart-condition-in-last-days = negli ultimi
smart-condition-not-in-last-days = non negli ultimi
smart-condition-not-rated = è assente
smart-condition-never = mai

smart-title-new = Nuovo scaffale smart
smart-title-edit = Modifica scaffale smart
smart-sheet-line = I libri entrano in questo scaffale e ne escono da soli.
smart-title-shelf = Modifica scaffale
smart-sheet-line-hand = Hai messo tu i libri in questo scaffale.
smart-name = Nome
smart-name-placeholder = Dai un nome a questo scaffale
smart-name-taken = Esiste già uno scaffale con questo nome. Scegli un altro nome.
smart-matching-before = Libri che soddisfano
smart-matching-after = regole
smart-match-all = tutte queste
smart-match-any = almeno una di queste
smart-matching-spoken =
    Libri che soddisfano { $matching ->
        [all] tutte queste
        [any] almeno una di queste
       *[other] { $matching }
    } regole
smart-rule-field-spoken = Regola { $number }, campo: { $value }
smart-rule-condition-spoken = Regola { $number }, condizione: { $value }
smart-rule-value-spoken = Regola { $number }, valore: { $value }
smart-choice-description = Apre un menu di scelte
smart-rule-value-field-spoken = Regola { $number }, valore
smart-remove-rule-spoken = Rimuovi la regola { $number }
smart-add-rule = Aggiungi una regola
smart-rule-unknown = Una versione più recente di { -brand-name } ha creato questa regola. Qui non corrisponde a nessun libro.
smart-rule-days-unit = { $count ->
    [one] giorno
    [many] giorni
   *[other] giorni
}
smart-value-none = Ancora nessuno
smart-no-status = Nessuno stato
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
smart-rating-stars = { $count ->
    [one] { $stars } stella
    [many] { $stars } stelle
   *[other] { $stars } stelle
}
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
smart-panel-finishing-leaves = Quando ne finisci uno, esce da questo scaffale.
smart-no-match = Un libro entra in questo scaffale appena corrisponde.
smart-no-match-unknown = { $system ->
    [mac] Questo scaffale richiede tutte le regole, e questo Mac non riesce a leggerne una. Aggiorna { -brand-name } o modifica la regola.
   *[other] Questo scaffale richiede tutte le regole, e questo computer non riesce a leggerne una. Aggiorna { -brand-name } o modifica la regola.
}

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
smart-not-saved = Lo scaffale non è stato salvato. { $reason }
smart-not-deleted = Lo scaffale non è stato eliminato. { $reason }
