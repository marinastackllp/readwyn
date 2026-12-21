## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = Buscar capas melhores…
covers-search-error = A pesquisa de capas parou antes do fim. Inicie-a novamente.
# The status while the app starts the search.
covers-starting = Iniciando a pesquisa de capas
# The status while the app replaces the covers.
covers-replacing = Substituindo as capas

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = sem{ "\u00A0" }capa
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = , agora{ "\u00A0" }{ $size }
covers-smaller = Menor que a capa atual.

### The notice of a run.

covers-running-headline = Buscando capas melhores · { $done } de { $total ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}
# The book that the run looks up now.
covers-running-now = · agora: { $title }
covers-running-note = O Open Library aceita uma solicitação por segundo, por isso a pesquisa demora um pouco. Nenhuma capa é alterada até você revisá-⁠las.
covers-stop = Parar
covers-found-headline = { $covers ->
    [one] { $covers_shown } capa melhor encontrada
    [many] { $covers_shown } de capas melhores encontradas
   *[other] { $covers_shown } capas melhores encontradas
} para { $books ->
    [one] { $books_shown } livro
    [many] { $books_shown } de livros
   *[other] { $books_shown } livros
}
covers-review = Revisar capas
# The sentences of the books whose cover stays, one after the other.
covers-kept-chosen = { $count ->
    [one] { $shown } capa que você escolheu é mantida.
    [many] { $shown } de capas que você escolheu são mantidas.
   *[other] { $shown } capas que você escolheu são mantidas.
}
covers-kept-no-taller = { $count ->
    [one] { $shown } livro não tem capa mais alta.
    [many] { $shown } de livros não têm capa mais alta.
   *[other] { $shown } livros não têm capa mais alta.
}
covers-kept-not-found = Nenhuma origem conhece { $count ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}.
covers-kept-failed = As origens não responderam sobre { $count ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}.
covers-until-review = Nenhuma capa é alterada até você revisá-⁠las.
# The toast of a run that found no better cover. covers-kept-chosen can follow it.
covers-none = { $count ->
    [one] Nenhuma capa melhor para este livro.
    [many] Nenhuma capa melhor para estes { $shown } de livros.
   *[other] Nenhuma capa melhor para estes { $shown } livros.
}

### The review sheet.

covers-review-title = Revisar as novas capas
covers-review-subtitle = { $covers ->
    [one] { $covers_shown } capa melhor
    [many] { $covers_shown } de capas melhores
   *[other] { $covers_shown } capas melhores
} para { $books ->
    [one] { $books_shown } livro
    [many] { $books_shown } de livros
   *[other] { $books_shown } livros
} · marque o que substituir. Nenhuma capa é alterada até você substituir.
# Why the cover of a book stays.
covers-reason-chosen = Você escolheu esta capa. Altere-⁠a em Editar detalhes.
covers-reason-no-taller = Nenhuma origem tem uma capa mais alta.
covers-reason-not-found = Nenhuma origem conhece este livro.
# $reason is the message of the error of the source, for example core-source-unreachable.
covers-reason-failed = As origens não responderam. { $reason }
covers-ticked = { $ticked } de { $count ->
    [one] { $shown } capa marcada
    [many] { $shown } de capas marcadas
   *[other] { $shown } capas marcadas
}
covers-replace = Substituir capas
covers-replace-count = Substituir { $count ->
    [one] { $shown } capa
    [many] { $shown } de capas
   *[other] { $shown } capas
}
# The toast after "Replace". covers-changed-since can follow it.
covers-replaced = { $count ->
    [one] { $shown } capa substituída.
    [many] { $shown } de capas substituídas.
   *[other] { $shown } capas substituídas.
}
covers-changed-since = { $count ->
    [one] { $shown } capa foi alterada desde a pesquisa e é mantida.
    [many] { $shown } de capas foram alteradas desde a pesquisa e são mantidas.
   *[other] { $shown } capas foram alteradas desde a pesquisa e são mantidas.
}
