## The faults of the computer: crates/ryn-api/src/fault.rs. A toast, a sheet, a report, or
## the state of a sync or a download shows each message (docs/storage.md, "Faults of the
## computer").

### A disk, a folder, or a file.

fault-disk-full = O disco está cheio. Libere espaço no disco e tente novamente.
fault-disk-error = O disco não conseguiu ler ou gravar um arquivo. Verifique o disco e tente novamente.
fault-no-access = O { -brand-name } não tem permissão para alterar um arquivo ou uma pasta de que precisa. Dê acesso ao { -brand-name } e tente novamente.
fault-read-only = O disco é somente leitura, então o { -brand-name } não pode salvar nele. Torne o disco gravável e tente novamente.
fault-folder-gone = Uma pasta de que o { -brand-name } precisa não existe mais. Conecte o disco dela novamente ou coloque a pasta de volta e tente novamente.
fault-file-gone = Um arquivo de que o { -brand-name } precisa não existe mais. Coloque o arquivo de volta e tente novamente.
fault-file-in-use = Outro programa está usando um arquivo de que o { -brand-name } precisa. Feche esse programa e tente novamente.
fault-low-memory = Não há memória suficiente. Encerre outros apps e tente novamente.

### The network.

fault-network-lost = A conexão foi perdida. Tente novamente quando a conexão funcionar.
fault-network-slow = A conexão está lenta demais. Tente novamente mais tarde.
fault-network-offline = { $system ->
    [mac] Este Mac não está conectado à internet. Conecte-se à internet e tente novamente.
   *[other] Este computador não está conectado à internet. Conecte-se à internet e tente novamente.
}
fault-network-portal = A rede pede um login. Faça login na rede em um navegador e tente novamente.

### An e-reader.

fault-device-gone = O e-⁠reader foi desconectado. Conecte-⁠o novamente e tente novamente.
fault-device-read-only = O e-⁠reader é somente leitura, então o { -brand-name } não pode salvar nele. Torne o e-⁠reader gravável e tente novamente.
