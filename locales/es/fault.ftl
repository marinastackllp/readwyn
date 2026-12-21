## The faults of the computer: crates/ryn-api/src/fault.rs. A toast, a sheet, a report, or
## the state of a sync or a download shows each message (docs/storage.md, "Faults of the
## computer").

### A disk, a folder, or a file.

fault-disk-full = El disco está lleno. Libera espacio en el disco y vuelve a intentarlo.
fault-disk-error = El disco no pudo leer ni escribir un archivo. Comprueba el disco y vuelve a intentarlo.
fault-no-access = { -brand-name } no tiene permiso para cambiar un archivo o una carpeta que necesita. Da acceso a { -brand-name } y vuelve a intentarlo.
fault-read-only = El disco es de solo lectura, así que { -brand-name } no puede guardar en él. Haz que se pueda escribir en el disco y vuelve a intentarlo.
fault-folder-gone = Falta una carpeta que { -brand-name } necesita. Conecta de nuevo su disco o devuelve la carpeta a su lugar, y vuelve a intentarlo.
fault-file-gone = Falta un archivo que { -brand-name } necesita. Devuelve el archivo a su lugar y vuelve a intentarlo.
fault-file-in-use = Otro programa usa un archivo que { -brand-name } necesita. Cierra ese programa y vuelve a intentarlo.
fault-low-memory = No hay memoria suficiente. Sal de otras apps y vuelve a intentarlo.

### The network.

fault-network-lost = Se perdió la conexión. Vuelve a intentarlo cuando la conexión funcione.
fault-network-slow = La conexión es demasiado lenta. Vuelve a intentarlo más tarde.
fault-network-offline = { $system ->
    [mac] Esta Mac no está conectada a internet. Conéctate a internet y vuelve a intentarlo.
   *[other] Este equipo no está conectado a internet. Conéctate a internet y vuelve a intentarlo.
}
fault-network-portal = La red pide iniciar sesión. Inicia sesión en la red en un navegador y vuelve a intentarlo.

### An e-reader.

fault-device-gone = Se desconectó el lector electrónico. Conéctalo de nuevo y vuelve a intentarlo.
fault-device-read-only = El lector electrónico es de solo lectura, así que { -brand-name } no puede guardar en él. Haz que se pueda escribir en el lector electrónico y vuelve a intentarlo.
