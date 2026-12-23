## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = Adicionar
# The status while the app adds the books.
import-adding-books = Adicionando livros
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = Adicionando o livro { $current } de { $total }
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = Convertendo o livro { $current } de { $total } para EPUB 3
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = Enviando o livro { $current } de { $total }
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
import-added = { $count ->
    [0] Nenhum livro adicionado.
    [one] { $count } livro adicionado.
    [many] { $count } de livros adicionados.
   *[other] { $count } livros adicionados.
}
import-added-to = { $count ->
    [0] Nenhum livro adicionado.
    [one] { $count } livro adicionado a { $library }.
    [many] { $count } de livros adicionados a { $library }.
   *[other] { $count } livros adicionados a { $library }.
}
import-files-skipped = { $count ->
    [one] { $count } arquivo ignorado.
    [many] { $count } de arquivos ignorados.
   *[other] { $count } arquivos ignorados.
}
import-already = Já na biblioteca: { $count }.
# A comic archive without a page image.
import-no-pages = O arquivo “{ $name }” foi ignorado: não tem imagens de página.
# The reason is a sentence of the importer.
import-failed = Erro ao importar { $name }: { $reason }
import-more-failed = Outros erros: { $count }.
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = biblioteca sem nome

### The overlay of a drop.

import-drop-accepted = O { -brand-name } adiciona arquivos EPUB, MOBI, AZW3, PDF e OEB e HQs CBZ, CB7 e CBT, e converte MOBI, AZW3, PDF e OEB para EPUB 3.
import-drop-unsaved = Salve ou cancele suas alterações primeiro
import-drop-no-library = Abra uma biblioteca para adicionar livros
import-drop-no-library-note = Crie uma biblioteca ou importe uma do calibre primeiro.
import-drop-cant-add = O { -brand-name } não pode adicionar estes arquivos
import-drop-cant-add-books = { $system ->
    [mac] Este Mac não pode adicionar livros
   *[other] Este computador não pode adicionar livros
}
# The name is the name of the other device.
import-drop-needs-admin = Adicionar livros requer o nível Administrador em { $name }.
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = Solte para adicionar { $count ->
    [one] { $count } livro
    [many] { $count } de livros
   *[other] { $count } livros
} a { $library }
# Before import-drop-accepted.
import-drop-skipped = { $count ->
    [one] { $count } arquivo é ignorado.
    [many] { $count } de arquivos são ignorados.
   *[other] { $count } arquivos são ignorados.
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
    [one] O { -brand-name } lê os detalhes do arquivo.
    [many] O { -brand-name } lê os detalhes dos arquivos.
   *[other] O { -brand-name } lê os detalhes dos arquivos.
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
    [one] O { -brand-name } lê os detalhes do arquivo e converte { $formats } para EPUB 3.
    [many] O { -brand-name } lê os detalhes dos arquivos e converte { $formats } para EPUB 3.
   *[other] O { -brand-name } lê os detalhes dos arquivos e converte { $formats } para EPUB 3.
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest } e { $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = Ignorado
import-drop-folder = Pasta
import-drop-file = Arquivo
# The files after the first rows of the list: "and 7 more".
import-drop-more = e mais { $count }

### Import from calibre.

import-title = Importar do calibre
import-subtitle = O { -brand-name } copia sua biblioteca do calibre uma vez. O calibre continua exatamente como está.
# The labels of the fields.
import-field-source = Biblioteca do calibre
import-field-into = Importar para
import-field-keeps = O que é copiado
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = O que é copiado: { $items }
import-keeps-and = { $all }, { $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }. { $time } { $using }
# What comes over from calibre.
import-keep-details = Títulos, autores, séries e etiquetas
import-keep-files = Arquivos e capas dos livros
import-keep-ids = IDs e identificadores dos livros
import-keep-ratings = Avaliações e resenhas
import-keep-kobo = Dados de leitura do Kobo
import-keep-goodreads = Estantes e datas do Goodreads
import-keep-converted = MOBI, AZW3 e PDF convertidos para EPUB 3
import-choose = Escolher…
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = Escolher outra biblioteca do calibre…
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = Biblioteca do calibre atual: { $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $line } em { $folder }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }. A nova biblioteca agora se chama { $name }.
# The button of the folder dialog.
import-choose-prompt = Escolher
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = Lendo a biblioteca…
import-new-library = Uma nova biblioteca
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = Importar para uma nova biblioteca
import-name-placeholder = Nome da biblioteca
# A library without books, in the list of the libraries.
import-empty = Vazia
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }, vazia
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }, { $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = { $index } de { $count }
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = Identificadores
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = Livros
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = Procurando os livros que já estão em { $library }…
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] { $library } tem todos os livros desta biblioteca do calibre.
    [one] { $new } livro ainda não está em { $library }.
    [many] { $new } de livros ainda não estão em { $library }.
   *[other] { $new } livros ainda não estão em { $library }.
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = Marque um livro no fim da lista para importar outra cópia.
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = Já em { $library } · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = O tempo estimado aparece depois que você escolher a biblioteca.
import-keep-using = Você pode continuar usando o { -brand-name } durante a importação. Os livros aparecem à medida que chegam.
import-cancel = Cancelar
# The status while the app starts the import.
import-starting = Iniciando a importação
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = A janela agora mostra a biblioteca que recebe os livros.
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = Escolha a pasta da sua biblioteca do calibre.
import-sandbox-note = { $system ->
    [mac] O { -brand-name } só pode abrir uma pasta que você escolher. O Finder abre em { $default }.
   *[other] O { -brand-name } só pode abrir uma pasta que você escolher. A janela para escolher a pasta abre em { $default }.
}
import-sandbox-button = Escolher biblioteca do calibre…

