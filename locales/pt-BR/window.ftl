window-place-library = Biblioteca
window-place-notebook = Caderno
window-place-stats = Estatísticas
window-place-health = Limpeza
window-place-sync = Sincronização
window-place-settings = Ajustes
window-place-library-spoken = { $count ->
    [one] Biblioteca, { $shown } livro
    [many] Biblioteca, { $shown } de livros
   *[other] Biblioteca, { $shown } livros
}
window-place-notebook-spoken = { $count ->
    [one] Caderno, { $shown } destaque
    [many] Caderno, { $shown } de destaques
   *[other] Caderno, { $shown } destaques
}
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] { $shown } palavra
    [many] { $shown } de palavras
   *[other] { $shown } palavras
}
window-place-notebook-description = Minhas palavras e suas notas sobre os livros
window-place-year-review-description = Uma pequena história do seu ano, cartão por cartão. Todos os anos estão em Estatísticas.
window-place-year-review-description-books = { $count ->
    [one] { $count } livro concluído. Uma pequena história do seu ano, cartão por cartão. Todos os anos estão em Estatísticas.
    [many] { $count } de livros concluídos. Uma pequena história do seu ano, cartão por cartão. Todos os anos estão em Estatísticas.
   *[other] { $count } livros concluídos. Uma pequena história do seu ano, cartão por cartão. Todos os anos estão em Estatísticas.
}
window-year-review-line = { $count ->
    [one] { $count } livro · Ver seu ano
    [many] { $count } de livros · Ver seu ano
   *[other] { $count } livros · Ver seu ano
}
window-year-review-line-see = Ver seu ano
window-sync-description = { $device }: Ejetar dispositivo, as opções deste dispositivo e a revisão das alterações dele.
window-place-health-spoken = { $count ->
    [one] Limpeza, { $shown } resultado
    [many] Limpeza, { $shown } de resultados
   *[other] Limpeza, { $shown } resultados
}
window-show-sidebar = Mostrar barra lateral
window-sidebar = Barra lateral
window-title = { -brand-name }
window-search-placeholder = Pesquisar títulos, autores, séries
window-search-spoken = Pesquisar títulos, autores, séries
window-shelf-name-placeholder = Nova estante
window-find-author-placeholder = Buscar um autor
window-find-tag-placeholder = Buscar uma etiqueta
window-review-placeholder = O que você achou do livro?
window-search-description = F1 diz as teclas da janela.

