<div align="center">
  <img src=".github/icon.svg" alt="Trasluz" width="96">
  <h1>Trasluz</h1>
  <p><strong>Tu fondo se ve a través de todo.</strong></p>
  <p>El aspecto de macOS 27 Golden Gate para Arch, Ubuntu y Debian con GNOME: escritorio, Notes, Chrome y los atajos de cada día.</p>
  <p><sub>Antes se llamaba Bisel. <a href="#si-vienes-de-bisel">Mira qué cambia para ti.</a></sub></p>

  <p>
    <a href="https://github.com/eyverode/trasluz/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/trasluz?style=flat-square&color=8a5fd0" alt="Última versión"></a>
    <a href="https://github.com/eyverode/trasluz/releases"><img src="https://img.shields.io/github/downloads/eyverode/trasluz/total?style=flat-square&color=8a5fd0" alt="Descargas"></a>
    <img src="https://img.shields.io/badge/platform-Arch%20%7C%20Ubuntu%20%7C%20Debian-333?style=flat-square" alt="Plataformas">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/trasluz?style=flat-square&color=333" alt="Licencia: MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/trasluz/">Web</a> ·
    <a href="https://eyver.top/trasluz/#film">Ver el video</a> ·
    <a href="#instalación">Instalación</a> ·
    <a href="#funciones">Funciones</a> ·
    <a href="#uso">Uso</a> ·
    <a href="#compatibilidad">Compatibilidad</a> ·
    <a href="#volver-atrás">Volver atrás</a> ·
    <a href="https://github.com/eyverode/trasluz/issues">Problemas</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · Español · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Trasluz. Tu fondo se ve a través de todo: el aspecto de macOS para Arch, Ubuntu y Debian" width="100%">
</p>

https://github.com/user-attachments/assets/79842950-6ca3-4a97-b748-3645e1483200

## Por qué Trasluz

Dar a GNOME el aspecto de un Mac a mano obliga a reunir un tema, iconos, punteros, tipografías y muchas extensiones, cada una de su página y para su versión de GNOME. Aquí es una línea, y otra lo devuelve todo a como estaba.

| | Trasluz | A mano |
| --- | --- | --- |
| Instalar | **Una línea en la terminal** | Tema, iconos, punteros, tipografías y cada extensión, de uno en uno |
| Tu versión de GNOME | **Elige lo que funciona, de la 42 a la 51** | Compruebas cada extensión |
| Actualizar | **Una línea, y conserva lo que cambiaste** | Cada parte por su lado |
| Volver atrás | **Una línea, a los ajustes de antes** | Lo que te acordaste de guardar |
| Notas, editor de fotos y barra de recorte | **Incluidos** | No vienen en un tema |
| Elegir cada pieza | Opciones del tema, y lo que quitas no vuelve | **Lo que tú quieras** |

