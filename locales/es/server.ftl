## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = Invitado
server-level-read = Lectura
server-level-admin = Administrador
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = Leer libros. No se guarda nada; cada libro se abre en privado.
server-level-read-summary = También guardar el progreso, los resaltados, las notas y Mis palabras, tener libros disponibles sin conexión y sincronizar un Kobo.
server-level-admin-summary = Todo, incluido agregar y quitar libros y editar detalles, bibliotecas y estos ajustes.
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = Leer libros y guardar el progreso, los resaltados, las notas y Mis palabras, tener libros disponibles sin conexión y sincronizar un Kobo.
# The warning under the level Admin in the level menu.
server-level-admin-caution = Solo para un dispositivo tuyo. Puede eliminar libros y bibliotecas de todos los dispositivos.
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = acceso de { $level }
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = Solicitar { $access }…
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = Solicitar { $access } a { $name }…
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = Leer todos los libros en privado. No se guarda nada.
server-your-access-read = Leer, guardar tu punto de lectura, resaltar, tener libros disponibles sin conexión y sincronizar un Kobo.
server-your-access-admin = Todo, incluido agregar y quitar libros y editar detalles, bibliotecas y los ajustes del servidor.

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = { -brand-name } no puede leer la clave guardada de este servidor, así que otros dispositivos no pueden conectarse. Puede que la haya guardado una versión más reciente de { -brand-name }, o la clave está dañada. { -brand-name } deja la clave como está.
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = { -brand-name } ya puede leer la clave guardada de este servidor, así que no crea una clave nueva.
server-devices-connected = { $count ->
    [0] Ningún dispositivo conectado
    [one] 1 dispositivo conectado
    [many] { $count } de dispositivos conectados
   *[other] { $count } dispositivos conectados
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
server-requests = { $count ->
    [one] 1 solicita conectarse
    [many] { $count } solicitan conectarse
   *[other] { $count } solicitan conectarse
}
server-access-requests = { $count ->
    [one] 1 solicita más acceso
    [many] { $count } solicitan más acceso
   *[other] { $count } solicitan más acceso
}
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
server-requests-spoken = { $count ->
    [one] 1 dispositivo solicita conectarse
    [many] { $count } de dispositivos solicitan conectarse
   *[other] { $count } dispositivos solicitan conectarse
}
server-access-requests-spoken = { $count ->
    [one] 1 dispositivo solicita más acceso
    [many] { $count } de dispositivos solicitan más acceso
   *[other] { $count } dispositivos solicitan más acceso
}
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }.
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] Solo esta Mac
   *[other] Solo este equipo
}
server-listen-all = Todas las redes
# The warning under "Network" while other computers can reach the server.
server-listen-warning-all = { $system ->
    [mac] Cualquier dispositivo de tus redes puede contactar con esta Mac. Solo los dispositivos vinculados pueden abrir las bibliotecas.
   *[other] Cualquier dispositivo de tus redes puede contactar con este equipo. Solo los dispositivos vinculados pueden abrir las bibliotecas.
}
server-listen-warning-network = { $system ->
    [mac] Cualquier dispositivo de tu red { $network } puede contactar con esta Mac. Solo los dispositivos vinculados pueden abrir las bibliotecas.
   *[other] Cualquier dispositivo de tu red { $network } puede contactar con este equipo. Solo los dispositivos vinculados pueden abrir las bibliotecas.
}
server-listen-warning-address = { $system ->
    [mac] Cualquier dispositivo de la red de { $address } puede contactar con esta Mac. Solo los dispositivos vinculados pueden abrir las bibliotecas.
   *[other] Cualquier dispositivo de la red de { $address } puede contactar con este equipo. Solo los dispositivos vinculados pueden abrir las bibliotecas.
}

### Pairing.