window-no-library = Nenhuma biblioteca
window-switcher-spoken = { $name }, { $line }
window-switcher-spoken-remote = { $name }, uma biblioteca de { $device }, acesso: { $level }
window-switcher-switch-or-create = Mudar para outra ou criar uma nova
window-switcher-description-remote = Escolha uma biblioteca. Seu acesso: { $access }
window-libraries-here = { $system ->
    [mac] Bibliotecas neste Mac
   *[other] Bibliotecas neste computador
}
window-create-library = Criar biblioteca…
window-import-calibre = Importar do calibre…
window-use-libraries-here = { $system ->
    [mac] Usar as bibliotecas deste Mac
   *[other] Usar as bibliotecas deste computador
}
window-use-libraries-other = Usar as bibliotecas em outro computador…
window-manage-libraries = Gerenciar bibliotecas…
window-no-device = Nenhum dispositivo
window-pair-deny = Negar
window-pair-allow = Permitir
window-device-access = Dar acesso…
window-device-open-sync = Abrir Sincronização
window-device-review = Revisar alterações
window-device-more = Mais opções deste dispositivo
window-device-more-spoken = Mais opções de { $device }
window-device-menu-sync = Sincronização
window-eject-device = Ejetar { $name }
window-importing-calibre = Importando do calibre
window-quit-importing-title = Parar a importação do calibre e encerrar?
window-quit-importing-device-title = Parar a importação do { $device } e encerrar?
window-quit-importing-text = { $count ->
    [one] A importação é interrompida depois do livro atual. { $count } livro que chegou continua em “{ $library }”.
    [many] A importação é interrompida depois do livro atual. Os { $count } de livros que chegaram continuam em “{ $library }”.
   *[other] A importação é interrompida depois do livro atual. Os { $count } livros que chegaram continuam em “{ $library }”.
}
window-quit-imports-title = Parar as importações e encerrar?
window-quit-imports-text = Cada importação é interrompida depois do seu livro atual. Os livros que chegaram continuam nas suas bibliotecas.
window-quit-importing-keep = Continuar importando
window-quit-importing-quit = Parar e encerrar
window-quit-stopping-import = Parando a importação…
window-quit-merge-title = Parar a mesclagem e encerrar?
window-quit-split-title = Parar a divisão e encerrar?
window-quit-add-title = Parar de adicionar livros e encerrar?
window-quit-fetch-title = Parar de obter os detalhes dos livros e encerrar?
window-quit-covers-title = Parar a pesquisa de capas e encerrar?
window-quit-count-title = Parar de contar palavras e encerrar?
window-quit-convert-title = Parar de converter livros e encerrar?
window-quit-check-title = Parar de verificar os arquivos dos livros e encerrar?
window-quit-sync-title = Parar a sincronização e encerrar?
window-quit-send-title = Parar o envio para o dispositivo e encerrar?
window-quit-remove-title = Parar de remover o livro do dispositivo e encerrar?
window-quit-eject-title = Parar de ejetar o dispositivo e encerrar?
window-quit-restore-title = Parar a restauração do backup e encerrar?
window-quit-goodreads-title = Parar a importação do Goodreads e encerrar?
window-quit-offline-title = Parar o download do livro e encerrar?
window-quit-tasks-title = Parar estas tarefas e encerrar?
window-quit-whole-text = Se a operação não for concluída, seus livros continuam como estão.
window-quit-parts-text = O que já foi feito é mantido.
window-quit-search-text = O que uma pesquisa encontrou até agora não é adicionado aos seus livros. Você pode pesquisar de novo mais tarde.
window-quit-device-text = O { -brand-name } primeiro termina o que está gravando no dispositivo, por no máximo um minuto. Mantenha o dispositivo conectado até o { -brand-name } encerrar.
window-quit-tasks-device-text = O que já foi feito é mantido. Se houver um dispositivo conectado, mantenha-o conectado até o { -brand-name } encerrar.
window-quit-tasks-keep = Continuar trabalhando
window-quit-tasks-quit = Parar e encerrar
window-quit-stopping-tasks = Parando as tarefas…
window-quit-lost-notes-title = { $count ->
    [one] Sua nota não está salva.
    [many] Suas notas não estão salvas.
   *[other] Suas notas não estão salvas.
}
window-quit-lost-notes-text = { $count ->
    [one] O { -brand-name } não consegue salvá-⁠la na biblioteca nem neste computador. Se você encerrar agora, a nota será perdida.
    [many] O { -brand-name } não consegue salvá-⁠las na biblioteca nem neste computador. Se você encerrar agora, as notas serão perdidas.
   *[other] O { -brand-name } não consegue salvá-⁠las na biblioteca nem neste computador. Se você encerrar agora, as notas serão perdidas.
}
window-quit-lost-reviews-title = { $count ->
    [one] Sua resenha não está salva.
    [many] Suas resenhas não estão salvas.
   *[other] Suas resenhas não estão salvas.
}
window-quit-lost-reviews-text = { $count ->
    [one] O { -brand-name } não consegue salvá-⁠la na biblioteca nem neste computador. Se você encerrar agora, a resenha será perdida.
    [many] O { -brand-name } não consegue salvá-⁠las na biblioteca nem neste computador. Se você encerrar agora, as resenhas serão perdidas.
   *[other] O { -brand-name } não consegue salvá-⁠las na biblioteca nem neste computador. Se você encerrar agora, as resenhas serão perdidas.
}
window-quit-lost-both-title = Suas notas e resenhas não estão salvas.
window-quit-lost-both-text = O { -brand-name } não consegue salvá-⁠las na biblioteca nem neste computador. Se você encerrar agora, as notas e resenhas serão perdidas.
window-quit-lost-quit = Encerrar mesmo assim
window-quit-lost-cancel = Cancelar
window-quit-saving-title = Suas alterações ainda estão sendo salvas
window-quit-saving-text = Se você encerrar agora, as alterações que não foram salvas serão perdidas.
window-quit-saving-keep = Continuar esperando
window-quit-saving-quit = Encerrar mesmo assim
window-waiting-to-send = Aguardando envio

