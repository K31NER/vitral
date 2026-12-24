//! El reloj, los grupos y los demás widgets sobre el escritorio.
//!
//! Regla de este archivo: nunca se llama al Explorador (COM) ni a un menú con `APP` prestada, porque
//! mientras esperan pueden entrar mensajes que también la necesitan.
use crate::{
    iconos, ocultar,
    pintor::{CAJA_MASCOTA, Lienzo, Mascota, Pintor},
    sistema,
    tiempo::ms_hasta_minuto,
};
use std::{
    cell::{Cell, RefCell},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    time::{Instant, SystemTime},
};
use vitral_nucleo::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::PROCESS_TERMINATE;
use windows::Win32::UI::Controls::{EM_SETCUEBANNER, EM_SETLIMITTEXT};
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, Result, w};

pub const CLASE_VIGIA: PCWSTR = w!("VitralVigia");
const CLASE_WIDGET: PCWSTR = w!("VitralWidget");
const CLASE_ABIERTO: PCWSTR = w!("VitralAbierto");
const CLASE_NUEVA: PCWSTR = w!("VitralNueva");
const TITULO_PANEL: PCWSTR = w!("Panel de Vitral");

pub const MSJ_RELEER: u32 = WM_APP + 1;
pub const MSJ_PANEL: u32 = WM_APP + 2;
pub const MSJ_SALIR: u32 = WM_APP + 3;
const MSJ_CERRAR_ABIERTO: u32 = WM_APP + 4;
/// Vuelve a su sitio inicial el reloj (0) o un widget (1 a 3).
const MSJ_SITIO: u32 = WM_APP + 7;
const MSJ_BANDEJA: u32 = WM_APP + 5;
/// Responde cuántas veces se ha dibujado; lo usan las pruebas.
const MSJ_DIBUJOS: u32 = WM_APP + 6;

const MSJ_CERRAR_NUEVA: u32 = WM_APP + 8;

const T_MINUTO: usize = 1;
const T_PASEO: usize = 2;
const T_EXPLORADOR: usize = 3;
const T_PANTALLA: usize = 4;

const T_PUERTOS: usize = 5;
const T_FUERA: usize = 6;

const PASEO_MS: f32 = 900.0;
const PUERTOS_MS: u32 = 10_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Que {
    Reloj,
    Grupo(u32),
    Otro(Cual),
}

struct Widget {
    v: HWND,
    que: Que,
    /// Esquina, en coordenadas de pantalla.
    x: i32,
    y: i32,
    lienzo: Lienzo,
    escala: f32,
    zonas: Vec<Rect>,
    /// Qué hace cada zona, en los que no son grupos.
    acciones: Vec<Accion>,
    imagenes: Imagenes,
    /// Donde vuelve al recogerse.
    casa: (i32, i32),
}

/// Iconos de carpeta ya cargados, con lo que hace falta para saber si siguen valiendo.
#[derive(Default)]
struct Imagenes {
    clave: (Vec<String>, i32),
    lista: Vec<Option<ID2D1Bitmap>>,
}

struct Abierto {
    v: HWND,
    grupo: u32,
    carpetas: Vec<String>,
    zonas: Vec<Rect>,
    escena: Escena,
    lienzo: Lienzo,
    escala: f32,
    x: i32,
    y: i32,
    imagenes: Imagenes,
    sobre: Option<usize>,
}

struct Paseo {
    desde: SitioMascota,
    inicio: Instant,
}

struct App {
    vigia: HWND,
    pintor: Pintor,
    datos: PathBuf,
    escritorio: PathBuf,
    ajustes: Ajustes,
    grupos: Grupos,
    otros: Widgets,
    info: Datos,
    escuchas: Vec<(u16, u32)>,
    /// Desplegados, en el orden de `Cual`.
    desplegado: [bool; 3],
    widgets: Vec<Widget>,
    abierto: Option<Abierto>,
    ultimo_cierre: Option<(u32, Instant)>,
    paseo: Option<Paseo>,
    sitio_mascota: Option<SitioMascota>,
    mascota: Option<(PathBuf, u32, ID2D1Bitmap)>,
    fondo: Option<String>,
    fondo_fecha: Option<SystemTime>,
    dibujos: isize,
    /// Carpetas agrupadas que no están en el escritorio.
    faltan: usize,
    /// Archivo dañado del que falta avisar.
    roto: Option<PathBuf>,
}

#[derive(Clone, Copy)]
struct Arrastre {
    v: HWND,
    cursor: POINT,
    x: i32,
    y: i32,
    movido: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// Desde que empieza a cerrarse, nada puede volver a ocultar carpetas.
    static SALIENDO: Cell<bool> = const { Cell::new(false) };
    static ARRASTRE: Cell<Option<Arrastre>> = const { Cell::new(None) };
    /// Ventana para escribir un pendiente.
    static NUEVA: Cell<Option<HWND>> = const { Cell::new(None) };
    static PREGUNTANDO: Cell<bool> = const { Cell::new(false) };
}

/// Usa la aplicación; si ya está en uso (un mensaje que entra a mitad de otro) devuelve `None`.
fn con<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with(|a| a.try_borrow_mut().ok()?.as_mut().map(f))
}

/// Si entra un mensaje mientras se espera al Explorador, a mitad de otro.
fn ocupada() -> bool {
    APP.with(|a| a.try_borrow_mut().is_err())
}

/// La ventana de los iconos: normalmente en `Progman`; en Windows 11 anteriores a 24H2, con un fondo
/// animado, en un `WorkerW`.
fn vista_iconos() -> Result<HWND> {
    unsafe {
        let en = |madre| FindWindowExW(Some(madre), None, w!("SHELLDLL_DefView"), None);
        if let Ok(v) = FindWindowW(w!("Progman"), None).and_then(en) {
            return Ok(v);
        }
        let mut otra = None;
        loop {
            let t = FindWindowExW(None, otra, w!("WorkerW"), None)?;
            if let Ok(v) = en(t) {
                return Ok(v);
            }
            otra = Some(t);
        }
    }
}

fn area() -> Rect {
    let mut r = RECT::default();
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&raw mut r).cast()), Default::default());
    }
    Rect::new(r.left as f32, r.top as f32, (r.right - r.left) as f32, (r.bottom - r.top) as f32)
}

fn ahora() -> Momento {
    let h = unsafe { GetLocalTime() };
    Momento {
        hora: h.wHour as u8,
        minuto: h.wMinute as u8,
        dia_semana: h.wDayOfWeek as u8,
        dia: h.wDay as u8,
        mes: h.wMonth as u8,
    }
}

fn cursor() -> POINT {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    p
}

/// De pantalla a la ventana madre, que es la que Windows usa para colocar una hija.
fn en_madre(v: HWND, x: i32, y: i32) -> (i32, i32) {
    let mut p = POINT { x, y };
    unsafe {
        if let Ok(m) = GetParent(v) {
            let _ = ScreenToClient(m, &mut p);
        }
    }
    (p.x, p.y)
}

fn carpeta_config_we() -> Option<PathBuf> {
    use windows::Win32::System::Registry::*;
    let mut b = [0u16; 512];
    let mut n = size_of_val(&b) as u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Valve\Steam"),
            w!("SteamPath"),
            RRF_RT_REG_SZ,
            None,
            Some(b.as_mut_ptr().cast()),
            Some(&mut n),
        )
        .ok()
        .ok()?;
    }
    let steam = String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]);
    Some(Path::new(&steam).join("steamapps/common/wallpaper_engine/config.json"))
}

impl App {
    /// Píxeles por unidad de la demo, que se dibujó en una pantalla al 125 %.
    fn escala(&self, que: Que) -> f32 {
        // La del escritorio y no la del sistema, que no cambia hasta cerrar la sesión
        let puntos = vista_iconos().map_or(0, |v| unsafe { GetDpiForWindow(v) });
        let puntos = if puntos == 0 { unsafe { GetDpiForSystem() } } else { puntos } as f32 / 120.0;
        match que {
            Que::Reloj => puntos * self.ajustes.tamano as f32 / 100.0,
            _ => puntos,
        }
    }

    fn abierto(&self, c: Cual) -> bool {
        self.desplegado[c as usize] && se_despliega(c, self.otros.de(c))
    }

