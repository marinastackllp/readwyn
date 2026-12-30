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

omnibus-merge-menu = Mesclar em um livro…
omnibus-merge-line = Um novo livro a partir dos { $books }
omnibus-merge-needs-epub = Cada livro precisa de um EPUB
omnibus-merge-needs-two = Selecione dois ou mais livros
omnibus-reading-books = Lendo os livros
omnibus-merge-title = Mesclar em um livro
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
omnibus-series-none = Nenhuma
omnibus-number = Número na série
omnibus-change-cover = Alterar capa
omnibus-no-cover = Sem capa
omnibus-cover-of = A capa de { $title }
omnibus-cover-pages = Começar cada livro com sua capa
omnibus-cover-pages-line = Cada livro abre na própria página de capa.
omnibus-remove-books = Remover os livros mesclados
omnibus-remove-books-on = Ativado: os { $count } livros saem da biblioteca, com seus destaques, progresso e leituras.
omnibus-remove-books-off = Desativado: os { $count } livros permanecem na biblioteca, com seus destaques, progresso e leituras.
omnibus-summary = O novo livro recebe um EPUB com uma entrada no sumário para cada livro.
omnibus-summary-pages = O novo livro recebe um EPUB com uma entrada no sumário para cada livro. Cerca de { $pages }.
omnibus-merge = Mesclar { $books }
omnibus-title-needed = Dê um título ao novo livro.
omnibus-number-invalid = O número na série não é um número. Digite um número, por exemplo 2 ou 2.5.
omnibus-merging = Mesclando os livros
omnibus-merged = { $books } mesclados em “{ $title }”.

omnibus-reading-contents = Lendo o sumário
omnibus-no-entry-to-split = Este livro não tem nenhuma entrada no sumário em que possa ser dividido.
omnibus-split-title = Dividir em livros
omnibus-split-help = Marque cada entrada que inicia um novo livro. Um livro vai até a próxima entrada marcada. Cada novo livro recebe os autores deste livro, sem capa.
omnibus-part-title = Título do novo livro
omnibus-part-checked-spoken = Marcada. Tab vai para o título do novo livro.
omnibus-split-count = Livro { $number } · ~{ $pages }
omnibus-before-entry = { $entry } vem antes da primeira entrada marcada: não entra em nenhum novo livro.
omnibus-before-text = O texto antes da primeira entrada marcada não entra em nenhum novo livro.
omnibus-before-entries = As entradas antes da primeira entrada marcada não entram em nenhum novo livro.
omnibus-remove-source = Remover o livro de origem
omnibus-remove-source-on = Ativado: { $title } sai da biblioteca, com seus destaques, progresso e leituras.
omnibus-remove-source-off = Desativado: { $title } permanece na biblioteca, com seus destaques, progresso e leituras.
omnibus-new-books = { $count ->
    [one] { $shown } novo livro.
    [many] { $shown } de novos livros.
   *[other] { $shown } novos livros.
}
omnibus-note-source-goes = O livro de origem sai da biblioteca.
omnibus-note-source-stays = O livro de origem não é alterado.
omnibus-split = Dividir em { $books }
omnibus-check-an-entry = Marque uma entrada para começar um novo livro.
omnibus-part-title-needed = Dê um título ao livro de “{ $entry }”.
omnibus-splitting = Dividindo o livro
omnibus-made = O livro “{ $title }” foi dividido em { $books }.
omnibus-contents-not-loaded = Não foi possível carregar o sumário do livro. { $reason }
omnibus-not-merged = Os livros não foram mesclados. { $reason }
omnibus-not-split = O livro não foi dividido. { $reason }
