client-server-needs-app = El servidor de { -brand-name } necesita { -brand-name }.app: macOS lo inicia desde el paquete de la app.
client-server-did-not-start = No se pudo iniciar el servidor de { -brand-name }. Vuelve a intentarlo.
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
client-this-mac = { $system ->
    [mac] Esta Mac
   *[other] Este equipo
}

client-enter-address = { $system ->
    [mac] Escribe la dirección de la otra Mac.
   *[other] Escribe la dirección del otro equipo.
}
client-cant-reach = No se puede contactar con { $name }. Comprueba que { $name } esté encendido y vuelve a intentarlo.
client-cant-reach-address = No se puede contactar con { $address }. Comprueba que los dos dispositivos estén en la misma red y que el servidor de { -brand-name } esté activado allí.
client-not-readwyn = El dispositivo de { $address } no respondió como responde un servidor de { -brand-name }. Comprueba la dirección y vuelve a intentarlo.
client-socket-of-another-user = { $path }: el socket pertenece a otro usuario
client-stopped-answering = el otro dispositivo dejó de responder
client-queue-newer = Un cambio que espera al otro dispositivo viene de una versión más reciente de { -brand-name }. Actualiza { -brand-name } para enviarlo junto con los cambios que van después.
client-other-mac-unreachable = { $system ->
    [mac] No se puede contactar con la otra Mac. Comprueba que esté encendida y vuelve a intentarlo.
   *[other] No se puede contactar con el otro equipo. Comprueba que esté encendido y vuelve a intentarlo.
}
client-connect-first = { $system ->
    [mac] Primero conéctate a la otra Mac.
   *[other] Primero conéctate al otro equipo.
}
client-not-here = { $system ->
    [mac] Esto lo responde esta Mac, no la Mac que tiene las bibliotecas. Vuelve a intentarlo.
   *[other] Esto lo responde este equipo, no el equipo que tiene las bibliotecas. Vuelve a intentarlo.
}

client-waiting-to-allow = { $system ->
    [mac] Esperando a que { $name } permita el acceso de esta Mac.
   *[other] Esperando a que { $name } permita el acceso de este equipo.
}
client-needs-to-know = { $system ->
    [mac] Se encontró { $name }. Primero tiene que conocer esta Mac.
   *[other] Se encontró { $name }. Primero tiene que conocer este equipo.
}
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

client-books-always-available = { $system ->
    [mac] Los libros de esta Mac siempre están disponibles.
   *[other] Los libros de este equipo siempre están disponibles.
}
client-not-offline = Este libro no está disponible sin conexión. Se abre cuando su biblioteca vuelva a estar disponible.
client-book-not-open = El libro no está abierto. Vuelve a abrir el libro.
client-highlight-cannot-come-back = { $system ->
    [mac] No se puede restaurar el resaltado mientras no se pueda contactar con la otra Mac. Vuelve a intentarlo cuando esté disponible.
   *[other] No se puede restaurar el resaltado mientras no se pueda contactar con el otro equipo. Vuelve a intentarlo cuando esté disponible.
}
client-choose-calibre-folder = Elige la carpeta de la biblioteca de calibre.
client-folder-empty = La carpeta { $folder } está vacía
client-file-too-large = No se puede enviar “{ $name }” al otro dispositivo porque es demasiado grande: el límite es { $size } GB.
client-no-device = No hay ningún dispositivo conectado.
client-preview-out-of-date = Esta vista previa no está actualizada. Vuelve a abrir la sincronización.
client-copy-not-uploaded = No se subió la copia del dispositivo.
client-device-changed = El dispositivo cambió durante la sincronización. Vuelve a abrir la sincronización.
client-device-link = Un archivo o una carpeta del dispositivo es un enlace a otro lugar. { -brand-name } no escribe a través de un enlace. Quita el enlace y vuelve a intentarlo.
client-device-copy-gone = { $system ->
    [mac] La otra Mac ya no tiene la copia del lector electrónico. Vuelve a intentarlo.
   *[other] El otro equipo ya no tiene la copia del lector electrónico. Vuelve a intentarlo.
}
client-connect-page-not-web = El otro dispositivo no indicó una página web para permitir el acceso.
client-device-name-too-long = { $system ->
    [mac] El nombre de su archivo en el dispositivo es demasiado largo para una copia en la otra Mac, así que { -brand-name } deja el archivo como está. Para sincronizar todo el libro, conecta el dispositivo a la Mac de la biblioteca.
   *[other] El nombre de su archivo en el dispositivo es demasiado largo para una copia en el otro equipo, así que { -brand-name } deja el archivo como está. Para sincronizar todo el libro, conecta el dispositivo al equipo de la biblioteca.
}