    fn escena(&self, que: Que) -> (Escena, Vec<Rect>, Vec<Accion>) {
        match que {
            Que::Reloj => {
                let a = &self.ajustes;
                let o = Opciones { h24: a.h24, fecha: a.fecha, mascota: a.mascota_visible };
                (componer(a.estilo, &ahora(), &o), vec![], vec![])
            }
            Que::Grupo(id) => {
                let g = self.grupos.de(id).cloned().unwrap_or_default();
                let (e, z) = componer_grupo(g.estilo, &g.nombre, &self.existentes(&g));
                (e, z, vec![])
            }
            Que::Otro(c) => {
                let (e, z) = componer_widget(c, self.otros.de(c), self.abierto(c), &self.info);
                let (zonas, acciones) = z.into_iter().unzip();
                (e, zonas, acciones)
            }
        }
    }

    /// Las que se borraron o renombraron fuera de Vitral no salen.
    fn existentes(&self, g: &Grupo) -> Vec<String> {
        g.carpetas.iter().filter(|c| self.escritorio.join(c).is_dir()).cloned().collect()
    }

    fn contar_faltan(&self) -> usize {
        self.grupos.grupos.iter().map(|g| g.carpetas.len() - self.existentes(g).len()).sum()
    }

    fn widget(&mut self, v: HWND) -> Option<&mut Widget> {
        self.widgets.iter_mut().find(|w| w.v == v)
    }

    fn preparar_mascota(&mut self, escala: f32, andando: bool) {
        let pose = if andando { Pose::Camina } else { ahora().actividad().into() };
        let ruta = imagen_mascota(&self.ajustes.mascota, pose, &self.datos);
        let ancho = (CAJA_MASCOTA.w * escala).round().max(1.0) as u32;
        match (&self.mascota, ruta) {
            (Some((r, w, _)), Some(n)) if *r == n && *w == ancho => {}
            (_, Some(n)) => {
                let alto = (CAJA_MASCOTA.h * escala).round().max(1.0) as u32;
                self.mascota = self.pintor.leer_png(&n, ancho, alto).ok().map(|i| (n, ancho, i));
            }
            (_, None) => self.mascota = None,
        }
    }

    /// Dibuja un widget en su lienzo y lo enseña.
    fn pintar(&mut self, v: HWND) -> Result<()> {
        let Some(i) = self.widgets.iter().position(|w| w.v == v) else { return Ok(()) };
        let (que, escala) = (self.widgets[i].que, self.widgets[i].escala);
        let (mut e, zonas, acciones) = self.escena(que);
        let mut patas = false;
        if que == Que::Reloj {
            if let (Some(p), Some(fin)) = (&self.paseo, e.mascota) {
                let ms = p.inicio.elapsed().as_millis() as f32;
                e.mascota = Some(SitioMascota::entre(p.desde, fin, ms / PASEO_MS));
                patas = ms < PASEO_MS && ((ms / 120.0) as u32).is_multiple_of(2);
            } else {
                self.sitio_mascota = e.mascota;
            }
            if let Some(m) = e.mascota {
                self.preparar_mascota(escala * m.escala, self.paseo.is_some());
            }
        }
        if let Que::Grupo(id) = que {
            let g = self.grupos.de(id).cloned().unwrap_or_default();
            let carpetas = self.existentes(&g);
            let (pintor, escritorio) = (&self.pintor, &self.escritorio);
            self.widgets[i].imagenes.cargar(pintor, escritorio, carpetas, &e, escala);
        }
        (self.widgets[i].zonas, self.widgets[i].acciones) = (zonas, acciones);
        let detalle = if let Que::Otro(c) = que { self.otros.de(c).detalle } else { self.ajustes.detalle };
        let trazos = claude(ahora().actividad(), patas);
        let mascota = match &self.mascota {
            Some((_, _, i)) => Mascota::Imagen(i),
            None => Mascota::Trazos(&trazos),
        };
        let w = &self.widgets[i];
        self.pintor.pintar(&w.lienzo, &e, escala, detalle, mascota, &w.imagenes.lista)?;
        let (x, y) = en_madre(v, w.x, w.y);
        w.lienzo.mostrar(v, x, y)?;
        self.dibujos += 1;
        Ok(())
    }

    fn pintar_abierto(&mut self) -> Result<()> {
        let Some(a) = &self.abierto else { return Ok(()) };
        let mut e = a.escena.clone();
        if let Some(z) = a.sobre.and_then(|i| a.zonas.get(i)) {
            let r = Rect::new(z.x + 2.0, z.y, z.w - 4.0, z.h - 4.0);
            e.trazos.insert(2, Trazo::Rect { r, radio: 10.0, color: Color::Fijo(0xffffff24) });
        }
        self.pintor.pintar(&a.lienzo, &e, a.escala, 0, Mascota::Trazos(&[]), &a.imagenes.lista)?;
        a.lienzo.mostrar(a.v, a.x, a.y)
    }

    fn guardar_ajustes(&mut self, cambio: impl FnOnce(&mut Ajustes)) {
        // El panel también escribe este archivo: se parte siempre de lo último
        if let Ok((a, roto)) = Ajustes::cambiar(&self.datos, cambio) {
            self.ajustes = a;
            self.roto = roto.or(self.roto.take());
        }
    }
    fn guardar_grupos(&mut self, cambio: impl FnOnce(&mut Grupos)) {
        if let Ok((g, roto)) = Grupos::cambiar(&self.datos, cambio) {
            self.grupos = g;
            self.roto = roto.or(self.roto.take());
        }
    }

    fn guardar_otros(&mut self, cambio: impl FnOnce(&mut Widgets)) {
        if let Ok((w, roto)) = Widgets::cambiar(&self.datos, cambio) {
            self.otros = w;
            self.roto = roto.or(self.roto.take());
        }
    }
    fn guardar_pendientes(&mut self, cambio: impl FnOnce(&mut Pendientes)) {
        if let Ok((p, roto)) = Pendientes::cambiar(&self.datos, cambio) {
            self.info.tareas = p.tareas;
            self.roto = roto.or(self.roto.take());
        }
    }

    /// Mira los puertos si se enseñan. Devuelve si han cambiado.
    fn revisar_puertos(&mut self) -> bool {
        if !self.otros.de(Cual::Puertos).visible {
            return false;
        }
        let e = sistema::escuchas();
        if e == self.escuchas {
            return false;
        }
        let nuevos = sistema::puertos(&e);
        self.escuchas = e;
        std::mem::replace(&mut self.info.puertos, nuevos) != self.info.puertos
    }
    fn revisar_equipo(&mut self) -> bool {
        self.otros.de(Cual::Equipo).visible && {
            let e = sistema::equipo();
            std::mem::replace(&mut self.info.equipo, e) != e
        }
    }

    fn posicion_guardada(&self, que: Que) -> Option<(f32, f32)> {
        match que {
            Que::Reloj => self.ajustes.posicion(self.fondo.as_deref()),
            Que::Grupo(id) => self.grupos.de(id)?.posicion,
            Que::Otro(c) => self.otros.de(c).posicion,
        }
    }

    fn guardar_posicion(&mut self, que: Que, p: (f32, f32)) {
        let fondo = self.fondo.clone();
        match que {
            Que::Reloj => self.guardar_ajustes(|a| a.recordar(fondo.as_deref(), p)),
            Que::Grupo(id) => self.guardar_grupos(|g| {
                if let Some(g) = g.de_mut(id) {
                    g.posicion = Some(p);
                }
            }),
            Que::Otro(c) => self.guardar_otros(|w| w.de_mut(c).posicion = Some(p)),
        }
    }

    /// Encima de lo que haya, desde su sitio y sin salirse de la pantalla.
    fn desplegar_en_casa(&mut self, v: HWND) {
        let g = area();
        if let Some(w) = self.widget(v) {
            let (an, al) = (w.lienzo.ancho as f32, w.lienzo.alto as f32);
            let (x1, y1) = ((g.x + g.w - an).max(g.x), (g.y + g.h - al).max(g.y));
            (w.x, w.y) = ((w.casa.0 as f32).clamp(g.x, x1) as i32, (w.casa.1 as f32).clamp(g.y, y1) as i32);
        }
        let _ = self.pintar(v);
    }