window-guest-private = Leitura privada
window-guest-badge = CONVIDADO
window-guest-connected-line = Conectado a { $name }
window-guest-unreachable-line = Não é possível contatar { $name }
window-guest-open = Abrir e ler todos os livros
window-guest-nothing-saved = Nada é salvo: nenhum progresso, destaque ou avaliação

window-toast-error = Erro
window-toast-dismiss = Dispensar
window-toast-undo = Desfazer
window-toast-held-spoken = { $text } Desfazer está no aviso.
window-toast-more-failures = { $more ->
    [one] { $shown } E mais { $more } problema.
    [many] { $shown } E mais { $more } de problemas.
   *[other] { $shown } E mais { $more } problemas.
}
window-chooser-opens = Abrindo o seletor de arquivos…
window-chooser-failed = { $system ->
    [mac] O seletor de arquivos não abriu. Reinicie o { -brand-name } e tente novamente.
    [windows] O { -brand-name } não recebeu nenhum arquivo ou pasta do seletor de arquivos. Escolha um em um disco deste computador e tente novamente.
   *[other] O seletor de arquivos não abriu. Instale o xdg-desktop-portal-gtk e tente novamente.
}
window-device-spoken = { $device }, { $line }
window-title-remote = { -brand-name }, bibliotecas em { $name }
window-switcher-description-remote-read = Escolha uma biblioteca. O nível Leitura permite definir o status de leitura de um livro, guardar sua posição, destacar, manter livros offline e sincronizar um e-⁠reader.
window-connection-description = Abre Outros dispositivos em Ajustes: a conexão, seu acesso e Desconectar.
window-device-status-spoken = { $device }, { $line }. { $action } está na barra lateral: pressione { $back } três vezes a partir da pesquisa.
window-pair-request-spoken = { $name } pede para se conectar, com o número de pareamento { $number }. Permitir e Negar estão na barra lateral: pressione { $back } a partir da pesquisa para chegar até eles. Em Outros dispositivos, em Ajustes, também é possível escolher o acesso desse dispositivo.
window-remote-status-spoken = Mostrando as bibliotecas em { $name }.
window-library-opened-spoken = A janela agora mostra { $place }.
window-keys-spoken = Tab vai da barra lateral para a pesquisa e os livros, e { $back } volta. A barra lateral contém a Biblioteca, o Caderno com seus destaques e Minhas palavras, as Estatísticas e a Sincronização, com a revisão de um e-⁠reader e Ejetar dispositivo. As teclas de seta vão de livro em livro, e Return abre a ficha de um livro. { $menu } abre o menu de um livro. { $search } vai para a pesquisa. { $add } adiciona livros. { $settings } abre os Ajustes, com as vozes, os e-⁠readers e os outros dispositivos. Escape volta à biblioteca. F1 repete estas teclas.
window-keys-notebook-spoken = Nas abas, as teclas de seta para a esquerda e para a direita mostram Destaques ou Minhas palavras. Tab vai para a pesquisa, os livros e a lista. Na lista, as teclas de seta para cima e para baixo vão de item em item. Em um destaque, Return vai para as ações dele. Em uma palavra, Return mostra a entrada completa, e Tab vai para Remover. Escape volta à biblioteca. F1 repete estas teclas.
window-keys-book-spoken = Tab percorre as ações do livro e vai até as abas dele, e { $back } volta. Nas abas, as teclas de seta para a esquerda e para a direita mostram Visão geral, Destaques, Resenha e Detalhes. Visão geral contém as estantes do livro. Escape volta à biblioteca. F1 repete estas teclas.
window-keys-filter-spoken = Tab vai para a próxima caixa de seleção ou seção, e { $back } volta. Espaço marca uma caixa de seleção ou escolhe uma opção. Em uma seção de opções, as teclas de seta para a esquerda e para a direita vão de opção em opção. Escape fecha o filtro. F1 repete estas teclas.
window-keys-place-spoken = Tab percorre esta página e depois a barra lateral, e { $back } volta. Escape volta à biblioteca. { $search } vai para a pesquisa. { $settings } abre os Ajustes. F1 repete estas teclas.
window-start-failed-title = Não foi possível iniciar o { -brand-name }
window-start-failed-text = { $reason } Encerre o { -brand-name } e abra-⁠o novamente.
window-start-failed-quit = Encerrar
window-start-failed-no-window = O sistema não abriu uma janela para o { -brand-name }.
