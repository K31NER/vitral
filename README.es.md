<p align="center">
  <img src="assets/pincel.svg" width="112" alt="Logo de Vitral">
</p>

<h1 align="center">Vitral</h1>

<p align="center">Reloj, grupos de carpetas y widgets nativos para el escritorio de Windows, sobre cualquier fondo.</p>

<p align="center"><a href="README.md">English</a> · <b>Español</b></p>

<p align="center">
  <a href="https://github.com/K31NER/vitral/releases/latest"><img src="https://img.shields.io/github/v/release/K31NER/vitral?style=flat&label=versi%C3%B3n" alt="Última versión"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licencia-MIT-blue?style=flat" alt="Licencia MIT"></a>
  <a href="#instalación"><img src="https://img.shields.io/badge/plataforma-Windows%2011-0078d4?style=flat" alt="Plataforma: Windows 11"></a>
  <a href="#compilar-desde-el-código"><img src="https://img.shields.io/badge/hecho%20con-Rust-b7410e?style=flat" alt="Hecho con Rust"></a>
</p>

Widgets para **Windows 11** pensados para quien cuida su escritorio y no quiere gastar recursos en ello. El reloj vive
sobre el fondo, también con Wallpaper Engine, y las carpetas se agrupan como en un móvil sin cambiar su ruta. Es 100 %
nativo, escrito en Rust y dibujado sin navegador: solo se redibuja cuando cambia lo que enseña.

<p align="center">
  <img src="capturas/escritorio.png" width="760" alt="Reloj Píxel, un grupo de carpetas abierto y los widgets Clima, Música, Pendientes, Puertos, Calendario, Cuenta atrás, Equipo, Limpieza y Sonido">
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
- **Alarma, temporizador y cronómetro**: opcionales. Salen al tocar el reloj, arriba, abajo, a los lados o donde los
  arrastres, y siguen en segundo plano. Puedes elegir un sonido de Windows o un archivo tuyo, y al sonar sale la mascota
  con un despertador.