    /// Mira si Wallpaper Engine cambió de fondo. Solo lee el archivo cuando cambia su fecha.
    fn revisar_fondo(&mut self) -> bool {
        let Some(r) = carpeta_config_we() else { return false };
        let fecha = std::fs::metadata(&r).and_then(|m| m.modified()).ok();
        if fecha == self.fondo_fecha {
            return false;
        }
        self.fondo_fecha = fecha;
        // A mitad de escritura no se puede leer: se conserva el que había
        let Some(f) = std::fs::read_to_string(&r).ok().and_then(|j| fondo_activo(&j)) else { return false };
        self.fondo.replace(f) != self.fondo
    }
}

impl Imagenes {
    fn cargar(&mut self, p: &Pintor, escritorio: &Path, carpetas: Vec<String>, e: &Escena, escala: f32) {
        let mayor = |m: f32, t: &Trazo| if let Trazo::Imagen { r, .. } = t { m.max(r.w) } else { m };
        let lado = (e.trazos.iter().fold(0.0, mayor) * escala).round() as i32;
        let clave = (carpetas, lado);
        if self.clave == clave || lado == 0 {
            return;
        }
        let usadas = |i: usize| e.trazos.iter().any(|t| matches!(t, Trazo::Imagen { cual, .. } if *cual == i));
        self.lista = (clave.0.iter().enumerate())
            .map(|(i, c)| {
                usadas(i).then(|| iconos::de_carpeta(&escritorio.join(c), lado).and_then(|d| p.imagen(&d)).ok())?
            })
            .collect();
        self.clave = clave;
    }
}

fn crear_ventana(clase: PCWSTR, madre: Option<HWND>) -> Result<HWND> {
    unsafe {
        let estilo = if madre.is_some() { WS_CHILD } else { WS_POPUP };
        let sin_foco = if madre.is_some() { WS_EX_NOACTIVATE } else { Default::default() };
        let modulo = GetModuleHandleW(None)?;
        let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | sin_foco;
        CreateWindowExW(ex, clase, w!("Vitral"), estilo, 0, 0, 1, 1, madre, None, Some(modulo.into()), None)
    }
}

/// Coloca un widget en el hueco libre más cercano a `deseado` y lo pinta.
fn colocar_en(v: HWND, deseado: (f32, f32), guardar: bool) {
    let iconos = iconos::leer().unwrap_or_default();
    con(|a| {
        let Some(w) = a.widgets.iter().find(|w| w.v == v) else { return };
        let (que, tam) = (w.que, (w.lienzo.ancho as f32, w.lienzo.alto as f32));
        let mut ocupados: Vec<Rect> = iconos.iter().map(|i| i.zona).collect();
        // Los desplegados están encima de lo demás solo un rato
        let fijo = |o: &&Widget| !matches!(o.que, Que::Otro(c) if a.abierto(c));
        for o in a.widgets.iter().filter(|o| o.v != v).filter(fijo) {
            ocupados.push(Rect::new(o.x as f32, o.y as f32, o.lienzo.ancho as f32, o.lienzo.alto as f32));
        }
        let (x, y) = colocar(Rect::new(deseado.0, deseado.1, tam.0, tam.1), area(), &ocupados);
        if let Some(w) = a.widget(v) {
            (w.x, w.y) = (x.round() as i32, y.round() as i32);
            w.casa = (w.x, w.y);
        }
        if guardar {
            a.guardar_posicion(que, (x.round(), y.round()));
        }
        let _ = a.pintar(v);
    });
}

/// Pone las ventanas de acuerdo con los ajustes y los grupos: crea, quita, redimensiona y repinta.
fn refrescar(recolocar: bool) {
    if SALIENDO.get() {
        return;
    }
    let Ok(madre) = vista_iconos() else { return };
    let Some((sobran, faltan)) = con(|a| {
        let mut quiero = Vec::new();
        if a.ajustes.visible {
            quiero.push(Que::Reloj);
        }
        quiero.extend(Cual::TODOS.into_iter().filter(|c| a.otros.de(*c).visible).map(Que::Otro));
        a.revisar_puertos();
        a.revisar_equipo();
        quiero.extend(a.grupos.grupos.iter().filter(|g| !g.carpetas.is_empty()).map(|g| Que::Grupo(g.id)));
        let vale = |w: &Widget| unsafe { IsWindow(Some(w.v)).as_bool() } && quiero.contains(&w.que);
        let (quedan, sobran): (Vec<_>, Vec<_>) = std::mem::take(&mut a.widgets).into_iter().partition(vale);
        a.widgets = quedan;
        let faltan: Vec<Que> = quiero.into_iter().filter(|q| !a.widgets.iter().any(|w| w.que == *q)).collect();
        (sobran, faltan)
    }) else {
        return;
    };
    for w in sobran {
        let _ = unsafe { DestroyWindow(w.v) };
    }
    for que in faltan {
        let Ok(v) = crear_ventana(CLASE_WIDGET, Some(madre)) else { continue };
        let Ok(lienzo) = Lienzo::nuevo(1, 1) else { continue };
        let w = Widget {
            v,
            que,
            x: 0,
            y: 0,
            lienzo,
            escala: 0.0,
            zonas: vec![],
            acciones: vec![],
            imagenes: Imagenes::default(),
            casa: (0, 0),
        };
        con(|a| {
            // Una ventana nueva aún no tiene sitio desde el que desplegarse
            if let Que::Otro(c) = que {
                a.desplegado[c as usize] = false;
            }
            a.widgets.push(w)
        });
    }
    let todos = con(|a| a.widgets.iter().map(|w| w.v).collect::<Vec<_>>()).unwrap_or_default();
    for v in todos {
        ajustar(v, recolocar);
    }
    con(|a| unsafe {
        if a.otros.de(Cual::Puertos).visible {
            SetTimer(Some(a.vigia), T_PUERTOS, PUERTOS_MS, None);
        } else {
            let _ = KillTimer(Some(a.vigia), T_PUERTOS);
        }
    });
    vigilar_fuera();
    // Con la posición bloqueada, los clics atraviesan el reloj
    if let Some(Some((v, fijo))) =
        con(|a| a.widgets.iter().find(|w| w.que == Que::Reloj).map(|w| (w.v, a.ajustes.bloqueado)))
    {
        unsafe {
            let e = GetWindowLongPtrW(v, GWL_EXSTYLE);
            let t = WS_EX_TRANSPARENT.0 as isize;
            SetWindowLongPtrW(v, GWL_EXSTYLE, if fijo { e | t } else { e & !t });
        }
    }
}

