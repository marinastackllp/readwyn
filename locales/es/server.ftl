server-level-guest = Invitado
server-level-read = Lectura
server-level-admin = Administrador
server-level-guest-summary = Leer libros. No se guarda nada; cada libro se abre en privado.
server-level-read-summary = También guardar el progreso, los resaltados, las notas y Mis palabras, tener libros disponibles sin conexión y sincronizar un lector electrónico.
server-level-admin-summary = Todo, incluido agregar y quitar libros y editar detalles, bibliotecas y estos ajustes.
server-level-read-summary-spoken = Leer libros y guardar el progreso, los resaltados, las notas y Mis palabras, tener libros disponibles sin conexión y sincronizar un lector electrónico.
server-level-admin-caution = Solo para un dispositivo tuyo. Puede eliminar libros y bibliotecas de todos los dispositivos.
server-access = acceso de { $level }
server-ask-for = Solicitar { $access }…
server-ask-name-for = Solicitar { $access } a { $name }…
server-your-access-guest = Leer todos los libros en privado. No se guarda nada.
server-your-access-read = Leer, guardar tu punto de lectura, resaltar, tener libros disponibles sin conexión y sincronizar un lector electrónico.
server-your-access-admin = Todo, incluido agregar y quitar libros y editar detalles, bibliotecas y los ajustes del servidor.

server-key-unreadable = { -brand-name } no puede leer la clave guardada de este servidor, así que otros dispositivos no pueden conectarse. Puede que la haya guardado una versión más reciente de { -brand-name }, o la clave está dañada. { -brand-name } deja la clave como está.
server-key-not-stored = { -brand-name } no puede leer ni guardar la clave de este servidor, así que otros dispositivos no pueden conectarse. { $reason }
server-key-reset-reads = { -brand-name } ya puede leer la clave guardada de este servidor, así que no crea una clave nueva.
server-devices-connected = { $count ->
    [0] Ningún dispositivo conectado
    [one] 1 dispositivo conectado
    [many] { $count } de dispositivos conectados
   *[other] { $count } dispositivos conectados
}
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
server-part-spoken = { $part }.
server-listen-this-mac = { $system ->
    [mac] Solo esta Mac
   *[other] Solo este equipo
}
server-listen-all = Todas las redes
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

server-too-many-wrong-codes = Demasiados códigos incorrectos. Crea un código nuevo.
server-same-number = Permite el acceso solo si { $name } muestra el mismo número.
server-sent-nothing = { -brand-name } cerró la conexión sin enviarle nada.
server-pair-title-headless = Escribe el código que da { $name }
server-pair-title = Escribe el código que muestra { $name }
server-pair-hint-headless = En { $name }, ejecuta
server-pair-hint = En { $name }: Ajustes › Otros dispositivos › Vincular un dispositivo…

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
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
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
server-list-and = { $rest } y { $last }
server-pending-one = { $list } se envía a { $name } cuando vuelva a estar disponible.
server-pending-many = { $list } se envían a { $name } cuando vuelva a estar disponible.
server-offline-refused = { $more ->
    [0] { $name } no aceptó tus cambios sin conexión en { $title }. Muestra lo que tiene { $name }.
    [one] { $name } no aceptó tus cambios sin conexión en { $title } y 1 libro más. Muestran lo que tiene { $name }.
    [many] { $name } no aceptó tus cambios sin conexión en { $title } y { $more } de libros más. Muestran lo que tiene { $name }.
   *[other] { $name } no aceptó tus cambios sin conexión en { $title } y { $more } libros más. Muestran lo que tiene { $name }.
}
server-offline-refused-untitled = { $count ->
    [one] { $name } no aceptó tus cambios sin conexión en 1 libro. Muestra lo que tiene { $name }.
    [many] { $name } no aceptó tus cambios sin conexión en { $count } de libros. Muestran lo que tiene { $name }.
   *[other] { $name } no aceptó tus cambios sin conexión en { $count } libros. Muestran lo que tiene { $name }.
}
server-note-refused = { $name } no aceptó la nota que escribiste sin conexión en { $title }. Se queda aquí hasta que la copies o la cierres.
server-notes-refused = { $count ->
    [one] { $name } no aceptó 1 nota que escribiste sin conexión. Se queda aquí hasta que la copies o la cierres.
    [many] { $name } no aceptó { $count } de notas que escribiste sin conexión. Se quedan aquí hasta que las copies o las cierres.
   *[other] { $name } no aceptó { $count } notas que escribiste sin conexión. Se quedan aquí hasta que las copies o las cierres.
}
server-note-refused-copy = Copiar

