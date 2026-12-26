//! La pregunta antes de cerrar un programa, los avisos cortos y los menús, en ventanas propias.
use super::menu::{self, De};
use super::*;
use vitral_nucleo::{componer_aviso, componer_pregunta};

pub const CLASE_PREGUNTA: PCWSTR = w!("VitralPregunta");
pub const CLASE_AVISO: PCWSTR = w!("VitralAviso");
pub const CLASE_MENU: PCWSTR = w!("VitralMenu");
pub const CLASE_FUNCIONES: PCWSTR = w!("VitralFunciones");
pub const CLASE_SUENA: PCWSTR = w!("VitralSuena");

/// Cierra el menú, fuera del mensaje que lo pide.
const MSJ_FUERA: u32 = WM_APP + 1;

const T_NACE: usize = 1;
const T_FIN: usize = 2;
/// Lo que cuenta la ventana de las funciones.
const T_LATE: usize = 3;
/// Una flecha que se mantiene pulsada.
const T_REPITE: usize = 4;
const NACE_MS: f32 = 200.0;
const DURA_MS: u32 = 6000;
/// Lo que sigue a la vista después de quitarle el ratón de encima.
const DURA_TRAS_RATON_MS: u32 = 3000;

enum Dice {
    Pregunta { programa: String, datos: Vec<(&'static str, String)>, proceso: sistema::Proceso, foco: usize },
    Aviso(String),
    Menu { de: De, menu: Menu, ordenes: Vec<menu::Orden> },
    Funciones { editor: Editor, toques: Vec<Toque>, tecleado: String },
    Suena { f: Funcion, titulo: &'static str, dice: String, otro: String, total: u64 },
}

struct Cartel {
    v: HWND,
    dice: Dice,
    detalle: u32,
    /// Último sitio del ratón: Windows repite el aviso al repintar aunque no se mueva.
    raton: isize,
    lienzo: Lienzo,
    escala: f32,
    x: i32,
    y: i32,
    nace: Option<Instant>,
    /// Botones, en unidades de la escena.
    botones: Vec<Rect>,
    sobre: Option<usize>,
    pulsado: Option<usize>,
    /// La mascota propia del usuario, si tiene.
    mascota: Option<ID2D1Bitmap>,
}

thread_local! {
    static CARTELES: RefCell<Vec<Cartel>> = const { RefCell::new(vec![]) };
}

/// Como `con`: dentro no se puede llamar a nada que mande mensajes a estas ventanas.
fn cartel<T>(v: HWND, f: impl FnOnce(&mut Cartel) -> T) -> Option<T> {
    CARTELES.with(|c| c.try_borrow_mut().ok()?.iter_mut().find(|c| c.v == v).map(f))
}
fn que(es: impl Fn(&Dice) -> bool) -> Option<HWND> {
    CARTELES.with(|c| c.try_borrow().ok()?.iter().find(|c| es(&c.dice)).map(|c| c.v))
}

impl Cartel {
    fn escena(&self) -> (Escena, Vec<Rect>) {
        match &self.dice {
            Dice::Pregunta { programa, datos, foco, .. } => {
                let (e, b) = componer_pregunta(programa, datos, self.sobre, Some(*foco));
                (e, b.to_vec())
            }
            Dice::Aviso(t) => {
                let (e, b) = componer_aviso(t, self.sobre.is_some());
                (e, vec![b])
            }
            Dice::Menu { menu, .. } => componer_menu(menu, self.sobre),
            Dice::Funciones { editor, .. } => {
                let (f, h24) = con(|a| (a.funciones.clone(), a.ajustes.h24)).unwrap_or_default();
                let (e, z) = componer_funciones(editor, &f, funciones::ms(), h24, self.sobre);
                (e, z.into_iter().map(|z| z.0).collect())
            }
            Dice::Suena { titulo, dice, otro, .. } => {
                let mascota = con(|a| a.ajustes.mascota_visible).unwrap_or_default();
                let (e, b) = componer_suena(titulo, dice, otro, mascota, self.sobre);
                (e, b.to_vec())
            }
        }
    }
    fn pintar(&mut self) {
        let (mut e, botones) = self.escena();
        self.botones = botones;
        if let Dice::Funciones { editor, toques, .. } = &mut self.dice {
            // Con cada página cambia de alto
            let (f, h24) = con(|a| (a.funciones.clone(), a.ajustes.h24)).unwrap_or_default();
            *toques = componer_funciones(editor, &f, 0, h24, None).1.into_iter().map(|z| z.1).collect();
            let (an, al) = ((e.caja.w * self.escala).ceil(), (e.caja.h * self.escala).ceil());
            if (self.lienzo.ancho, self.lienzo.alto) != (an as i32, al as i32)
                && let (Ok(l), Some((x, y))) = (Lienzo::nuevo(an as i32, al as i32), funciones::sitio((an, al)))
            {
                (self.lienzo, self.x, self.y) = (l, x as i32, y as i32);
            }
        }
        let trazos = if e.mascota.is_some() { cuco(Pose::Alarma, false) } else { vec![] };
        let mascota = self.mascota.as_ref().map_or(Mascota::Trazos(&trazos), Mascota::Imagen);
        let _ = con(|a| {
            if let Some(m) = &mut e.mascota {
                m.giro = a.giro_alarma().unwrap_or(0.0);
            }
            a.pintor.pintar(&self.lienzo, &e, self.escala, self.detalle, mascota, &[])
        });
        self.mostrar();
    }
    fn mostrar(&mut self) {
        let parte = self.nace.map_or(1.0, |n| (n.elapsed().as_secs_f32() * 1000.0 / NACE_MS).min(1.0));
        let falta = (1.0 - parte).powi(4);
        let baja = (12.0 * self.escala * falta).round() as i32;
        let _ = self.lienzo.mostrar_con(self.v, self.x, self.y + baja, (255.0 * (1.0 - falta)) as u8);
    }
    fn boton(&self, l: LPARAM) -> Option<usize> {
        let (x, y) = ((l.0 & 0xffff) as i16 as f32, (l.0 >> 16 & 0xffff) as i16 as f32);
        self.botones.iter().position(|b| b.contiene(x / self.escala, y / self.escala))
    }
}

fn abrir(dice: Dice, detalle: u32) {
    let clase = match &dice {
        Dice::Pregunta { .. } => CLASE_PREGUNTA,
        Dice::Aviso(_) => CLASE_AVISO,
        Dice::Menu { .. } => CLASE_MENU,
        Dice::Funciones { .. } => CLASE_FUNCIONES,
        Dice::Suena { .. } => CLASE_SUENA,
    };
    // Lo que sale solo no quita el foco: una tecla suelta no puede parar la alarma
    let (pregunta, de_aviso) = (clase == CLASE_PREGUNTA, clase == CLASE_AVISO || clase == CLASE_SUENA);
    let Some((escala, anima)) = con(|a| (a.escala(Que::Otro(Cual::Puertos)), a.anima())) else { return };
    let Ok(v) = crear_ventana(clase, None) else { return };
    // El título es lo que leen los lectores de pantalla
    let titulo = match &dice {
        Dice::Pregunta { programa, datos, .. } => {
            let d: Vec<_> = datos.iter().map(|(n, v)| format!("{n}: {v}")).collect();
            format!("¿Cerrar {programa}? {}. Intro cancela; Tab cambia de botón.", d.join(". "))
        }
        Dice::Aviso(t) => t.clone(),
        Dice::Menu { menu, .. } => format!("Menú de {}", menu.titulo),
        Dice::Funciones { editor, .. } => editor.ver.nombre().into(),
        Dice::Suena { titulo, dice, .. } => format!("{titulo}: {dice}"),
    };
    unsafe {
        let _ = SetWindowTextW(v, &HSTRING::from(titulo));
        if de_aviso {
            let ex = GetWindowLongPtrW(v, GWL_EXSTYLE);
            SetWindowLongPtrW(v, GWL_EXSTYLE, ex | WS_EX_NOACTIVATE.0 as isize);
        }
    }
    let Ok(lienzo) = Lienzo::nuevo(1, 1) else { return };
    let nace = anima.then(Instant::now);
    let mut c = Cartel {
        v,
        dice,
        detalle,
        raton: 0,
        lienzo,
        escala,
        x: 0,
        y: 0,
        nace,
        botones: vec![],
        sobre: None,
        pulsado: None,
        mascota: None,
    };
    let (suya, caja) = {
        let e = c.escena().0;
        (e.mascota, e.caja)
    };
    if let Some(m) = suya {
        c.mascota = con(|a| {
            let ruta = imagen_mascota(&a.ajustes.mascota, Pose::Alarma, &a.datos)?;
            let k = escala * m.escala;
            let (w, h) = ((CAJA_MASCOTA.w * k).round() as u32, (CAJA_MASCOTA.h * k).round() as u32);
            a.pintor.leer_png(&ruta, w, h).ok()
        })
        .flatten();
    }
    let (an, al) = ((caja.w * escala).ceil(), (caja.h * escala).ceil());
    let Ok(lienzo) = Lienzo::nuevo(an as i32, al as i32) else {
        let _ = unsafe { DestroyWindow(v) };
        return;
    };
    c.lienzo = lienzo;
    let g = area();
    let (x, y) = if pregunta {
        (g.x + (g.w - an) / 2.0, g.y + (g.h - al) * 0.44)
    } else if clase == CLASE_MENU {
        junto_al_raton(an, al, 4.0 * escala)
    } else if clase != CLASE_AVISO
        && let Some(p) = funciones::sitio((an, al))
    {
        p
    } else {
        (g.x + g.w - an - 12.0 * escala, g.y + g.h - al - 12.0 * escala)
    };
    (c.x, c.y) = (x as i32, y as i32);
    c.pintar();
    CARTELES.with(|l| l.borrow_mut().push(c));
    unsafe {
        if anima {
            SetTimer(Some(v), T_NACE, 15, None);
        }
        let quieta = if de_aviso { SWP_NOACTIVATE } else { Default::default() };
        let _ = SetWindowPos(v, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | quieta);
        if clase == CLASE_AVISO {
            SetTimer(Some(v), T_FIN, DURA_MS, None);
        }
        if !de_aviso {
            let _ = SetForegroundWindow(v);
        }
    }
}

fn cerrar(v: HWND) -> Option<Cartel> {
    let c = CARTELES.with(|l| {
        let mut l = l.try_borrow_mut().ok()?;
        let i = l.iter().position(|c| c.v == v)?;
        Some(l.swap_remove(i))
    });
    let _ = unsafe { DestroyWindow(v) };
    c
}

/// Con la esquina en el ratón, hacia donde quepa. `aire` es el borde vacío de la ventana.
fn junto_al_raton(an: f32, al: f32, aire: f32) -> (f32, f32) {
    let c = cursor();
    let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let g = unsafe {
        match GetMonitorInfoW(MonitorFromPoint(c, MONITOR_DEFAULTTONEAREST), &mut m).as_bool() {
            true => m.rcWork,
            false => RECT { right: c.x + an as i32, bottom: c.y + al as i32, ..Default::default() },
        }
    };
    let encaja = |p: i32, largo: f32, desde: i32, hasta: i32| {
        let p = p as f32;
        let q = if p + largo - aire > hasta as f32 { p.min(hasta as f32) - largo + aire } else { p - aire };
        q.max(desde as f32)
    };
    (encaja(c.x, an, g.left, g.right), encaja(c.y, al, g.top, g.bottom))
}

/// Las tres funciones del reloj, abiertas por `f`. Si ya se veía esa, se cierra.
pub fn funciones(f: Funcion) {
    let v = que(|d| matches!(d, Dice::Funciones { .. }));
    let Some(v) = v else {
        let detalle = con(|a| a.ajustes.detalle).unwrap_or_default();
        let editor = Editor { ver: f, ..Default::default() };
        abrir(Dice::Funciones { editor, toques: vec![], tecleado: String::new() }, detalle);
        if let Some(v) = que(|d| matches!(d, Dice::Funciones { .. })) {
            latir(v);
        }
        return;
    };
    let misma = cartel(v, |c| matches!(&c.dice, Dice::Funciones { editor, .. } if editor.ver == f));
    if misma == Some(true) {
        return super::funciones::ver(false);
    }
    aplicar(v, Toque::Ver(f));
    let _ = unsafe { SetForegroundWindow(v) };
}
pub fn cerrar_funciones() {
    if let Some(v) = que(|d| matches!(d, Dice::Funciones { .. })) {
        cerrar(v);
    }
}

/// Se repinta sola mientras cuenta, y solo si se está viendo.
fn latir(v: HWND) {
    let ver = cartel(v, |c| if let Dice::Funciones { editor, .. } = &c.dice { Some(editor.ver) } else { None });
    let falta = con(|a| match ver.flatten()? {
        Funcion::Cronometro => a.funciones.cronometro.desde.map(|_| 100),
        Funcion::Temporizador => {
            let x = a.funciones.temporizador.as_ref().filter(|x| x.pausa.is_none())?;
            Some((x.queda(super::funciones::ms()) % 1000) as u32 + 15)
        }
        Funcion::Alarma => None,
    });
    unsafe {
        match falta.flatten() {
            Some(n) => _ = SetTimer(Some(v), T_LATE, n, None),
            None => _ = KillTimer(Some(v), T_LATE),
        }
    }
}

/// Hace lo que dice un botón de la ventana de las funciones.
fn aplicar(v: HWND, q: Toque) {
    let e = cartel(v, |c| {
        let Dice::Funciones { editor, tecleado, .. } = &mut c.dice else { return None };
        editor.mover(q);
        tecleado.clear();
        if matches!(q, Toque::Ver(_)) {
            c.sobre = None;
        }
        Some(editor.clone())
    });
    let Some(Some(e)) = e else { return };
    if !q.repite() && !matches!(q, Toque::Ver(_) | Toque::Dia(_)) {
        super::funciones::tocar(&e, q);
    }
    if let Toque::Ver(f) = q {
        let _ = unsafe { SetWindowTextW(v, &HSTRING::from(f.nombre())) };
    }
    cartel(v, |c| c.pintar());
    latir(v);
}
fn toque(c: &Cartel, i: usize) -> Option<Toque> {
    if let Dice::Funciones { toques, .. } = &c.dice { toques.get(i).copied() } else { None }
}

/// La rueda sobre la hora, los minutos o la duración.
fn rueda(c: &Cartel, sube: bool) -> Option<Toque> {
    let (n, p) = (if sube { 1 } else { -1 }, cursor());
    let (x, y) = ((p.x - c.x) as f32 / c.escala, (p.y - c.y) as f32 / c.escala);
    let Dice::Funciones { toques, .. } = &c.dice else { return None };
    [Toque::Hora as fn(i8) -> Toque, Toque::Minuto, Toque::Minutos].into_iter().find_map(|q| {
        let r = |n| toques.iter().position(|t| *t == q(n)).and_then(|i| c.botones.get(i));
        let (a, b) = (r(1)?, r(-1)?);
        let (x0, y0) = (a.x.min(b.x), a.y.min(b.y));
        let (x1, y1) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
        Rect::new(x0, y0, x1 - x0, y1 - y0).contiene(x, y).then_some(q(n))
    })
}

/// La hora o los minutos, escritos con el teclado.
fn teclear(v: HWND, cifra: char) {
    cartel(v, |c| {
        let Dice::Funciones { editor, tecleado, .. } = &mut c.dice else { return };
        if tecleado.len() >= 4 {
            tecleado.clear();
        }
        tecleado.push(cifra);
        match editor.ver {
            Funcion::Alarma => {
                if let Some(h) = hora_tecleada(tecleado) {
                    (editor.hora, editor.minuto) = h;
                }
            }
            Funcion::Temporizador => editor.minutos = tecleado.parse().unwrap_or(1).clamp(1, 1440),
            Funcion::Cronometro => return,
        }
        c.pintar();
    });
}

pub fn suena(f: Funcion, titulo: &'static str, dice: String, otro: String, total: u64) {
    let detalle = con(|a| a.ajustes.detalle).unwrap_or_default();
    abrir(Dice::Suena { f, titulo, dice, otro, total }, detalle);
}
pub fn repintar_suena() {
    if let Some(v) = que(|d| matches!(d, Dice::Suena { .. })) {
        cartel(v, |c| c.pintar());
    }
}
pub fn cerrar_suena() {
    if let Some(v) = que(|d| matches!(d, Dice::Suena { .. })) {
        cerrar(v);
    }
}

fn responder(v: HWND, boton: usize) {
    let suena = cartel(v, |c| if let Dice::Suena { f, total, .. } = c.dice { Some((f, total)) } else { None });
    if let Some(Some((f, total))) = suena {
        return super::funciones::responder(f, total, boton);
    }
    let Some(c) = cerrar(v) else { return };
    if let Dice::Pregunta { programa, proceso, .. } = c.dice
        && boton == 1
    {
        if proceso.terminar().is_err() {
            return aviso(&format!("No se ha podido cerrar {programa}."));
        }
        mirar_puertos();
    }
}

/// Una tarjeta abajo a la derecha que se va sola y no quita el foco. Sustituye a la que hubiera.
pub fn aviso(texto: &str) {
    if let Some(v) = que(|d| matches!(d, Dice::Aviso(_))) {
        cerrar(v);
    }
    abrir(Dice::Aviso(texto.into()), 0);
}

/// Pregunta antes de terminar `proceso`; si ya hay una pregunta abierta, la trae delante.
pub fn preguntar(programa: String, datos: Vec<(&'static str, String)>, proceso: sistema::Proceso) {
    match que(|d| matches!(d, Dice::Pregunta { .. })) {
        Some(v) => {
            let _ = unsafe { SetForegroundWindow(v) };
        }
        None => {
            let detalle = con(|a| a.otros.de(Cual::Puertos).detalle).unwrap_or_default();
            abrir(Dice::Pregunta { programa, datos, proceso, foco: 0 }, detalle)
        }
    }
}

/// Abre el menú de `de` junto al ratón. Sustituye al que hubiera.
pub fn menu(de: De) {
    cerrar_menu();
    if let Some((menu, ordenes, detalle)) = menu::armar(de) {
        abrir(Dice::Menu { de, menu, ordenes }, detalle);
    }
}
pub fn cerrar_menu() {
    if let Some(v) = que(|d| matches!(d, Dice::Menu { .. })) {
        cerrar(v);
    }
}

fn elegir_del_menu(v: HWND, i: usize) {
    let elegida =
        cartel(v, |c| if let Dice::Menu { de, ordenes, .. } = &c.dice { Some((*de, *ordenes.get(i)?)) } else { None });
    let Some((de, o)) = elegida.flatten() else { return };
    if !menu::sigue_abierto(o) {
        cerrar(v);
        return menu::hacer(de, o);
    }
    menu::hacer(de, o);
    // Al hacerlo pudo cambiar el estilo o el color, y hasta cerrarse el menú
    if let Some((nuevo, _, _)) = menu::armar(de) {
        cartel(v, |c| {
            if let Dice::Menu { menu, .. } = &mut c.dice {
                *menu = nuevo;
            }
            c.pintar();
        });
    }
}

/// Pide a Windows que diga cuándo sale el ratón de `v`.
pub fn avisar_al_salir(v: HWND) {
    let mut t = TRACKMOUSEEVENT {
        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
        dwFlags: TME_LEAVE,
        hwndTrack: v,
        dwHoverTime: 0,
    };
    let _ = unsafe { TrackMouseEvent(&mut t) };
}

pub extern "system" fn proceso_cartel(v: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let elegir = |n: Option<usize>| {
        cartel(v, |c| {
            if c.sobre != n {
                c.sobre = n;
                c.pintar();
            }
        })
    };
    let es_menu = || cartel(v, |c| matches!(c.dice, Dice::Menu { .. })) == Some(true);
    let de_funciones = || cartel(v, |c| matches!(c.dice, Dice::Funciones { .. })) == Some(true);
    let es_aviso = || cartel(v, |c| matches!(c.dice, Dice::Aviso(_))) == Some(true);
    unsafe {
        match m {
            WM_MOUSEMOVE => {
                if cartel(v, |c| std::mem::replace(&mut c.raton, l.0) != l.0) == Some(true) {
                    elegir(cartel(v, |c| c.boton(l)).flatten());
                }
                avisar_al_salir(v);
                if es_aviso() {
                    let _ = KillTimer(Some(v), T_FIN);
                }
            }
            WM_MOUSELEAVE => {
                cartel(v, |c| c.raton = -1);
                elegir(None);
                if es_aviso() {
                    SetTimer(Some(v), T_FIN, DURA_TRAS_RATON_MS, None);
                }
            }
            WM_LBUTTONDOWN => {
                let q = cartel(v, |c| {
                    c.pulsado = c.boton(l);
                    c.pulsado.and_then(|i| toque(c, i)).filter(|q| q.repite())
                });
                if let Some(Some(q)) = q {
                    aplicar(v, q);
                    SetTimer(Some(v), T_REPITE, 400, None);
                }
            }
            WM_TIMER if w.0 == T_REPITE => {
                // Solo mientras siga pulsada y con el ratón encima
                let q = cartel(v, |c| c.pulsado.filter(|p| c.sobre == Some(*p)).and_then(|i| toque(c, i))).flatten();
                match q.filter(|_| GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0) {
                    Some(q) => {
                        aplicar(v, q);
                        SetTimer(Some(v), T_REPITE, 70, None);
                    }
                    None => _ = KillTimer(Some(v), T_REPITE),
                }
            }
            WM_TIMER if w.0 == T_LATE => {
                cartel(v, |c| c.pintar());
                latir(v);
            }
            WM_MOUSEWHEEL if de_funciones() => {
                if let Some(Some(q)) = cartel(v, |c| rueda(c, (w.0 >> 16) as i16 > 0)) {
                    aplicar(v, q);
                }
            }
            WM_CHAR if de_funciones() => {
                if let Some(c) = char::from_u32(w.0 as u32).filter(char::is_ascii_digit) {
                    teclear(v, c);
                }
            }
            WM_LBUTTONUP => {
                let b = cartel(v, |c| c.pulsado.take().filter(|p| c.boton(l) == Some(*p))).flatten();
                let _ = KillTimer(Some(v), T_REPITE);
                if let Some(b) = b {
                    if de_funciones() {
                        // Las flechas ya contaron al pulsarlas
                        if let Some(q) = cartel(v, |c| toque(c, b)).flatten().filter(|q| !q.repite()) {
                            aplicar(v, q);
                        }
                    } else if es_menu() {
                        elegir_del_menu(v, b)
                    } else {
                        responder(v, b)
                    }
                }
            }
            WM_ACTIVATE if w.0 & 0xffff == WA_INACTIVE as usize => {
                if es_menu() || de_funciones() {
                    let _ = PostMessageW(Some(v), MSJ_FUERA, WPARAM(0), LPARAM(0));
                }
            }
            MSJ_FUERA if de_funciones() => {
                // Si se pulsa el reloj o su cápsula, ya deciden ellos
                let debajo = WindowFromPoint(cursor());
                let suyo = con(|a| a.widget(debajo).is_some_and(|w| matches!(w.que, Que::Reloj | Que::Capsula)));
                if suyo != Some(true) {
                    super::funciones::ver(false);
                }
            }
            MSJ_FUERA => {
                cerrar(v);
            }
            WM_KEYDOWN if de_funciones() && w.0 == VK_ESCAPE.0 as usize => super::funciones::ver(false),
            WM_KEYDOWN if es_menu() || de_funciones() => {
                let Some((n, i)) = cartel(v, |c| (c.botones.len(), c.sobre)) else { return LRESULT(0) };
                match VIRTUAL_KEY(w.0 as u16) {
                    VK_ESCAPE => {
                        cerrar(v);
                    }
                    VK_DOWN | VK_TAB => _ = elegir(Some(i.map_or(0, |i| (i + 1) % n))),
                    VK_UP => _ = elegir(Some(i.map_or(n - 1, |i| (i + n - 1) % n))),
                    VK_HOME => _ = elegir(Some(0)),
                    VK_END => _ = elegir(Some(n - 1)),
                    VK_RETURN | VK_SPACE if l.0 >> 30 & 1 == 0 => match i {
                        Some(i) if es_menu() => elegir_del_menu(v, i),
                        Some(i) => {
                            if let Some(q) = cartel(v, |c| toque(c, i)).flatten() {
                                aplicar(v, q);
                            }
                        }
                        None => {}
                    },
                    _ => {}
                }
            }
            WM_KEYDOWN => match VIRTUAL_KEY(w.0 as u16) {
                VK_ESCAPE => responder(v, 0),
                // Una tecla que ya venía pulsada no contesta
                VK_RETURN | VK_SPACE if l.0 >> 30 & 1 == 0 => {
                    let f = cartel(v, |c| if let Dice::Pregunta { foco, .. } = c.dice { foco } else { 0 });
                    responder(v, f.unwrap_or(0));
                }
                VK_TAB | VK_LEFT | VK_RIGHT => {
                    cartel(v, |c| {
                        if let Dice::Pregunta { foco, .. } = &mut c.dice {
                            *foco = 1 - *foco;
                        }
                        c.pintar();
                    });
                }
                _ => {}
            },
            WM_CLOSE => responder(v, 0),
            WM_TIMER if w.0 == T_FIN => responder(v, 0),
            WM_TIMER if w.0 == T_NACE => {
                let listo = cartel(v, |c| {
                    c.mostrar();
                    let listo = c.nace.is_none_or(|n| n.elapsed().as_secs_f32() * 1000.0 >= NACE_MS);
                    if listo {
                        c.nace = None;
                    }
                    listo
                });
                if listo != Some(false) {
                    let _ = KillTimer(Some(v), T_NACE);
                }
            }
            _ => return DefWindowProcW(v, m, w, l),
        }
    }
    LRESULT(0)
}