- **Mascota con horario**: duerme, toma café, trabaja, come o escucha música según la hora. Puedes usar
  [la tuya](#mascotas-propias) en SVG o desactivarla. La que viene por defecto es Cuco, un pájaro de reloj.
- **Grupos de carpetas**: varias carpetas del escritorio en un solo sitio. Un clic abre una ventana pequeña para elegir
  la carpeta. Hay cuatro estilos:
  - **Cuadrícula**, **Pila** y **Cápsula**: ocupan poco y se abren al tocarlas.
  - **Repisa**: deja las carpetas a la vista, a un clic.

  Las carpetas **no se mueven**: su ruta sigue siendo la misma para tus programas.

  Cada grupo puede tener también **accesos directos** a programas y páginas web, junto a las carpetas: enciende
  «Aceptar accesos directos» al editarlo. Sus carpetas pueden llevar el icono de Windows o uno de línea con tu color.
- **Once widgets**, cada uno con cuatro estilos:
  - **Pendientes**: una lista corta de tareas para marcar, añadir y quitar.
  - **Puertos**: los servidores de desarrollo que tienes abiertos, con su proyecto. Un clic los abre en el navegador y la
    × cierra el programa, siempre preguntando antes.
  - **Equipo**: batería, memoria y disco.
  - **Calendario**: el mes, la semana o el día.
  - **Música**: lo que suena en Windows, con su carátula y los botones para pausar y cambiar de canción.
  - **Clima**: ahora, las próximas horas y los próximos días en [tu ciudad](#clima-y-conexión).
  - **Cuenta atrás**: los días que faltan para tus fechas.
  - **Limpieza**: cuánto ocupan las carpetas que tus proyectos pueden volver a crear (`target`, `node_modules`, `.venv`).
    Las [borra](#qué-borra-limpieza) después de preguntar; al tocar el nombre se abre el proyecto.
  - **Proyectos**: tus repositorios de git, con su rama y los cambios sin guardar, y botones para abrirlos en el editor o
    en la terminal.
  - **Sonido**: el volumen de cada programa y la salida de audio.
  - **Bandeja**: suelta aquí archivos para tenerlos a mano y arrástralos fuera después. No se mueven de su sitio.
- **Modo compacto**: cada widget se queda en un círculo o una etiqueta con lo esencial y se despliega al tocarlo. El de
  Música puede enseñar la carátula y pausar sin abrirse. Los grupos también pueden ser compactos, con o sin nombre, y un
  deslizador lleva los bordes de cuadrado puro a círculo.
- **Animaciones**: los grupos y los widgets se abren y se cierran con **Rebote**, **Suave** o **Fundido**. Se pueden
  quitar.
- **Color a tu gusto**: uno para todo o uno por widget, con cinco listos y un selector para elegir cualquier otro. También
  puede seguir el color de énfasis de Windows.
- **Panel flotante**: una ventana pequeña para configurarlo todo, con vista previa. Es un programa aparte que solo ocupa
  memoria mientras está abierto.
- **Ligero**: unos 13 MB de memoria y menos de 0,1 segundos de procesador por minuto con el reloj, un grupo, Puertos,
  Música sonando, una alarma, un temporizador y el cronómetro. Instalado ocupa 26 MB.

![Los relojes Paseo, Órbita, Cornisa y Ventana](capturas/relojes.png)

![Alarma, temporizador, cronómetro y el aviso al sonar](capturas/funciones.png)

![Los cuatro estilos de grupo y los grupos compactos: con nombre, sin él, con carpeta de línea y con otros bordes](capturas/grupos.png)

![Los estilos de Pendientes, Puertos y Equipo](capturas/widgets.png)

![Los estilos de Calendario, Música, Clima y Cuenta atrás](capturas/widgets-dia.png)

![Los estilos de Limpieza, Proyectos, Sonido y Bandeja](capturas/widgets-trabajo.png)

| Panel | Ajustes del reloj |
|---|---|
| ![Inicio del panel](capturas/panel-inicio.png) | ![Ajustes del reloj](capturas/panel-funciones.png) |
| **Ajustes de un widget** | **Selector de color** |
| ![Ajustes de Pendientes](capturas/panel-widget.png) | ![Selector de color](capturas/panel-color.png) |
| **Ajustes de un grupo** | **Ajustes de Limpieza** |
| ![Ajustes de un grupo](capturas/panel-grupo.png) | ![Ajustes de Limpieza](capturas/panel-limpieza.png) |

## Instalación

1. Descarga `Vitral-<versión>-instalador.exe` de la
   [última versión](https://github.com/K31NER/vitral/releases/latest).
2. Ábrelo. El instalador no está firmado, así que SmartScreen de Windows puede avisar: elige **Más información → Ejecutar
   de todas formas**. Si antes quieres comprobar la descarga, compárala con el `SHA256SUMS.txt` de la misma versión:

   ```powershell
   Get-FileHash .\Vitral-*-instalador.exe
   ```

3. Vitral se abre al terminar. Para que arranque con Windows, activa **Iniciar con Windows** en el panel.

El instalador hace esto:

- Copia Vitral a `%LOCALAPPDATA%\Programs\Vitral`. No pide permisos de administrador.
- Pone un acceso en el menú Inicio y, si quieres, otro en el escritorio.
- Al actualizar, cierra Vitral y lo vuelve a abrir con tus grupos intactos.
- Al desinstalar, primero vuelve a mostrar tus carpetas. Si no puede, se detiene y avisa.

Los ajustes se guardan en `%APPDATA%\Vitral` y se conservan al desinstalar.

### Compilar desde el código

Necesitas Rust, Python e [Inno Setup](https://jrsoftware.org/isinfo.php) 6.6 o posterior (`ISCC.exe` en el `PATH`):

```powershell
cargo build --release --workspace
python instalador\licencias.py target\LICENCIAS-DE-TERCEROS.txt
ISCC.exe instalador\vitral.iss
.\target\Vitral-0.5.0-instalador.exe
```

## Cómo se usa

| Acción | Qué hace |
|---|---|
| **Reloj** | |
| Arrastrar | Moverlo por las zonas libres |
| Clic | Sacar o recoger la alarma, el temporizador y el cronómetro, si están activados |
| Arrastrar esos iconos | Dejarlos donde quieras; van con el reloj |
| Clic derecho | Siguiente estilo, configurar, bloquear u ocultar |
| **Grupos** | |
| Clic | Abrir el grupo (en Repisa, la carpeta) |
| Flechas o Tab, Intro | Elegir y abrir una carpeta |
| Esc | Cerrar el grupo |
| Clic derecho | Siguiente estilo, configurar, bloquear o deshacer el grupo |
| **Widgets** | |
| Activarlos | En el panel, con el interruptor de su tarjeta |
| Clic | Usar sus botones o desplegar la cápsula o el modo compacto |
| Clic fuera | Recoger el modo compacto |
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
| `alarma.svg` | Mientras suena una alarma o el temporizador |

Sin `camina.svg`, la mascota sigue con lo que estuviera haciendo mientras da el paso. Para que mueva las patas, añade un
segundo fotograma con `-paso` en el nombre, como `cafe-paso.svg`: se alternan los dos. Los dibujos se ajustan a un marco de
18 × 14; con `overflow="visible"` en la etiqueta `<svg>` también se ve lo que se sale del `viewBox` (hasta 4 unidades por
cada lado y 2 por arriba).

Cada archivo puede pesar hasta 1 MB. Se convierten en imágenes al añadirlos, así que no ejecutan nada.

## Qué pasa con las carpetas agrupadas

Para quitar su icono del escritorio, Vitral marca la carpeta como **oculta y de sistema**. Mientras esté agrupada:

- No sale al abrir «Escritorio» en el Explorador y puede faltar en algún buscador.
- Lo mismo pasa con los accesos directos agrupados. Si uno es del escritorio común a todos los usuarios, se esconde
  para todos, y Windows puede pedir permiso de administrador.
- Vuelve a verse en su sitio al sacarla del grupo, al salir de Vitral o al desinstalarlo. Si apagas el PC, recupera el
  sitio cuando Vitral se abre de nuevo.

Si algo falla, este comando vuelve a mostrarlo todo:

```powershell
& "$env:LOCALAPPDATA\Programs\Vitral\vitral.exe" --mostrar-todo
```

## Qué enseña Puertos

Los servidores de desarrollo (Node, Python, bases de datos, Docker…) y los programas que se ejecutan desde tus carpetas.
Deja fuera los servicios de Windows y los puertos que el sistema reparte al azar, del 49152 en adelante. Los de Docker se
ven, pero se cierran desde Docker. La lista se revisa cada 10 segundos y solo mientras el widget está visible.

## Qué borra Limpieza

Solo `target`, `node_modules`, `.venv` y `venv`, y solo si al lado está el archivo que permite volver a crearlas
(`Cargo.toml`, `package.json`, `requirements.txt`…). Busca en el escritorio o en la carpeta que elijas en el panel. Siempre
pregunta antes, no toca lo que esté en uso y **borra para siempre**: nada va a la Papelera.

## Clima y conexión

Clima es lo único que usa Internet. Escribe tu ciudad en su página del panel y Vitral pregunta a
[Open-Meteo](https://open-meteo.com) cada media hora, solo mientras el widget está visible. Envía el nombre de la ciudad y
sus coordenadas, nada más.

## Alarmas

Suenan con el PC encendido y Vitral abierto. Con la posición del reloj bloqueada, los clics lo atraviesan y los iconos no
salen al tocarlo.

## Código

| Carpeta | Contenido |
|---|---|
| `crates/nucleo` | Estilos, animaciones, fechas, alarmas y ajustes, sin nada de Windows |
| `crates/reloj` | `vitral.exe`: escritorio, carpetas ocultas, puertos, música, clima, sonidos e icono junto a la hora |
| `crates/panel` | `vitral-panel.exe`: configuración, hecha con [Slint](https://slint.dev) |
| `instalador` | Guion de Inno Setup y licencias de las bibliotecas |

Las pruebas se pasan con `cargo test --workspace`.

## Créditos

Los datos del clima son de [Open-Meteo](https://open-meteo.com). El panel está hecho con Slint:

<a href="https://slint.dev"><img src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png" width="140" alt="Hecho con Slint"></a>

## Licencia

[MIT](LICENSE). Las bibliotecas que incluye conservan la suya.
