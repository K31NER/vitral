//! El reloj, los grupos y los demás widgets sobre el escritorio.
//!
//! Regla de este archivo: nunca se llama al Explorador (COM) ni a un menú con `APP` prestada, porque
//! mientras esperan pueden entrar mensajes que también la necesitan.
mod avisos;
mod funciones;
mod menu;

use crate::{
    clima::segundos,
    iconos, imagen,
    mesa::Mesa,
    musica::Escucha,
    ocultar,
    pintor::{Dibujo, Foto, Lienzo, Mascota, Pintor},
    sistema, soltar,
    tiempo::ms_hasta_minuto,
    trabajo::{self, Hecho},
};
use avisos::aviso;
use std::{
    cell::{Cell, RefCell},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};
use vitral_nucleo::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::PROCESS_TERMINATE;
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, EM_SETCUEBANNER, EM_SETLIMITTEXT, EM_SETSEL, WM_MOUSELEAVE};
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
/// Vuelve a su sitio inicial el reloj (0) o un widget (desde 1, en el orden de `Cual`).
const MSJ_SITIO: u32 = WM_APP + 7;
const MSJ_BANDEJA: u32 = WM_APP + 5;
/// Responde cuántas veces se ha dibujado; lo usan las pruebas.
const MSJ_DIBUJOS: u32 = WM_APP + 6;

const MSJ_CERRAR_NUEVA: u32 = WM_APP + 8;
/// Hay un `clima.toml` nuevo.
pub const MSJ_CLIMA: u32 = WM_APP + 9;
const MSJ_MUSICA: u32 = WM_APP + 10;
/// Se pulsó «Añadir» en la ventana de una fecha.
const MSJ_ACEPTAR_NUEVA: u32 = WM_APP + 11;
/// El panel pide probar la alarma.
const MSJ_PROBAR: u32 = WM_APP + 12;
/// Ha acabado algo de Limpieza o de Proyectos.
const MSJ_TRABAJO: u32 = WM_APP + 13;
const MSJ_SONIDO: u32 = WM_APP + 14;
/// Algo entra (1), se va (0) o se suelta (2) en la Bandeja.
const MSJ_SOLTAR: u32 = WM_APP + 15;

const T_MINUTO: usize = 1;
const T_PASEO: usize = 2;
const T_EXPLORADOR: usize = 3;
const T_PANTALLA: usize = 4;

const T_PUERTOS: usize = 5;
const T_FUERA: usize = 6;
const T_VUELO: usize = 7;
/// Cambia lo que dice la cápsula del reloj.
const T_CAPSULA: usize = 8;
/// Acaba el temporizador o una alarma pospuesta.
const T_SUENA: usize = 9;
const T_MECE: usize = 10;
const T_COLOR: usize = 11;

const PASEO_MS: f32 = 900.0;
const PUERTOS_MS: u32 = 10_000;
const REPOS_CADA: Duration = Duration::from_secs(300);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Que {
    Reloj,
    Grupo(u32),
    Otro(Cual),
    /// Alarma, temporizador y cronómetro, junto al reloj.
    Capsula,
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
    /// El reloj ya dibujado sin la mascota, para mover solo a ella.
    fondo: Option<(Escena, Vec<u8>)>,
}

/// Algo que se está abriendo o cerrando.
struct EnVuelo {
    v: HWND,
    vuelo: Vuelo,
    inicio: Instant,
    lienzo: Lienzo,
    /// Esquina del lienzo en la pantalla.
    x: f32,
    y: f32,
    /// De donde salen los colores de la funda; nada si va dentro de las fotos.
    fondo: Option<Escena>,
    escala: f32,
    detalle: u32,
    grande: Foto,
    chica: Option<(Foto, Rect)>,
    /// Lo último pintado.
    puesto: Option<Cuadro>,
}

/// Cómo se ve un widget antes de cambiar de tamaño.
struct Retrato {
    forma: Forma,
    foto: Foto,
    escena: Escena,
}

struct App {
    vigia: HWND,
    pintor: Pintor,
    datos: PathBuf,
    /// El escritorio propio y el común a todos los usuarios.
    lugares: Vec<PathBuf>,
    ajustes: Ajustes,
    grupos: Grupos,
    otros: Widgets,
    info: Datos,
    escuchas: Vec<(u16, u32)>,
    /// Desplegados, en el orden de `Cual`.
    desplegado: [bool; Cual::TODOS.len()],
    widgets: Vec<Widget>,
    abierto: Option<Abierto>,
    /// La ventana de un grupo mientras se va.
    cerrando: Option<HWND>,
    vuelos: Vec<EnVuelo>,
    /// Pinta sin enseñarlo: lo hará la animación.
    callado: bool,
    escucha: Option<Escucha>,
    caratula: Option<Arc<Vec<u8>>>,
    /// Cambia con cada carátula.
    version: u32,
    clima: Option<Clima>,
    /// Último intento de saber el tiempo, en segundos desde 1970.
    clima_pedido: Option<u64>,
    ultimo_cierre: Option<(u32, Instant)>,
    paseo: Option<Paseo>,
    sitio_mascota: Option<SitioMascota>,
    mascota: Option<(PathBuf, f32, Dibujo)>,
    mascota_previa: Option<(PathBuf, f32, Dibujo)>,
    fondo: Option<String>,
    fondo_fecha: Option<SystemTime>,
    dibujos: isize,
    /// Carpetas agrupadas que no están en el escritorio.
    faltan: usize,
    funciones: Funciones,
    /// Se ha tocado el reloj y se ven las tres funciones.
    capsula: bool,
    /// Lo dibujado del reloj, dentro de su ventana.
    cuerpo: Option<Rect>,
    /// Último minuto en el que se miraron las alarmas.
    visto: i64,
    sonando: Option<funciones::Sonando>,
    mesa: Option<Mesa>,
    /// De qué carpeta son los restos y los proyectos que se enseñan.
    restos_de: Option<PathBuf>,
    repos_de: Option<PathBuf>,
    repos_cuando: Option<Instant>,
    mirando_repos: bool,
    /// Cuándo se preguntó si borrar, para que un doble clic no conteste.
    preguntado: Option<Instant>,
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
    /// Ventana para escribir un pendiente o una fecha.
    static NUEVA: Cell<Option<HWND>> = const { Cell::new(None) };
    static ES_FECHA: Cell<bool> = const { Cell::new(false) };
}