/// Da a un widget el tamaño que pide su contenido, lo coloca si hace falta y lo pinta.
fn ajustar(v: HWND, recolocar: bool) {
    let destino = con(|a| {
        let que = a.widget(v)?.que;
        let escala = a.escala(que);
        let caja = a.escena(que).0.caja;
        let (ancho, alto) = ((caja.w * escala).ceil() as i32, (caja.h * escala).ceil() as i32);
        let guardada = a.posicion_guardada(que);
        let w = a.widget(v)?;
        let nueva = w.escala == 0.0;
        w.escala = escala;
        if !nueva && !recolocar && (w.lienzo.ancho, w.lienzo.alto) == (ancho, alto) {
            return None;
        }
        // Al cambiar de tamaño se conserva el borde derecho
        let derecha = (w.x + w.lienzo.ancho) as f32;
        let (x0, y0) = (w.x as f32, w.y as f32);
        if (w.lienzo.ancho, w.lienzo.alto) != (ancho, alto) {
            w.lienzo = Lienzo::nuevo(ancho, alto).ok()?;
        }
        let g = area();
        let k = escala;
        if let Que::Otro(c) = que
            && a.abierto(c)
        {
            return Some((guardada.unwrap_or_default(), false));
        }
        let inicial = match que {
            Que::Reloj => (g.x + g.w - ancho as f32 - 130.0, g.y + 48.0),
            Que::Grupo(_) => (g.x + g.w - ancho as f32 - 130.0, g.y + 320.0),
            Que::Otro(Cual::Pendientes) => (g.x + 420.0 * k, g.y + 60.0 * k),
            Que::Otro(Cual::Puertos) => (g.x + 420.0 * k, g.y + 370.0 * k),
            Que::Otro(Cual::Equipo) => (g.x + 800.0 * k, g.y + 60.0 * k),
        };
        if nueva || recolocar || matches!(que, Que::Otro(_)) {
            Some((guardada.unwrap_or(inicial), false))
        } else {
            Some(((derecha - ancho as f32, y0), guardada.is_some() && x0 >= 0.0))
        }
    })
    .flatten();
    let encima = con(|a| {
        let que = a.widget(v)?.que;
        matches!(que, Que::Otro(c) if a.abierto(c)).then_some(())
    });
    match destino {
        Some((p, guardar)) => {
            if encima.flatten().is_some() {
                con(|a| a.desplegar_en_casa(v));
            } else {
                colocar_en(v, p, guardar);
            }
            unsafe {
                let _ = SetWindowPos(
                    v,
                    Some(HWND_TOP),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
        None => {
            con(|a| a.pintar(v));
        }
    }
}

fn agrupadas(g: &Grupos) -> Vec<String> {
    g.grupos.iter().flat_map(|g| g.carpetas.clone()).collect()
}

/// Oculta las carpetas agrupadas y enseña las que ya no lo están.
fn poner_carpetas(agrupar: bool) -> ocultar::Cambio {
    if agrupar && SALIENDO.get() {
        return Default::default();
    }
    let Some((vigia, escritorio, datos, todas)) = con(|a| {
        // Se puede cambiar de sitio con Vitral abierto (OneDrive, propiedades de la carpeta)
        if let Ok(e) = crate::carpeta(&FOLDERID_Desktop) {
            a.escritorio = e;
        }
        (a.vigia, a.escritorio.clone(), a.datos.clone(), agrupadas(&a.grupos))
    }) else {
        return Default::default();
    };
    // Sin dónde dibujar los grupos no se oculta nada; se reintenta
    if agrupar && vista_iconos().is_err() {
        unsafe { SetTimer(Some(vigia), T_EXPLORADOR, 1000, None) };
        return Default::default();
    }
    let deseadas = if agrupar { todas.clone() } else { vec![] };
    let iconos = if deseadas.is_empty() { vec![] } else { iconos::leer().unwrap_or_default() };
    let c = ocultar::aplicar(&escritorio, &datos, &deseadas, &todas, |n| {
        iconos.iter().find(|i| i.nombre.to_lowercase() == n.to_lowercase()).map(|i| i.posicion)
    });
    if c.cambios > 0 {
        iconos::refrescar(&escritorio);
    }
    iconos::volver_con_calma(&c.mostradas);
    if !c.fuera.is_empty() {
        let fuera: Vec<String> = c.fuera.iter().map(|n| n.to_lowercase()).collect();
        con(|a| {
            a.guardar_grupos(|g| {
                for g in &mut g.grupos {
                    g.carpetas.retain(|n| !fuera.contains(&n.to_lowercase()));
                }
            })
        });
    }
    con(|a| {
        a.faltan = a.contar_faltan();
        if c.roto.is_some() {
            a.roto = c.roto.clone();
        }
    });
    c
}

/// Muestra todas las carpetas sin abrir Vitral (`--mostrar-todo`).
pub fn mostrar_todo(escritorio: &Path, datos: &Path) -> bool {
    let grupos = Grupos::leer(datos);
    let todas = grupos.as_ref().map(|g| agrupadas(&g.0)).unwrap_or_default();
    let c = ocultar::aplicar(escritorio, datos, &[], &todas, |_| None);
    iconos::refrescar(escritorio);
    iconos::volver_con_calma(&c.mostradas);
    c.fallos.is_empty() && grupos.is_ok()
}

fn releer() {
    con(|a| {
        if let Ok((x, roto)) = Ajustes::leer(&a.datos) {
            a.ajustes = x;
            a.roto = roto.or(a.roto.take());
        }
        if let Ok((g, roto)) = Grupos::leer(&a.datos) {
            a.grupos = g;
            a.roto = roto.or(a.roto.take());
        }
        if let Ok((w, roto)) = Widgets::leer(&a.datos) {
            for c in Cual::TODOS {
                let (x, y) = (w.de(c), a.otros.de(c));
                if (x.visible, x.estilo, x.compacto) != (y.visible, y.estilo, y.compacto) {
                    a.desplegado[c as usize] = false;
                }
            }
            a.otros = w;
            a.roto = roto.or(a.roto.take());
        }
        if let Ok((p, roto)) = Pendientes::leer(&a.datos) {
            a.info.tareas = p.tareas;
            a.roto = roto.or(a.roto.take());
        }
        // Puede haber cambiado el dibujo sin cambiar de nombre
        a.mascota = None;
    });
    cerrar_abierto();
    let c = poner_carpetas(true);
    refrescar(false);
    avisar_roto();
    if !c.fallos.is_empty() {
        aviso(&format!("No se han podido agrupar: {}", c.fallos.join(", ")));
    }
}

fn avisar_roto() {
    if let Some(Some(r)) = con(|a| a.roto.take()) {
        aviso(&format!("Un archivo de ajustes estaba dañado. Se guardó como {}.", r.display()));
    }
}

fn programar_minuto(v: HWND) {
    let h = unsafe { GetLocalTime() };
    unsafe { SetTimer(Some(v), T_MINUTO, ms_hasta_minuto(h.wSecond, h.wMilliseconds) + 15, None) };
}

fn con_animaciones() -> bool {
    let mut b = BOOL(1);
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut b).cast()), Default::default());
    }
    b.as_bool()
}

fn minuto(vigia: HWND) {
    programar_minuto(vigia);
    let (mut otro_fondo, mut perdido, mut escala) = (false, false, false);
    con(|a| {
        otro_fondo = a.revisar_fondo();
        perdido = a.widgets.iter().any(|w| unsafe { !IsWindow(Some(w.v)).as_bool() }) || a.contar_faltan() != a.faltan;
        escala = a.widgets.iter().any(|w| w.escala != a.escala(w.que));
    });
    avisar_roto();
    if perdido {
        poner_carpetas(true);
    }
    if perdido || escala {
        refrescar(false);
    }
    if con(|a| a.revisar_equipo()) == Some(true) {
        actualizar(Cual::Equipo);
    }
    let reloj = con(|a| {
        let w = a.widgets.iter().find(|w| w.que == Que::Reloj)?;
        Some((w.v, a.posicion_guardada(Que::Reloj)))
    });
    let Some(Some((v, guardada))) = reloj else { return };
    if otro_fondo && let Some(p) = guardada {
        return colocar_en(v, p, false);
    }
    let anima = con_animaciones();
    con(|a| {
        a.paseo = match a.sitio_mascota {
            Some(desde) if anima && a.ajustes.mascota_visible => Some(Paseo { desde, inicio: Instant::now() }),
            _ => None,
        };
        let _ = a.pintar(v);
        if a.paseo.is_some() {
            unsafe { SetTimer(Some(vigia), T_PASEO, 33, None) };
        }
    });
}

fn paso_del_paseo(vigia: HWND) {
    con(|a| {
        if a.paseo.as_ref().is_none_or(|p| p.inicio.elapsed().as_millis() as f32 >= PASEO_MS) {
            a.paseo = None;
            let _ = unsafe { KillTimer(Some(vigia), T_PASEO) };
        }
        if let Some(v) = a.widgets.iter().find(|w| w.que == Que::Reloj).map(|w| w.v) {
            let _ = a.pintar(v);
        }
    });
}

// ---------- Grupos ----------

fn abrir_carpeta(nombre: &str) {
    let Some(ruta) = con(|a| a.escritorio.join(nombre)) else { return };
    if !ruta.is_dir() {
        return aviso(&format!("«{nombre}» ya no está en el escritorio."));
    }
    // En otro proceso: ShellExecute deja cargados unos 6 MB de bibliotecas del Explorador
    let abierta =
        std::env::current_exe().and_then(|yo| std::process::Command::new(yo).arg("--abrir").arg(&ruta).spawn());
    if abierta.is_err() {
        aviso(&format!("No se ha podido abrir «{nombre}»."));
    }
}

fn cerrar_abierto() {
    let v = con(|a| {
        let x = a.abierto.take()?;
        a.ultimo_cierre = Some((x.grupo, Instant::now()));
        Some(x.v)
    });
    if let Some(Some(v)) = v {
        let _ = unsafe { DestroyWindow(v) };
    }
}