server-this-mac = { $system ->
    [mac] Esta Mac
   *[other] Este equipo
}
server-not-offline = { $title } no está disponible sin conexión. Se abre cuando su biblioteca vuelva a estar disponible.
server-not-offline-untitled = Este libro no está disponible sin conexión. Se abre cuando su biblioteca vuelva a estar disponible.
server-waiting-for = Esperando a { $name }…
server-cant-reach = No se puede contactar con { $name }. Comprueba que { $name } esté encendido y vuelve a intentarlo.
server-connecting = Conectando

server-fallback-name = { $system ->
    [mac] Esta Mac
   *[other] Este equipo
}
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Otra copia de { -brand-name } está usando las bibliotecas de esta Mac.
   *[other] Otra copia de { -brand-name } está usando las bibliotecas de este equipo.
}
server-cannot-listen = El servidor de { -brand-name } no puede usar el puerto { $port }. Cierra el programa que lo usa o elige otro puerto.
server-catalogue-cannot-listen = El catálogo no puede usar el puerto { $port }. Cierra el programa que lo usa o elige otro puerto.
server-socket-folder-not-private = Una carpeta que { -brand-name } necesita está abierta a otro usuario de este equipo. Reinicia este equipo.
server-turn-on-to-connect = Activa el servidor de { -brand-name } para que otros dispositivos se puedan conectar.
server-sharing-paused = { $system ->
    [mac] El uso compartido está en pausa: esta Mac está en una red en la que no compartiste. Para vincular un dispositivo, primero haz clic en “Compartir en esta red” en Ajustes › Otros dispositivos.
   *[other] El uso compartido está en pausa: este equipo está en una red en la que no compartiste. Para vincular un dispositivo, primero haz clic en “Compartir en esta red” en Ajustes › Otros dispositivos.
}
server-not-the-command-host = Este proceso no es el proceso de comandos de readwyn-cli. Inicia readwyn-cli de nuevo y vuelve a intentarlo.
server-command-host-no-network = El proceso de comandos de readwyn-cli tiene ahora las bibliotecas: no abre ningún puerto de red. Abre { -brand-name } para activar el servidor de { -brand-name }.
server-port-range = El puerto debe estar entre 1 y 65535.
server-not-an-ip = { $ip } no es una dirección IP. Escribe una dirección como 192.168.1.20.
server-upload-interrupted = La subida se interrumpió. Vuelve a iniciarla.
server-too-many-uploads = Este dispositivo tiene { $count } subidas en curso. Espera a que se agreguen y luego envía más.
server-answer-not-sent = El servidor de { -brand-name } no pudo enviar su respuesta. Vuelve a intentarlo.
server-almost-out-of-space = { $name } casi no tiene espacio.
server-removed-this-mac = { $name } quitó este dispositivo.
server-stopped-sharing = { $name } dejó de compartir sus bibliotecas. Activa el servidor de { -brand-name } en { $name } y vuelve a intentarlo.
server-only-the-app = Solo la app de { $name } puede hacer esto.
server-app-has-every-level = La app de este dispositivo tiene todos los niveles.
server-level-too-low = Este dispositivo tiene el nivel { $level } en { $name }. Para esto se necesita el nivel { $needed }. Pide a { $name } el nivel { $needed }.
server-call-too-large = Este dispositivo tiene el nivel { $level } en { $name }. Una llamada en este nivel tiene como máximo { $size } MiB. Envía menos datos a la vez.
server-call-too-many-values = Esta llamada contiene demasiados valores para { $name }. Una llamada contiene como máximo { $count } valores. Envía menos valores a la vez.
server-other-version = Este dispositivo tiene otra versión de { -brand-name }.
server-call-unknown = { $name } tiene una versión anterior de { -brand-name } y no puede hacer esto. Actualiza { -brand-name } en { $name }.
server-device-name-too-long = El nombre de este dispositivo es demasiado largo. Dale un nombre más corto.
server-device-id-not-valid = El ID de este dispositivo no es válido. Vuelve a vincular este dispositivo.
server-other-macos-user = { $system ->
    [mac] Otro usuario de macOS no puede usar estas bibliotecas.
    [windows] Otro usuario de Windows no puede usar estas bibliotecas.
   *[other] Otro usuario de este equipo no puede usar estas bibliotecas.
}
server-must-pair-first = Este dispositivo debe vincularse primero.
server-code-not-right-headless = El código no es correcto. Vuelve a ejecutar ryn-server code en { $name }.
server-code-not-right = El código no es correcto. Compruébalo en { $name }.
server-no-code-headless = { $name } no tiene código de vinculación. Primero ejecuta ryn-server code allí.
server-no-code = { $name } no muestra ningún código de vinculación. Primero elige Vincular un dispositivo allí.
server-blocked-headless = Demasiados códigos incorrectos de este dispositivo. Vuelve a ejecutar ryn-server code en { $name }.
server-blocked = Demasiados códigos incorrectos de este dispositivo. Crea un código nuevo en { $name }.
server-key-did-not-match = La clave de este dispositivo no coincidió con el código. Crea un código nuevo y vuelve a intentar la vinculación.
server-key-not-valid = La clave de este dispositivo no es válida. Vuelve a vincular este dispositivo.
server-too-many-requests = { $name } tiene demasiadas solicitudes de vinculación. Vincula con un código.
server-request-waits = Otra solicitud de este dispositivo espera en { $name }. Primero respóndela allí.
server-request-not-open = La solicitud ya no está abierta. Haz una nueva solicitud.
server-request-changed = La solicitud cambió.
server-mac-not-paired = El dispositivo no está vinculado. Vincúlalo primero.
server-has-access-already = Este dispositivo ya tiene { $access }.
server-sync-not-previewed = Este dispositivo no hizo la vista previa de esta sincronización. Vuelve a abrir la sincronización.
server-only-files-it-sends = Este dispositivo solo puede usar los archivos que envía. No puede usar un archivo de { $name }.
server-device-of-another-mac = Un dispositivo funciona con el equipo al que está conectado. Este equipo no puede usar un dispositivo de { $name }.
server-device-copy-unknown = No se conoce esta copia del dispositivo.
server-file-does-not-exist = Este archivo ya no está en las bibliotecas. Sincroniza de nuevo y vuelve a intentarlo.
server-not-a-file-of-libraries = Este archivo no es un archivo de las bibliotecas, así que el servidor de { -brand-name } no lo envía.
server-not-a-plain-file-name = “{ $name }” no es un nombre de archivo simple. Usa un nombre sin carpeta.
server-file-name-too-long = El nombre de archivo “{ $name }” es demasiado largo. Dale al archivo un nombre más corto y vuelve a intentarlo.
server-upload-folder-not-valid = La carpeta de subida de esta solicitud no es válida. Vuelve a intentarlo.

