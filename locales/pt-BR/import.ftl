import-add-prompt = Adicionar
import-adding-books = Adicionando livros
import-adding-progress = Adicionando o livro { $current } de { $total }
import-converting-progress = Convertendo o livro { $current } de { $total } para EPUB 3
import-uploading-progress = Enviando o livro { $current } de { $total }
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
import-no-pages = O arquivo “{ $name }” foi ignorado: não tem imagens de página.
import-failed = Erro ao importar { $name }: { $reason }
import-more-failed = Outros erros: { $count }.
import-not-reviewed = { $count ->
    [one] { $count } arquivo parece um livro que você tem, por isso não foi adicionado.
    [many] { $count } de arquivos parecem livros que você tem, por isso não foram adicionados.
   *[other] { $count } arquivos parecem livros que você tem, por isso não foram adicionados.
}
import-the-library = biblioteca sem nome

import-drop-accepted = O { -brand-name } adiciona arquivos EPUB, MOBI, AZW3, PDF e OEB e HQs CBZ, CB7 e CBT, e converte MOBI, AZW3, PDF e OEB para EPUB 3.
import-drop-unsaved = Salve ou cancele suas alterações primeiro
import-drop-no-library = Abra uma biblioteca para adicionar livros
import-drop-no-library-note = Crie uma biblioteca ou importe uma do calibre primeiro.
import-drop-cant-add = O { -brand-name } não pode adicionar estes arquivos
import-drop-cant-add-books = { $system ->
    [mac] Este Mac não pode adicionar livros
   *[other] Este computador não pode adicionar livros
}
import-drop-needs-admin = Adicionar livros requer o nível Administrador em { $name }.
import-drop-add = Solte para adicionar { $count ->
    [one] { $count } livro
    [many] { $count } de livros
   *[other] { $count } livros
} a { $library }
import-drop-skipped = { $count ->
    [one] { $count } arquivo é ignorado.
    [many] { $count } de arquivos são ignorados.
   *[other] { $count } arquivos são ignorados.
}
import-drop-details = { $files ->
    [one] O { -brand-name } lê os detalhes do arquivo.
    [many] O { -brand-name } lê os detalhes dos arquivos.
   *[other] O { -brand-name } lê os detalhes dos arquivos.
}
import-drop-details-converts = { $files ->
    [one] O { -brand-name } lê os detalhes do arquivo e converte { $formats } para EPUB 3.
    [many] O { -brand-name } lê os detalhes dos arquivos e converte { $formats } para EPUB 3.
   *[other] O { -brand-name } lê os detalhes dos arquivos e converte { $formats } para EPUB 3.
}
import-drop-list-and = { $rest } e { $last }
import-drop-row-skipped = Ignorado
import-drop-folder = Pasta
import-drop-file = Arquivo
import-drop-more = e mais { $count }

import-title = Importar do calibre
import-subtitle = O { -brand-name } copia sua biblioteca do calibre uma vez. O calibre continua exatamente como está.
import-field-source = Biblioteca do calibre
import-field-into = Importar para
import-field-keeps = O que é copiado
import-keeps-spoken = O que é copiado: { $items }
import-keeps-and = { $all }, { $item }
import-sheet-spoken = { $keeps }. { $time } { $using }
import-keep-details = Títulos, autores, séries e etiquetas
import-keep-files = Arquivos e capas dos livros
import-keep-ids = IDs e identificadores dos livros
import-keep-ratings = Avaliações e resenhas
import-keep-kobo = Dados de leitura do Kobo
import-keep-goodreads = Estantes e datas do Goodreads
import-keep-converted = MOBI, AZW3 e PDF convertidos para EPUB 3
import-choose = Escolher…
import-choose-name = Escolher outra biblioteca do calibre…
import-choose-spoken = Biblioteca do calibre atual: { $folder }
import-scan-spoken = { $line } em { $folder }
import-scan-renamed-spoken = { $found }. A nova biblioteca agora se chama { $name }.
import-choose-prompt = Escolher
import-reading = Lendo a biblioteca…
import-new-library = Uma nova biblioteca
import-into-new-spoken = Importar para uma nova biblioteca
import-name-placeholder = Nome da biblioteca
import-empty = Vazia
import-into-empty-spoken = { $name }, vazia
import-into-library-spoken = { $name }, { $books }
import-into-place-spoken = { $index } de { $count }
import-keep-identifiers = Identificadores
import-field-books = Livros
import-books-comparing = Procurando os livros que já estão em { $library }…
import-books-new = { $new ->
    [0] { $library } tem todos os livros desta biblioteca do calibre.
    [one] { $new } livro ainda não está em { $library }.
    [many] { $new } de livros ainda não estão em { $library }.
   *[other] { $new } livros ainda não estão em { $library }.
}
import-books-have-note = Marque um livro no fim da lista para importar outra cópia.
import-books-have = Já em { $library } · { $count }
import-time-after-choose = O tempo estimado aparece depois que você escolher a biblioteca.
import-keep-using = Você pode continuar usando o { -brand-name } durante a importação. Os livros aparecem à medida que chegam.
import-cancel = Cancelar
import-starting = Iniciando a importação
import-window-shows-library = A janela agora mostra a biblioteca que recebe os livros.
import-sandbox-choose = Escolha a pasta da sua biblioteca do calibre.
import-sandbox-note = { $system ->
    [mac] O { -brand-name } só pode abrir uma pasta que você escolher. O Finder abre em { $default }.
   *[other] O { -brand-name } só pode abrir uma pasta que você escolher. A janela para escolher a pasta abre em { $default }.
}
import-sandbox-button = Escolher biblioteca do calibre…