#[derive(Clone, Copy)]
struct Desliza {
    v: HWND,
    zona: Rect,
    canal: usize,
    de_pie: bool,
}
thread_local! {
    static DESLIZA: Cell<Option<Desliza>> = const { Cell::new(None) };
    /// Lo que había bajo el ratón al pulsar.
    static PULSADO: Cell<Option<Accion>> = const { Cell::new(None) };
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

fn hoy() -> Fecha {
    let h = unsafe { GetLocalTime() };
    Fecha::new(h.wYear as i32, h.wMonth as u8, h.wDay as u8)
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

/// Si otra ventana ocupa la pantalla entera y el escritorio no se ve.
fn tapado() -> bool {
    unsafe {
        let v = GetForegroundWindow();
        if v.is_invalid() || vista_iconos().is_ok_and(|i| GetAncestor(i, GA_ROOT) == v) {
            return false;
        }
        let (mut r, g) = (RECT::default(), area());
        let _ = GetWindowRect(v, &mut r);
        let (x, y) = (r.left as f32, r.top as f32);
        IsZoomed(v).as_bool() || (x <= g.x && y <= g.y && r.right as f32 >= g.x + g.w && r.bottom as f32 >= g.y + g.h)
    }
}

/// El color de énfasis elegido en Windows.
fn color_de_windows() -> Option<u32> {
    use windows::Win32::System::Registry::*;
    let (mut c, mut n) = (0u32, 4u32);
    let clave = w!(r"Software\Microsoft\Windows\DWM");
    let destino = Some((&raw mut c).cast());
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, clave, w!("AccentColor"), RRF_RT_REG_DWORD, None, destino, Some(&mut n))
    };
    r.is_ok().then(|| acento(c))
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
                let dentro = self.existentes(&g);
                let (e, z) = componer_cerrado(&g, &dentro);
                (if g.compacto { con_bordes(e, self.ajustes.bordes) } else { e }, z, vec![])
            }
            Que::Capsula => {
                let (e, z) = componer_capsula(&self.partes(), self.ajustes.en_pila());
                (e, z.into_iter().map(|z| z.0).collect(), vec![])
            }
            Que::Otro(c) => {
                let (e, z) = componer_widget(c, self.otros.de(c), self.abierto(c), &self.info);
                let (zonas, acciones) = z.into_iter().unzip();
                let compacto = self.otros.de(c).compacto && !self.abierto(c);
                (if compacto { con_bordes(e, self.ajustes.bordes) } else { e }, zonas, acciones)
            }
        }
    }

    /// Las que se borraron o renombraron fuera de Vitral no salen.
    fn existentes(&self, g: &Grupo) -> Vec<String> {
        g.carpetas.iter().filter(|c| ubicar(&self.lugares, c).is_some()).cloned().collect()
    }

    fn contar_faltan(&self) -> usize {
        self.grupos.grupos.iter().map(|g| g.carpetas.len() - self.existentes(g).len()).sum()
    }

    fn widget(&mut self, v: HWND) -> Option<&mut Widget> {
        self.widgets.iter_mut().find(|w| w.v == v)
    }

    /// Deja en `mascota` el dibujo de `ruta`. Guarda también el anterior: al andar se alternan dos.
    fn preparar_mascota(&mut self, escala: f32, ruta: Option<PathBuf>) {
        let Some(n) = ruta else {
            (self.mascota, self.mascota_previa) = (None, None);
            return;
        };
        let es = |m: &Option<(PathBuf, f32, Dibujo)>| m.as_ref().is_some_and(|m| m.0 == n && m.1 == escala);
        if es(&self.mascota) {
            return;
        }
        std::mem::swap(&mut self.mascota, &mut self.mascota_previa);
        if !es(&self.mascota) {
            self.mascota = self.pintor.leer_mascota(&n, escala).ok().map(|d| (n, escala, d));
        }
    }

    /// Dibuja un widget en su lienzo y lo enseña.
    fn pintar(&mut self, v: HWND) -> Result<()> {
        let Some(i) = self.widgets.iter().position(|w| w.v == v) else { return Ok(()) };
        let (que, escala) = (self.widgets[i].que, self.widgets[i].escala);
        let (mut e, zonas, acciones) = self.escena(que);
        let alarma = self.giro_alarma().filter(|_| que == Que::Reloj);
        if que == Que::Reloj {
            if self.paseo.is_some() && e.mascota.is_some() {
                let sola = Escena { mascota: None, ..e.clone() };
                let w = &mut self.widgets[i];
                let nadie = Mascota::Trazos(&[]);
                self.pintor.pintar(&w.lienzo, &sola, escala, self.ajustes.detalle, nadie, &[])?;
                let copia = w.lienzo.copia();
                if let Some(p) = &mut self.paseo {
                    p.fondo = Some((e, copia));
                }
                return self.pintar_paseo(v);
            }
            self.sitio_mascota = e.mascota;
            if let Some(m) = &mut e.mascota {
                let pose = if alarma.is_some() { Pose::Alarma } else { ahora().actividad().into() };
                let ruta = imagen_mascota(&self.ajustes.mascota, pose, &self.datos);
                self.preparar_mascota(escala * m.escala, ruta);
                if let Some(giro) = alarma {
                    m.giro += giro;
                    // Con el despertador en alto, Cuco es más grande; un dibujo que sobresale, también
                    m.escala *= if self.mascota.as_ref().is_none_or(|m| m.2.caja.h > 14.0) { 0.7 } else { 1.0 };
                }
            }
        }
        if que == Que::Otro(Cual::Musica) {
            self.cargar_caratula(i, &e, escala);
        }
        if let Que::Grupo(id) = que {
            let g = self.grupos.de(id).cloned().unwrap_or_default();
            let carpetas = self.existentes(&g);
            let (pintor, lugares) = (&self.pintor, &self.lugares);
            self.widgets[i].imagenes.cargar(pintor, lugares, carpetas, &e, escala);
        }
        (self.widgets[i].zonas, self.widgets[i].acciones) = (zonas, acciones);
        let detalle = self.detalle(que);
        let trazos = cuco(if alarma.is_some() { Pose::Alarma } else { ahora().actividad().into() }, false);
        let mascota = match &self.mascota {
            Some((_, _, i)) => Mascota::Imagen(i),
            None => Mascota::Trazos(&trazos),
        };
        let w = &self.widgets[i];
        self.pintor.pintar(&w.lienzo, &e, escala, detalle, mascota, &w.imagenes.lista)?;
        self.dibujos += 1;
        if que == Que::Reloj && alarma.is_none() {
            self.medir_cuerpo(i);
        }
        let w = &self.widgets[i];
        // Mientras se abre o se cierra manda la animación
        if self.callado || self.volando(v) {
            return Ok(());
        }
        let (x, y) = en_madre(v, w.x, w.y);
        w.lienzo.mostrar(v, x, y)
    }

    /// Un paso del paseo del minuto: solo se repinta la mascota.
    fn pintar_paseo(&mut self, v: HWND) -> Result<()> {
        let Some(i) = self.widgets.iter().position(|w| w.v == v) else { return Ok(()) };
        let Some(p) = &self.paseo else { return Ok(()) };
        let (Some((e, _)), ms) = (&p.fondo, p.inicio.elapsed().as_millis() as f32) else { return Ok(()) };
        let Some(fin) = e.mascota else { return Ok(()) };
        let m = SitioMascota::entre(p.desde, fin, ms / PASEO_MS);
        let patas = ms < PASEO_MS && ((ms / 120.0) as u32).is_multiple_of(2);
        let (caja, escala) = (e.caja, self.widgets[i].escala);
        let ruta = imagen_paseo(&self.ajustes.mascota, ahora().actividad(), patas, &self.datos);
        self.preparar_mascota(escala * m.escala, ruta);
        let trazos = cuco(Pose::Camina, patas);
        let mascota = match &self.mascota {
            Some((_, _, i)) => Mascota::Imagen(i),
            None => Mascota::Trazos(&trazos),
        };
        let Some((_, fondo)) = self.paseo.as_ref().and_then(|p| p.fondo.as_ref()) else { return Ok(()) };
        let e = Escena { trazos: vec![], mascota: Some(m), caja };
        let w = &mut self.widgets[i];
        self.pintor.pintar_mascota(&mut w.lienzo, fondo, &e, escala, self.ajustes.detalle, mascota)?;
        let (x, y) = en_madre(v, w.x, w.y);
        w.lienzo.mostrar(v, x, y)?;
        self.dibujos += 1;
        Ok(())
    }

    fn detalle(&self, que: Que) -> u32 {
        if let Que::Otro(c) = que { self.otros.de(c).detalle } else { self.ajustes.detalle }
    }

    /// Deja la carátula al tamaño exacto con el que se va a enseñar.
    fn cargar_caratula(&mut self, i: usize, e: &Escena, escala: f32) {
        let r = e.trazos.iter().find_map(|t| if let Trazo::Imagen { r, .. } = t { Some(*r) } else { None });
        let (Some(r), Some(bytes)) = (r, &self.caratula) else { return };
        let lado = (r.w * escala).round().max(1.0);
        let musica = self.otros.de(Cual::Musica);
        let radio = match musica.estilo {
            _ if musica.compacto && !self.abierto(Cual::Musica) => f32::from(self.ajustes.bordes) * escala,
            2 => lado / 2.0,
            _ => 14.0 * escala,
        }
        .min(lado / 2.0);
        let clave = (vec![self.version.to_string(), radio.to_string()], lado as i32);
        if self.widgets[i].imagenes.clave != clave {
            let imagen = self.pintor.leer_cuadrada(bytes, lado as u32, radio).ok();
            self.widgets[i].imagenes = Imagenes { clave, lista: vec![imagen] };
        }
    }

    // ---------- Animaciones ----------

    fn volando(&self, v: HWND) -> bool {
        self.vuelos.iter().any(|x| x.v == v)
    }
    fn anima(&self) -> bool {
        self.ajustes.animaciones && !SALIENDO.get() && con_animaciones()
    }

    fn retrato(&self, v: HWND) -> Option<Retrato> {
        let w = self.widgets.iter().find(|w| w.v == v)?;
        let escena = self.escena(w.que).0;
        let k = w.escala;
        let f = funda(&escena)?;
        let r = Rect::new(
            w.x as f32 + (f.r.x - escena.caja.x) * k,
            w.y as f32 + (f.r.y - escena.caja.y) * k,
            f.r.w * k,
            f.r.h * k,
        );
        let con_fondo = self.ajustes.movimiento == Movimiento::Fundido;
        let foto = self.pintor.foto(&escena, k, self.detalle(w.que), &w.imagenes.lista, con_fondo).ok()?;
        Some(Retrato { forma: (r, f.radio * k), foto, escena })
    }

    /// Pone a volar `v`. Si ya volaba, sale de donde estuviera.
    fn despegar(&mut self, v: HWND, abre: bool, grande: Retrato, chica: (Forma, Option<Foto>), k: f32, detalle: u32) {
        let antes = self.vuelos.iter().position(|x| x.v == v).map(|i| self.vuelos.swap_remove(i));
        let como = self.ajustes.movimiento;
        let vuelo = match &antes {
            Some(x) => x.vuelo.vuelta(x.inicio.elapsed().as_secs_f32() * 1000.0, chica.0, grande.forma, abre),
            None => Vuelo::nuevo(chica.0, grande.forma, abre, como),
        };
        let mut c = vuelo.caja();
        if como == Movimiento::Fundido {
            // Las fotos llevan también el aire de alrededor
            let aire = 8.0 * k;
            c = Rect::new(c.x - aire, c.y - aire, c.w + 2.0 * aire, c.h + 2.0 * aire);
        }
        let (x, y) = (c.x.floor(), c.y.floor());
        let Ok(lienzo) = Lienzo::nuevo(c.w.ceil() as i32 + 1, c.h.ceil() as i32 + 1) else { return };
        self.vuelos.push(EnVuelo {
            v,
            vuelo,
            inicio: Instant::now(),
            lienzo,
            x,
            y,
            fondo: (como != Movimiento::Fundido).then_some(grande.escena),
            escala: k,
            detalle,
            grande: grande.foto,
            chica: chica.1.map(|f| (f, chica.0.0)),
            puesto: None,
        });
        let _ = self.pintar_vuelo(self.vuelos.len() - 1);
        unsafe { SetTimer(Some(self.vigia), T_VUELO, USER_TIMER_MINIMUM, None) };
    }

    fn pintar_vuelo(&mut self, i: usize) -> Result<()> {
        let x = &mut self.vuelos[i];
        let q = x.vuelo.cuadro(x.inicio.elapsed().as_secs_f32() * 1000.0);
        // Al final apenas se mueve: lo que no se notaría no se pinta
        let igual = |p: &Cuadro| {
            let cerca = |a: f32, b: f32| (a - b).abs() < 0.3;
            (p.grande, p.chico) == (q.grande, q.chico)
                && cerca(p.r.x, q.r.x)
                && cerca(p.r.y, q.r.y)
                && cerca(p.r.w, q.r.w)
                && cerca(p.r.h, q.r.h)
        };
        if x.puesto.as_ref().is_some_and(igual) {
            return Ok(());
        }
        x.puesto = Some(q);
        let fondo = x.fondo.as_ref().map(|e| vestir(e, q.r, q.radio, x.escala)).unwrap_or_default();
        let chica = x.chica.as_ref().map(|(f, r)| (f, *r));
        self.pintor.volar(&x.lienzo, (x.x, x.y), &q, &fondo, x.detalle, &x.grande, chica)?;
        let (px, py) = en_madre(x.v, x.x as i32, x.y as i32);
        x.lienzo.mostrar(x.v, px, py)
    }

    /// Avanza todo lo que se mueve. Devuelve lo que ha llegado y hay que quitar.
    fn paso_de_vuelo(&mut self) -> Vec<HWND> {
        let llega = |x: &EnVuelo| x.inicio.elapsed().as_secs_f32() * 1000.0 >= x.vuelo.dura();
        let (fin, siguen): (Vec<_>, Vec<_>) = std::mem::take(&mut self.vuelos).into_iter().partition(llega);
        self.vuelos = siguen;
        for i in 0..self.vuelos.len() {
            let _ = self.pintar_vuelo(i);
        }
        let mut quitar = vec![];
        for x in fin {
            if self.cerrando == Some(x.v) {
                quitar.extend(self.cerrando.take());
            } else if self.widgets.iter().any(|w| w.v == x.v && w.que == Que::Capsula) && !self.hay_capsula() {
                self.widgets.retain(|w| w.v != x.v);
                quitar.push(x.v);
            } else if self.abierto.as_ref().is_some_and(|a| a.v == x.v) {
                let _ = self.pintar_abierto();
            } else {
                let _ = self.pintar(x.v);
            }
        }
        if self.vuelos.is_empty() {
            let _ = unsafe { KillTimer(Some(self.vigia), T_VUELO) };
        }
        quitar
    }

    /// Lo deja ya en su sitio final.
    fn aterrizar(&mut self, v: HWND) {
        if self.volando(v) {
            self.vuelos.retain(|x| x.v != v);
            let _ = self.pintar(v);
        }
    }

    fn pintar_abierto(&mut self) -> Result<()> {
        let Some(a) = &self.abierto else { return Ok(()) };
        if self.volando(a.v) {
            return Ok(());
        }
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

    fn guardar_fechas(&mut self, cambio: impl FnOnce(&mut Fechas)) {
        if let Ok((f, roto)) = Fechas::cambiar(&self.datos, hoy(), cambio) {
            self.info.fechas = f;
            self.roto = roto.or(self.roto.take());
        }
    }

    /// Devuelve si ha empezado otro día.
    fn revisar_dia(&mut self) -> bool {
        let h = hoy();
        let otro = std::mem::replace(&mut self.info.hoy, h) != h;
        if otro {
            self.info.mes = 0;
        }
        otro
    }

    /// Escucha la música solo mientras se enseña.
    fn revisar_musica(&mut self) {
        let quiere = self.otros.de(Cual::Musica).visible;
        if quiere && self.escucha.is_none() {
            self.escucha = Some(Escucha::nueva(self.vigia, MSJ_MUSICA));
        } else if !quiere {
            self.escucha = None;
            self.caratula = None;
            self.info.musica = Musica::default();
        }
    }
    fn oir(&mut self) {
        let Some(e) = &self.escucha else { return };
        let (m, c) = e.ultimo();
        if c != self.caratula {
            self.version += 1;
            self.caratula = c;
        }
        self.info.musica = m;
    }

    /// Prepara lo que enseña Clima y, si toca, lo pregunta en otro proceso.
    fn revisar_clima(&mut self) -> bool {
        /// Pasado este tiempo sin conexión, el dato ya no dice nada.
        const CADUCA: u64 = 6 * 3600;
        let ciudad = self.ajustes.ciudad.trim().to_string();
        let t = segundos();
        if ciudad != self.info.ciudad {
            self.info.ciudad = ciudad.clone();
            self.clima_pedido = None;
        }
        let dato = self.clima.clone().filter(|c| c.ciudad == ciudad && !ciudad.is_empty());
        let cuando = dato.as_ref().map(|c| c.cuando);
        if self.otros.de(Cual::Clima).visible && !ciudad.is_empty() && toca_clima(t, cuando, self.clima_pedido) {
            self.clima_pedido = Some(t);
            let _ = std::env::current_exe().and_then(|yo| Command::new(yo).arg("--clima").spawn());
        }
        let dato = dato.filter(|c| t.saturating_sub(c.cuando) < CADUCA);
        std::mem::replace(&mut self.info.clima, dato.clone()) != dato
    }

    fn raiz(&self) -> PathBuf {
        match self.ajustes.carpeta_proyectos.trim() {
            "" => self.lugares.first().cloned().unwrap_or_default(),
            c => c.into(),
        }
    }

    /// La primera vez, o si se elige otra carpeta, mide; después solo cuando se pide.
    fn revisar_limpieza(&mut self) {
        let raiz = self.raiz();
        if !self.otros.de(Cual::Limpieza).visible || self.restos_de.as_ref() == Some(&raiz) {
            return;
        }
        let m: Medida = leer_toml(&self.datos, "limpieza").unwrap_or_default().0;
        if Path::new(&m.de) != raiz {
            return self.medir();
        }
        self.info.restos = m.restos.into_iter().filter(|r| r.bytes > 0 && Path::new(&r.ruta).is_dir()).collect();
        self.info.borra = None;
        self.restos_de = Some(raiz);
    }
    fn medir(&mut self) {
        if self.info.limpiando.is_some() {
            return;
        }
        let raiz = self.raiz();
        self.restos_de = Some(raiz.clone());
        (self.info.limpiando, self.info.borra) = (Some("Midiendo…"), None);
        trabajo::aparte(self.vigia, MSJ_TRABAJO, true, move || Hecho::Medido(trabajo::medir(&raiz)));
    }
    fn borrar(&mut self) {
        let Some(b) = self.info.borra.take() else { return };
        let suyo = |i: &usize| b == Borra::Todo || b == Borra::Uno(*i);
        let sucios = self.info.restos.iter().enumerate().filter(|(i, r)| suyo(i) && r.bytes > 0);
        let rutas = sucios.map(|(_, r)| (r.nombre.clone(), r.ruta.clone())).collect();
        self.info.limpiando = Some("Borrando…");
        trabajo::aparte(self.vigia, MSJ_TRABAJO, false, move || trabajo::borrar(rutas));
    }

    /// Mira los repositorios cada pocos minutos, y solo con el escritorio a la vista.
    fn revisar_proyectos(&mut self) {
        let raiz = self.raiz();
        let otra = self.repos_de.as_ref() != Some(&raiz);
        let toca = otra || (self.repos_cuando.is_none_or(|c| c.elapsed() >= REPOS_CADA) && !tapado());
        if !self.otros.de(Cual::Proyectos).visible || self.mirando_repos || !toca {
            return;
        }
        if otra {
            self.info.proyectos.clear();
        }
        self.mirando_repos = true;
        self.repos_de = Some(raiz.clone());
        trabajo::aparte(self.vigia, MSJ_TRABAJO, !otra, move || Hecho::Repos(trabajo::repos(&raiz)));
    }

    /// Apunta lo que han acabado los hilos. Devuelve lo que no se ha podido borrar.
    fn recoger_trabajo(&mut self) -> Vec<String> {
        let mut mal = vec![];
        for h in trabajo::hechos() {
            match h {
                Hecho::Repos(v) => {
                    let abierto = self.info.proyecto.and_then(|i| self.info.proyectos.get(i)).map(|p| p.ruta.clone());
                    self.info.proyecto = abierto.and_then(|r| v.iter().position(|p| p.ruta == r));
                    self.info.proyectos = v;
                    self.mirando_repos = false;
                    self.repos_cuando = Some(Instant::now());
                    continue;
                }
                Hecho::Medido(v) => self.info.restos = v,
                Hecho::Borrado(v, fallos) => {
                    for (ruta, bytes) in v {
                        self.info.restos.iter_mut().filter(|r| r.ruta == ruta).for_each(|r| r.bytes = bytes);
                    }
                    mal = fallos;
                }
            }
            self.info.limpiando = None;
            let de = self.restos_de.clone().unwrap_or_default().to_string_lossy().into_owned();
            let _ = guardar_toml(&self.datos, "limpieza", &Medida { de, restos: self.info.restos.clone() });
        }
        mal
    }

    /// Escucha el sonido solo mientras se enseña.
    fn revisar_sonido(&mut self) {
        let quiere = self.otros.de(Cual::Sonido).visible;
        if quiere && self.mesa.is_none() {
            self.mesa = Some(Mesa::nueva(self.vigia, MSJ_SONIDO));
        } else if !quiere {
            self.mesa = None;
            self.info.sonido = Sonido::default();
        }
    }
    fn poner_volumen(&mut self, canal: usize, v: u8) {
        let (Some(m), Some(c)) = (&self.mesa, self.info.sonido.canales.get_mut(canal)) else { return };
        if (c.volumen, c.mudo) != (v, false) {
            (c.volumen, c.mudo) = (v, false);
            m.volumen(canal, &c.nombre, v);
        }
    }
    fn guardar_bandeja(&mut self, cambio: impl FnOnce(&mut Bandeja)) {
        if let Ok((b, roto)) = Bandeja::cambiar(&self.datos, cambio) {
            self.info.bandeja = b.archivos;
            self.info.sobre_ficha = None;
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
            Que::Capsula => None,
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
            Que::Capsula => {}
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
    fn cargar(&mut self, p: &Pintor, lugares: &[PathBuf], carpetas: Vec<String>, e: &Escena, escala: f32) {
        let mayor = |m: f32, t: &Trazo| if let Trazo::Imagen { r, .. } = t { m.max(r.w) } else { m };
        let lado = (e.trazos.iter().fold(0.0, mayor) * escala).round() as i32;
        let clave = (carpetas, lado);
        if self.clave == clave || lado == 0 {
            return;
        }
        let usadas = |i: usize| e.trazos.iter().any(|t| matches!(t, Trazo::Imagen { cual, .. } if *cual == i));
        self.lista = (clave.0.iter().enumerate())
            .map(|(i, c)| {
                let ruta = usadas(i).then(|| ubicar(lugares, c))??;
                imagen::de(&ruta, lado).and_then(|d| p.imagen(&d)).ok()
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
        let fijo = |o: &&Widget| match o.que {
            Que::Otro(c) => !a.abierto(c),
            q => q != Que::Capsula,
        };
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
    if con(|a| a.widget(v).is_some_and(|w| w.que == Que::Reloj)) == Some(true) {
        funciones::poner_capsula();
    }
}

fn crear_widget(que: Que) -> Option<HWND> {
    let v = crear_ventana(CLASE_WIDGET, Some(vista_iconos().ok()?)).ok()?;
    let lienzo = Lienzo::nuevo(1, 1).ok()?;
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
    if que == Que::Otro(Cual::Bandeja)
        && let Some(vigia) = con(|a| a.vigia)
    {
        let _ = soltar::admitir(v, vigia, MSJ_SOLTAR);
    }
    Some(v)
}

/// Pone las ventanas de acuerdo con los ajustes y los grupos: crea, quita, redimensiona y repinta.
fn refrescar(recolocar: bool) {
    if SALIENDO.get() {
        return;
    }
    if vista_iconos().is_err() {
        return;
    }
    let Some((sobran, faltan)) = con(|a| {
        let mut quiero = Vec::new();
        if a.ajustes.visible {
            quiero.push(Que::Reloj);
        }
        quiero.extend(Cual::TODOS.into_iter().filter(|c| a.otros.de(*c).visible).map(Que::Otro));
        a.revisar_puertos();
        a.revisar_equipo();
        a.revisar_dia();
        a.revisar_musica();
        a.revisar_clima();
        a.revisar_limpieza();
        a.revisar_proyectos();
        a.revisar_sonido();
        quiero.extend(a.grupos.grupos.iter().filter(|g| !g.carpetas.is_empty()).map(|g| Que::Grupo(g.id)));
        // De la cápsula se ocupa `funciones`
        let vale = |w: &Widget| {
            let vive = unsafe { IsWindow(Some(w.v)).as_bool() };
            vive && (w.que == Que::Capsula || quiero.contains(&w.que))
        };
        let (quedan, sobran): (Vec<_>, Vec<_>) = std::mem::take(&mut a.widgets).into_iter().partition(vale);
        a.widgets = quedan;
        let faltan: Vec<Que> = quiero.into_iter().filter(|q| !a.widgets.iter().any(|w| w.que == *q)).collect();
        (sobran, faltan)
    }) else {
        return;
    };
    for w in sobran {
        if w.que == Que::Otro(Cual::Bandeja) {
            soltar::dejar_de_admitir(w.v);
        }
        let _ = unsafe { DestroyWindow(w.v) };
    }
    for que in faltan {
        crear_widget(que);
    }
    let todos = con(|a| a.widgets.iter().filter(|w| w.que != Que::Capsula).map(|w| w.v).collect::<Vec<_>>());
    for v in todos.unwrap_or_default() {
        ajustar(v, recolocar);
    }
    if con(|a| a.capsula && !(a.ajustes.funciones && a.ajustes.visible)) == Some(true) {
        funciones::ver(false);
    }
    funciones::poner_capsula();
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
            Que::Reloj | Que::Capsula => (g.x + g.w - ancho as f32 - 130.0, g.y + 48.0),
            Que::Grupo(_) => (g.x + g.w - ancho as f32 - 130.0, g.y + 320.0),
            Que::Otro(Cual::Pendientes) => (g.x + 420.0 * k, g.y + 60.0 * k),
            Que::Otro(Cual::Puertos) => (g.x + 420.0 * k, g.y + 370.0 * k),
            Que::Otro(Cual::Equipo) => (g.x + 800.0 * k, g.y + 60.0 * k),
            Que::Otro(Cual::Calendario) => (g.x + 420.0 * k, g.y + 570.0 * k),
            Que::Otro(Cual::Musica) => (g.x + 770.0 * k, g.y + 780.0 * k),
            Que::Otro(Cual::Clima) => (g.x + 1100.0 * k, g.y + 570.0 * k),
            Que::Otro(Cual::Cuenta) => (g.x + 770.0 * k, g.y + 570.0 * k),
            Que::Otro(Cual::Limpieza) => (g.x + 800.0 * k, g.y + 330.0 * k),
            Que::Otro(Cual::Proyectos) => (g.x + 1160.0 * k, g.y + 60.0 * k),
            Que::Otro(Cual::Sonido) => (g.x + 1160.0 * k, g.y + 330.0 * k),
            Que::Otro(Cual::Bandeja) => (g.x + 420.0 * k, g.y + 780.0 * k),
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
            let encima = encima.flatten().is_some();
            if encima {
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
            // Los iconos pueden ir sobre el reloj: debajo se quedarían sin clics
            if !encima {
                funciones::ensenar();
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
    let Some((vigia, lugares, datos, todas)) = con(|a| {
        // Se puede cambiar de sitio con Vitral abierto (OneDrive, propiedades de la carpeta)
        if let Ok(l) = crate::lugares() {
            a.lugares = l;
        }
        (a.vigia, a.lugares.clone(), a.datos.clone(), agrupadas(&a.grupos))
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
    let c = ocultar::aplicar(&lugares, &datos, &deseadas, &todas, |n| {
        iconos.iter().find(|i| i.nombre.to_lowercase() == n.to_lowercase()).map(|i| i.posicion)
    });
    if c.cambios > 0 {
        iconos::refrescar(&lugares);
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
pub fn mostrar_todo(lugares: &[PathBuf], datos: &Path) -> bool {
    let grupos = Grupos::leer(datos);
    let todas = grupos.as_ref().map(|g| agrupadas(&g.0)).unwrap_or_default();
    let c = ocultar::aplicar(lugares, datos, &[], &todas, |_| None);
    iconos::refrescar(lugares);
    iconos::volver_con_calma(&c.mostradas);
    c.fallos.is_empty() && grupos.is_ok()
}

fn releer() {
    con(|a| {
        if let Ok((x, roto)) = Ajustes::leer(&a.datos) {
            a.ajustes = x;
            a.roto = roto.or(a.roto.take());
            // Si se acaba de ocultar a medio paso, no lo termina
            if !a.ajustes.mascota_visible {
                a.paseo = None;
            }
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
        if let Ok((b, roto)) = Bandeja::leer(&a.datos) {
            a.info.bandeja = b.archivos;
            a.roto = roto.or(a.roto.take());
        }
        if let Ok((p, roto)) = Pendientes::leer(&a.datos) {
            a.info.tareas = p.tareas;
            a.roto = roto.or(a.roto.take());
        }
        if let Ok((f, roto)) = Fechas::leer(&a.datos, hoy()) {
            a.info.fechas = f;
            a.roto = roto.or(a.roto.take());
        }
        if let Ok((f, roto)) = Funciones::leer(&a.datos) {
            a.funciones = f;
            a.roto = roto.or(a.roto.take());
        }
        a.cuerpo = None;
        // Puede haber cambiado el dibujo sin cambiar de nombre
        (a.mascota, a.mascota_previa) = (None, None);
    });
    cerrar_abierto();
    let c = poner_carpetas(true);
    refrescar(false);
    avisar_roto();
    if !c.fallos.is_empty() {
        aviso(&format!(
            "No se han podido agrupar: {}",
            c.fallos.iter().map(|n| nombre_visible(n)).collect::<Vec<_>>().join(", ")
        ));
    }
}

/// Si el color de todos sigue al de Windows y allí ha cambiado, lo pone. Dice si hay que repintar.
fn seguir_a_windows() -> bool {
    con(|a| {
        let Some(c) = a.ajustes.color_windows.then(color_de_windows).flatten() else { return false };
        if a.ajustes.detalle == c && Cual::TODOS.into_iter().all(|x| a.otros.de(x).detalle == c) {
            return false;
        }
        a.guardar_ajustes(|x| x.detalle = c);
        a.guardar_otros(|w| Cual::TODOS.into_iter().for_each(|x| w.de_mut(x).detalle = c));
        true
    }) == Some(true)
}

fn avisar_roto() {
    if let Some(Some(r)) = con(|a| a.roto.take()) {
        let nombre = r.file_name().unwrap_or_default().to_string_lossy();
        aviso(&format!("Un archivo de ajustes estaba dañado. Se guardó como {nombre}."));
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
    funciones::revisar();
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
    if con(|a| a.revisar_dia()) == Some(true) {
        actualizar(Cual::Calendario);
        actualizar(Cual::Cuenta);
    }
    if con(|a| a.revisar_clima()) == Some(true) {
        actualizar(Cual::Clima);
    }
    con(|a| a.revisar_proyectos());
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
            Some(desde) if anima && a.ajustes.mascota_visible && a.sonando.is_none() => {
                Some(Paseo { desde, inicio: Instant::now(), fondo: None })
            }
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
            let _ = if a.paseo.is_some() { a.pintar_paseo(v) } else { a.pintar(v) };
        }
    });
    if con(|a| a.paseo.is_none()) == Some(true) {
        funciones::poner_capsula();
    }
}

// ---------- Grupos ----------

fn abrir_carpeta(nombre: &str) {
    let Some(ruta) = con(|a| ubicar(&a.lugares, nombre)) else { return };
    let nombre = nombre_visible(nombre);
    let Some(ruta) = ruta else { return aviso(&format!("«{nombre}» ya no está en el escritorio.")) };
    // En otro proceso: ShellExecute deja cargados unos 6 MB de bibliotecas del Explorador
    let abierta =
        std::env::current_exe().and_then(|yo| std::process::Command::new(yo).arg("--abrir").arg(&ruta).spawn());
    if abierta.is_err() {
        aviso(&format!("No se ha podido abrir «{nombre}»."));
    }
}

fn cerrar_abierto() {
    let quitar = con(|a| {
        let Some(x) = a.abierto.take() else { return vec![] };
        a.ultimo_cierre = Some((x.grupo, Instant::now()));
        // Si aún se estaba yendo otra, ya no se espera
        let mut quitar: Vec<HWND> = a.cerrando.take().into_iter().collect();
        a.vuelos.retain(|f| !quitar.contains(&f.v));
        let sale = a.forma_grupo(x.grupo).filter(|_| a.anima()).and_then(|chica| {
            let g = a.retrato_abierto(&x)?;
            a.cerrando = Some(x.v);
            a.despegar(x.v, false, g, (chica, None), x.escala, 0);
            a.volando(x.v).then_some(())
        });
        if sale.is_none() {
            a.cerrando = None;
            a.vuelos.retain(|f| f.v != x.v);
            quitar.push(x.v);
        } else {
            // Ya no recibe el ratón
            unsafe {
                let e = GetWindowLongPtrW(x.v, GWL_EXSTYLE);
                SetWindowLongPtrW(x.v, GWL_EXSTYLE, e | WS_EX_TRANSPARENT.0 as isize);
            }
        }
        quitar
    });
    for v in quitar.unwrap_or_default() {
        let _ = unsafe { DestroyWindow(v) };
    }
}

impl App {
    /// La forma de un grupo en la pantalla, de donde sale su ventana.
    fn forma_grupo(&self, id: u32) -> Option<Forma> {
        let w = self.widgets.iter().find(|w| w.que == Que::Grupo(id))?;
        let (k, e) = (w.escala, self.escena(w.que).0);
        // Pila no tiene fondo: sale del montón de carpetas
        let (r, radio) = funda(&e).map_or((Rect::new(35.0, 22.0, 60.0, 60.0), 14.0), |f| (f.r, f.radio));
        let (x, y) = (w.x as f32 + (r.x - e.caja.x) * k, w.y as f32 + (r.y - e.caja.y) * k);
        Some((Rect::new(x, y, r.w * k, r.h * k), radio * k))
    }
    fn retrato_abierto(&self, x: &Abierto) -> Option<Retrato> {
        let (f, k) = (funda(&x.escena)?, x.escala);
        let con_fondo = self.ajustes.movimiento == Movimiento::Fundido;
        let foto = self.pintor.foto(&x.escena, k, 0, &x.imagenes.lista, con_fondo).ok()?;
        let r = Rect::new(x.x as f32, x.y as f32, f.r.w * k, f.r.h * k);
        Some(Retrato { forma: (r, f.radio * k), foto, escena: x.escena.clone() })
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
        imagenes.cargar(&a.pintor, &a.lugares, carpetas.clone(), &escena, escala);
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
        if a.anima()
            && let Some(chica) = a.forma_grupo(id)
            && let Some(g) = a.abierto.as_ref().and_then(|x| a.retrato_abierto(x))
        {
            a.despegar(v, true, g, (chica, None), escala, 0);
        }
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
            // Hasta que no está abierta, sus carpetas no están en su sitio
            if con(|a| a.volando(v)) == Some(false) {
                elegir(con(|a| a.abierto.as_ref().and_then(sobre)).flatten());
            }
        }
        WM_LBUTTONUP => {
            let n = con(|a| {
                let x = a.abierto.as_ref().filter(|_| !a.volando(v))?;
                x.carpetas.get(sobre(x)?).cloned()
            })
            .flatten();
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

// ---------- Los demás widgets ----------

fn ventana_de(c: Cual) -> Option<HWND> {
    con(|a| a.widgets.iter().find(|w| w.que == Que::Otro(c)).map(|w| w.v)).flatten()
}

fn actualizar(c: Cual) {
    if let Some(v) = ventana_de(c) {
        ajustar(v, false);
    }
}

fn desplegar(c: Cual, si: bool) {
    let Some(v) = ventana_de(c) else { return };
    let antes = con(|a| {
        let r = a.retrato(v).filter(|_| a.anima());
        a.callado = r.is_some();
        a.desplegado[c as usize] = si;
        if c == Cual::Calendario && !si {
            a.info.mes = 0;
        }
        if c == Cual::Limpieza {
            a.info.borra = None;
        }
        r
    });
    actualizar(c);
    con(|a| {
        a.callado = false;
        let Some(antes) = antes.flatten() else { return };
        let ahora = a.retrato(v);
        let area = |r: &Retrato| r.forma.0.w * r.forma.0.h;
        if let Some(ahora) = ahora
            && area(&ahora) != area(&antes)
        {
            let abre = area(&ahora) > area(&antes);
            let (grande, chica) = if abre { (ahora, antes) } else { (antes, ahora) };
            let (k, detalle) = (a.escala(Que::Otro(c)), a.otros.de(c).detalle);
            a.despegar(v, abre, grande, (chica.forma, Some(chica.foto)), k, detalle);
        }
        if !a.volando(v) {
            let _ = a.pintar(v);
        }
    });
    vigilar_fuera();
}

/// Mientras haya un círculo desplegado, mira si se pulsa fuera. El resto del tiempo no cuesta nada.
fn vigilar_fuera() {
    con(|a| unsafe {
        if a.capsula || Cual::TODOS.into_iter().any(|c| a.otros.de(c).compacto && a.abierto(c)) {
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
        funciones::ver(false);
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
        Accion::Nueva | Accion::NuevaFecha if NUEVA.get().is_some() => cerrar_nueva(true),
        Accion::Nueva | Accion::NuevaFecha => abrir_nueva(v, a == Accion::NuevaFecha),
        Accion::QuitarFecha(i) => {
            cerrar_nueva(false);
            con(|a| a.guardar_fechas(|f| f.quitar(i)));
            actualizar(Cual::Cuenta);
        }
        Accion::Mes(n) => {
            con(|a| a.info.mes = (a.info.mes + n as i32).clamp(-1200, 1200));
            actualizar(Cual::Calendario);
        }
        Accion::Musica(o) => {
            con(|a| a.escucha.iter().for_each(|e| e.mandar(o)));
        }
        Accion::AbrirPuerto(p) => {
            let r = std::env::current_exe().and_then(|yo| Command::new(yo).arg("--web").arg(p.to_string()).spawn());
            if r.is_err() {
                aviso("No se ha podido abrir el navegador.");
            }
        }
        Accion::CerrarPuerto(p) => cerrar_puerto(p),
        Accion::Medir => {
            con(|a| a.medir());
            actualizar(Cual::Limpieza);
        }
        Accion::VerResto(i) => {
            let ruta = con(|a| a.info.restos.get(i).map(|r| r.ruta.clone())).flatten();
            if let Some(p) = ruta.as_deref().and_then(|r| Path::new(r).parent()?.to_str()) {
                abrir_ruta(p);
            }
        }
        Accion::Borrar(b) => {
            con(|a| (a.info.borra, a.preguntado) = (Some(b), Some(Instant::now())));
            actualizar(Cual::Limpieza);
        }
        Accion::BorrarSi => {
            con(|a| {
                let pausa = Duration::from_millis(unsafe { GetDoubleClickTime() } as u64);
                if a.preguntado.is_some_and(|p| p.elapsed() > pausa) {
                    a.borrar();
                }
            });
            actualizar(Cual::Limpieza);
        }
        Accion::BorrarNo => {
            con(|a| a.info.borra = None);
            actualizar(Cual::Limpieza);
        }
        Accion::Proyecto(i) => {
            con(|a| a.info.proyecto = if a.info.proyecto == Some(i) { None } else { Some(i) });
            actualizar(Cual::Proyectos);
        }
        Accion::Otro => {
            con(|a| a.info.retomar = (a.info.retomar + 1) % a.info.proyectos.len().max(1));
            actualizar(Cual::Proyectos);
        }
        Accion::Ir(i, donde) => {
            let Some(Some(ruta)) = con(|a| a.info.proyectos.get(i).map(|p| p.ruta.clone())) else { return };
            if donde == Ir::Carpeta {
                return abrir_ruta(&ruta);
            }
            if let Err(t) = trabajo::abrir(&ruta, donde) {
                aviso(t);
            }
        }
        // Se pone al pulsar, no al soltar
        Accion::Volumen { .. } => {}
        Accion::Subir(n) => {
            con(|a| {
                let v = a.info.sonido.canales.first().map_or(0, |c| c.volumen as i32);
                a.poner_volumen(0, (v + n as i32).clamp(0, 100) as u8);
                a.pintar(v_de(a, Cual::Sonido)?).ok()
            });
        }
        Accion::Silenciar(i) => {
            con(|a| {
                if let (Some(m), Some(c)) = (&a.mesa, a.info.sonido.canales.get(i)) {
                    m.silenciar(i, &c.nombre);
                }
            });
        }
        Accion::Salida(i) => {
            con(|a| a.mesa.iter().for_each(|m| m.salida(i)));
        }
        Accion::Archivo(i) => {
            if let Some(Some(r)) = con(|a| a.info.bandeja.get(i).cloned()) {
                abrir_ruta(&r);
            }
        }
        Accion::Archivos => {}
        Accion::QuitarArchivo(i) => {
            let r = con(|a| a.info.bandeja.get(i).cloned()).flatten();
            con(|a| a.guardar_bandeja(|b| b.archivos.retain(|x| Some(x) != r.as_ref())));
            actualizar(Cual::Bandeja);
        }
        Accion::Vaciar => {
            con(|a| a.guardar_bandeja(|b| b.archivos.clear()));
            actualizar(Cual::Bandeja);
        }
    }
}

fn v_de(a: &App, c: Cual) -> Option<HWND> {
    a.widgets.iter().find(|w| w.que == Que::Otro(c)).map(|w| w.v)
}

/// Como con doble clic.
fn abrir_ruta(ruta: &str) {
    let nombre = ruta.rsplit('\\').next().unwrap_or(ruta);
    if !Path::new(ruta).exists() {
        return aviso(&format!("«{nombre}» ya no está ahí."));
    }
    if std::env::current_exe().and_then(|yo| Command::new(yo).arg("--abrir").arg(ruta).spawn()).is_err() {
        aviso(&format!("No se ha podido abrir «{nombre}»."));
    }
}

/// Lo que hay en (x, y) de la ventana, y su zona ya a escala.
fn accion_en(v: HWND, x: f32, y: f32) -> Option<(Accion, Rect, usize)> {
    con(|a| {
        if a.volando(v) {
            return None;
        }
        let w = a.widgets.iter().find(|w| w.v == v)?;
        let k = w.escala;
        let i = w.zonas.iter().position(|z| z.contiene(x / k, y / k))?;
        let z = w.zonas[i];
        Some((*w.acciones.get(i)?, Rect::new(z.x * k, z.y * k, z.w * k, z.h * k), i))
    })?
}

fn deslizar(x: f32, y: f32) {
    let Some(d) = DESLIZA.get() else { return };
    con(|a| {
        // El tirador también va a escala
        let k = a.widget(d.v).map_or(1.0, |w| w.escala);
        let z = Rect::new(d.zona.x / k, d.zona.y / k, d.zona.w / k, d.zona.h / k);
        a.poner_volumen(d.canal, volumen_en(&z, x / k, y / k, d.de_pie));
        let _ = a.pintar(d.v);
    });
}

/// La rueda del ratón sobre Sonido: el programa que haya debajo o, si no, el general.
fn rodar(v: HWND, arriba: bool, x: f32, y: f32) -> bool {
    if con(|a| a.widget(v).is_some_and(|w| w.que == Que::Otro(Cual::Sonido))) != Some(true) {
        return false;
    }
    let canal = match accion_en(v, x, y) {
        Some((Accion::Volumen { canal, .. } | Accion::Silenciar(canal), ..)) => canal,
        _ => 0,
    };
    con(|a| {
        let Some(c) = a.info.sonido.canales.get(canal) else { return };
        let n = (c.volumen as i32 + if arriba { 5 } else { -5 }).clamp(0, 100);
        a.poner_volumen(canal, n as u8);
        let _ = a.pintar(v);
    });
    true
}

/// Arrastra fuera lo que se pulsó en la Bandeja. Dice si era suyo.
fn llevar_fuera(v: HWND) -> bool {
    let archivos = con(|a| match PULSADO.get() {
        Some(Accion::Archivo(i)) => a.info.bandeja.get(i).cloned().into_iter().collect(),
        Some(Accion::Archivos) => a.info.bandeja.clone(),
        _ => vec![],
    });
    let archivos = archivos.unwrap_or_default();
    if archivos.is_empty() {
        return false;
    }
    PULSADO.set(None);
    ARRASTRE.set(None);
    let _ = unsafe { ReleaseCapture() };
    let quedan: Vec<String> = archivos.into_iter().filter(|a| Path::new(a).exists()).collect();
    if quedan.is_empty() {
        aviso("Ese archivo ya no está ahí.");
    } else {
        let _ = soltar::llevar(v, &quedan);
    }
    true
}

/// Marca la ficha del Cajón que está bajo el ratón.
fn sobre_ficha(v: HWND, punto: Option<(f32, f32)>) {
    if con(|a| a.widget(v).is_some_and(|w| w.que == Que::Otro(Cual::Bandeja))) != Some(true) {
        return;
    }
    let i = match punto.and_then(|(x, y)| accion_en(v, x, y)) {
        Some((Accion::Archivo(i) | Accion::QuitarArchivo(i), ..)) => Some(i),
        _ => None,
    };
    con(|a| {
        if a.info.sobre_ficha != i {
            a.info.sobre_ficha = i;
            if a.otros.de(Cual::Bandeja).estilo == 1 && !a.volando(v) {
                let _ = a.pintar(v);
            }
        }
    });
    if i.is_some() {
        avisos::avisar_al_salir(v);
    }
}

fn cerrar_puerto(puerto: u16) {
    let Some(Some((p, otros))) = con(|a| {
        let p = a.info.puertos.iter().find(|p| p.puerto == puerto)?.clone();
        let otros = a.info.puertos.iter().filter(|o| o.pid == p.pid && o.puerto != puerto);
        Some((p.clone(), otros.map(|o| o.puerto.to_string()).collect::<Vec<_>>()))
    }) else {
        return;
    };
    // Se abre antes de preguntar: así, aunque se tarde en contestar, no puede acabar siendo otro programa
    let proceso = sistema::Proceso::abrir(p.pid, PROCESS_TERMINATE);
    let sigue = sistema::escuchas().contains(&(puerto, p.pid));
    if sigue {
        let Ok(proceso) = proceso else { return aviso(&format!("Windows no deja cerrar {}.", p.programa)) };
        let mut datos = vec![("Puerto", puerto.to_string())];
        if !p.proyecto.is_empty() {
            datos.push(("Proyecto", p.proyecto));
        }
        if !otros.is_empty() {
            datos.push(("También usa", otros.join(", ")));
        }
        return avisos::preguntar(p.programa, datos, proceso);
    }
    mirar_puertos();
}

fn mirar_puertos() {
    if let Some(vigia) = con(|a| a.vigia) {
        unsafe { SetTimer(Some(vigia), T_PUERTOS, 300, None) };
    }
}

const ID_TEXTO: i32 = 1;
const ID_FECHA: i32 = 2;
const ID_ANADIR: i32 = 3;

/// Una línea para escribir un pendiente, o dos y un botón para una fecha, justo debajo del widget.
fn abrir_nueva(widget: HWND, fecha: bool) {
    let Some(Some((x, y, an, al, k))) =
        con(|a| a.widget(widget).map(|w| (w.x, w.y, w.lienzo.ancho, w.lienzo.alto, w.escala)))
    else {
        return;
    };
    let px = |n: f32| (n * k).round() as i32;
    let g = area();
    let (w, h) = ((an - px(8.0)).max(px(240.0)), px(if fecha { 134.0 } else { 44.0 }));
    let debajo = y + al;
    let y = if (debajo + h) as f32 <= g.y + g.h { debajo } else { y - h };
    let x = (x + px(4.0)).min((g.x + g.w) as i32 - w);
    unsafe {
        let Ok(modulo) = GetModuleHandleW(None) else { return };
        let modulo = Some(modulo.into());
        let ex = WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
        let nombre = if fecha { w!("Nueva fecha") } else { w!("Nuevo pendiente") };
        let Ok(v) = CreateWindowExW(ex, CLASE_NUEVA, nombre, WS_POPUP, x, y, w, h, None, None, modulo, None) else {
            return;
        };
        let c = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(v, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const c).cast(), 4);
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
        let poner = |clase, texto, estilo: i32, id: i32, r: (f32, f32), alto: f32| {
            let e = CreateWindowExW(
                Default::default(),
                clase,
                texto,
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(estilo as u32),
                px(r.0),
                px(r.1),
                w - 2 * px(r.0),
                px(alto),
                Some(v),
                Some(HMENU(id as usize as *mut _)),
                modulo,
                None,
            )?;
            SendMessageW(e, WM_SETFONT, Some(WPARAM(letra.0 as usize)), Some(LPARAM(0)));
            Result::Ok(e)
        };
        let campo = |id, y, largo: usize, pista: PCWSTR| {
            let e = poner(w!("EDIT"), PCWSTR::null(), ES_AUTOHSCROLL, id, (14.0, y), 26.0)?;
            SendMessageW(e, EM_SETLIMITTEXT, Some(WPARAM(largo)), Some(LPARAM(0)));
            SendMessageW(e, EM_SETCUEBANNER, Some(WPARAM(1)), Some(LPARAM(pista.0 as isize)));
            Result::Ok(e)
        };
        let primero = if fecha {
            campo(ID_TEXTO, 9.0, 30, w!("Qué esperas")).and_then(|e| {
                let f = hoy().sumar(7);
                let f = HSTRING::from(format!("{:02}/{:02}/{}", f.dia, f.mes, f.ano));
                SetWindowTextW(campo(ID_FECHA, 50.0, 10, w!("Día/mes/año"))?, &f)?;
                poner(w!("BUTTON"), w!("Añadir"), BS_OWNERDRAW, ID_ANADIR, (8.0, 90.0), 36.0)?;
                Ok(e)
            })
        } else {
            campo(ID_TEXTO, 9.0, 60, w!("Escribe y pulsa Intro"))
        };
        let Ok(e) = primero else {
            let _ = DestroyWindow(v);
            return;
        };
        ES_FECHA.set(fecha);
        NUEVA.set(Some(v));
        let _ = ShowWindow(v, SW_SHOW);
        let _ = SetForegroundWindow(v);
        let _ = SetFocus(Some(e));
    }
}

fn escrito(v: HWND, id: i32) -> String {
    let mut b = [0u16; 128];
    let n = unsafe { GetDlgItem(Some(v), id).map_or(0, |e| GetWindowTextW(e, &mut b)) };
    String::from_utf16_lossy(&b[..n as usize])
}

fn cerrar_nueva(guardar: bool) {
    let Some(v) = NUEVA.take() else { return };
    let (texto, fecha) = (escrito(v, ID_TEXTO), ES_FECHA.get().then(|| escrito(v, ID_FECHA)));
    let _ = unsafe { DestroyWindow(v) };
    if !guardar || texto.trim().is_empty() {
        return;
    }
    match fecha {
        None => {
            con(|a| {
                a.guardar_pendientes(|p| {
                    p.anadir(&texto);
                })
            });
            actualizar(Cual::Pendientes);
        }
        Some(f) => {
            // Una fecha pasada no se vería nunca
            let Some(f) = Fecha::leer(&f, hoy()).filter(|f| *f >= hoy()) else { return };
            con(|a| {
                a.guardar_fechas(|x| {
                    x.anadir(&texto, f);
                })
            });
            actualizar(Cual::Cuenta);
        }
    }
}

/// Guarda la fecha o lleva el cursor a lo que está mal.
fn aceptar_fecha() {
    let Some(v) = NUEVA.get() else { return };
    let mal = if escrito(v, ID_TEXTO).trim().is_empty() {
        ID_TEXTO
    } else if Fecha::leer(&escrito(v, ID_FECHA), hoy()).is_none_or(|f| f < hoy()) {
        ID_FECHA
    } else {
        return cerrar_nueva(true);
    };
    enfocar(v, mal);
}
fn otro_campo() {
    let Some(v) = NUEVA.get() else { return };
    let en_texto = unsafe { GetDlgItem(Some(v), ID_TEXTO).is_ok_and(|e| e == GetFocus()) };
    enfocar(v, if en_texto { ID_FECHA } else { ID_TEXTO });
}
fn enfocar(v: HWND, id: i32) {
    unsafe {
        if let Ok(e) = GetDlgItem(Some(v), id) {
            let _ = SetFocus(Some(e));
            SendMessageW(e, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
    }
}

/// El botón «Añadir», con el color del widget.
fn pintar_anadir(d: &DRAWITEMSTRUCT) {
    let detalle = con(|a| a.otros.de(Cual::Cuenta).detalle).unwrap_or(NARANJA);
    let gdi = |c: u32| COLORREF((c & 0xff) << 16 | (c & 0xff00) | (c >> 16 & 0xff));
    unsafe {
        let mut r = d.rcItem;
        SetDCBrushColor(d.hDC, COLORREF(0x28_26_26));
        FillRect(d.hDC, &r, HBRUSH(GetStockObject(DC_BRUSH).0));
        SelectObject(d.hDC, GetStockObject(DC_BRUSH));
        SelectObject(d.hDC, GetStockObject(NULL_PEN));
        SetDCBrushColor(d.hDC, gdi(detalle));
        let q = (r.bottom - r.top) / 2;
        let _ = RoundRect(d.hDC, r.left, r.top, r.right + 1, r.bottom + 1, q, q);
        SetTextColor(d.hDC, gdi(Color::Sobre.rgba(detalle) >> 8));
        SetBkMode(d.hDC, TRANSPARENT);
        let mut t: Vec<u16> = "Añadir".encode_utf16().collect();
        DrawTextW(d.hDC, &mut t, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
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
            WM_COMMAND if w.0 == ID_ANADIR as usize => {
                if let Ok(vigia) = FindWindowW(CLASE_VIGIA, None) {
                    let _ = PostMessageW(Some(vigia), MSJ_ACEPTAR_NUEVA, WPARAM(v.0 as usize), LPARAM(0));
                }
            }
            WM_DRAWITEM => {
                pintar_anadir(&*(l.0 as *const DRAWITEMSTRUCT));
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

/// Intro, Esc y Tab en la ventana de escribir. Devuelve si el mensaje era para eso.
fn tecla_de_nueva(m: &MSG) -> bool {
    let suya = NUEVA.get().is_some_and(|v| unsafe { GetParent(m.hwnd) }.is_ok_and(|p| p == v));
    let tecla = VIRTUAL_KEY(m.wParam.0 as u16);
    if !suya || m.message != WM_KEYDOWN {
        return false;
    }
    match tecla {
        VK_TAB if ES_FECHA.get() => otro_campo(),
        VK_RETURN if ES_FECHA.get() => aceptar_fecha(),
        VK_RETURN => cerrar_nueva(true),
        VK_ESCAPE => cerrar_nueva(false),
        _ => return false,
    }
    true
}

// ---------- Widgets ----------

extern "system" fn proceso_widget(v: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_LBUTTONDOWN => {
                avisos::cerrar_menu();
                let (x, y) = punto(l);
                let a = accion_en(v, x, y);
                PULSADO.set(a.map(|a| a.0));
                if let Some((Accion::Volumen { canal, de_pie }, zona, _)) = a {
                    DESLIZA.set(Some(Desliza { v, zona, canal, de_pie }));
                    SetCapture(v);
                    deslizar(x, y);
                    return LRESULT(0);
                }
                if let Some(Some((x, y))) = con(|a| a.widget(v).map(|w| (w.x, w.y))) {
                    ARRASTRE.set(Some(Arrastre { v, cursor: cursor(), x, y, movido: false }));
                    SetCapture(v);
                }
            }
            WM_MOUSEMOVE => {
                if DESLIZA.get().is_some_and(|d| d.v == v) {
                    let (x, y) = punto(l);
                    deslizar(x, y);
                    return LRESULT(0);
                }
                if ARRASTRE.get().is_none() {
                    sobre_pausa(v, Some(punto(l)));
                    sobre_ficha(v, Some(punto(l)));
                }
                if let Some(mut a) = ARRASTRE.get().filter(|a| a.v == v) {
                    let c = cursor();
                    let (dx, dy) = (c.x - a.cursor.x, c.y - a.cursor.y);
                    if !a.movido && dx.abs().max(dy.abs()) < 6 {
                        return LRESULT(0);
                    }
                    if !a.movido && llevar_fuera(v) {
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
                        avisos::cerrar_funciones();
                        con(|p| p.aterrizar(v));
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
                    match con(|p| p.widget(v).map(|w| w.que)).flatten() {
                        Some(Que::Reloj) => funciones::seguir(),
                        Some(Que::Capsula) => _ = con(|p| p.llevar_capsula()),
                        _ => {}
                    }
                }
            }
            WM_LBUTTONUP => {
                if DESLIZA.take().is_some() {
                    let _ = ReleaseCapture();
                    actualizar_sonido();
                    return LRESULT(0);
                }
                let a = ARRASTRE.take();
                let _ = ReleaseCapture();
                match a.filter(|a| a.v == v) {
                    Some(a) if a.movido => soltar_widget(v),
                    Some(_) => clic(v, l),
                    None => {}
                }
            }
            // Otra ventana se quedó con el ratón a mitad del arrastre
            WM_CAPTURECHANGED => {
                DESLIZA.set(None);
                if ARRASTRE.take().is_some_and(|a| a.v == v && a.movido) {
                    soltar_widget(v);
                }
            }
            WM_RBUTTONUP => menu_widget(v),
            WM_MOUSELEAVE => {
                sobre_pausa(v, None);
                sobre_ficha(v, None);
            }
            WM_MOUSEWHEEL => {
                let (x, y) = punto(l);
                let mut p = POINT { x: x as i32, y: y as i32 };
                let _ = ScreenToClient(v, &mut p);
                if !rodar(v, (w.0 >> 16) as i16 > 0, p.x as f32, p.y as f32) {
                    return DefWindowProcW(v, m, w, l);
                }
            }
            _ => return DefWindowProcW(v, m, w, l),
        }
        LRESULT(0)
    }
}

fn punto(l: LPARAM) -> (f32, f32) {
    ((l.0 & 0xffff) as i16 as f32, (l.0 >> 16 & 0xffff) as i16 as f32)
}

fn actualizar_sonido() {
    // Mientras se mueve un tirador manda el ratón
    if DESLIZA.get().is_none() {
        con(|a| a.info.sonido = a.mesa.as_ref().map(Mesa::ultimo).unwrap_or_default());
        actualizar(Cual::Sonido);
    }
}

fn soltar_widget(v: HWND) {
    if con(|a| a.widget(v).is_some_and(|w| w.que == Que::Capsula)) == Some(true) {
        olvidar_pulsaciones();
        return funciones::soltar_capsula();
    }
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
    let (x, y) = punto(l);
    olvidar_pulsaciones();
    match con(|a| a.widget(v).map(|w| w.que)).flatten() {
        Some(Que::Reloj) => {
            if let Some((true, si)) = con(|a| (a.ajustes.funciones, !a.capsula)) {
                funciones::ver(si);
            }
            return;
        }
        Some(Que::Capsula) => return funciones::tocar_capsula(v, x, y),
        _ => {}
    }
    let otro = con(|a| {
        let w = a.widget(v)?;
        let Que::Otro(c) = w.que else { return None };
        // A medio abrir los botones no están en su sitio: tocarlo da la vuelta
        let i = w.zonas.iter().position(|z| z.contiene(x / w.escala, y / w.escala));
        let i = i.filter(|_| !a.volando(v));
        let w = a.widgets.iter().find(|w| w.v == v)?;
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

fn menu_widget(v: HWND) {
    let Some(Some(que)) = con(|a| a.widget(v).map(|w| w.que)) else { return };
    cerrar_abierto();
    cerrar_nueva(true);
    avisos::menu(menu::De::Widget(if que == Que::Capsula { Que::Reloj } else { que }));
}

/// Marca el botón de pausa del círculo de Música si el ratón está encima.
fn sobre_pausa(v: HWND, punto: Option<(f32, f32)>) {
    let cambia = con(|a| {
        let w = a.widgets.iter().find(|w| w.v == v && w.que == Que::Otro(Cual::Musica))?;
        let circulo = a.otros.de(Cual::Musica).compacto && !a.abierto(Cual::Musica) && !a.volando(v);
        let si = circulo && punto.is_some_and(|(x, y)| w.zonas.iter().any(|z| z.contiene(x / w.escala, y / w.escala)));
        if a.info.sobre_pausa != si {
            a.info.sobre_pausa = si;
            if circulo {
                let _ = a.pintar(v);
            }
        }
        Some(si)
    });
    if cambia.flatten() == Some(true) {
        avisos::avisar_al_salir(v);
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

fn salir() {
    if SALIENDO.replace(true) {
        return;
    }
    if let Ok(p) = unsafe { FindWindowW(None, TITULO_PANEL) } {
        let _ = unsafe { PostMessageW(Some(p), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
    cerrar_abierto();
    cerrar_nueva(true);
    funciones::callar();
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
            | MSJ_CLIMA | MSJ_MUSICA | MSJ_ACEPTAR_NUEVA | MSJ_PROBAR | MSJ_TRABAJO | MSJ_SONIDO | MSJ_SOLTAR
                if ocupada() =>
            {
                let _ = PostMessageW(Some(v), m, w, l);
            }
            WM_TIMER => match w.0 {
                T_MINUTO => minuto(v),
                T_PASEO => paso_del_paseo(v),
                T_FUERA => mirar_fuera(),
                T_CAPSULA => funciones::poner_capsula(),
                T_SUENA => {
                    let _ = KillTimer(Some(v), T_SUENA);
                    funciones::revisar();
                }
                T_MECE => funciones::mecer(),
                T_VUELO => {
                    for v in con(|a| a.paso_de_vuelo()).unwrap_or_default() {
                        let _ = DestroyWindow(v);
                    }
                }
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
                T_COLOR => {
                    let _ = KillTimer(Some(v), T_COLOR);
                    if seguir_a_windows() {
                        refrescar(false);
                    }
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
            MSJ_RELEER | MSJ_SALIR | MSJ_PANEL | MSJ_SITIO | MSJ_PROBAR if InSendMessage().as_bool() => {
                let _ = PostMessageW(Some(v), m, w, l);
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED => {
                SetTimer(Some(v), T_PANTALLA, 600, None);
            }
            WM_SETTINGCHANGE if w.0 == SPI_SETWORKAREA.0 as usize => {
                SetTimer(Some(v), T_PANTALLA, 600, None);
            }
            // Al arrastrar en el selector de Windows llegan muchos: basta el último
            WM_DWMCOLORIZATIONCOLORCHANGED | WM_SETTINGCHANGE => {
                SetTimer(Some(v), T_COLOR, 300, None);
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
            MSJ_ACEPTAR_NUEVA => {
                if NUEVA.get().is_some_and(|x| x.0 as usize == w.0) {
                    aceptar_fecha();
                }
            }
            MSJ_CLIMA => {
                con(|a| {
                    a.clima = leer_toml(&a.datos, "clima").unwrap_or_default().0;
                    a.revisar_clima()
                });
                actualizar(Cual::Clima);
            }
            MSJ_MUSICA => {
                con(|a| a.oir());
                actualizar(Cual::Musica);
            }
            MSJ_TRABAJO => {
                let mal = con(|a| a.recoger_trabajo()).unwrap_or_default();
                actualizar(Cual::Limpieza);
                actualizar(Cual::Proyectos);
                // Si mientras tanto se eligió otra carpeta
                con(|a| a.revisar_proyectos());
                if !mal.is_empty() {
                    aviso(&format!("Algo está usando {}: no se ha borrado. Cierra lo que lo use.", mal.join(", ")));
                }
            }
            MSJ_SONIDO => actualizar_sonido(),
            MSJ_SOLTAR => {
                con(|a| a.info.soltando = w.0 == 1);
                let v = soltar::recoger();
                if !v.is_empty() {
                    con(|a| a.guardar_bandeja(|b| b.anadir(v)));
                }
                actualizar(Cual::Bandeja);
            }
            MSJ_PROBAR => {
                let hora = con(|a| hora_completa(ahora().hora, ahora().minuto, a.ajustes.h24));
                funciones::suena(Funcion::Alarma, hora.unwrap_or_default(), 0);
            }
            MSJ_DIBUJOS => return LRESULT(con(|a| a.dibujos).unwrap_or(-1)),
            MSJ_BANDEJA => match l.0 as u32 {
                WM_LBUTTONUP => alternar_panel(),
                WM_RBUTTONUP => avisos::menu(menu::De::Barra),
                _ => {}
            },
            // Si no va a arrancar solo, no deja carpetas ocultas al apagar
            WM_ENDSESSION if w.0 != 0 && !arranca_con_windows() => {
                SALIENDO.set(true);
                if let Some((e, d, t)) = con(|a| (a.lugares.clone(), a.datos.clone(), agrupadas(&a.grupos))) {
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

pub fn iniciar(lugares: Vec<PathBuf>, datos: PathBuf) -> Result<()> {
    unsafe {
        let modulo = GetModuleHandleW(None)?;
        type Proceso = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
        let clases: [(PCWSTR, Proceso); 9] = [
            (CLASE_VIGIA, proceso_vigia),
            (CLASE_WIDGET, proceso_widget),
            (CLASE_ABIERTO, proceso_abierto),
            (CLASE_NUEVA, proceso_nueva),
            (avisos::CLASE_PREGUNTA, avisos::proceso_cartel),
            (avisos::CLASE_AVISO, avisos::proceso_cartel),
            (avisos::CLASE_MENU, avisos::proceso_cartel),
            (avisos::CLASE_FUNCIONES, avisos::proceso_cartel),
            (avisos::CLASE_SUENA, avisos::proceso_cartel),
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
        let (fechas, fechas_rotas) = Fechas::leer(&datos, hoy()).unwrap_or_default();
        let (archivos, bandeja_rota) = Bandeja::leer(&datos).unwrap_or_default();
        let (funciones, funciones_rotas) = Funciones::leer(&datos).unwrap_or_default();
        let mut app = App {
            vigia,
            pintor: Pintor::nuevo()?,
            lugares,
            ajustes,
            grupos,
            otros,
            info: Datos {
                tareas: pendientes.tareas,
                hoy: hoy(),
                fechas,
                bandeja: archivos.archivos,
                ..Default::default()
            },
            escuchas: vec![],
            desplegado: Default::default(),
            widgets: vec![],
            abierto: None,
            cerrando: None,
            vuelos: vec![],
            callado: false,
            escucha: None,
            caratula: None,
            version: 0,
            clima: leer_toml(&datos, "clima").unwrap_or_default().0,
            clima_pedido: None,
            ultimo_cierre: None,
            paseo: None,
            sitio_mascota: None,
            mascota: None,
            mascota_previa: None,
            fondo: None,
            fondo_fecha: None,
            dibujos: 0,
            faltan: 0,
            funciones,
            capsula: false,
            cuerpo: None,
            visto: funciones::minuto_local(),
            sonando: None,
            mesa: None,
            restos_de: None,
            repos_de: None,
            repos_cuando: None,
            mirando_repos: false,
            preguntado: None,
            roto: (roto.or(grupos_rotos).or(otros_rotos).or(tareas_rotas).or(fechas_rotas))
                .or(funciones_rotas)
                .or(bandeja_rota),
            datos,
        };
        app.revisar_fondo();
        APP.set(Some(app));
        let _ = Shell_NotifyIconW(NIM_ADD, &bandeja(vigia));
        // Al apagar no dio tiempo a devolver los iconos a su sitio
        if let Some(d) = con(|a| a.datos.clone()) {
            iconos::volver_con_calma(&ocultar::recoger_sitios(&d));
        }
        seguir_a_windows();
        // Un archivo de grupos dañado no debe sacar al escritorio lo que estaba agrupado… ni perderlo: se muestra
        poner_carpetas(true);
        refrescar(false);
        funciones::al_arrancar();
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
