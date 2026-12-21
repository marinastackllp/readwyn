## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = Texto simples
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - Destaques.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = Sem título
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = , em { $title }

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = Caderno
# The tabs of the head.
notebook-tab-highlights = Destaques
notebook-tab-words = Minhas palavras
# The placeholders of the search fields.
notebook-search-highlights = Pesquisar destaques e notas
notebook-search-words = Pesquisar minhas palavras
notebook-export = Exportar
notebook-exported = Exportado.
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = “{ $file }” exportado.
notebook-show-in-folder = { $system ->
    [mac] Mostrar no Finder
    [windows] Mostrar no Explorador de Arquivos
   *[other] Mostrar na pasta
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = Arquivo “{ $file }” salvo em { $folder }.
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = Abrindo o seletor de arquivos em { $folder }…
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = O arquivo não foi salvo. Escolha outra pasta e tente novamente.
notebook-copy-all-highlights = Copiar tudo
notebook-open-book = Abrir livro
# The status while the app opens the book.
notebook-opening-book = Abrindo o livro
notebook-not-offline = Este livro não está disponível offline. Ele abre quando a biblioteca dele voltar.

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
notebook-book-line = { $highlights ->
    [one] { $highlights } destaque
    [many] { $highlights } de destaques
   *[other] { $highlights } destaques
}
notebook-book-line-with-notes = { $highlights ->
    [one] { $highlights } destaque
    [many] { $highlights } de destaques
   *[other] { $highlights } destaques
} · { $notes ->
    [one] { $notes } nota
    [many] { $notes } de notas
   *[other] { $notes } notas
}
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = Todos { $count }
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] este Mac
   *[other] este computador
}
notebook-from-a-kobo = um Kobo
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] Origem destes destaques: { $from }. A cópia neste Mac é outra edição e não tem o texto deles, por isso eles não têm página nem contexto. Eles continuam no Caderno e no dispositivo.
   *[other] Origem destes destaques: { $from }. A cópia neste computador é outra edição e não tem o texto deles, por isso eles não têm página nem contexto. Eles continuam no Caderno e no dispositivo.
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = Estes destaques vieram de um Tolino. O arquivo notes.txt não informa a posição no livro, e o texto marcado deles não aparece exatamente uma vez no livro, por isso eles não têm página nem contexto. Eles continuam no Caderno.
# The count of the results of a search.
notebook-matches = { $count ->
    [one] { $count } resultado
    [many] { $count } de resultados
   *[other] { $count } resultados
}
notebook-no-hits = Nenhum destaque ou nota contém “{ $query }”.
notebook-no-highlights-yet = Nenhum destaque ainda. Destaque no leitor ou sincronize um dispositivo.
notebook-loading = Carregando…
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = Destaque { $colour }
notebook-highlight-spoken-page = Destaque { $colour }, { $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }. Nota: { $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = página { $page }
notebook-page-estimated-spoken = cerca da página { $page }
notebook-percent-spoken = em cerca de { $percent }%
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = As teclas de seta para cima e para baixo vão de um destaque a outro, e Return vai para as ações dele.
# The first words of a long highlight, in the names of its actions.
notebook-highlight-start = { $start }…
# The name of an action of a highlight for a screen reader: the label of its button, then
# the start of the highlight. "Add note: “The log book lay open on…”".
notebook-highlight-action = { $action }: “{ $highlight }”
# An item of an Export menu: the name of a format, and the dots of an item that opens a file
# chooser: "Markdown…".
notebook-export-format = { $format }…
# The heading and the name of the Export menu of the Highlights tab of a book and of the
# reader (design/quire/BookHighlightsExport.dc.html): "Export 14 highlights".
notebook-export-count = { $count ->
    [one] Exportar { $count } destaque
    [many] Exportar { $count } de destaques
   *[other] Exportar { $count } destaques
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = Cor: { $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = Cor
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight } Shift+Tab vai para Abrir no Caderno, Exportar e Copiar tudo.

### My Words.

# The count of words of a book.
notebook-words = { $count ->
    [one] { $count } palavra
    [many] { $count } de palavras
   *[other] { $count } palavras
}
# The line of "All books".
notebook-all-words = { $count ->
    [one] { $count } palavra
    [many] { $count } de palavras
   *[other] { $count } palavras
} · todas as bibliotecas
notebook-all-books = Todos os livros
notebook-words-loading = Carregando…
notebook-no-words-yet = Nenhuma palavra ainda
notebook-no-words-help = Mantenha uma palavra pressionada no leitor para consultá-⁠la e, depois, salve-⁠a em Minhas palavras.
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = Mantenha uma palavra pressionada no leitor para consultá-⁠la e, depois, salve-⁠a em Minhas palavras. As palavras salvas em um Kobo ou um Kindle chegam com uma sincronização: revise Dispositivo → { -brand-name } na tela Sincronização.
notebook-go-to-sync = Ir para Sincronização
notebook-no-words-hold = Nenhuma palavra contém “{ $query }”.
notebook-words-order = Mais recentes primeiro · clique em uma palavra para ver a entrada completa
notebook-copy-all-words = Copiar tudo
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = em { $title }
notebook-no-entry = { $system ->
    [mac] Nenhuma entrada nos dicionários deste Mac.
   *[other] Nenhuma entrada nos dicionários deste computador.
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = Nenhum dicionário está pronto. Baixe um em Ajustes › Leitura › Consultar.
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] Remover
    [one] Remover
    [many] Remover { $count } de palavras
   *[other] Remover { $count } palavras
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] Remover { $word }
    [one] Remover { $word }
    [many] Remover { $count } de palavras de { $word }
   *[other] Remover { $count } palavras de { $word }
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = Tab vai para { $remove }.
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
    [one] Removida de Minhas palavras: { $word }.
    [many] Removidas de Minhas palavras: { $count } de palavras de { $word }.
   *[other] Removidas de Minhas palavras: { $count } palavras de { $word }.
}
