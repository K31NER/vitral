<p align="center">
  <img src="assets/pincel.svg" width="112" alt="Logo de Vitral">
</p>

<h1 align="center">Vitral</h1>

<p align="center">Reloj, grupos de carpetas y widgets nativos para el escritorio de Windows, sobre cualquier fondo.</p>

Widgets para **Windows 11** pensados para quien cuida su escritorio y no quiere gastar recursos en ello. El reloj vive
sobre el fondo, también con Wallpaper Engine, y las carpetas se agrupan como en un móvil sin cambiar su ruta. Es 100 %
nativo, escrito en Rust y dibujado sin navegador: solo se redibuja cuando cambia lo que enseña.

<p align="center">
  <img src="capturas/escritorio.png" width="760" alt="Reloj Píxel, un grupo de carpetas abierto y los widgets Pendientes, Equipo y Puertos">
</p>

## Qué hace

- **Cinco relojes**, se cambian al vuelo desde el panel o con clic derecho:
  - **Píxel**: números de píxeles con la mascota en la esquina.
  - **Paseo**: la mascota camina por una línea de 60 marcas y hace de minutero.
  - **Órbita**: da la vuelta a un anillo alrededor de la hora.
  - **Cornisa**: va subida a unos números enormes.
  - **Ventana**: pasea bajo un sol y una luna que se mueven con la hora.

  Todos permiten elegir color, tamaño, 12 o 24 horas, fecha y mascota.
- **Se coloca donde quieras**: el reloj se arrastra por las zonas libres, esquiva los iconos y recuerda un sitio para
  cada fondo de Wallpaper Engine. Con la posición bloqueada, los clics lo atraviesan.