fn abrir_grupo(id: u32) {
    // El mismo clic que la cierra al perder el foco no debe volver a abrirla
    let recien = con(|a| {
        a.abierto.as_ref().is_some_and(|x| x.grupo == id)
            || a.ultimo_cierre.is_some_and(|(g, t)| g == id && t.elapsed().as_millis() < 250)
    });
    cerrar_abierto();
    if recien != Some(false) {
        return;
    }
    let Ok(v) = crear_ventana(CLASE_ABIERTO, None) else { return };
    let hecho = con(|a| {
        let g = a.grupos.de(id)?.clone();
        let carpetas = a.existentes(&g);
        let w = a.widgets.iter().find(|w| w.que == Que::Grupo(id))?;
        let escala = w.escala;
        let grupo = Rect::new(w.x as f32, w.y as f32, w.lienzo.ancho as f32, w.lienzo.alto as f32);
        let (escena, zonas) = componer_abierto(&g.nombre, &carpetas);
        let (an, al) = ((escena.caja.w * escala).ceil(), (escena.caja.h * escala).ceil());
        let (x, y) = junto_a(grupo, (an, al), area());
        let mut imagenes = Imagenes::default();
        imagenes.cargar(&a.pintor, &a.escritorio, carpetas.clone(), &escena, escala);
        let lienzo = Lienzo::nuevo(an as i32, al as i32).ok()?;
        a.abierto = Some(Abierto {
            v,
            grupo: id,
            carpetas,
            zonas,
            escena,
            lienzo,
            escala,
            x: x as i32,
            y: y as i32,
            imagenes,
            sobre: None,
        });
        a.pintar_abierto().ok()
    });
    unsafe {
        if hecho.flatten().is_none() {
            let _ = DestroyWindow(v);
            return;
        }
        let _ = ShowWindow(v, SW_SHOW);
        let _ = SetForegroundWindow(v);
    }
}

extern "system" fn proceso_abierto(v: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let punto = || ((l.0 & 0xffff) as i16 as f32, (l.0 >> 16 & 0xffff) as i16 as f32);
    let sobre = |a: &Abierto| {
        let (x, y) = punto();
        a.zonas.iter().position(|z| z.contiene(x / a.escala, y / a.escala))
    };
    let elegir = |i: Option<usize>| {
        con(|a| {
            if let Some(x) = &mut a.abierto
                && x.sobre != i
            {
                x.sobre = i;
                let _ = a.pintar_abierto();
            }
        });
    };
    match m {
        WM_ACTIVATE if w.0 & 0xffff == WA_INACTIVE as usize => unsafe {
            if let Ok(vigia) = FindWindowW(CLASE_VIGIA, None) {
                let _ = PostMessageW(Some(vigia), MSJ_CERRAR_ABIERTO, WPARAM(v.0 as usize), LPARAM(0));
            }
        },
        WM_MOUSEMOVE => {
            let i = con(|a| a.abierto.as_ref().and_then(sobre)).flatten();
            elegir(i);
        }
        WM_LBUTTONUP => {
            let n = con(|a| a.abierto.as_ref().and_then(|x| x.carpetas.get(sobre(x)?).cloned())).flatten();
            if let Some(n) = n {
                cerrar_abierto();
                abrir_carpeta(&n);
            }
        }
        WM_KEYDOWN => {
            let Some(Some((actual, n, columnas))) = con(|a| {
                let x = a.abierto.as_ref()?;
                let y0 = x.zonas.first()?.y;
                Some((x.sobre, x.zonas.len(), x.zonas.iter().filter(|z| z.y == y0).count()))
            }) else {
                if w.0 == VK_ESCAPE.0 as usize {
                    cerrar_abierto();
                }
                return LRESULT(0);
            };
            let salto = |d: isize| Some(actual.map_or(0, |i| (i as isize + d).clamp(0, n as isize - 1) as usize));
            match VIRTUAL_KEY(w.0 as u16) {
                VK_ESCAPE => cerrar_abierto(),
                VK_RIGHT | VK_TAB => elegir(salto(1)),
                VK_LEFT => elegir(salto(-1)),
                VK_DOWN => elegir(salto(columnas as isize)),
                VK_UP => elegir(salto(-(columnas as isize))),
                VK_RETURN | VK_SPACE => {
                    let n = con(|a| a.abierto.as_ref().and_then(|x| x.carpetas.get(x.sobre?).cloned())).flatten();
                    if let Some(n) = n {
                        cerrar_abierto();
                        abrir_carpeta(&n);
                    }
                }
                _ => {}
            }
        }
        _ => return unsafe { DefWindowProcW(v, m, w, l) },
    }
    LRESULT(0)
}

// ---------- Pendientes, Puertos y Equipo ----------

fn ventana_de(c: Cual) -> Option<HWND> {
    con(|a| a.widgets.iter().find(|w| w.que == Que::Otro(c)).map(|w| w.v)).flatten()
}

fn actualizar(c: Cual) {
    if let Some(v) = ventana_de(c) {
        ajustar(v, false);
    }
}

fn desplegar(c: Cual, si: bool) {
    con(|a| a.desplegado[c as usize] = si);
    actualizar(c);
    vigilar_fuera();
}

/// Mientras haya un círculo desplegado, mira si se pulsa fuera. El resto del tiempo no cuesta nada.
fn vigilar_fuera() {
    con(|a| unsafe {
        if Cual::TODOS.into_iter().any(|c| a.otros.de(c).compacto && a.abierto(c)) {
            olvidar_pulsaciones();
            SetTimer(Some(a.vigia), T_FUERA, 120, None);
        } else {
            let _ = KillTimer(Some(a.vigia), T_FUERA);
        }
    });
}

/// `GetAsyncKeyState` recuerda lo pulsado desde la última pregunta.
fn olvidar_pulsaciones() {
    for t in [VK_LBUTTON, VK_RBUTTON, VK_ESCAPE] {
        unsafe { GetAsyncKeyState(t.0 as i32) };
    }
}

fn mirar_fuera() {
    let pulsado = |t: VIRTUAL_KEY| unsafe { GetAsyncKeyState(t.0 as i32) } != 0;
    let (raton, esc) = (pulsado(VK_LBUTTON) | pulsado(VK_RBUTTON), pulsado(VK_ESCAPE));
    if ARRASTRE.get().is_some() || !(raton || esc) {
        return;
    }
    let en_escritorio = || unsafe { vista_iconos().is_ok_and(|v| GetAncestor(v, GA_ROOT) == GetForegroundWindow()) };
    let nuestro = || unsafe {
        let v = WindowFromPoint(cursor());
        let mut id = 0;
        GetWindowThreadProcessId(v, Some(&mut id));
        id == std::process::id() || FindWindowW(None, TITULO_PANEL).is_ok_and(|p| p == GetAncestor(v, GA_ROOT))
    };
    if (raton && !nuestro()) || (esc && NUEVA.get().is_none() && en_escritorio()) {
        cerrar_nueva(true);
        for c in Cual::TODOS {
            if con(|a| a.otros.de(c).compacto && a.abierto(c)) == Some(true) {
                desplegar(c, false);
            }
        }
    }
}

fn hacer(a: Accion, v: HWND) {
    match a {
        Accion::Tarea(i) => {
            con(|a| a.guardar_pendientes(|p| p.alternar(i)));
            actualizar(Cual::Pendientes);
        }
        Accion::Limpiar => {
            con(|a| a.guardar_pendientes(|p| p.limpiar()));
            actualizar(Cual::Pendientes);
        }
        Accion::Nueva if NUEVA.get().is_some() => cerrar_nueva(true),
        Accion::Nueva => abrir_nueva(v),
        Accion::AbrirPuerto(p) => {
            let r = std::env::current_exe().and_then(|yo| Command::new(yo).arg("--web").arg(p.to_string()).spawn());
            if r.is_err() {
                aviso("No se ha podido abrir el navegador.");
            }
        }
        Accion::CerrarPuerto(p) => cerrar_puerto(p),
    }
}

