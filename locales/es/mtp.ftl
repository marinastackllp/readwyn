## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = El dispositivo { $device } está ocupado y no responde. Espera un momento y vuelve a intentarlo.
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = Otro programa está usando el dispositivo { $device }: Captura de Imagen, Fotos o Android File Transfer. Sal de ese programa. Si el dispositivo { $device } sigue ocupado, desconéctalo y vuelve a conectarlo, y luego vuelve a intentarlo.
mtp-held-linux = Otro programa está usando el dispositivo { $device }: el administrador de archivos de tu escritorio lo abrió. Desmonta el dispositivo { $device } en el administrador de archivos y vuelve a intentarlo.
mtp-held-windows = Otro programa está usando el dispositivo { $device }. Cierra los otros programas que muestran el dispositivo { $device } y vuelve a intentarlo.
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = Este usuario no puede abrir el dispositivo { $device }. Instala el paquete de { -brand-name }, que agrega la regla que te permite abrirlo, y luego desconecta el dispositivo { $device } y vuelve a conectarlo.
mtp-refused = El dispositivo { $device } rechazó el cambio de { $file }. Desconéctalo, conéctalo de nuevo y vuelve a intentarlo.
mtp-full = El almacenamiento del dispositivo { $device } está lleno. Quita libros del dispositivo y vuelve a intentarlo.
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = El dispositivo { $device } no respondió como se esperaba. Desconéctalo, conéctalo de nuevo y vuelve a intentarlo.
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = { $file } cambió en el dispositivo { $device } después de que { -brand-name } lo leyera. { -brand-name } no lo modificó. Vuelve a sincronizar para leer el archivo nuevo.
# A write-back leaves a file out: the file left the device after Readwyn read it.
mtp-gone-file = { $file } ya no está en el dispositivo { $device }. { -brand-name } no lo escribió. Vuelve a sincronizar.