- **Mascota con horario**: duerme, toma café, trabaja, come o escucha música según la hora. Puedes usar
  [la tuya](#mascotas-propias) en SVG.
- **Grupos de carpetas**: varias carpetas del escritorio en un solo sitio. Un clic abre una ventana pequeña para elegir
  la carpeta. Hay cuatro estilos:
  - **Cuadrícula**, **Pila** y **Cápsula**: ocupan poco y se abren al tocarlas.
  - **Repisa**: deja las carpetas a la vista, a un clic.

  Las carpetas **no se mueven**: su ruta sigue siendo la misma para tus programas.
- **Pendientes**: una lista corta de tareas para marcar, añadir y quitar.
- **Puertos**: los servidores de desarrollo que tienes abiertos, con su proyecto. Un clic los abre en el navegador y la ×
  cierra el programa, siempre preguntando antes.
- **Equipo**: batería, memoria y disco.
- **Cuatro estilos por widget y modo compacto**: un círculo con su icono y un número (tareas sin hacer, servidores
  abiertos o batería) que se despliega al tocarlo.
- **Color a tu gusto**: uno para todo o uno por widget, con cinco listos y un selector para elegir cualquier otro.
- **Panel flotante**: una ventana pequeña para configurarlo todo, con vista previa. Es un programa aparte que solo ocupa
  memoria mientras está abierto.
- **Ligero**: unos 8 MB de memoria con el reloj y los tres widgets, y unos 4 MB más con un grupo de carpetas. Con el
  reloj y los widgets, usa menos de 0,1 segundos de procesador por minuto.

![Los relojes Paseo, Órbita, Cornisa y Ventana](capturas/relojes.png)

![Los cuatro estilos de grupo](capturas/grupos.png)

![Los estilos de Pendientes, Puertos y Equipo](capturas/widgets.png)

| Panel | Ajustes del reloj |
|---|---|
| ![Inicio del panel](capturas/panel-inicio.png) | ![Ajustes del reloj](capturas/panel-reloj.png) |
| **Ajustes de un widget** | **Selector de color** |
| ![Ajustes de Pendientes](capturas/panel-widget.png) | ![Selector de color](capturas/panel-color.png) |

## Cómo se usa

| Acción | Qué hace |
|---|---|
| **Reloj** | |
| Arrastrar | Moverlo por las zonas libres |
| Clic derecho | Siguiente estilo, configurar, bloquear u ocultar |
| **Grupos** | |
| Clic | Abrir el grupo (en Repisa, la carpeta) |
| Flechas o Tab, Intro | Elegir y abrir una carpeta |
| Esc | Cerrar el grupo |
| Clic derecho | Siguiente estilo, configurar, bloquear o deshacer el grupo |
| **Pendientes, Puertos y Equipo** | |
| Activarlos | En el panel, con el interruptor de su tarjeta |
| Clic | Marcar una tarea, abrir un servidor o desplegar la cápsula o el círculo |
| Clic fuera | Recoger el círculo |
| Arrastrar | Moverlos |
| Clic derecho | Siguiente estilo, modo compacto, configurar u ocultar |
| **Icono junto a la hora** | |
| Clic | Abrir el panel |
| Clic derecho | Configurar, mostrar u ocultar el reloj, bloquearlo o salir |

## Mascotas propias

En el panel, **Reloj → Mascota → Añadir**. El SVG que elijas será su dibujo por defecto y saldrá a todas horas. Al tocar
la mascota se abren sus horarios: toca uno para darle un dibujo propio, o la × para volver al de por defecto.

También puedes añadir el set completo de una vez, seleccionando varios archivos con estos nombres:

| Archivo | Cuándo aparece |
|---|---|
| `base.svg` | Obligatorio en un set; se usa cuando falta alguno de los otros |
| `duerme.svg` | De 11 p. m. a 7 a. m. |
| `cafe.svg` | De 7 a 9 a. m. |
| `trabaja.svg` | De 9 a. m. a 1 p. m. y de 2 a 6 p. m. |
| `come.svg` | De 1 a 2 p. m. |
| `musica.svg` | De 6 a 11 p. m. |
| `camina.svg` | Al dar el paso de cada minuto |

Cada archivo puede pesar hasta 1 MB. Se convierten en imágenes al añadirlos, así que no ejecutan nada.

## Qué pasa con las carpetas agrupadas

Para quitar su icono del escritorio, Vitral marca la carpeta como **oculta y de sistema**. Mientras esté agrupada:

- No sale al abrir «Escritorio» en el Explorador y puede faltar en algún buscador.
- Vuelve a verse en su sitio al sacarla del grupo, al salir de Vitral o al desinstalarlo. Si apagas el PC, recupera el
  sitio cuando Vitral se abre de nuevo.

Si algo falla, este comando muestra todas las carpetas:

```powershell
& "$env:LOCALAPPDATA\Programs\Vitral\vitral.exe" --mostrar-todo
```

## Qué enseña Puertos

Los servidores de desarrollo (Node, Python, bases de datos, Docker…) y los programas que se ejecutan desde tus carpetas.
Deja fuera los servicios de Windows y los puertos que el sistema reparte al azar, del 49152 en adelante. Los de Docker se
ven, pero se cierran desde Docker. La lista se revisa cada 10 segundos y solo mientras el widget está visible.

## Instalación

Necesitas Rust, Python e [Inno Setup 7](https://jrsoftware.org/isinfo.php) (`ISCC.exe` en el `PATH`):

```powershell
cargo build --release --workspace
python instalador\licencias.py target\LICENCIAS-DE-TERCEROS.txt
ISCC.exe instalador\vitral.iss
.\target\Vitral-0.1.0-instalador.exe
```

El instalador hace esto:

- Copia Vitral a `%LOCALAPPDATA%\Programs\Vitral`. No pide permisos de administrador.
- Pone un acceso en el menú Inicio y, si quieres, otro en el escritorio.
- Al actualizar, cierra Vitral y lo vuelve a abrir con tus grupos intactos.
- Al desinstalar, primero vuelve a mostrar tus carpetas. Si no puede, se detiene y avisa.

Para que arranque con Windows, activa **Iniciar con Windows** en el panel.

Los ajustes se guardan en `%APPDATA%\Vitral` y se conservan al desinstalar.

## Código

| Carpeta | Contenido |
|---|---|
| `crates/nucleo` | Estilos, zonas libres, tareas y ajustes, sin nada de Windows |
| `crates/reloj` | `vitral.exe`: escritorio, carpetas ocultas, puertos e icono junto a la hora |
| `crates/panel` | `vitral-panel.exe`: configuración, hecha con [Slint](https://slint.dev) |
| `instalador` | Guion de Inno Setup y licencias de las bibliotecas |

Las pruebas se pasan con `cargo test --workspace`.

## Licencia

[MIT](LICENSE). Las bibliotecas que incluye conservan la suya.
