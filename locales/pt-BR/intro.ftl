## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = Deixe o { -brand-name } fácil para você
intro-choices-lead = Ative o que ajuda você. Cada alteração aparece na hora.
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = Texto maior no app e nos livros.
intro-easy-books = Os livros abrem em uma fonte legível, com mais espaço.
intro-stronger-contrast = Bordas e linhas mais fortes e uma página de alto contraste.
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = Bordas e traços mais marcados e uma página de alto contraste.
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = Sem curvatura de página, sem deslizamento e com esmaecimento na biblioteca 3D.
intro-shapes = O status de leitura e os erros mostram uma forma ou uma palavra.
intro-same-choices = Ajustes › Acessibilidade tem as mesmas opções.
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = Pular introdução
intro-next = Avançar
intro-back = Voltar
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = Voltar · ←
intro-next-tip = Avançar · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = Começar a ler · →
intro-go-to-library-tip = Ir para minha biblioteca · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = Introdução ao { -brand-name }, { $place }
# The place of a slide: "3 of 6".
intro-place = { $place } de { $total }
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence } { $place }
# The default button on the last slide over a library with books
# (IntroductionStartReading.dc.html).
intro-start-reading = Começar a ler
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = Ir para minha biblioteca
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = Pular
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = Pular a introdução

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = Buscar um livro
intro-slide-search-sentence = Digite em “Pesquisar” para encontrar um livro ou percorra seus livros com as teclas de seta.
intro-slide-book-menu = A ficha do livro
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = Na ficha do livro, “Ler” abre o livro e o botão “…” o envia para seu e-⁠reader.
# The topic of the slide of the reader. "Read" is the verb, as in the other topics ("Find
# a book", "Go back"), not the past tense.
intro-slide-reader-text = Ler
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = As teclas de seta viram as páginas e “Aa” aumenta as palavras.
intro-slide-go-back = Voltar
intro-slide-go-back-sentence = O botão de voltar com o título do livro sai do livro e “Biblioteca” mostra todos os seus livros.
intro-slide-sync-review = Seu e-⁠reader
intro-slide-sync-review-sentence = Conecte seu e-⁠reader e verifique cada alteração antes que o { -brand-name } a sincronize.
intro-slide-start = Começar
intro-slide-start-sentence = Comece com “Adicionar livros” ou com “Importar do calibre” para copiar sua biblioteca do calibre.

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = Ler
intro-picture-send = Enviar para o dispositivo
intro-picture-private = Ler em modo privado
intro-picture-edit = Editar detalhes…
intro-picture-size = Tamanho
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = Biblioteca
intro-picture-notebook = Caderno
intro-picture-review = Revisar alterações
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = Adicionar · Destaque
intro-picture-reading-place = Posição de leitura: 34%
intro-picture-update-progress = Atualizar · Progresso 18% → 22%
intro-picture-welcome = Boas-vindas ao { -brand-name }
intro-picture-add-books = Adicionar livros
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = Arquivos EPUB, MOBI, AZW3, PDF e OEB, e HQs CBZ, CB7 e CBT.
intro-picture-import = Importar do calibre
intro-picture-import-line = Copie sua biblioteca do calibre uma vez.
