# Vitral

Reloj y grupos de carpetas para el escritorio de Windows 11, sobre cualquier fondo (también de Wallpaper Engine). Escrito en Rust y pensado para no gastar: el reloj se dibuja una vez por minuto.

## Qué hace

- **Reloj** con cinco estilos (Píxel, Paseo, Órbita, Cornisa y Ventana), color, tamaño, 12/24 h, fecha y mascota. Se arrastra por las zonas libres, esquiva los iconos y recuerda su sitio en cada fondo.
- **Mascotas propias**: un SVG, o un set con `base.svg` y, si quieres, `duerme`, `cafe`, `trabaja`, `come`, `musica` y `camina`.
- **Grupos de carpetas** con cuatro estilos (Cuadrícula, Pila, Cápsula y Repisa). Las carpetas no se mueven: su ruta sigue siendo la misma.
- **Panel** desde el icono junto a la hora o con clic derecho en el reloj o en un grupo.

## Lo que conviene saber de los grupos

Para quitar un icono del escritorio, Vitral marca esa carpeta como oculta y de sistema. Mientras esté agrupada tampoco sale al abrir «Escritorio» en el Explorador y puede faltar en algún buscador. Al sacarla del grupo, al salir de Vitral o al desinstalarlo, vuelve a su sitio (si apagas el PC, al abrir Vitral de nuevo). Si algo falla: `vitral.exe --mostrar-todo`.

## Compilar

```powershell
cargo build --release --workspace
cargo test --workspace
python instalador\licencias.py target\LICENCIAS-DE-TERCEROS.txt
ISCC.exe instalador\vitral.iss
```

| Carpeta | Contenido |
|---|---|
| `crates/nucleo` | Estilos, zonas libres y ajustes, sin nada de Windows |
| `crates/reloj` | `vitral.exe`: escritorio, carpetas ocultas e icono de la bandeja |
| `crates/panel` | `vitral-panel.exe`: configuración; solo ocupa memoria mientras está abierto |
| `instalador` | Guion de Inno Setup y licencias de las bibliotecas |