import-device-title = Importar do { $device }
import-device-menu = Importar do { $device }…
import-device-welcome-line = Copia os livros dele para esta biblioteca. O e-⁠reader continua como está.
import-device-subtitle = O { -brand-name } copia os livros. O e-⁠reader continua como está.
import-device-books = Livros
import-device-reading = Lendo o e-⁠reader…
import-device-new = { $count ->
    [one] { $count } livro do e-⁠reader não está em { $library }.
    [many] { $count } de livros do e-⁠reader não estão em { $library }.
   *[other] { $count } livros do e-⁠reader não estão em { $library }.
}
import-device-have = { $count ->
    [one] Mais { $count } já está lá.
    [many] Mais { $count } já estão lá.
   *[other] Mais { $count } já estão lá.
}
import-device-all = Todos os livros
import-device-chosen = { $chosen } de { $total } escolhidos
import-device-cannot = Estes livros não podem ser importados · { $count }
import-device-protected = Tem proteção contra cópia
import-device-needs-password = Precisa de uma senha
import-device-cloud = Só na nuvem, não no e-⁠reader
import-device-format = O { -brand-name } não lê arquivos { $format }
import-device-gone = O arquivo não está mais no e-⁠reader
import-device-damaged = O arquivo está danificado
import-device-read = { $percent } lido
import-device-finished = terminado
import-device-not-opened = não aberto
import-device-row-spoken = de { $author }. { $facts }
import-device-sync = Seu progresso, seus destaques e suas notas vêm com uma sincronização.
import-device-sync-offer = Quando os livros estiverem aqui, o { -brand-name } vai oferecer uma.
import-device-none = Todos os livros do { $device } já estão em { $library }.
import-device-no-books = Não há livros no { $device }.
import-device-cancel = Cancelar
import-device-done = OK
import-device-running = Importando do { $device }
import-device-note = Mantenha o { $device } conectado. Você pode ler durante a importação.
import-device-imported = Importado do { $device } para { $library }: { $books }.
import-device-imported-none = Nenhum livro novo veio do { $device }.
import-device-left-out = { $count ->
    [one] { $count } livro não foi importado.
    [many] { $count } de livros não foram importados.
   *[other] { $count } livros não foram importados.
}
import-device-why-protected = { $title }: tem proteção contra cópia
import-device-why-needs-password = { $title }: precisa de uma senha
import-device-why-cloud = { $title }: só na nuvem, não no e-⁠reader
import-device-why-format = { $title }: o { -brand-name } não lê arquivos { $format }
import-device-why-gone = { $title }: o arquivo não está mais no e-⁠reader
import-device-why-damaged = { $title }: o arquivo está danificado
import-device-more = { $count ->
    [one] Mais { $count } livro não foi importado.
    [many] Mais { $count } de livros não foram importados.
   *[other] Mais { $count } livros não foram importados.
}
import-device-show = Mostrar os livros novos
import-device-bring = Trazer progresso e destaques…
import-device-unplugged = A importação parou: o e-⁠reader foi desconectado.
import-device-stopped = A importação parou.
import-device-connect-again = Em { $library }: { $done } de { $books }. Conecte o e-⁠reader e importe novamente para trazer o restante.
import-device-again = Em { $library }: { $done } de { $books }. Importe novamente para trazer o restante.

