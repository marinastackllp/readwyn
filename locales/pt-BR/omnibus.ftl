## The merge of books into one book and the split of a book: crates/ryn-view/src/omnibus/,
## crates/ryn-ui/src/omnibus/, and the boards EpubMerge.dc.html and EpubSplit.dc.html of
## design/quire/. "shown" is a count with a group separator.

# A count of books and a count of pages, in the other texts.
omnibus-books = { $count ->
    [one] { $shown } livro
    [many] { $shown } de livros
   *[other] { $shown } livros
}
omnibus-pages = { $count ->
    [one] { $shown } página
    [many] { $shown } de páginas
   *[other] { $shown } páginas
}
omnibus-more-actions = Mais ações
omnibus-cancel = Cancelar

### The merge sheet.

# The item of the "…" menu of the selection bar, and its second line.
omnibus-merge-menu = Mesclar em um livro…
omnibus-merge-line = Um novo livro a partir dos { $books }
omnibus-merge-needs-epub = Cada livro precisa de um EPUB
# The second line of the item while fewer than two books of the selection show.
omnibus-merge-needs-two = Selecione dois ou mais livros
# The status while the app reads the books.
omnibus-reading-books = Lendo os livros
omnibus-merge-title = Mesclar em um livro
# The heading with more than two authors: "4 books · Ann, Bo and 2 other authors".
omnibus-heading-many-authors = { $books } · { $first }, { $second } e { $others ->
    [one] { $others } outro autor
    [many] { $others } de outros autores
   *[other] { $others } outros autores
}
omnibus-books-in-order = Livros, em ordem
omnibus-move-up = Mover para cima
omnibus-move-down = Mover para baixo
omnibus-title = Título
omnibus-authors = Autores
omnibus-add-author = Adicionar autor
omnibus-series = Série
# The placeholder of the series.
omnibus-series-none = Nenhuma
omnibus-number = Número na série
omnibus-change-cover = Alterar capa
omnibus-no-cover = Sem capa
omnibus-cover-of = A capa de { $title }
omnibus-cover-pages = Começar cada livro com sua capa
omnibus-cover-pages-line = Cada livro abre na própria página de capa.
omnibus-remove-books = Remover os livros mesclados
# The line under the switch. "go" means that the books leave the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-books-on = Ativado: os { $count } livros saem da biblioteca, com seus destaques, progresso e leituras.
omnibus-remove-books-off = Desativado: os { $count } livros permanecem na biblioteca, com seus destaques, progresso e leituras.
omnibus-summary = O novo livro recebe um EPUB com uma entrada no sumário para cada livro.
omnibus-summary-pages = O novo livro recebe um EPUB com uma entrada no sumário para cada livro. Cerca de { $pages }.
# The button: "Merge 3 books".
omnibus-merge = Mesclar { $books }
omnibus-title-needed = Dê um título ao novo livro.
omnibus-number-invalid = O número na série não é um número. Digite um número, por exemplo 2 ou 2.5.
# The status while the app merges.
omnibus-merging = Mesclando os livros
omnibus-merged = { $books } mesclados em “{ $title }”.

### The split sheet.

# The status while the app reads the contents.
omnibus-reading-contents = Lendo o sumário
omnibus-no-entry-to-split = Este livro não tem nenhuma entrada no sumário em que possa ser dividido.
omnibus-split-title = Dividir em livros
# "Check" means: tick the box of an entry in the contents.
omnibus-split-help = Marque cada entrada que inicia um novo livro. Um livro vai até a próxima entrada marcada. Cada novo livro recebe os autores deste livro, sem capa.
# The placeholder of the title of a new book.
omnibus-part-title = Título do novo livro
# The count of a checked entry: "Book 2 · ~120 pages".
omnibus-split-count = Livro { $number } · ~{ $pages }
omnibus-before-entry = { $entry } vem antes da primeira entrada marcada: não entra em nenhum novo livro.
omnibus-before-text = O texto antes da primeira entrada marcada não entra em nenhum novo livro.
omnibus-before-entries = As entradas antes da primeira entrada marcada não entram em nenhum novo livro.
omnibus-remove-source = Remover o livro de origem
# The line under the switch. "goes" means that the book leaves the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-source-on = Ativado: { $title } sai da biblioteca, com seus destaques, progresso e leituras.
omnibus-remove-source-off = Desativado: { $title } permanece na biblioteca, com seus destaques, progresso e leituras.
omnibus-new-books = { $count ->
    [one] { $shown } novo livro.
    [many] { $shown } de novos livros.
   *[other] { $shown } novos livros.
}
omnibus-note-source-goes = O livro de origem sai da biblioteca.
omnibus-note-source-stays = O livro de origem não é alterado.
# The button: "Split into 3 books".
omnibus-split = Dividir em { $books }
# The error if no entry is ticked. "Check" means: tick the box of an entry.
omnibus-check-an-entry = Marque uma entrada para começar um novo livro.
omnibus-part-title-needed = Dê um título ao livro de “{ $entry }”.
# The status while the app splits.
omnibus-splitting = Dividindo o livro
omnibus-made = O livro “{ $title }” foi dividido em { $books }.
