## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = O { $device } está ocupado e não responde. Aguarde um momento e tente novamente.
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = Outro programa está usando o { $device }: Captura de Imagem, Fotos ou Android File Transfer. Encerre esse programa. Se o { $device } continuar ocupado, desconecte-⁠o e conecte-⁠o novamente, depois tente outra vez.
mtp-held-linux = Outro programa está usando o { $device }: o gerenciador de arquivos do seu desktop o abriu. Desmonte o { $device } no gerenciador de arquivos e tente novamente.
mtp-held-windows = Outro programa está usando o { $device }. Feche os outros programas que mostram o { $device } e tente novamente.
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = Este usuário não pode abrir o { $device }. Instale o pacote do { -brand-name }, que adiciona a regra que permite abri-⁠lo, depois desconecte o { $device } e conecte-⁠o novamente.
mtp-refused = O { $device } recusou a alteração de { $file }. Desconecte o { $device }, conecte-o de novo e tente novamente.
mtp-full = O armazenamento do { $device } está cheio. Remova livros do { $device } e tente novamente.
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = O { $device } não respondeu como esperado. Desconecte o { $device }, conecte-o de novo e tente novamente.
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = { $file } mudou no { $device } depois que o { -brand-name } o leu. O { -brand-name } não o alterou. Sincronize novamente para ler o novo arquivo.
# A write-back leaves a file out: the file left the device after Readwyn read it.
mtp-gone-file = { $file } não está mais no { $device }. O { -brand-name } não o gravou. Sincronize novamente.