fn cerrar_puerto(puerto: u16) {
    if PREGUNTANDO.get() {
        return;
    }
    let Some(Some((vigia, p, otros))) = con(|a| {
        let p = a.info.puertos.iter().find(|p| p.puerto == puerto)?.clone();
        let otros = a.info.puertos.iter().filter(|o| o.pid == p.pid && o.puerto != puerto);
        Some((a.vigia, p.clone(), otros.map(|o| o.puerto.to_string()).collect::<Vec<_>>()))
    }) else {
        return;
    };
    // Se abre antes de preguntar: así, aunque se tarde en contestar, no puede acabar siendo otro programa
    let proceso = sistema::Proceso::abrir(p.pid, PROCESS_TERMINATE);
    let sigue = sistema::escuchas().contains(&(puerto, p.pid));
    if sigue {
        let Ok(proceso) = proceso else { return aviso(&format!("Windows no deja cerrar {}.", p.programa)) };
        let de = if p.proyecto.is_empty() { String::new() } else { format!(" de «{}»", p.proyecto) };
        let mas = if otros.is_empty() { String::new() } else { format!(" También usa: {}.", otros.join(", ")) };
        let texto = format!(
            "¿Cerrar {}{de}, que usa el puerto {puerto}?{mas}\n\nEl programa termina al momento y lo que no haya guardado se pierde.",
            p.programa
        );
        PREGUNTANDO.set(true);
        let modo = MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2 | MB_SETFOREGROUND | MB_TOPMOST;
        let r = unsafe { MessageBoxW(Some(vigia), &HSTRING::from(texto), w!("Vitral"), modo) };
        PREGUNTANDO.set(false);
        if r != IDYES {
            return;
        }
        if proceso.terminar().is_err() {
            return aviso(&format!("No se ha podido cerrar {}.", p.programa));
        }
    }
    unsafe { SetTimer(Some(vigia), T_PUERTOS, 300, None) };
}

/// Una línea para escribir, justo debajo del widget.
fn abrir_nueva(widget: HWND) {
    let Some(Some((x, y, an, al, k))) =
        con(|a| a.widget(widget).map(|w| (w.x, w.y, w.lienzo.ancho, w.lienzo.alto, w.escala)))
    else {
        return;
    };
    let px = |n: f32| (n * k).round() as i32;
    let (g, w, h) = (area(), an - px(8.0), px(44.0));
    let debajo = y + al;
    let y = if (debajo + h) as f32 <= g.y + g.h { debajo } else { y - h };
    unsafe {
        let Ok(modulo) = GetModuleHandleW(None) else { return };
        let modulo = Some(modulo.into());
        let ex = WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
        let nombre = w!("Nuevo pendiente");
        let Ok(v) = CreateWindowExW(ex, CLASE_NUEVA, nombre, WS_POPUP, x + px(4.0), y, w, h, None, None, modulo, None)
        else {
            return;
        };
        let c = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(v, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const c).cast(), 4);
        let estilo = WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32);
        let alto = px(26.0);
        let caja = (px(14.0), (h - alto) / 2, w - px(28.0), alto);
        let Ok(e) = CreateWindowExW(
            Default::default(),
            w!("EDIT"),
            None,
            estilo,
            caja.0,
            caja.1,
            caja.2,
            caja.3,
            Some(v),
            None,
            modulo,
            None,
        ) else {
            let _ = DestroyWindow(v);
            return;
        };
        let letra = CreateFontW(
            -px(18.0),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            w!("Segoe UI Variable Text"),
        );
        SetWindowLongPtrW(v, GWLP_USERDATA, letra.0 as isize);
        SendMessageW(e, WM_SETFONT, Some(WPARAM(letra.0 as usize)), Some(LPARAM(0)));
        SendMessageW(e, EM_SETLIMITTEXT, Some(WPARAM(60)), Some(LPARAM(0)));
        let pista = w!("Escribe y pulsa Intro");
        SendMessageW(e, EM_SETCUEBANNER, Some(WPARAM(1)), Some(LPARAM(pista.as_ptr() as isize)));
        NUEVA.set(Some(v));
        let _ = ShowWindow(v, SW_SHOW);
        let _ = SetForegroundWindow(v);
        let _ = SetFocus(Some(e));
    }
}

fn cerrar_nueva(guardar: bool) {
    let Some(v) = NUEVA.take() else { return };
    let mut b = [0u16; 128];
    let texto = unsafe {
        let n = FindWindowExW(Some(v), None, w!("EDIT"), None).map_or(0, |e| GetWindowTextW(e, &mut b));
        let _ = DestroyWindow(v);
        String::from_utf16_lossy(&b[..n as usize])
    };
    if guardar && !texto.trim().is_empty() {
        con(|a| {
            a.guardar_pendientes(|p| {
                p.anadir(&texto);
            })
        });
        actualizar(Cual::Pendientes);
    }
}

extern "system" fn proceso_nueva(v: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    const FONDO: COLORREF = COLORREF(0x28_26_26);
    unsafe {
        match m {
            WM_CTLCOLOREDIT => {
                let dc = HDC(w.0 as *mut _);
                SetTextColor(dc, COLORREF(0xec_f1_f3));
                SetBkColor(dc, FONDO);
                SetDCBrushColor(dc, FONDO);
                return LRESULT(GetStockObject(DC_BRUSH).0 as isize);
            }
            WM_ERASEBKGND => {
                let dc = HDC(w.0 as *mut _);
                let mut r = RECT::default();
                let _ = GetClientRect(v, &mut r);
                SetDCBrushColor(dc, FONDO);
                FillRect(dc, &r, HBRUSH(GetStockObject(DC_BRUSH).0));
                return LRESULT(1);
            }
            WM_ACTIVATE if w.0 & 0xffff == WA_INACTIVE as usize => {
                if let Ok(vigia) = FindWindowW(CLASE_VIGIA, None) {
                    let _ = PostMessageW(Some(vigia), MSJ_CERRAR_NUEVA, WPARAM(v.0 as usize), LPARAM(0));
                }
            }
            WM_NCDESTROY => {
                let _ = DeleteObject(HGDIOBJ(GetWindowLongPtrW(v, GWLP_USERDATA) as *mut _));
            }
            _ => {}
        }
        DefWindowProcW(v, m, w, l)
    }
}

/// Intro y Esc en la línea de un pendiente. Devuelve si el mensaje era para eso.
fn tecla_de_nueva(m: &MSG) -> bool {
    let suya = NUEVA.get().is_some_and(|v| unsafe { GetParent(m.hwnd) }.is_ok_and(|p| p == v));
    let tecla = VIRTUAL_KEY(m.wParam.0 as u16);
    if !suya || m.message != WM_KEYDOWN || (tecla != VK_RETURN && tecla != VK_ESCAPE) {
        return false;
    }
    cerrar_nueva(tecla == VK_RETURN);
    true
}

// ---------- Widgets ----------

extern "system" fn proceso_widget(v: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_LBUTTONDOWN => {
                if let Some(Some((x, y))) = con(|a| a.widget(v).map(|w| (w.x, w.y))) {
                    ARRASTRE.set(Some(Arrastre { v, cursor: cursor(), x, y, movido: false }));
                    SetCapture(v);
                }
            }
            WM_MOUSEMOVE => {
                if let Some(mut a) = ARRASTRE.get().filter(|a| a.v == v) {
                    let c = cursor();
                    let (dx, dy) = (c.x - a.cursor.x, c.y - a.cursor.y);
                    if !a.movido && dx.abs().max(dy.abs()) < 6 {
                        return LRESULT(0);
                    }
                    let fijo = con(|p| match p.widget(v).map(|w| w.que) {
                        Some(Que::Grupo(id)) => p.grupos.de(id).is_some_and(|g| g.bloqueado),
                        Some(Que::Otro(_)) => false,
                        _ => p.ajustes.bloqueado,
                    });
                    if fijo != Some(false) {
                        return LRESULT(0);
                    }
                    if !a.movido {
                        cerrar_abierto();
                        cerrar_nueva(true);
                    }
                    a.movido = true;
                    ARRASTRE.set(Some(a));
                    con(|p| {
                        if let Some(w) = p.widget(v) {
                            (w.x, w.y) = (a.x + dx, a.y + dy);
                        }
                    });
                    let (x, y) = en_madre(v, a.x + dx, a.y + dy);
                    let _ = SetWindowPos(v, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
                }
            }
            WM_LBUTTONUP => {
                let a = ARRASTRE.take();
                let _ = ReleaseCapture();
                match a.filter(|a| a.v == v) {
                    Some(a) if a.movido => soltar(v),
                    Some(_) => clic(v, l),
                    None => {}
                }
            }
            // Otra ventana se quedó con el ratón a mitad del arrastre
            WM_CAPTURECHANGED => {
                if ARRASTRE.take().is_some_and(|a| a.v == v && a.movido) {
                    soltar(v);
                }
            }
            WM_RBUTTONUP => menu_widget(v),
            _ => return DefWindowProcW(v, m, w, l),
        }
        LRESULT(0)
    }
}