### Import from an e-reader: crates/ryn-view/src/import/device.rs, and the boards
### ImportDevice*.dc.html and WelcomeDevice.dc.html. "device" is the name of the e-reader:
### "Kobo Clara 2E".

# The title of the sheet, and the way on the welcome page.
import-device-title = Importar do { $device }
# The item of the menu of "Add books".
import-device-menu = Importar do { $device }…
# The line under import-device-title on the welcome page.
import-device-welcome-line = Copia os livros dele para esta biblioteca. O e-⁠reader continua como está.
import-device-subtitle = O { -brand-name } copia os livros. O e-⁠reader continua como está.
# The label of the list.
import-device-books = Livros
# While the app reads the list of the books from the e-reader.
import-device-reading = Lendo o e-⁠reader…
# Under the label "Books": the count of the books that the library does not have.
import-device-new = { $count ->
    [one] { $count } livro do e-⁠reader não está em { $library }.
    [many] { $count } de livros do e-⁠reader não estão em { $library }.
   *[other] { $count } livros do e-⁠reader não estão em { $library }.
}
# After import-device-new, if the library has some of the books.
import-device-have = { $count ->
    [one] Mais { $count } já está lá.
    [many] Mais { $count } já estão lá.
   *[other] Mais { $count } já estão lá.
}
# The check box that ticks every book, or none.
import-device-all = Todos os livros
# At the right of import-device-all: "3 of 4 chosen".
import-device-chosen = { $chosen } de { $total } escolhidos
# The heading over the books that cannot come in, with their count.
import-device-cannot = Estes livros não podem ser importados · { $count }
# Why a book cannot come in, at the right of its row.
import-device-protected = Tem proteção contra cópia
import-device-cloud = Só na nuvem, não no e-⁠reader
# "format" is the extension of the file: "TXT".
import-device-format = O { -brand-name } não lê arquivos { $format }
import-device-gone = O arquivo não está mais no e-⁠reader
import-device-damaged = O arquivo está danificado
# How far the user read a book on the e-reader, after its size: "1.1 MB · 62% read".
import-device-read = { $percent } lido
import-device-finished = terminado
import-device-not-opened = não aberto
# A row for a screen reader, after its title: "by Jane Austen. 1.1 MB, 62% read". "facts"
# also holds a reason: "by Andy Weir. Has copy protection".
import-device-row-spoken = de { $author }. { $facts }
# The notice under the list, and under it, when the sheet offers books.
import-device-sync = Seu progresso, seus destaques e suas notas vêm com uma sincronização.
import-device-sync-offer = Quando os livros estiverem aqui, o { -brand-name } vai oferecer uma.
# The sheet when the library has every book of the e-reader.
import-device-none = Todos os livros do { $device } já estão em { $library }.
# The sheet when the e-reader has no book.
import-device-no-books = Não há livros no { $device }.
import-device-cancel = Cancelar
import-device-done = OK
# The title of the import in the sidebar while it runs.
import-device-running = Importando do { $device }
# The notice in the library while the import runs, under its bar.
import-device-note = Mantenha o { $device } conectado. Você pode ler durante a importação.
# The notice after the import. "books" is a count: "10 books".
import-device-imported = Importado do { $device } para { $library }: { $books }.
import-device-imported-none = Nenhum livro novo veio do { $device }.
import-device-left-out = { $count ->
    [one] { $count } livro não foi importado.
    [many] { $count } de livros não foram importados.
   *[other] { $count } livros não foram importados.
}
# A book that did not come in, and why, under import-device-left-out.
import-device-why-protected = { $title }: tem proteção contra cópia
import-device-why-cloud = { $title }: só na nuvem, não no e-⁠reader
import-device-why-format = { $title }: o { -brand-name } não lê arquivos { $format }
import-device-why-gone = { $title }: o arquivo não está mais no e-⁠reader
import-device-why-damaged = { $title }: o arquivo está danificado
import-device-more = { $count ->
    [one] Mais { $count } livro não foi importado.
    [many] Mais { $count } de livros não foram importados.
   *[other] Mais { $count } livros não foram importados.
}
# The buttons of the notice.
import-device-show = Mostrar os livros novos
import-device-bring = Trazer progresso e destaques…
# The notice after a fault. The message of the fault follows import-device-stopped, for
# example "The disk is full. Make space on the disk, then try again."
import-device-unplugged = A importação parou: o e-⁠reader foi desconectado.
import-device-stopped = A importação parou.
import-device-connect-again = Em { $library }: { $done } de { $books }. Conecte o e-⁠reader e importe novamente para trazer o restante.
import-device-again = Em { $library }: { $done } de { $books }. Importe novamente para trazer o restante.

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = Importar do Goodreads
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = Suas estantes, avaliações, resenhas e datas de leitura, de uma exportação do Goodreads.
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = Em goodreads.com, abra { $books } e depois { $export }.
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = Clique em { $button }. Quando a exportação estiver pronta, baixe-⁠a.
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = Escolha o arquivo aqui. O nome dele é { $file }.
# The notice under the steps: the import adds no book.
import-goodreads-notice = Só mudam os livros que já estão em { $library }.
import-goodreads-notice-note = Você vê cada alteração antes. As resenhas chegam inteiras, mesmo as longas.
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = Escolher arquivo…
import-goodreads-prompt = Escolher
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = O { -brand-name } não conseguiu ler este arquivo. Escolha o arquivo que Export Library gera.
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = Este arquivo é grande demais para uma importação: o { -brand-name } lê até { $size } MB. Nada foi importado. Divida o arquivo e importe cada parte.
# The chosen file is not text.
import-goodreads-not-text = Este arquivo não é uma exportação da biblioteca do Goodreads: não é um arquivo de texto. Escolha o arquivo gerado por Export Library.
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = Lendo a exportação…
import-goodreads-reading-note = O { -brand-name } procura cada livro da exportação em { $library }.
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · marque as alterações a importar. Nada muda até você importar.
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = encontrado pelo ID do Goodreads
import-goodreads-found-by-isbn = encontrado pelo ISBN
import-goodreads-found-by-title = encontrado pelo título e autor
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
import-goodreads-whole-review = A resenha inteira, { $length } caracteres. { $library } tem os primeiros { $start }: uma sincronização com o Goodreads não traz mais.
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = Estas chegam juntas.
# The button of the review.
import-goodreads-import-changes = { $count ->
    [one] Importar { $count } alteração
    [many] Importar { $count } de alterações
   *[other] Importar { $count } alterações
}
# The button of the review while the app reads the export.
import-goodreads-import = Importar
# The button of the review while the import runs.
import-goodreads-importing = Importando…
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = Não importados
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] { $count } livro da exportação
    [many] { $count } de livros da exportação
   *[other] { $count } livros da exportação
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = Não está em { $library }
import-goodreads-several-books = Corresponde a { $count } livros em { $library }
import-goodreads-another-edition = Outra edição na exportação corresponde a este livro
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
    [one] { $count } outro livro da exportação é igual em { $library }.
    [many] { $count } de outros livros da exportação são iguais em { $library }.
   *[other] { $count } outros livros da exportação são iguais em { $library }.
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = Nada a importar
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
    [one] O outro livro da exportação é igual em { $library }.
    [many] Os outros { $count } de livros da exportação são iguais em { $library }.
   *[other] Os outros { $count } livros da exportação são iguais em { $library }.
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
    [one] O livro da exportação é igual em { $library }.
    [many] Os { $count } de livros da exportação são iguais em { $library }.
   *[other] Os { $count } livros da exportação são iguais em { $library }.
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = Nenhum livro da exportação está em { $library }.
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = Importação do Goodreads concluída
import-goodreads-done-changed = { $count ->
    [one] { $count } livro alterado em { $library }
    [many] { $count } de livros alterados em { $library }
   *[other] { $count } livros alterados em { $library }
}
import-goodreads-done-nothing = Nada mudou em { $library }.
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· estes não foram importados
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = Não marcada.
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
    [one] Alterações de { $count } livro importadas do Goodreads.
    [many] Alterações de { $count } de livros importadas do Goodreads.
   *[other] Alterações de { $count } livros importadas do Goodreads.
}