server-reader-app-needs-name = Ponle un nombre a la app de lectura.
server-reader-app-removed = Se quitó esta app de lectura.
server-catalogue-not-found = Esta página no está en el catálogo. Vuelve al inicio del catálogo.
server-catalogue-could-not-answer = El catálogo no pudo responder a esta solicitud. Vuelve a intentarlo.
server-catalogue-no-page = Esta página no está en el catálogo. Vuelve al inicio del catálogo.
server-catalogue-sign-in = Este catálogo necesita el nombre de usuario y la contraseña de una app de lectura. Se crean en { -brand-name } › Ajustes › Otros dispositivos › Apps de lectura.
server-catalogue-too-many = Demasiadas conexiones. Vuelve a intentarlo más tarde.
server-catalogue-bad-request = El catálogo no conoce esta solicitud. Vuelve al inicio del catálogo.
server-catalogue-moved = El catálogo se movió. Vuelve a conectarte.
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
server-catalogue-all-summary = { $books }, por título.
server-catalogue-search = Búsqueda: { $words }
server-catalogue-search-library = Buscar en { $library } de { $name }
server-catalogue-by-author = Por autor
server-catalogue-by-author-summary = Los libros de cada autor.
server-catalogue-by-series = Por serie
server-catalogue-by-series-summary = Los libros de cada serie, en su orden.
server-catalogue-by-shelf = Por estante
server-catalogue-by-shelf-summary = Los libros de cada estante.
server-catalogue-series-book = { $series }, libro { $number }
server-catalogue-epub3 = EPUB 3
server-catalogue-original = { $format } (original)
server-showing-this-device-libraries = { $system ->
    [mac] Mostrando las bibliotecas de esta Mac.
   *[other] Mostrando las bibliotecas de este equipo.
}
server-code-not-made = No se creó el código. { $reason }
server-connection-not-changed = No se cambió la conexión. { $reason }
server-not-connected = { -brand-name } no se conectó. { $reason }
server-not-loaded = { -brand-name } no pudo comprobar la conexión. { $reason }
server-request-not-answered = No se respondió a la solicitud. { $reason }
server-request-not-sent = No se envió la solicitud. { $reason }