fn soltar(v: HWND) {
    // Desplegado no se aparta de los iconos: ya lo hará al recogerse
    let suelto = con(|a| {
        let w = a.widget(v)?;
        let (que, p) = (w.que, (w.x, w.y));
        let Que::Otro(c) = que else { return None };
        if !a.abierto(c) {
            return None;
        }
        a.widget(v)?.casa = p;
        a.desplegar_en_casa(v);
        let w = a.widget(v)?;
        w.casa = (w.x, w.y);
        let p = (w.x as f32, w.y as f32);
        a.guardar_posicion(que, p);
        Some(())
    });
    olvidar_pulsaciones();
    if suelto.flatten().is_some() {
        return;
    }
    if let Some(Some((x, y))) = con(|a| a.widget(v).map(|w| (w.x, w.y))) {
        colocar_en(v, (x as f32, y as f32), true);
    }
}

fn clic(v: HWND, l: LPARAM) {
    let (x, y) = ((l.0 & 0xffff) as i16 as f32, (l.0 >> 16 & 0xffff) as i16 as f32);
    olvidar_pulsaciones();
    let otro = con(|a| {
        let w = a.widget(v)?;
        let Que::Otro(c) = w.que else { return None };
        let i = w.zonas.iter().position(|z| z.contiene(x / w.escala, y / w.escala));
        Some((c, i.map(|i| w.acciones[i]), se_despliega(c, a.otros.de(c)), a.desplegado[c as usize]))
    });
    if let Some((c, accion, plegable, abierto)) = otro.flatten() {
        match accion {
            Some(a) => hacer(a, v),
            None if plegable => {
                cerrar_nueva(true);
                desplegar(c, !abierto);
            }
            None => {}
        }
        return;
    }
    let que = con(|a| {
        let w = a.widget(v)?;
        let Que::Grupo(id) = w.que else { return None };
        let i = w.zonas.iter().position(|z| z.contiene(x / w.escala, y / w.escala));
        Some((id, !w.zonas.is_empty(), i.and_then(|i| w.imagenes.clave.0.get(i).cloned())))
    });
    match que.flatten() {
        Some((_, true, Some(n))) => abrir_carpeta(&n),
        Some((id, false, _)) => abrir_grupo(id),
        _ => {}
    }
}

/// Enseña un menú junto al cursor y devuelve la opción elegida, empezando en 1. Un texto vacío separa.
fn menu(opciones: &[&str]) -> usize {
    let Some(vigia) = con(|a| a.vigia) else { return 0 };
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return 0 };
        for (i, o) in opciones.iter().enumerate() {
            let _ = if o.is_empty() {
                AppendMenuW(m, MF_SEPARATOR, 0, None)
            } else {
                AppendMenuW(m, MF_STRING, i + 1, &HSTRING::from(*o))
            };
        }
        let c = cursor();
        // Sin esto el menú no se cierra al pulsar fuera
        let _ = SetForegroundWindow(vigia);
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, c.x, c.y, None, vigia, None);
        let _ = DestroyMenu(m);
        r.0 as usize
    }
}

fn menu_widget(v: HWND) {
    let Some(Some(que)) = con(|a| a.widget(v).map(|w| w.que)) else { return };
    cerrar_abierto();
    cerrar_nueva(true);
    match que {
        Que::Otro(c) => {
            let compacto = con(|a| a.otros.de(c).compacto) == Some(true);
            let modo = if compacto { "Quitar modo compacto" } else { "Modo compacto" };
            let configurar = format!("Configurar {}", c.nombre().to_lowercase());
            match menu(&["Siguiente estilo", modo, &configurar, "", "Ocultar"]) {
                1 => con(|a| a.guardar_otros(|w| w.de_mut(c).estilo = (w.de(c).estilo + 1) % 4)),
                2 => con(|a| a.guardar_otros(|w| w.de_mut(c).compacto = !compacto)),
                3 => return abrir_panel(["--pendientes", "--puertos", "--equipo"][c as usize]),
                5 => con(|a| a.guardar_otros(|w| w.de_mut(c).visible = false)),
                _ => return,
            };
            con(|a| a.desplegado[c as usize] = false);
            refrescar(false);
        }
        Que::Reloj => {
            let ops = ["Siguiente estilo", "Configurar reloj", "", "Bloquear posición", "Ocultar reloj"];
            match menu(&ops) {
                1 => {
                    con(|a| a.guardar_ajustes(|x| x.estilo = x.estilo.siguiente()));
                }
                2 => return abrir_panel("--reloj"),
                4 => {
                    con(|a| a.guardar_ajustes(|x| x.bloqueado = true));
                }
                5 => {
                    con(|a| a.guardar_ajustes(|x| x.visible = false));
                }
                _ => return,
            }
            refrescar(false);
        }
        Que::Grupo(id) => {
            let fijo = con(|a| a.grupos.de(id).is_some_and(|g| g.bloqueado)) == Some(true);
            let bloqueo = if fijo { "Desbloquear posición" } else { "Bloquear posición" };
            match menu(&["Siguiente estilo", "Configurar grupos", "", bloqueo, "Deshacer grupo"]) {
                1 => {
                    con(|a| {
                        a.guardar_grupos(|g| g.de_mut(id).into_iter().for_each(|g| g.estilo = g.estilo.siguiente()))
                    });
                }
                2 => return abrir_panel("--grupos"),
                4 => {
                    con(|a| a.guardar_grupos(|g| g.de_mut(id).into_iter().for_each(|g| g.bloqueado = !fijo)));
                }
                5 => {
                    con(|a| a.guardar_grupos(|g| g.quitar(id)));
                    poner_carpetas(true);
                }
                _ => return,
            }
            refrescar(false);
        }
    }
}

// ---------- Icono junto a la hora y panel ----------

fn bandeja(vigia: HWND) -> NOTIFYICONDATAW {
    let mut n = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: vigia,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: MSJ_BANDEJA,
        ..Default::default()
    };
    unsafe {
        let modulo = GetModuleHandleW(None).unwrap_or_default();
        let (w, h) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
        #[allow(clippy::manual_dangling_ptr)]
        let recurso = PCWSTR(1 as _);
        n.hIcon = LoadImageW(Some(modulo.into()), recurso, IMAGE_ICON, w, h, LR_SHARED)
            .map(|i| HICON(i.0))
            .unwrap_or_default();
    }
    copiar(&mut n.szTip, "Vitral");
    n
}

fn copiar(donde: &mut [u16], texto: &str) {
    let n = donde.len() - 1;
    for (d, c) in donde[..n].iter_mut().zip(texto.encode_utf16()) {
        *d = c;
    }
}

fn aviso(texto: &str) {
    let Some(v) = con(|a| a.vigia) else { return };
    let mut n = bandeja(v);
    n.uFlags |= NIF_INFO;
    n.dwInfoFlags = NIIF_WARNING;
    copiar(&mut n.szInfoTitle, "Vitral");
    copiar(&mut n.szInfo, texto);
    let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &n) };
}

fn abrir_panel(pagina: &str) {
    let Ok(yo) = std::env::current_exe() else { return };
    let c = cursor();
    let panel = yo.with_file_name("vitral-panel.exe");
    if unsafe { FindWindowW(None, TITULO_PANEL) }.is_err() || !pagina.is_empty() {
        let mut o = Command::new(panel);
        if !pagina.is_empty() {
            o.arg(pagina);
        }
        o.arg("--en").arg(format!("{},{}", c.x, c.y)).creation_flags(0x0800_0000);
        if o.spawn().is_err() {
            aviso("No se encuentra vitral-panel.exe junto a Vitral.");
        }
    }
}

