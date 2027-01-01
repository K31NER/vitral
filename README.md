<p align="center">
  <img src="assets/pincel.svg" width="112" alt="Vitral logo">
</p>

<h1 align="center">Vitral</h1>

<p align="center">A clock, folder groups and native widgets for the Windows desktop, on top of any wallpaper.</p>

<p align="center"><b>English</b> · <a href="README.es.md">Español</a></p>

<p align="center">
  <a href="https://github.com/K31NER/vitral/releases/latest"><img src="https://img.shields.io/github/v/release/K31NER/vitral?style=flat&label=release" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat" alt="MIT license"></a>
  <a href="#install"><img src="https://img.shields.io/badge/platform-Windows%2011-0078d4?style=flat" alt="Platform: Windows 11"></a>
  <a href="#build-from-source"><img src="https://img.shields.io/badge/built%20with-Rust-b7410e?style=flat" alt="Built with Rust"></a>
</p>

Widgets for **Windows 11**, made for people who care about their desktop and don't want to spend resources on it. The
clock lives on the wallpaper, Wallpaper Engine included, and folders are grouped the way a phone does it, without changing
their path. It is 100% native, written in Rust and drawn without a browser: it only redraws when what it shows changes.

The interface is in Spanish only for now. This page gives the Spanish name of each option in parentheses.

<p align="center">
  <img src="capturas/escritorio.png" width="760" alt="Pixel clock, an open folder group and the Weather, Music, To-do, Ports, Calendar, Countdown, System, Cleanup and Sound widgets">
</p>

## Features

- **Five clocks**, switched on the fly from the panel or with a right-click:
  - **Pixel** (Píxel): pixel digits with the mascot in the corner.
  - **Stroll** (Paseo): the mascot walks along a line of 60 marks and acts as the minute hand.
  - **Orbit** (Órbita): it goes around a ring that surrounds the time.
  - **Ledge** (Cornisa): it rides on top of huge digits.
  - **Window** (Ventana): it strolls under a sun and a moon that move with the time.

  All of them let you choose the color, size, 12- or 24-hour format, date and mascot.
- **Goes where you want it**: drag the clock through the free areas of the desktop. It avoids the icons and remembers a
  spot for each Wallpaper Engine wallpaper. When its position is locked, clicks pass through it.
- **Alarm, timer and stopwatch**: optional. They come out when you click the clock: above, below, to either side or
  wherever you drag them, and they keep running in the background. Pick a Windows sound or a file of your own; when it
  goes off, the mascot shows up holding an alarm clock.