server-too-many-wrong-codes = Demasiados códigos incorrectos. Crea un código nuevo.
# The check of a pairing number before Allow.
server-same-number = Permite el acceso solo si { $name } muestra el mismo número.
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = { -brand-name } cerró la conexión sin enviarle nada.
# The heading of the code entry.
server-pair-title-headless = Escribe el código que da { $name }
server-pair-title = Escribe el código que muestra { $name }
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = En { $name }, ejecuta
server-pair-hint = En { $name }: Ajustes › Otros dispositivos › Vincular un dispositivo…

### The books and the changes on this computer.

server-offline-books = { $count ->
    [0] { $system ->
        [mac] Ningún libro conservado en esta Mac
       *[other] Ningún libro conservado en este equipo
    }
    [one] { $system ->
        [mac] 1 libro conservado en esta Mac · { $size }
       *[other] 1 libro conservado en este equipo · { $size }
    }
    [many] { $system ->
        [mac] { $count } de libros conservados en esta Mac · { $size }
       *[other] { $count } de libros conservados en este equipo · { $size }
    }
   *[other] { $system ->
        [mac] { $count } libros conservados en esta Mac · { $size }
       *[other] { $count } libros conservados en este equipo · { $size }
    }
}
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
server-pending-books = { $count ->
    [one] El progreso de 1 libro
    [many] El progreso de { $count } de libros
   *[other] El progreso de { $count } libros
}
server-pending-highlights = { $count ->
    [one] 1 resaltado
    [many] { $count } de resaltados
   *[other] { $count } resaltados
}
server-pending-bookmarks = { $count ->
    [one] 1 marcador
    [many] { $count } de marcadores
   *[other] { $count } marcadores
}
server-pending-words = { $count ->
    [one] 1 palabra guardada
    [many] { $count } de palabras guardadas
   *[other] { $count } palabras guardadas
}
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest } y { $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = { $list } se envía a { $name } cuando vuelva a estar disponible.
server-pending-many = { $list } se envían a { $name } cuando vuelva a estar disponible.
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] { $name } no aceptó tus cambios sin conexión en { $title }. Muestra lo que tiene { $name }.
    [one] { $name } no aceptó tus cambios sin conexión en { $title } y 1 libro más. Muestran lo que tiene { $name }.
    [many] { $name } no aceptó tus cambios sin conexión en { $title } y { $more } de libros más. Muestran lo que tiene { $name }.
   *[other] { $name } no aceptó tus cambios sin conexión en { $title } y { $more } libros más. Muestran lo que tiene { $name }.
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
    [one] { $name } no aceptó tus cambios sin conexión en 1 libro. Muestra lo que tiene { $name }.
    [many] { $name } no aceptó tus cambios sin conexión en { $count } de libros. Muestran lo que tiene { $name }.
   *[other] { $name } no aceptó tus cambios sin conexión en { $count } libros. Muestran lo que tiene { $name }.
}

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] Esta Mac
   *[other] Este equipo
}
# The toast of a book that is not available offline.
server-not-offline = { $title } no está disponible sin conexión. Se abre cuando su biblioteca vuelva a estar disponible.
# The same toast for a book without a known title.
server-not-offline-untitled = Este libro no está disponible sin conexión. Se abre cuando su biblioteca vuelva a estar disponible.
# The button of a request to the other Mac while the request waits.
server-waiting-for = Esperando a { $name }…
# The error of Try Again.
server-cant-reach = No se puede contactar con { $name }. Comprueba que { $name } esté encendido y vuelve a intentarlo.
# The status while the app connects again.
server-connecting = Conectando

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] Esta Mac
   *[other] Este equipo
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Otro proceso tiene abiertas las bibliotecas de esta Mac.
   *[other] Otro proceso tiene abiertas las bibliotecas de este equipo.
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = El servidor de { -brand-name } no puede usar el puerto { $port }. Cierra el programa que lo usa o elige otro puerto.
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = El catálogo no puede usar el puerto { $port }. Cierra el programa que lo usa o elige otro puerto.
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = Una carpeta que { -brand-name } necesita está abierta a otro usuario de este equipo. Reinicia este equipo.
server-turn-on-to-connect = Activa el servidor de { -brand-name } para que otros dispositivos se puedan conectar.
server-not-the-command-host = Este proceso no es el proceso de comandos de readwyn-cli. Inicia readwyn-cli de nuevo y vuelve a intentarlo.
server-command-host-no-network = El proceso de comandos de readwyn-cli tiene ahora las bibliotecas: no abre ningún puerto de red. Abre { -brand-name } para activar el servidor de { -brand-name }.
server-port-range = El puerto debe estar entre 1 y 65535.
server-not-an-ip = { $ip } no es una dirección IP. Escribe una dirección como 192.168.1.20.
server-upload-interrupted = La subida se interrumpió. Vuelve a iniciarla.
server-too-many-uploads = Esta Mac tiene { $count } subidas en curso. Espera a que se agreguen y luego envía más.
server-answer-not-sent = El servidor de { -brand-name } no pudo enviar su respuesta. Vuelve a intentarlo.
server-almost-out-of-space = { $name } casi no tiene espacio.
server-removed-this-mac = { $name } quitó esta Mac.
server-stopped-sharing = { $name } dejó de compartir sus bibliotecas. Activa el servidor de { -brand-name } en { $name } y vuelve a intentarlo.
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = Solo la app de { $name } puede hacer esto.
server-app-has-every-level = La app de esta Mac tiene todos los niveles.
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = Esta Mac tiene el nivel { $level } en { $name }. Para esto se necesita el nivel { $needed }. Pide a { $name } el nivel { $needed }.
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = Esta Mac tiene el nivel { $level } en { $name }. Una llamada en este nivel tiene como máximo { $size } MiB. Envía menos datos a la vez.
server-call-too-many-values = Esta llamada contiene demasiados valores para { $name }. Una llamada contiene como máximo { $count } valores. Envía menos valores a la vez.
server-other-version = Esta Mac tiene otra versión de { -brand-name }.
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = { $name } tiene una versión anterior de { -brand-name } y no puede hacer esto. Actualiza { -brand-name } en { $name }.
server-device-name-too-long = El nombre de este dispositivo es demasiado largo. Dale un nombre más corto.
server-device-id-not-valid = El ID de este dispositivo no es válido. Vuelve a vincular este dispositivo.
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] Otro usuario de macOS no puede usar estas bibliotecas.
    [windows] Otro usuario de Windows no puede usar estas bibliotecas.
   *[other] Otro usuario de este equipo no puede usar estas bibliotecas.
}
server-must-pair-first = Esta Mac debe vincularse primero.
server-code-not-right-headless = El código no es correcto. Vuelve a ejecutar ryn-server code en { $name }.
server-code-not-right = El código no es correcto. Compruébalo en { $name }.
server-no-code-headless = { $name } no tiene código de vinculación. Primero ejecuta ryn-server code allí.
server-no-code = { $name } no muestra ningún código de vinculación. Primero elige Vincular un dispositivo allí.
server-blocked-headless = Demasiados códigos incorrectos de esta Mac. Vuelve a ejecutar ryn-server code en { $name }.
server-blocked = Demasiados códigos incorrectos de esta Mac. Crea un código nuevo en { $name }.
server-key-did-not-match = La clave de esta Mac no coincidió con el código. Crea un código nuevo y vuelve a intentar la vinculación.
server-key-not-valid = La clave de esta Mac no es válida. Vuelve a vincular esta Mac.
server-too-many-requests = { $name } tiene demasiadas solicitudes de vinculación. Vincula con un código.
server-request-waits = Otra solicitud de esta Mac espera en { $name }. Primero respóndela allí.
server-request-not-open = La solicitud ya no está abierta. Haz una nueva solicitud.
server-request-changed = La solicitud cambió.
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = { $system ->
    [mac] La Mac no está vinculada. Vincúlala primero.
   *[other] El equipo no está vinculado. Vincúlalo primero.
}
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = Esta Mac ya tiene { $access }.
server-sync-not-previewed = Esta Mac no hizo la vista previa de esta sincronización. Vuelve a abrir la sincronización.
server-only-files-it-sends = Esta Mac solo puede usar los archivos que envía. No puede usar un archivo de { $name }.
server-device-of-another-mac = Un dispositivo funciona con el equipo al que está conectado. Esta Mac no puede usar un dispositivo de { $name }.
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = No se conoce esta copia del dispositivo.
server-file-does-not-exist = Este archivo ya no está en las bibliotecas. Sincroniza de nuevo y vuelve a intentarlo.
server-not-a-file-of-libraries = Este archivo no es un archivo de las bibliotecas, así que el servidor de { -brand-name } no lo envía.
server-not-a-plain-file-name = “{ $name }” no es un nombre de archivo simple. Usa un nombre sin carpeta.
server-upload-folder-not-valid = La carpeta de subida de esta solicitud no es válida. Vuelve a intentarlo.

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = Ponle un nombre a la app de lectura.
server-reader-app-removed = Se quitó esta app de lectura.
server-catalogue-not-found = Esta página no está en el catálogo. Vuelve al inicio del catálogo.
server-catalogue-could-not-answer = El catálogo no pudo responder a esta solicitud. Vuelve a intentarlo.
server-catalogue-no-page = Esta página no está en el catálogo. Vuelve al inicio del catálogo.
server-catalogue-sign-in = Este catálogo necesita el nombre de usuario y la contraseña de una app de lectura. Se crean en { -brand-name } › Ajustes › Otros dispositivos › Apps de lectura.
server-catalogue-too-many = Demasiadas conexiones. Vuelve a intentarlo más tarde.
server-catalogue-bad-request = El catálogo no conoce esta solicitud. Vuelve al inicio del catálogo.
server-catalogue-moved = El catálogo se movió. Vuelve a conectarte.
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
server-catalogue-other-name = { $system ->
    [mac] Esta Mac no ofrece el catálogo con este nombre. Usa su dirección o agrega el nombre en { -brand-name } › Ajustes › Otros dispositivos › Apps de lectura › Otros nombres.
   *[other] Este equipo no ofrece el catálogo con este nombre. Usa su dirección o agrega el nombre en { -brand-name } › Ajustes › Otros dispositivos › Apps de lectura › Otros nombres.
}
server-catalogue-name-bad = “{ $name }” no es un nombre de equipo. Un nombre tiene letras, dígitos y guiones, con puntos entre sus partes, por ejemplo mac.home.
server-catalogue-names-too-many = La lista admite como máximo { $count } nombres.
server-catalogue-off = El catálogo está desactivado.
server-catalogue-read-only = El catálogo es de solo lectura.
server-catalogue-other-site = El catálogo responde a apps de lectura, no a las páginas de un sitio web.
server-catalogue-books = { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}
server-catalogue-recent = Agregados recientemente
server-catalogue-recent-summary = Los últimos libros agregados.
server-catalogue-reading = Leyendo ahora
server-catalogue-all = Todos los libros
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }, por título.
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = Búsqueda: { $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = Buscar en { $library } de { $name }
server-catalogue-by-author = Por autor
server-catalogue-by-author-summary = Los libros de cada autor.
server-catalogue-by-series = Por serie
server-catalogue-by-series-summary = Los libros de cada serie, en su orden.
server-catalogue-by-shelf = Por estante
server-catalogue-by-shelf-summary = Los libros de cada estante.
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }, libro { $number }
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format } (original)
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] Mostrando las bibliotecas de esta Mac.
   *[other] Mostrando las bibliotecas de este equipo.
}