import-goodreads-title = Importar do Goodreads
import-goodreads-subtitle = Suas estantes, avaliações, resenhas e datas de leitura, de uma exportação do Goodreads.
import-goodreads-step-open = Em goodreads.com, abra { $books } e depois { $export }.
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = Clique em { $button }. Quando a exportação estiver pronta, baixe-⁠a.
import-goodreads-export-library = Export Library
import-goodreads-step-choose = Escolha o arquivo aqui. O nome dele é { $file }.
import-goodreads-notice = Só mudam os livros que já estão em { $library }.
import-goodreads-notice-note = Você vê cada alteração antes. As resenhas chegam inteiras, mesmo as longas.
import-goodreads-choose = Escolher arquivo…
import-goodreads-prompt = Escolher
import-goodreads-not-read = O { -brand-name } não conseguiu ler este arquivo. Escolha o arquivo que Export Library gera.
import-goodreads-too-large = Este arquivo é grande demais para uma importação: o { -brand-name } lê até { $size } MB. Nada foi importado. Divida o arquivo e importe cada parte.
import-goodreads-not-text = Este arquivo não é uma exportação da biblioteca do Goodreads: não é um arquivo de texto. Escolha o arquivo gerado por Export Library.
import-goodreads-reading = Lendo a exportação…
import-goodreads-reading-note = O { -brand-name } procura cada livro da exportação em { $library }.
import-goodreads-review-subtitle = { $file } · marque as alterações a importar. Nada muda até você importar.
import-goodreads-found-by-id = encontrado pelo ID do Goodreads
import-goodreads-found-by-isbn = encontrado pelo ISBN
import-goodreads-found-by-title = encontrado pelo título e autor
import-goodreads-whole-review = A resenha inteira, { $length } caracteres. { $library } tem os primeiros { $start }: uma sincronização com o Goodreads não traz mais.
import-goodreads-linked = Estas chegam juntas.
import-goodreads-import-changes = { $count ->
    [one] Importar { $count } alteração
    [many] Importar { $count } de alterações
   *[other] Importar { $count } alterações
}
import-goodreads-import = Importar
import-goodreads-importing = Importando…
import-goodreads-not-imported = Não importados
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] { $count } livro da exportação
    [many] { $count } de livros da exportação
   *[other] { $count } livros da exportação
}
import-goodreads-not-in-library = Não está em { $library }
import-goodreads-several-books = Corresponde a { $count } livros em { $library }
import-goodreads-another-edition = Outra edição na exportação corresponde a este livro
import-goodreads-same = { $count ->
    [one] { $count } outro livro da exportação é igual em { $library }.
    [many] { $count } de outros livros da exportação são iguais em { $library }.
   *[other] { $count } outros livros da exportação são iguais em { $library }.
}
import-goodreads-nothing = Nada a importar
import-goodreads-nothing-other-same = { $count ->
    [one] O outro livro da exportação é igual em { $library }.
    [many] Os outros { $count } de livros da exportação são iguais em { $library }.
   *[other] Os outros { $count } livros da exportação são iguais em { $library }.
}
import-goodreads-nothing-all-same = { $count ->
    [one] O livro da exportação é igual em { $library }.
    [many] Os { $count } de livros da exportação são iguais em { $library }.
   *[other] Os { $count } livros da exportação são iguais em { $library }.
}
import-goodreads-nothing-none = Nenhum livro da exportação está em { $library }.
import-goodreads-nothing-reasons = Nenhum livro da exportação pode ser importado para { $library }. A lista informa os motivos.
import-goodreads-done-title = Importação do Goodreads concluída
import-goodreads-done-changed = { $count ->
    [one] { $count } livro alterado em { $library }
    [many] { $count } de livros alterados em { $library }
   *[other] { $count } livros alterados em { $library }
}
import-goodreads-done-nothing = Nada mudou em { $library }.
import-goodreads-done-didnt-come = { " " }· estes não foram importados
import-goodreads-left-unticked = Não marcada.
import-goodreads-state-imported = { $count ->
    [one] Alterações de { $count } livro importadas do Goodreads.
    [many] Alterações de { $count } de livros importadas do Goodreads.
   *[other] Alterações de { $count } livros importadas do Goodreads.
}
import-device-not-loaded = Não foi possível carregar os livros do dispositivo. { $reason }
import-goodreads-not-complete = A importação do Goodreads não foi concluída. { $reason }
import-library-not-read = A biblioteca do calibre não foi lida. { $reason }
import-not-compared = Os livros não foram comparados com a biblioteca. { $reason }
import-not-started = A importação não foi iniciada. { $reason }
import-not-stopped = A importação não foi interrompida. { $reason }