- **A mascot with a schedule**: it sleeps, drinks coffee, works, eats or listens to music depending on the time. You can
  use [your own](#custom-mascots) in SVG or turn it off. The default one is Cuco, a cuckoo out of its clock.
- **Folder groups**: several desktop folders in a single place. One click opens a small window to pick the folder. There
  are four styles:
  - **Grid** (Cuadrícula), **Stack** (Pila) and **Capsule** (Cápsula): they take up little space and open when clicked.
  - **Shelf** (Repisa): keeps the folders in view, one click away.

  The folders **are not moved**: their path stays the same for your programs.

  Each group can also hold **shortcuts** to programs and websites, next to the folders: turn on «Aceptar accesos
  directos» when editing it. Its folders can use the Windows icon or a line icon in your color.
- **Eleven widgets**, each with four styles:
  - **To-do** (Pendientes): a short list of tasks to check off, add and remove.
  - **Ports** (Puertos): the development servers you have open, with their project. One click opens them in the browser and
    the × closes the program, always asking first.
  - **System** (Equipo): battery, memory and disk.
  - **Calendar** (Calendario): the month, the week or the day.
  - **Music** (Música): what is playing in Windows, with its cover art and buttons to pause and change tracks.
  - **Weather** (Clima): now, the next few hours and the next few days in [your city](#weather-and-network-use).
  - **Countdown** (Cuenta atrás): the days left until your dates.
  - **Cleanup** (Limpieza): how much space the folders your projects can rebuild take up (`target`, `node_modules`,
    `.venv`). It [deletes them](#what-cleanup-deletes) after asking; clicking the name opens the project.
  - **Projects** (Proyectos): your git repositories, with their branch and unsaved changes, and buttons to open them in
    the editor or the terminal.
  - **Sound** (Sonido): the volume of each program and the audio output.
  - **Tray** (Bandeja): drop files here to keep them at hand and drag them out later. They stay where they are.
- **Compact mode** (Modo compacto): each widget shrinks to a circle or a label with the essentials and expands when
  clicked. Music can show the cover art and pause without being opened. Groups can be compact too, with or without their
  name, and a slider goes from a perfect square to a circle.
- **Animations**: groups and widgets open and close with **Bounce** (Rebote), **Smooth** (Suave) or **Fade** (Fundido).
  They can be turned off.
- **Your colors**: one for everything or one per widget, with five presets and a picker for any other. It can also follow
  the Windows accent color.
- **Floating panel**: a small window to configure everything, with a preview. It is a separate program that only uses
  memory while it is open.
- **Lightweight**: about 13 MB of memory and less than 0.1 seconds of processor time per minute with the clock, one group,
  Ports, Music playing, an alarm, a timer and the stopwatch. It takes up 26 MB once installed.

![The Stroll, Orbit, Ledge and Window clocks](capturas/relojes.png)

![Alarm, timer, stopwatch and the alert when one goes off](capturas/funciones.png)

![The four group styles, and compact groups with a name, without it, with a line icon and with other corners](capturas/grupos.png)

![The To-do, Ports and System styles](capturas/widgets.png)

![The Calendar, Music, Weather and Countdown styles](capturas/widgets-dia.png)

![The Cleanup, Projects, Sound and Tray styles](capturas/widgets-trabajo.png)

| Panel | Clock settings |
|---|---|
| ![Panel home](capturas/panel-inicio.png) | ![Clock settings](capturas/panel-funciones.png) |
| **Widget settings** | **Color picker** |
| ![To-do settings](capturas/panel-widget.png) | ![Color picker](capturas/panel-color.png) |
| **Group settings** | **Cleanup settings** |
| ![Group settings](capturas/panel-grupo.png) | ![Cleanup settings](capturas/panel-limpieza.png) |

## Install

1. Download `Vitral-<version>-instalador.exe` from the
   [latest release](https://github.com/K31NER/vitral/releases/latest).
2. Run it. The installer is not signed, so Windows SmartScreen may show a warning: choose **More info → Run anyway**.
   To check the download first, compare it with `SHA256SUMS.txt` from the same release:

   ```powershell
   Get-FileHash .\Vitral-*-instalador.exe
   ```

3. Vitral opens when the installer finishes. To start it with Windows, turn on **Start with Windows** (Iniciar con
   Windows) in the panel.

The installer, also in Spanish, does the following:

- Copies Vitral to `%LOCALAPPDATA%\Programs\Vitral`. It does not ask for administrator rights.
- Adds a Start menu shortcut and, if you want, another one on the desktop.
- When updating, it closes Vitral and opens it again with your groups intact.
- When uninstalling, it first makes your folders visible again. If it can't, it stops and tells you.

Settings are stored in `%APPDATA%\Vitral` and are kept when you uninstall.

### Build from source

You need Rust, Python and [Inno Setup](https://jrsoftware.org/isinfo.php) 6.6 or later (`ISCC.exe` on the `PATH`):

```powershell
cargo build --release --workspace
python instalador\licencias.py target\LICENCIAS-DE-TERCEROS.txt
ISCC.exe instalador\vitral.iss
.\target\Vitral-0.5.0-instalador.exe
```

## How to use it

| Action | What it does |
|---|---|
| **Clock** | |
| Drag | Move it through the free areas |
| Click | Bring out or put away the alarm, timer and stopwatch, if they are enabled |
| Drag those icons | Leave them wherever you want; they travel with the clock |
| Right-click | Next style (Siguiente estilo), configure (Configurar), lock (Bloquear posición) or hide (Ocultar) |
| **Groups** | |
| Click | Open the group (in Shelf, the folder) |
| Arrow keys or Tab, Enter | Choose and open a folder |
| Esc | Close the group |
| Right-click | Next style, configure, lock or ungroup (Deshacer grupo) |
| **Widgets** | |
| Turn them on | In the panel, with the switch on each card |
| Click | Use their buttons, or expand the capsule or compact mode |
| Click outside | Collapse compact mode |
| Drag | Move them |
| Right-click | Next style, compact mode, configure or hide |
| **Notification area icon** | |
| Click | Open the panel |
| Right-click | Configure, show or hide the clock, lock it or quit (Salir) |

## Custom mascots

In the panel, go to **Clock → Mascot → Add** (Reloj → Mascota → Añadir). The SVG you choose becomes its default drawing and
appears at all hours. Click the mascot to open its schedule: click a time slot to give it its own drawing, or the × to go
back to the default one.

You can also add the whole set at once by selecting several files with these names:

| File | When it appears |
|---|---|
| `base.svg` | Required in a set; used when any of the others is missing |
| `duerme.svg` | From 11 p.m. to 7 a.m. (sleeping) |
| `cafe.svg` | From 7 to 9 a.m. (coffee) |
| `trabaja.svg` | From 9 a.m. to 1 p.m. and from 2 to 6 p.m. (working) |
| `come.svg` | From 1 to 2 p.m. (eating) |
| `musica.svg` | From 6 to 11 p.m. (music) |
| `camina.svg` | When taking each minute's step (walking) |
| `alarma.svg` | While an alarm or the timer goes off (alarm) |

Without `camina.svg`, the mascot keeps doing what it was doing while it takes the step. To make its legs move, add a
second frame with `-paso` in the name, such as `cafe-paso.svg`: both alternate. Drawings are fitted into an 18 × 14 frame;
with `overflow="visible"` in the `<svg>` tag, whatever sticks out of the `viewBox` is shown too (up to 4 units on each side
and 2 above).

Each file can be up to 1 MB. They are converted to images when you add them, so they don't run anything.

## What happens to grouped folders

To remove a folder's icon from the desktop, Vitral marks the folder as **hidden and system**. While it is grouped:

- It does not appear when you open "Desktop" in File Explorer, and some search tools may miss it.
- The same happens to the shortcuts you group. If one belongs to the desktop shared by all users, it is hidden for all
  of them, and Windows may ask for administrator permission.
- It becomes visible again, in its place, when you take it out of the group, quit Vitral or uninstall it. If you shut down
  the PC, it gets its place back when Vitral opens again.

If something goes wrong, this command shows everything again:

```powershell
& "$env:LOCALAPPDATA\Programs\Vitral\vitral.exe" --mostrar-todo
```

## What Ports shows

Development servers (Node, Python, databases, Docker…) and programs that run from your folders. It leaves out Windows
services and the ports the system hands out at random, from 49152 up. Docker ports are listed, but you close them from
Docker. The list is checked every 10 seconds, and only while the widget is visible.

## What Cleanup deletes

Only `target`, `node_modules`, `.venv` and `venv`, and only when the file needed to create them again is next to them
(`Cargo.toml`, `package.json`, `requirements.txt`…). It looks in the desktop or in the folder you choose in the panel. It
always asks first, leaves alone whatever is in use and **deletes for good**: nothing goes to the Recycle Bin.

## Weather and network use

Weather is the only part that uses the Internet. Type your city on its page in the panel and Vitral asks
[Open-Meteo](https://open-meteo.com) every half hour, only while the widget is visible. It sends the name of the city and
its coordinates, nothing else.

## Alarms

They ring while the PC is on and Vitral is open. When the clock's position is locked, clicks pass through it and the icons
don't come out when you click it.

## Code

| Folder | Contents |
|---|---|
| `crates/nucleo` | Styles, animations, dates, alarms and settings, with nothing Windows-specific |
| `crates/reloj` | `vitral.exe`: desktop, hidden folders, ports, music, weather, sounds and notification area icon |
| `crates/panel` | `vitral-panel.exe`: configuration, built with [Slint](https://slint.dev) |
| `instalador` | Inno Setup script and library licenses |

Run the tests with `cargo test --workspace`.

## Credits

Weather data by [Open-Meteo](https://open-meteo.com). The panel is built with Slint:

<a href="https://slint.dev"><img src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png" width="140" alt="Made with Slint"></a>

## License

[MIT](LICENSE). The libraries it includes keep their own.