<sub>La primera vez, el instalador copia además todo el sistema con Timeshift, si cabe en el disco. Lo que recibe cada sistema está en [Compatibilidad](#compatibilidad).</sub>

## Contenido

- [Por qué Trasluz](#por-qué-trasluz)
- [Funciones](#funciones)
- [Demostración](#demostración)
- [Capturas](#capturas)
- [Instalación](#instalación)
- [Uso](#uso)
- [Actualizar](#actualizar)
- [Compatibilidad](#compatibilidad)
- [Volver atrás](#volver-atrás)
- [Compilar desde el código](#compilar-desde-el-código)
- [Notas](#notas)
- [Contribuir](#contribuir)
- [Licencia](#licencia)
- [Agradecimientos](#agradecimientos)
- [Historial de estrellas](#historial-de-estrellas)

## Funciones

| Parte | Lo que queda |
|---|---|
| Aspecto | Tema MacTahoe para la shell y GTK, los iconos y carpetas de macOS 27, claros y oscuros, los punteros de macOS 27, SF Pro y SF Mono, y acento azul. Claro y oscuro siguen el interruptor Estilo oscuro y se funden en toda la pantalla |
| Fondo | Dos fondos propios, Golden Gate e Iridescence, cada uno claro y oscuro |
| Firefox | La barra redondeada, las pestañas y los menús de macOS 27, con los tres botones de la ventana a la izquierda |
| Barra superior | Menú del sistema y menús de la aplicación a la izquierda, reloj y avisos a la derecha, menús de vidrio. Su texto pasa a negro sobre un fondo claro |
| Centro de control | Los ajustes rápidos ordenados como el Centro de control de macOS. Cada interruptor es una sola pastilla, entera azul mientras está activo: su flecha abre el menú y el resto lo activa o desactiva |
| Dock | Animado, con Archivos, Notes, Chrome, Terminal, Descargas, Papelera y la cuadrícula de aplicaciones |
| Widgets | Calendario, reloj, batería y tiempo en el escritorio, que se vuelven de vidrio mientras trabajas en una ventana. El tiempo aparece cuando GNOME Meteo tiene una ciudad. Arrástralos por la pantalla principal: cada uno ocupa el sitio más cercano de una cuadrícula y ahí se queda. Con el clic derecho se quitan |
| Iconos del escritorio | Los archivos de tu carpeta Escritorio y tus discos, desde arriba a la derecha. Mantén pulsado el botón y arrastra para seleccionar varios. En Arch, el instalador añade la extensión que los muestra |
| Aplicaciones | Archivos, Configuración, Monitor del sistema y las demás ventanas GTK 4 con las formas y los colores de macOS 27 y la barra lateral translúcida, en claro y oscuro. Todos los diálogos, de las aplicaciones y del sistema, son una hoja de vidrio con cápsulas: la respuesta principal en azul y la que borra en rojo. Las preferencias de la terminal tienen una barra para su opacidad. También se instala VLC |
| Ventanas | Botones a la izquierda, también en Telegram, que dibuja su propia barra, esquinas redondeadas en todas las aplicaciones, efecto lámpara al minimizar, Mission Control, carrusel de ventanas con <kbd>Alt</kbd>+<kbd>Tab</kbd> y buscador con <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>Espacio</kbd> |
| Pantalla de bloqueo | Desde GNOME 46, <kbd>Super</kbd>+<kbd>L</kbd> muestra la fecha y la hora arriba, y tu foto y la contraseña abajo, sobre tu fondo. La contraseña la sigue pidiendo GNOME: no cambian ni ella ni el tiempo de espera |
| Terminal | En Arch, Console recibe lo mejor de Windows Terminal: pestañas con nombre y color, paneles, paleta de comandos, un teclado para todos los paneles y pestañas cerradas que vuelven. |
| Además | Historial del portapapeles, diseños de ventanas, conexión con el teléfono, desplazamiento con la rueda y documentos nuevos desde Archivos |
| También | Pantalla de inicio de sesión, aplicaciones Flatpak, la terminal y el volumen en la esquina superior derecha; la barra espaciadora previsualiza un archivo. Todas las variantes del tema están en Retoques |

### Notes

Una aplicación de notas propia, rediseñada al estilo de Notas de macOS. Se abre donde la dejaste, incluso tras un cierre inesperado, y nunca pregunta si quieres guardar. Carpetas, etiquetas, listas de tareas, tablas, imágenes, dibujo con pluma, lápiz, marcador y borrador, búsqueda y archivos `.txt`, que se abren en ella y no en el editor de texto del sistema. Arrastra cualquier sitio vacío fuera de la nota para mover la ventana. Todo se queda en tu equipo.

<p align="center">
  <img src=".github/shots/notes.gif" alt="Dos notas escritas, cada una en su pestaña" width="100%">
</p>

### Photos

Las imágenes (JPEG, PNG, WebP, BMP y TIFF) se abren en Photos con doble clic. Si prefieres otro visor, elígelo en *Abrir con…* de Archivos: las actualizaciones lo respetan. Los GIF se siguen abriendo con el visor que tenías, porque Photos solo muestra su primer cuadro.

En Photos puedes recortar, enderezar y girar la imagen, ajustar su luz y su color, ponerle un filtro, dibujar encima, quitar objetos, desenfocar o cambiar el fondo o añadir una luz. Quitar objetos, el fondo y las luces usan modelos de IA que funcionan en tu equipo: la primera vez pregunta antes de descargarlos y dice cuánto ocupan, y tus imágenes nunca salen de él. *Volver al original* recupera la imagen de antes, incluso después de guardar.

*Formato* la guarda como JPEG, PNG, WebP, TIFF o BMP junto al original, que se queda como está. En Archivos, *Convertir a* hace lo mismo sin abrir nada, con varios archivos a la vez, y también con videos (MP4, MOV, MKV, WebM o solo su sonido en MP3) y con audios (MP3, M4A, WAV, FLAC, OGG). Un video que ya sirve para el formato nuevo se copia sin perder calidad, en segundos; los demás se codifican de nuevo, con una barra de progreso y un botón para cancelar. Lo transparente queda blanco en JPEG y BMP, y de una imagen animada solo se convierte el primer cuadro.

<p align="center">
  <img src=".github/shots/convert.gif" alt="Tres imágenes elegidas y convertidas a JPEG desde el menú de Archivos" width="100%">
</p>

<p align="center">
  <img src=".github/shots/photos.gif" alt="Rodear la cucharilla de una foto para quitarla, y después un filtro" width="100%">
</p>

### Chrome

En PC de 64 bits (amd64), Trasluz instala Google Chrome desde el repositorio firmado de Google, lo deja como navegador predeterminado y le da colores al estilo de Safari a través del tema GTK, en claro y oscuro. No toca tus perfiles de Chrome. Chrome conserva sus formas y botones, así que no es una copia de Safari. En ARM se queda tu navegador.

<p align="center">
  <img src=".github/shots/chrome.gif" alt="Chrome con la página de inicio y una pestaña nueva" width="100%">
</p>

### Barra de recorte

<kbd>Super</kbd>+<kbd>Mayús</kbd>+<kbd>S</kbd> abre una barra de vidrio: recorta un rectángulo, una forma libre, una ventana o la pantalla, graba, toma un color o copia el texto de una imagen. La barra se cierra al momento y deja el resultado en el portapapeles y en *Imágenes/Capturas de pantalla* o *Vídeos/Grabaciones*.

Recuerda lo último que hiciste: ábrela y pulsa <kbd>Intro</kbd> o <kbd>Espacio</kbd> para repetirlo. Para marcar un recorte con la pluma, el resaltador, líneas, flechas, rectángulos y elipses, elige *Draw on it* en el aviso o activa *Draw after the snip* en la barra. En las opciones se decide si copia y si guarda.

Si la barra tapa lo que quieres recortar, arrástrala por cualquier parte sin botones; la próxima vez se abre en su sitio de siempre. O activa *Hide the bar until the pointer is near* en sus opciones: deja una pequeña marca y vuelve cuando te acercas.

<p align="center">
  <img src=".github/shots/snip.gif" alt="Recorte de un rectángulo: la barra se cierra, el aviso ofrece dibujar encima, y una elipse y una flecha marcan la cuchara" width="100%">
</p>

### Liquid Glass e iconos

Desde GNOME 46, en *Configuración > Apariencia* puedes activar o desactivar Liquid Glass para las ventanas, el dock, los menús y los widgets. Muestra lo que hay detrás de verdad, también otras ventanas. Elige *Transparente* o *Tintado* y ajusta el desenfoque (30 por defecto). En *Iconos y widgets*, elige *Tintado* para escoger un color o usar el de acento del sistema. Ubuntu 22.04 conserva su aspecto actual.

En *Apariencia*, elige **MacTahoe** para usar sus fondos de día y de noche. El predeterminado es Golden Gate. Calendario, Calculadora y las demás ventanas GTK 4 reflejan los cambios al instante. Archivos usa cristal en la barra lateral y mantiene opaca la lista de archivos. Las aplicaciones que dibujan su propio fondo pueden seguir opacas. Calculadora se abre en tamaño compacto en modo básico si aún no guardaste otro tamaño o un lanzador propio.

El instalador también activa [GNOME 4x UI Improvements](https://extensions.gnome.org/extension/4158/gnome-40-ui-improvements/), [Space Bar](https://extensions.gnome.org/extension/5090/space-bar/), [Vitals](https://extensions.gnome.org/extension/1460/vitals/) y [Compiz windows effect](https://extensions.gnome.org/extension/3210/compiz-windows-effect/) en las versiones compatibles. Gira la rueda sobre los números de los espacios de trabajo para cambiar de escritorio.

<p align="center">
  <img src=".github/shots/glass.gif" alt="Liquid Glass apagado y encendido en Configuración, y los iconos del dock cambiando de color" width="100%">
</p>

### Terminal

En Arch, Console recibe lo mejor de Windows Terminal. <kbd>F2</kbd> renombra la pestaña y <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>P</kbd> abre una paleta con todas las órdenes: colores, paneles o escribir en todos los paneles a la vez. Las teclas están en [Uso](#uso).

<p align="center">
  <img src=".github/shots/terminal.gif" alt="Dos pestañas con nombre, un color desde la paleta, tres paneles y una orden escrita en todos" width="100%">
</p>

### Ventanas y diseños

<kbd>Super</kbd>+<kbd>Z</kbd> ofrece mitades, tercios, cuartos y más; también puedes arrastrar una ventana a un lado o a una esquina. Llévala al borde de arriba, sobre el reloj, y ahí aparecen los diseños: baja para elegir uno o suéltala para maximizar. <kbd>Super</kbd>+<kbd>Tab</kbd> reparte todas las ventanas sobre el fondo, y al minimizar entran en su icono del dock.

## Demostración

<p align="center">
  <a href="https://eyver.top/trasluz/film/"><img src=".github/shots/film.jpg" alt="El video de Trasluz" width="100%"></a>
</p>

<sub>32 segundos, en inglés y con sonido. En [la web](https://eyver.top/trasluz/film/) lleva subtítulos en nueve idiomas.</sub>

## Capturas

<p align="center">
  <img src=".github/shots/desktop.jpg" alt="El escritorio con Trasluz: fondo Golden Gate, widgets, barra superior transparente y dock" width="100%">
</p>

<p align="center">
  <img src=".github/shots/desktop.gif" alt="El menú del sistema, el Centro de control y el cambio de claro a oscuro" width="100%">
</p>

<p align="center">
  <img src=".github/shots/settings.gif" alt="Configuración cambia el escritorio de claro a oscuro" width="100%">
</p>

<p align="center">
  <img src=".github/shots/windows.gif" alt="Mission Control: todas las ventanas repartidas sobre el fondo" width="100%">
</p>

<p align="center">
  <img src=".github/shots/minimize.gif" alt="Una ventana que se pliega hasta su icono del dock y vuelve" width="100%">
</p>

## Instalación

Abre una terminal en tu escritorio.

<details open>
<summary><b>Arch Linux</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/arch.sh | bash
```

Actualiza el sistema, instala Node.js, Python, Obsidian, GitHub CLI y otras herramientas, y después aplica el escritorio. Si solo quieres el escritorio, usa la línea de abajo. Google Chrome sale del AUR, y el propio script construye su paquete.

</details>

<details open>
<summary><b>Ubuntu y Debian</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash
```

<p align="center">
  <img src=".github/shots/install.gif" alt="La línea de instalación escrita en la terminal y el banner de Trasluz" width="760">
</p>

Pide tu contraseña una vez, muestra su banner y trabaja solo. Al final el equipo se reinicia a los 20 segundos: guarda antes tu trabajo o pulsa <kbd>Ctrl</kbd>+<kbd>C</kbd> para reiniciar más tarde. Si algo falla, dice qué y no reinicia.

La primera vez copia todo el sistema con Timeshift, y eso puede tardar varios minutos. Si en el disco no cabe, lo dice y sigue sin la copia.

</details>

<details>
<summary><b>Conservar tu navegador</b></summary>

También instala Google Chrome y lo deja como navegador predeterminado. Para conservar el tuyo:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | MACOS27_SKIP_CHROME=1 bash
```

</details>

<details>
<summary><b>Un Debian 13 recién instalado</b></summary>

Con un Debian 13 y GNOME recién instalado, la [posinstalación de Debian](DEBIAN-ES.md) prepara además APT, códecs, Flathub y aplicaciones, y después ejecuta este mismo instalador.

</details>

## Uso

| Para… | Haz esto |
| --- | --- |
| **Recortar o grabar la pantalla** | <kbd>Super</kbd>+<kbd>Mayús</kbd>+<kbd>S</kbd>, e <kbd>Intro</kbd> para repetir lo último |
| **Ver lo que copiaste** | <kbd>Super</kbd>+<kbd>V</kbd> |
| **Colocar una ventana** | <kbd>Super</kbd>+<kbd>Z</kbd>, o arrástrala a un lado o a una esquina |
| **Ver todas las ventanas** | <kbd>Super</kbd>+<kbd>Tab</kbd> |
| **Editar una foto** | Doble clic en Archivos, o clic derecho y *Editar* |
| **Cambiar el formato de imágenes, videos o audios** | Clic derecho en Archivos y *Convertir a* |
| **Cambiar el vidrio o los iconos** | *Configuración > Apariencia*, desde GNOME 46 |
| **Pasar de claro a oscuro** | El interruptor Estilo oscuro del Centro de control |
| **Quitar un widget** | Clic derecho sobre él |
| **Actualizar** | La línea de [Actualizar](#actualizar) |
| **Deshacerlo todo** | La línea de [Volver atrás](#volver-atrás) |

<details>
<summary><b>Atajos</b></summary>

Los de Windows 11. Si ya usas una tecla en un atajo tuyo, se queda el tuyo.

| Teclas | Acción |
|---|---|
| <kbd>Super</kbd>+<kbd>Mayús</kbd>+<kbd>S</kbd> | Recortar, grabar, copiar texto o tomar un color |
| <kbd>Super</kbd>+<kbd>V</kbd> · <kbd>Super</kbd>+<kbd>Z</kbd> | Historial del portapapeles · diseños de ventanas |
| <kbd>Super</kbd>+<kbd>flechas</kbd> | Llevar la ventana a un lado, maximizarla o devolverla |
| <kbd>Super</kbd>+<kbd>Tab</kbd> · <kbd>Alt</kbd>+<kbd>Tab</kbd> | Todas las ventanas · carrusel de ventanas |
| <kbd>Super</kbd>+<kbd>L</kbd> | Bloquear la pantalla |
| <kbd>Super</kbd>+<kbd>D</kbd> o <kbd>Super</kbd>+<kbd>M</kbd> | Mostrar el escritorio |
| <kbd>Super</kbd>+<kbd>E</kbd> · <kbd>Super</kbd>+<kbd>I</kbd> · <kbd>Super</kbd>+<kbd>U</kbd> | Archivos · Configuración · Accesibilidad |
| <kbd>Super</kbd>+<kbd>R</kbd> · <kbd>Super</kbd>+<kbd>S</kbd> | Ejecutar una orden · buscar |
| <kbd>Super</kbd>+<kbd>N</kbd> · <kbd>Super</kbd>+<kbd>A</kbd> | Notificaciones · ajustes rápidos |
| <kbd>Super</kbd>+<kbd>X</kbd> · <kbd>Super</kbd>+<kbd>.</kbd> | Menú del sistema · emojis, que se copian |
| <kbd>Super</kbd>+<kbd>1</kbd> a <kbd>9</kbd> | Aplicación del dock. Con <kbd>Mayús</kbd>, una ventana nueva |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> | Escritorio nuevo · cerrarlo |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>←</kbd> y <kbd>→</kbd> | Cambiar de escritorio |
| <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>Esc</kbd> · <kbd>Alt</kbd>+<kbd>F4</kbd> | Monitor del sistema · cerrar la ventana |
| <kbd>Super</kbd>+<kbd>Impr Pant</kbd> | La pantalla entera en un archivo |

En 22.04, <kbd>Super</kbd>+<kbd>A</kbd>, <kbd>Super</kbd>+<kbd>X</kbd>, <kbd>Mayús</kbd> con un número y <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> no hacen esto.

</details>

<details>
<summary><b>Atajos de la terminal</b></summary>

Funcionan en Console, en Arch.

| Teclas | Acción |
|---|---|
| <kbd>F2</kbd> | Renombrar la pestaña, también con doble clic en ella o en el título |
| <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>P</kbd> | Paleta de comandos, con todo lo de abajo y más |
| <kbd>Alt</kbd>+<kbd>Mayús</kbd>+<kbd>D</kbd> · <kbd>Alt</kbd>+<kbd>Mayús</kbd>+<kbd>+</kbd> · <kbd>Alt</kbd>+<kbd>Mayús</kbd>+<kbd>-</kbd> | Dividir el panel · a la derecha · hacia abajo |
| <kbd>Alt</kbd>+<kbd>flechas</kbd> · <kbd>Alt</kbd>+<kbd>Mayús</kbd>+<kbd>flechas</kbd> | Ir a otro panel · cambiar su tamaño |
| <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>W</kbd> | Duplicar la pestaña · cerrar el panel |
| <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>K</kbd> · <kbd>F11</kbd> | Limpiar · pantalla completa |

En `htop`, `btop`, `mc` y `dialog`, que usan <kbd>F2</kbd>, se renombra con doble clic. El nombre dura lo que dura la pestaña.

</details>

<details>
<summary><b>Vidrio e iconos desde una terminal</b></summary>

También puedes probar el vidrio transparente y los iconos azules desde una terminal. El esquema viene con la extensión, así que hay que indicarle su carpeta a `gsettings`.

```sh
dir=~/.local/share/gnome-shell/extensions/macos27@eyverode/schemas
schema=org.gnome.shell.extensions.macos27
gsettings --schemadir "$dir" set "$schema" liquid-glass true  # true, false
gsettings --schemadir "$dir" set "$schema" glass-style clear  # clear, tinted
gsettings --schemadir "$dir" set "$schema" glass-blur 30      # 0–100
gsettings --schemadir "$dir" set "$schema" icon-style tinted  # default, dark, clear, tinted
gsettings --schemadir "$dir" set "$schema" icon-tint blue     # accent, blue, teal, green, yellow, orange, red, pink, purple, slate
```

</details>

<details>
<summary><b>Opciones del tema</b></summary>

Algunas opciones del [tema MacTahoe](https://github.com/vinceliuice/MacTahoe-gtk-theme) se excluyen entre sí, y ahí manda el video. Para elegir otra, añádela después de `-s --`:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --shell -i ubuntu -h bigger
```

| Opción | Resultado |
|---|---|
| `--shell -i apple` | Icono del botón Actividades: `apple`, `ubuntu`, `tux`, `gnome`, `debian`... |
| `--shell -h bigger` | Altura de la barra superior: `smaller` o `bigger` |
| `--shell -sf` | Texto más pequeño en la barra y los menús |
| `--shell -ns` | Menús sin sombra |
| `--round` | Las ventanas maximizadas conservan las esquinas redondas |
| `--darker` | Variantes oscuras más oscuras |
| `-f` | Color de acento fijo |
| `-HD` | Tamaños para pantallas de alta definición |

</details>

### Tu teléfono

1. Instala KDE Connect en el teléfono, conéctalo a la misma red que el equipo y ábrelo.
2. Elige este equipo y pide el emparejamiento.
3. Acéptalo en el equipo, después de comprobar que los dos muestran la misma clave.

Se comparte todo lo que copias, también las contraseñas. Para evitarlo, apaga el portapapeles en los ajustes de GSConnect, dentro de los ajustes rápidos de la barra superior. Si ya tenías KDE Connect en el equipo, se queda y esto no se instala.

## Actualizar

Esta línea trae la última versión del tema, los iconos y las extensiones, y lo nuevo de Trasluz:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --update
```

Cuando hay una versión nueva, un aviso ofrece ejecutarla. El escritorio la busca como mucho una vez al día en un archivo público de este repositorio y no envía nada sobre ti. Para apagar el aviso:

```sh
gsettings --schemadir ~/.local/share/gnome-shell/extensions/macos27@eyverode/schemas set org.gnome.shell.extensions.macos27 update-notice false
```

Conserva lo que hayas cambiado: ajustes, colores, el dock, los atajos, plantillas y extensiones que apagaste o quitaste, las opciones del tema y tus preferencias de Firefox. No reinstala un Chrome que quitaste ni cambia tu navegador predeterminado. Si instalaste Trasluz antes de que trajera Chrome, actualizar no lo añade: ejecuta la línea de instalación, que lo deja todo como el primer día.

### Si vienes de Bisel

Bisel ahora se llama Trasluz. Ejecuta la línea de actualizar de arriba: convierte tu carpeta `~/.bisel` en `~/.trasluz` y pone los nombres nuevos a lo que dejó Bisel (las extensiones, Notes, Photos y tu dock), para que actualizar y volver atrás lo sigan encontrando. No se pierde nada.

Si ya tienes las dos carpetas, te avisa y no toca ninguna: júntalas tú.

## Compatibilidad

El proyecto trae pruebas que instalan estas versiones de Ubuntu y Debian en un contenedor limpio, arrancan un GNOME Shell real y comprueban las extensiones; corren en cada pull request y se pueden lanzar a mano en [GitHub Actions](.github/workflows/test.yml). El inicio de sesión, el bloqueo y el escritorio de Debian se prueban en [máquinas virtuales](.github/workflows/iso-vm.yml). Los enlaces descargan directamente la imagen oficial (PC de 64 bits):

| Sistema | GNOME | Resultado | Descarga |
|---|---|---|---|
| Arch Linux | 51 | Todo | [ISO](https://archlinux.org/download/) |
| 22.04 LTS | 42 | Sin widgets de escritorio, esquinas redondeadas en todas las aplicaciones, reloj a la derecha, menú del sistema, menús de la aplicación, Mission Control, volumen en la esquina ni pantalla de bloqueo propia. La barra de recorte es la de GNOME, el portapapeles solo guarda texto, que se pega con <kbd>Ctrl</kbd>+<kbd>V</kbd>, y la rueda solo desplaza en los navegadores | [ISO, 4,8 GB](https://releases.ubuntu.com/22.04/ubuntu-22.04.5-desktop-amd64.iso) |
| 24.04 LTS | 46 | Todo menos los menús de la aplicación y, en Archivos, enviar al teléfono desde el menú | [ISO, 6,3 GB](https://releases.ubuntu.com/24.04/ubuntu-24.04.5.1-desktop-amd64.iso) |
| 25.10 | 49 | Todo. Canonical ya no actualiza esta versión | [ISO, 5,7 GB](https://releases.ubuntu.com/25.10/ubuntu-25.10-desktop-amd64.iso) |
| 26.04 LTS | 50 | Todo | [ISO, 6,5 GB](https://releases.ubuntu.com/26.04/ubuntu-26.04.1-desktop-amd64.iso) |
| 26.10 | 51 | Todo | [ISO, 6,6 GB](https://releases.ubuntu.com/26.10/ubuntu-26.10-desktop-amd64.iso) |
| Debian 13 | 48 | Todo | [ISO, 0,8 GB](https://cdimage.debian.org/cdimage/release/13.8.0/amd64/iso-cd/debian-13.8.0-amd64-netinst.iso) |

Debian es la más ligera: su imagen oficial descarga el resto mientras se instala. En el instalador deja vacía la contraseña de root, para que tu usuario pueda usar `sudo`, elige GNOME y, antes de la línea de arriba, ejecuta `sudo apt install curl`.

Necesita el escritorio GNOME. En Kubuntu, Xubuntu o Ubuntu Server se detiene sin cambiar nada.

Los menús de una aplicación salen de sus atajos de teclado. En Ubuntu 22.04 y 24.04 y en Debian 13, una aplicación que ya estaba abierta cambia entre claro y oscuro al cerrarla y volver a abrirla.

## Volver atrás

Antes de cambiar un ajuste los guarda todos en `~/.trasluz/system/backup-<fecha>`, junto con tu carpeta de GTK 4, tus permisos de Flatpak y el `user.js` y `chrome` de cada perfil de Firefox. Para recuperar la copia más antigua, la de antes de la primera instalación, cierra Firefox y ejecuta:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --restore
```

Todo lo que Trasluz añade a tu carpeta personal está en una sola carpeta oculta, `~/.trasluz`; donde GNOME lo necesita en otro sitio hay un enlace. Lo que solo funciona en su lugar se queda allí: los perfiles de los navegadores, los permisos de Flatpak, tus plantillas de documentos, las fuentes y, si hay snaps instalados, los iconos. Al volver atrás se quitan la carpeta y sus enlaces. Tus notas, tus fotos originales y los ajustes guardados pasan a `~/.local/share`.

Vuelven tu navegador, tu editor de texto y tu visor de imágenes predeterminados de antes; Chrome, con sus datos, y VLC se quedan instalados.

También devuelve la pantalla de inicio de sesión de Arch, Ubuntu o Debian y quita Notes, pero no lo que escribiste en ella, las plantillas que sigan vacías y los puertos que abrió en el cortafuegos para el teléfono. Después cierra la sesión y vuelve a entrar. Las extensiones, los temas, los iconos y los paquetes se quedan en el disco, sin usarse.

La pantalla de inicio de sesión es una para todo el equipo, así que los demás usuarios también la ven. En Ubuntu 22.04 y 24.04 comparte el estilo con el escritorio, así que también cambian su barra superior y sus menús. Cuando Ubuntu actualiza su propio tema, esa pantalla vuelve a la normal: ejecuta la línea de actualizar para cambiarla.

En Debian 13 se conserva después de una actualización. Cuando se actualice GNOME, ejecuta la línea de actualizar para rehacer esa pantalla con sus archivos nuevos.

En Arch no se cambia ningún archivo de GNOME: el estilo se pone encima, solo en esa pantalla, y se rehace solo cada vez que se actualiza GNOME Shell.

### El sistema entero

Si el escritorio no arranca, o quieres que también los paquetes vuelvan a estar como antes, recupera la copia hecha antes de la primera instalación. Tus archivos de `/home` se quedan como están ahora. En una terminal, o en la consola de texto que abre <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F3</kbd>, ejecuta:

```sh
sudo timeshift --restore
```

Elige la copia llamada «Before Golden Gate» y acepta las opciones que propone. Para borrar las copias y recuperar su espacio: `sudo timeshift --delete-all`.

## Compilar desde el código

Para instalar Trasluz no hace falta: el instalador descarga sus programas ya compilados. Notes, Photos, el desplazamiento y las piezas de Archivos y Configuración están en Rust; el resto es JavaScript para GNOME Shell, CSS y Bash.

En Ubuntu 22.04 o posterior, con [Rust](https://rustup.rs/):

```sh
sudo apt install build-essential pkg-config libsqlite3-dev libgtk-4-dev libwebkitgtk-6.0-dev
git clone https://github.com/eyverode/trasluz.git
cd trasluz
cargo test --workspace --locked --release
cargo build --release -p macos27-notes -p macos27-photos --locked
```

Los programas quedan en `target/release/`. La compilación completa, la de las versiones publicadas, es [`test/build.sh`](test/build.sh).

## Notas

- Es un parecido, no macOS. Los menús, las ventanas y las aplicaciones siguen siendo de GNOME.
- Google Chrome necesita amd64. En Arch viene del AUR.
- Notes, Photos y sus opciones en Archivos están en inglés, español y chino.
- Las imágenes salen de las pruebas automáticas. No se ha probado en un equipo físico.

## Contribuir

¿Algo se ve mal en tu escritorio? [Abre un issue](https://github.com/eyverode/trasluz/issues) con tu sistema, tu versión de GNOME y una captura. Los pull requests son bienvenidos. Cómo hacerlo está en [Contributing](CONTRIBUTING.md) (en inglés). Para avisar de una vulnerabilidad, sigue la [política de seguridad](SECURITY.md): en privado, nunca en un issue.

## Licencia

Trasluz tiene licencia [MIT](LICENSE). Los cambios para GNOME 51 de [`ports/`](ports/gnome-51) conservan la [GPL-3.0](ports/LICENSE) de sus extensiones, y las licencias de las demás partes están en [NOTICE.txt](NOTICE.txt).

## Agradecimientos

El aspecto es obra de otras personas y se descarga de sus propias páginas al ejecutar el script: [GWfox-T](https://github.com/akkva/GWfox-T) de akkva para Firefox (MPL-2.0, con [nuestro añadido para Linux](firefox/linux.css)), los [macOS 27 cursors](https://github.com/Juwan-Hwang/macOS27-Cursors) que reunió Juwan-Hwang, cuyo dibujo es de Apple, [tema MacTahoe](https://github.com/vinceliuice/MacTahoe-gtk-theme) e [iconos](https://github.com/vinceliuice/MacTahoe-icon-theme) de vinceliuice, los iconos de macOS 27 que reunieron [ljmng7](https://github.com/ljmng7/macOS27-system-icons) (sus capas, con las que tu equipo dibuja los oscuros) y [zagnut531](https://github.com/zagnut531/macOS-27-Icons) (los claros), cuyo dibujo es de Apple, la carpeta de [folderify](https://github.com/lgarron/folderify) de lgarron, [Dash2Dock Animated](https://github.com/icedman/dash2dock-lite) y [Search Light](https://github.com/icedman/search-light) de icedman, con [cambios para GNOME 51](ports/gnome-51) de nilaymallikk, smolpupperino, juanresendiz813 y HackerShohag, bajo la [GPL-3.0](ports/LICENSE) como ambas extensiones, [Coverflow Alt-Tab](https://github.com/dsheeler/CoverflowAltTab) de dsheeler, [Kiwi](https://extensions.gnome.org/extension/8276/kiwi-is-not-apple/) y [Kiwi Menu](https://extensions.gnome.org/extension/8697/kiwi-menu/) de Arnis K, [Global Menu](https://github.com/Unmade760/orbit-global-menu) de Unmade, [Clipboard Indicator](https://github.com/Tudmotu/gnome-shell-extension-clipboard-indicator) de Tudmotu, [Tiling Shell](https://github.com/domferr/tilingshell) de domferr, [Rounded Window Corners Reborn](https://github.com/flexagoon/rounded-window-corners) de flexagoon, [GSConnect](https://github.com/GSConnect/gnome-shell-extension-gsconnect) de Andy Holmes, [Timeshift](https://github.com/linuxmint/timeshift) de Linux Mint, la interfaz de Notes, de [NotesCTL](https://github.com/viticci/notesctl), y los autores de cada extensión. El aviso de actualización, la barra que se adapta al fondo y la idea de Iridescence nacen de ver [macOS Golden Gate para KDE](https://github.com/lestercorderomurillo/macos-golden-gate-liquid-kde), de lestercorderomurillo; no se tomó código ni arte suyo. San Francisco es la fuente de Apple y tiene su propia licencia; este repositorio no la incluye. Sin relación con Apple ni Canonical.

Google Chrome es software de Google, con sus propios términos.

macOS es una marca de Apple Inc. Este proyecto no está afiliado a Apple ni cuenta con su respaldo.

## Historial de estrellas

<a href="https://www.star-history.com/?repos=eyverode%2Ftrasluz&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
   <img alt="Historial de estrellas" src="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
 </picture>
</a>
