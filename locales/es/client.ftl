## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = El servidor de { -brand-name } necesita { -brand-name }.app: macOS lo inicia desde el paquete de la app.
client-server-did-not-start = No se pudo iniciar el servidor de { -brand-name }. Vuelve a intentarlo.
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
client-bad-answer = { $name } envió una respuesta que esta versión de { -brand-name } no puede leer. Actualiza { -brand-name } en los dos dispositivos.
client-server-did-not-stop = No se pudo detener el servidor de { -brand-name }. Ciérralo desde el Monitor de Actividad.
client-server-switch-in-the-app = Activa o desactiva el servidor de { -brand-name } en { -brand-name }: readwyn-cli no tiene las bibliotecas.
client-choose-this-mac-for-server = { $system ->
    [mac] Para activar el servidor de { -brand-name }, elige Esta Mac en Mostrar bibliotecas de.
   *[other] Para activar el servidor de { -brand-name }, elige Este equipo en Mostrar bibliotecas de.
}
client-libraries-held = { $system ->
    [mac] Otro proceso está usando las bibliotecas de esta Mac.
   *[other] Otro proceso está usando las bibliotecas de este equipo.
}
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] Esta Mac
   *[other] Este equipo
}

### The connection to another Mac.

client-enter-address = { $system ->
    [mac] Escribe la dirección de la otra Mac.
   *[other] Escribe la dirección del otro equipo.
}
client-cant-reach = No se puede contactar con { $name }. Comprueba que { $name } esté encendido y vuelve a intentarlo.
client-cant-reach-address = No se puede contactar con { $address }. Comprueba que los dos dispositivos estén en la misma red y que el servidor de { -brand-name } esté activado allí.
client-not-readwyn = El dispositivo de { $address } no respondió como responde un servidor de { -brand-name }. Comprueba la dirección y vuelve a intentarlo.
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = { $path }: el socket pertenece a otro usuario
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = el otro dispositivo dejó de responder
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = Un cambio que espera al otro dispositivo viene de una versión más reciente de { -brand-name }. Actualiza { -brand-name } para enviarlo junto con los cambios que van después.
client-other-mac-unreachable = { $system ->
    [mac] No se puede contactar con la otra Mac. Comprueba que esté encendida y vuelve a intentarlo.
   *[other] No se puede contactar con el otro equipo. Comprueba que esté encendido y vuelve a intentarlo.
}
client-connect-first = { $system ->
    [mac] Primero conéctate a la otra Mac.
   *[other] Primero conéctate al otro equipo.
}
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] Esto lo responde esta Mac, no la Mac que tiene las bibliotecas. Vuelve a intentarlo.
   *[other] Esto lo responde este equipo, no el equipo que tiene las bibliotecas. Vuelve a intentarlo.
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] Esperando a que { $name } permita el acceso de esta Mac.
   *[other] Esperando a que { $name } permita el acceso de este equipo.
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] Se encontró { $name }. Primero tiene que conocer esta Mac.
   *[other] Se encontró { $name }. Primero tiene que conocer este equipo.
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
client-did-not-allow = { $name } no permitió el { $access }.
client-did-not-allow-this-mac = { $system ->
    [mac] { $name } no permitió el acceso de esta Mac.
   *[other] { $name } no permitió el acceso de este equipo.
}
client-removed-this-mac = { $system ->
    [mac] { $name } quitó esta Mac. Vuelve a vincularla.
   *[other] { $name } quitó este equipo. Vuelve a vincularlo.
}
client-not-the-paired = { $system ->
    [mac] Este no es el dispositivo { $name } con el que se vinculó esta Mac.
   *[other] Este no es el dispositivo { $name } con el que se vinculó este equipo.
}
client-not-the-asked = { $system ->
    [mac] Este no es el dispositivo { $name } con el que esta Mac solicitó vincularse. Comprueba la dirección y vuelve a intentar la vinculación.
   *[other] Este no es el dispositivo { $name } con el que este equipo solicitó vincularse. Comprueba la dirección y vuelve a intentar la vinculación.
}
client-code-not-right = El código no es correcto. Compruébalo en { $name }.
client-mac-paired = La Mac está vinculada.
client-forget-only-another-key = { $system ->
    [mac] Esta Mac solo puede olvidar un dispositivo que mostró otra clave.
   *[other] Este equipo solo puede olvidar un dispositivo que mostró otra clave.
}
client-no-access-request-here = { $system ->
    [mac] Las bibliotecas de esta Mac no necesitan una solicitud de acceso: esta Mac tiene todos los niveles.
   *[other] Las bibliotecas de este equipo no necesitan una solicitud de acceso: este equipo tiene todos los niveles.
}
client-guest-needs-read = { $system ->
    [mac] Esta Mac tiene el nivel Invitado en { $name }. Para esto se necesita el nivel Lectura.
   *[other] Este equipo tiene el nivel Invitado en { $name }. Para esto se necesita el nivel Lectura.
}

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] Los libros de esta Mac siempre están disponibles.
   *[other] Los libros de este equipo siempre están disponibles.
}
client-not-offline = Este libro no está disponible sin conexión. Se abre cuando su biblioteca vuelva a estar disponible.
client-book-not-open = El libro no está abierto. Vuelve a abrir el libro.
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = { $system ->
    [mac] No se puede restaurar el resaltado mientras no se pueda contactar con la otra Mac. Vuelve a intentarlo cuando esté disponible.
   *[other] No se puede restaurar el resaltado mientras no se pueda contactar con el otro equipo. Vuelve a intentarlo cuando esté disponible.
}
client-choose-calibre-folder = Elige la carpeta de la biblioteca de calibre.
# The folder of an import from calibre has no file.
client-folder-empty = La carpeta { $folder } está vacía
client-no-device = No hay ningún dispositivo conectado.
client-preview-out-of-date = Esta vista previa no está actualizada. Vuelve a abrir la sincronización.
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = No se subió la copia del dispositivo.
client-device-changed = El dispositivo cambió durante la sincronización. Vuelve a abrir la sincronización.
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it (`docs/security.md`).
client-device-link = Un archivo o una carpeta del dispositivo es un enlace a otro lugar. { -brand-name } no escribe a través de un enlace. Quita el enlace y vuelve a intentarlo.
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = { $system ->
    [mac] La otra Mac ya no tiene la copia del lector electrónico. Vuelve a intentarlo.
   *[other] El otro equipo ya no tiene la copia del lector electrónico. Vuelve a intentarlo.
}
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = El otro dispositivo no indicó una página web para permitir el acceso.
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title.
client-device-name-too-long = { $system ->
    [mac] El nombre de su archivo en el dispositivo es demasiado largo para una copia en la otra Mac, así que { -brand-name } deja el archivo como está. Para sincronizar todo el libro, conecta el dispositivo a la Mac de la biblioteca.
   *[other] El nombre de su archivo en el dispositivo es demasiado largo para una copia en el otro equipo, así que { -brand-name } deja el archivo como está. Para sincronizar todo el libro, conecta el dispositivo al equipo de la biblioteca.
}
