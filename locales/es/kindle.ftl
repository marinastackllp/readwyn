## The messages of a Kindle: crates/ryn-kindle. The sheet of a sync, the facts of the
## device in Settings › Devices, and a toast show them (the boards Device*.dc.html and
## Sync*.dc.html of design/quire/).

### Collections of a classic Kindle.

# The title of the notice of a review with collection changes.
kindle-restart-title = Reinicia el Kindle para ver las colecciones
kindle-restart-steps = Después de aplicar los cambios, expulsa el Kindle y desenchúfalo. En el Kindle, presiona Inicio y luego Menú, elige Configuración, vuelve a presionar Menú y elige Reiniciar. El botón de encendido no las carga. { -brand-name } primero hace una copia de seguridad del archivo de colecciones anterior.
# The toast after a sync that wrote collections.
kindle-restart-toast = Reinicia el Kindle para ver las colecciones.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collection-form = Una colección del archivo del Kindle tiene una estructura que { -brand-name } no cambia.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collections-form = El archivo de colecciones del Kindle tiene una estructura que { -brand-name } no cambia.
kindle-collections-classic-only = Solo el firmware 1 a 4 de Kindle guarda las colecciones en un archivo.
kindle-collections-unreadable = No se puede leer el archivo de colecciones del Kindle: no es un archivo normal o es demasiado grande. { -brand-name } deja las colecciones como están.
kindle-collections-book-missing = { $path }: el archivo del libro no está en el Kindle
# After the write, the app reads the collections file again, and the file does not show
# the new collections. The app puts the old file back.
kindle-collections-not-back = Las colecciones no aparecieron al volver a leer el archivo, así que se restauró el archivo anterior. Vuelve a sincronizar.

### What a Kindle lacks: the reason of each part of e-reader support.

kindle-lacks-model = Un Kindle solo indica su modelo en el número de serie, que { -brand-name } no lee.
kindle-lacks-firmware = Este Kindle no escribe la versión de su firmware en su almacenamiento.
kindle-lacks-status = Un Kindle no guarda ningún estado de lectura en los archivos a los que { -brand-name } puede acceder por USB.
kindle-lacks-rating = Un Kindle no guarda ninguna valoración en su almacenamiento.
kindle-lacks-time = Un Kindle no guarda el tiempo de lectura en su almacenamiento.
kindle-lacks-colours = Los resaltados de Kindle no tienen ningún color que { -brand-name } pueda leer. Llegan en amarillo y se conserva el color que se establezca en { -brand-name }.
kindle-lacks-modern-colours = Un Kindle guarda el color de un resaltado a partir del software 5.18.1. Los resaltados amarillos, rosas, azules y verdes llegan con su color. Los demás resaltados llegan en amarillo, el color establecido en { -brand-name } se conserva y no se envía ningún color al Kindle.
kindle-lacks-classic-highlights = El archivo de anotaciones del firmware 1 a 4 de Kindle no tiene una descripción pública de cómo agregar un registro, y un archivo dañado pierde las notas propias del Kindle.
kindle-lacks-classic-words = El firmware 1 a 4 de Kindle no tiene Generador de vocabulario.
kindle-lacks-unknown = Este Kindle aún no abrió ningún libro, así que { -brand-name } no puede saber qué archivos guarda.
kindle-lacks-modern-highlights = Las posiciones del firmware 5 de Kindle en los libros MOBI no tienen una descripción pública, y el Kindle envía sus propias anotaciones a Amazon.
kindle-lacks-modern-words = El Generador de vocabulario del Kindle no tiene una descripción pública de cómo agregar una palabra.
kindle-lacks-modern-collections = A partir del firmware 5, Kindle guarda las colecciones en su propia base de datos, que el modo USB no muestra.
kindle-lacks-modern-progress = La posición de la última lectura del firmware 5 de Kindle en un libro MOBI no tiene una descripción pública.
# A Kindle that connects over MTP (USB on Kindles of 2024 and later) and hides the folder
# system/ from the computer: firmware 5.16.3 and 5.17.1 and later.
kindle-mtp-lacks-firmware = Este Kindle oculta su carpeta del sistema por USB (MTP), y la versión del firmware está en esa carpeta.
kindle-mtp-lacks-words = Este Kindle oculta su carpeta del sistema por USB (MTP), y el Generador de vocabulario está en esa carpeta.

### The reading position of a book on a classic Kindle.

kindle-book-not-there = El archivo del libro no está en el Kindle. Vuelve a enviar el libro.
kindle-no-position = El Kindle no guarda ninguna posición para un libro en este formato.
kindle-not-opened = El Kindle aún no abrió este libro. Ábrelo una vez en el Kindle.
kindle-file-unreadable = No se puede leer el archivo del Kindle de este libro. { -brand-name } lo deja como está.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-file-form = El archivo del Kindle de este libro tiene una estructura que { -brand-name } no cambia.
kindle-position-unreadable = { $path }: no se puede leer el archivo del Kindle de este libro
# After the write, the app reads the file again, and the file does not show the new
# position. The app puts the old file back.
kindle-position-not-back = { $path }: la posición no aparece al volver a leer el archivo; se restauró el archivo anterior