fn alternar_panel() {
    unsafe {
        match FindWindowW(None, TITULO_PANEL) {
            Ok(p) => {
                let _ = PostMessageW(Some(p), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            Err(_) => abrir_panel(""),
        }
    }
}

fn menu_bandeja() {
    let Some((visible, fijo)) = con(|a| (a.ajustes.visible, a.ajustes.bloqueado)) else { return };
    let ver = if visible { "Ocultar reloj" } else { "Mostrar reloj" };
    let bloqueo = if fijo { "Desbloquear reloj" } else { "Bloquear reloj" };
    match menu(&["Configurar Vitral", "", ver, bloqueo, "", "Salir"]) {
        1 => return abrir_panel("--inicio"),
        3 => {
            con(|a| a.guardar_ajustes(|x| x.visible = !visible));
        }
        4 => {
            con(|a| a.guardar_ajustes(|x| x.bloqueado = !fijo));
        }
        6 => return salir(),
        _ => return,
    }
    refrescar(false);
}

fn salir() {
    if SALIENDO.replace(true) {
        return;
    }
    if let Ok(p) = unsafe { FindWindowW(None, TITULO_PANEL) } {
        let _ = unsafe { PostMessageW(Some(p), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
    cerrar_abierto();
    cerrar_nueva(true);
    poner_carpetas(false);
    let Some((vigia, vs)) = con(|a| (a.vigia, a.widgets.drain(..).map(|w| w.v).collect::<Vec<_>>())) else { return };
    unsafe {
        for v in vs {
            let _ = DestroyWindow(v);
        }
        let _ = Shell_NotifyIconW(NIM_DELETE, &bandeja(vigia));
        PostQuitMessage(0);
    }
}

pub fn arranca_con_windows() -> bool {
    use windows::Win32::System::Registry::*;
    let clave = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
    // El Administrador de tareas no lo quita de ahí: apunta aparte que está desactivado (primer byte impar)
    let permiso = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
    let (mut b, mut n) = ([0u8; 64], 64);
    unsafe {
        let puesto = RegGetValueW(HKEY_CURRENT_USER, clave, w!("Vitral"), RRF_RT_REG_SZ, None, None, None).is_ok();
        let destino = Some(b.as_mut_ptr().cast());
        let r = RegGetValueW(HKEY_CURRENT_USER, permiso, w!("Vitral"), RRF_RT_REG_BINARY, None, destino, Some(&mut n));
        puesto && !(r.is_ok() && b[0] & 1 == 1)
    }
}

extern "system" fn proceso_vigia(v: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    thread_local!(static BARRA: u32 = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
    unsafe {
        match m {
            // Lo que llega a mitad de otra cosa se deja para enseguida, no se pierde
            WM_TIMER if ocupada() => {
                SetTimer(Some(v), w.0, 50, None);
            }
            MSJ_RELEER | MSJ_SALIR | MSJ_PANEL | MSJ_SITIO | MSJ_BANDEJA | MSJ_CERRAR_ABIERTO | MSJ_CERRAR_NUEVA
                if ocupada() =>
            {
                let _ = PostMessageW(Some(v), m, w, l);
            }
            WM_TIMER => match w.0 {
                T_MINUTO => minuto(v),
                T_PASEO => paso_del_paseo(v),
                T_FUERA => mirar_fuera(),
                T_PUERTOS => {
                    SetTimer(Some(v), T_PUERTOS, PUERTOS_MS, None);
                    if con(|a| a.revisar_puertos()) == Some(true) {
                        actualizar(Cual::Puertos);
                    }
                }
                // El Explorador ha vuelto: en cuanto exista la vista de iconos, todo a su sitio
                T_EXPLORADOR if vista_iconos().is_ok() => {
                    let _ = KillTimer(Some(v), T_EXPLORADOR);
                    poner_carpetas(true);
                    refrescar(true);
                }
                T_PANTALLA => {
                    let _ = KillTimer(Some(v), T_PANTALLA);
                    refrescar(true);
                }
                _ => {}
            },
            // Mientras se atiende un mensaje enviado por otro programa, Windows no deja preguntar nada al
            // Explorador: se deja para enseguida
            WM_TIMECHANGE | WM_POWERBROADCAST => {
                SetTimer(Some(v), T_MINUTO, 10, None);
                return LRESULT(1);
            }
            MSJ_RELEER | MSJ_SALIR | MSJ_PANEL | MSJ_SITIO if InSendMessage().as_bool() => {
                let _ = PostMessageW(Some(v), m, w, l);
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED => {
                SetTimer(Some(v), T_PANTALLA, 600, None);
            }
            WM_SETTINGCHANGE if w.0 == SPI_SETWORKAREA.0 as usize => {
                SetTimer(Some(v), T_PANTALLA, 600, None);
            }
            MSJ_RELEER => releer(),
            MSJ_SITIO => {
                con(|a| {
                    if let Some(c) = w.0.checked_sub(1).and_then(|i| Cual::TODOS.get(i)) {
                        a.desplegado[*c as usize] = false;
                        return a.guardar_otros(|x| x.de_mut(*c).posicion = None);
                    }
                    let fondo = a.fondo.clone().unwrap_or_default();
                    a.guardar_ajustes(|x| {
                        x.ultima = None;
                        x.posiciones.remove(&fondo);
                    });
                });
                refrescar(true);
            }
            MSJ_PANEL => abrir_panel("--inicio"),
            MSJ_SALIR => salir(),
            MSJ_CERRAR_ABIERTO => {
                if con(|a| a.abierto.as_ref().is_some_and(|x| x.v.0 as usize == w.0)) == Some(true) {
                    cerrar_abierto();
                }
            }
            MSJ_CERRAR_NUEVA => {
                if NUEVA.get().is_some_and(|x| x.0 as usize == w.0) {
                    cerrar_nueva(true);
                }
            }
            MSJ_DIBUJOS => return LRESULT(con(|a| a.dibujos).unwrap_or(-1)),
            MSJ_BANDEJA => match l.0 as u32 {
                WM_LBUTTONUP => alternar_panel(),
                WM_RBUTTONUP => menu_bandeja(),
                _ => {}
            },
            // Si no va a arrancar solo, no deja carpetas ocultas al apagar
            WM_ENDSESSION if w.0 != 0 && !arranca_con_windows() => {
                SALIENDO.set(true);
                if let Some((e, d, t)) = con(|a| (a.escritorio.clone(), a.datos.clone(), agrupadas(&a.grupos))) {
                    let c = ocultar::aplicar(&e, &d, &[], &t, |_| None);
                    ocultar::apuntar_sitios(&d, &c.mostradas);
                }
                PostQuitMessage(0);
            }
            _ if m == BARRA.with(|b| *b) => {
                let _ = Shell_NotifyIconW(NIM_ADD, &bandeja(v));
                SetTimer(Some(v), T_EXPLORADOR, 200, None);
            }
            _ => return DefWindowProcW(v, m, w, l),
        }
        LRESULT(0)
    }
}

pub fn iniciar(escritorio: PathBuf, datos: PathBuf) -> Result<()> {
    unsafe {
        let modulo = GetModuleHandleW(None)?;
        type Proceso = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
        let clases: [(PCWSTR, Proceso); 4] = [
            (CLASE_VIGIA, proceso_vigia),
            (CLASE_WIDGET, proceso_widget),
            (CLASE_ABIERTO, proceso_abierto),
            (CLASE_NUEVA, proceso_nueva),
        ];
        for (nombre, f) in clases {
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(f),
                hInstance: modulo.into(),
                lpszClassName: nombre,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                ..Default::default()
            });
        }
        let vigia = crear_ventana(CLASE_VIGIA, None)?;
        let (ajustes, roto) = Ajustes::leer(&datos).unwrap_or_default();
        let (grupos, grupos_rotos) = Grupos::leer(&datos).unwrap_or_default();
        let (otros, otros_rotos) = Widgets::leer(&datos).unwrap_or_default();
        let (pendientes, tareas_rotas) = Pendientes::leer(&datos).unwrap_or_default();
        let mut app = App {
            vigia,
            pintor: Pintor::nuevo()?,
            datos,
            escritorio,
            ajustes,
            grupos,
            otros,
            info: Datos { tareas: pendientes.tareas, ..Default::default() },
            escuchas: vec![],
            desplegado: [false; 3],
            widgets: vec![],
            abierto: None,
            ultimo_cierre: None,
            paseo: None,
            sitio_mascota: None,
            mascota: None,
            fondo: None,
            fondo_fecha: None,
            dibujos: 0,
            faltan: 0,
            roto: roto.or(grupos_rotos).or(otros_rotos).or(tareas_rotas),
        };
        app.revisar_fondo();
        APP.set(Some(app));
        let _ = Shell_NotifyIconW(NIM_ADD, &bandeja(vigia));
        // Al apagar no dio tiempo a devolver los iconos a su sitio
        if let Some(d) = con(|a| a.datos.clone()) {
            iconos::volver_con_calma(&ocultar::recoger_sitios(&d));
        }
        // Un archivo de grupos dañado no debe sacar al escritorio lo que estaba agrupado… ni perderlo: se muestra
        poner_carpetas(true);
        refrescar(false);
        programar_minuto(vigia);
        avisar_roto();
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if tecla_de_nueva(&m) {
                continue;
            }
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    // Antes de que Windows descargue Direct2D, no al destruirse el hilo
    drop(APP.take());
    Ok(())
}
