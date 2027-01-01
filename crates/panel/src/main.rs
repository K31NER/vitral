//! Panel de Vitral: guarda los ajustes y avisa al reloj. Termina al cerrarse.
#![windows_subsystem = "windows"]
mod arranque;
#[path = "../../reloj/src/imagen.rs"]
mod imagen;
mod importar;
mod permiso;

use slint::{
    ComponentHandle, Image, Model, ModelRc, PhysicalPosition, Timer, TimerMode, VecModel,
    platform::PointerEventButton,
    winit_030::{
        EventResult, WinitWindowAccessor,
        winit::{
            event::{ElementState, MouseButton, WindowEvent},
            platform::windows::WindowAttributesExtWindows,
        },
    },
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    path::PathBuf,
    rc::Rc,
    time::Duration,
};
use vitral_nucleo::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{GUID, PCWSTR, w};

slint::include_modules!();

const TITULO: PCWSTR = w!("Panel de Vitral");
const COLORES: [u32; 5] = [0xe07a55, 0xd8303c, 0xf2c14e, 0x8fc7e8, 0xf3f1ec];
const MSJ_RELEER: u32 = WM_APP + 1;
const MSJ_SITIO: u32 = WM_APP + 7;
const MSJ_PROBAR: u32 = WM_APP + 12;

struct Estado {
    datos: PathBuf,
    /// El escritorio propio y el común a todos los usuarios.
    lugares: Vec<PathBuf>,
    /// Los iconos de la lista de un grupo ya leídos.
    iconos: RefCell<HashMap<PathBuf, Image>>,
    ajustes: Ajustes,
    grupos: Grupos,
    otros: Widgets,
    tareas: Vec<Tarea>,
    fechas: Fechas,
    /// Ciudad a medio escribir: se guarda al parar, para no buscar cada letra.
    ciudad: Option<String>,
    escribiendo: Timer,
    /// El widget de la página abierta.
    cual: Cual,
    /// Color elegido que falta por guardar, con su destino.
    color: Option<(String, u32)>,
    /// El de énfasis de Windows la última vez que se miró.
    windows: Option<u32>,
    grupo: u32,
    aviso: Timer,
    /// Mensaje para enseñar la próxima vez que se repinte.
    pendiente: Cell<Option<String>>,
    /// El sonido que se está escuchando.
    oyendo: Option<(String, std::process::Child)>,
}
type Comun = Rc<RefCell<Estado>>;

fn carpeta(id: &GUID) -> PathBuf {
    unsafe {
        let Ok(p) = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) else { return PathBuf::new() };
        let r = PathBuf::from(p.to_string().unwrap_or_default());
        CoTaskMemFree(Some(p.0 as *const _));
        r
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

/// Para enseñar cada widget sin tener que preguntar a Windows.
fn ejemplo(tareas: &[Tarea], fechas: &Fechas, ciudad: &str) -> Datos {
    let hoy = hoy();
    let futura = |nombre: &str, dias| Cuenta { nombre: nombre.into(), fecha: hoy.sumar(dias).texto() };
    let dia = |n: i32| hoy.sumar(n).dia_semana();
    let t = |texto: &str, hecha| Tarea { texto: texto.into(), hecha };
    let p = |puerto, programa: &str, proyecto: &str| Puerto {
        puerto,
        programa: programa.into(),
        proyecto: proyecto.into(),
        cerrable: true,
        ..Default::default()
    };
    let resto = |nombre: &str, lenguaje, mb: u64| Resto {
        nombre: nombre.into(),
        ruta: String::new(),
        lenguaje,
        bytes: mb << 20,
    };
    let repo = |nombre: &str, cambios, minutos| Proyecto {
        nombre: nombre.into(),
        rama: "main".into(),
        cambios,
        minutos,
        ..Default::default()
    };
    let canal = |nombre: &str, volumen| Canal { nombre: nombre.into(), volumen, mudo: false };
    let inventadas = [t("Revisar el informe", false), t("Llamar al banco", false), t("Regar las plantas", true)];
    Datos {
        tareas: if tareas.is_empty() { inventadas.into() } else { tareas.into() },
        puertos: vec![p(5173, "node", "tienda"), p(8000, "python", "api"), p(5432, "postgres", "")],
        equipo: Equipo { bateria: Some(76), memoria: 52, disco: 81 },
        hoy,
        fechas: if fechas.proximas(hoy).is_empty() {
            Fechas { fechas: vec![futura("Vacaciones", 12), futura("Cumpleaños", 25)] }
        } else {
            fechas.clone()
        },
        musica: Musica {
            titulo: "Una canción".into(),
            artista: "Quien la canta".into(),
            suena: true,
            ..Default::default()
        },
        ciudad: if ciudad.is_empty() { "Tu ciudad".into() } else { ciudad.into() },
        clima: Some(Clima {
            ahora: 21,
            codigo: 2,
            de_dia: true,
            horas: vec![(14, 21), (16, 23), (18, 22), (20, 19), (22, 17), (0, 16)],
            dias: vec![(dia(1), 22), (dia(2), 24), (dia(3), 19), (dia(4), 18)],
            ..Default::default()
        }),
        restos: vec![
            resto("tienda", Lenguaje::Rust, 6350),
            resto("api", Lenguaje::JavaScript, 1843),
            resto("tesis", Lenguaje::Python, 740),
        ],
        proyectos: vec![repo("tienda", 3, 20), repo("api", 0, 1500), repo("tesis", 12, 6000)],
        sonido: Sonido {
            canales: vec![canal("General", 70), canal("Música", 45), canal("Navegador", 80), canal("Juego", 30)],
            salidas: vec!["Altavoces".into(), "Auriculares".into()],
            salida: 0,
        },
        bandeja: ["informe.pdf", "foto.png", "logo.zip"].map(Into::into).into(),
        ..Default::default()
    }
}

fn hoy() -> Fecha {
    let h = unsafe { GetLocalTime() };
    Fecha::new(h.wYear as i32, h.wMonth as u8, h.wDay as u8)
}

/// La lista de sonidos: los de Windows que estén en este equipo y el del usuario.
fn sonidos(a: &Ajustes) -> Vec<SonidoVista> {
    let v = |id: &str, nombre: &str| SonidoVista { id: id.into(), nombre: nombre.into() };
    let propio = match a.nombre_propio() {
        n if n.is_empty() => "Elegir un archivo de audio…".into(),
        n => n,
    };
    let mut l = vec![v("no", "Sin sonido"), v("", "Tuyo"), v("propio", &propio)];
    let media = media();
    for (titulo, grupo) in SONIDOS {
        let hay: Vec<_> = grupo.iter().filter(|s| media.join(format!("{}.wav", s.0)).is_file()).collect();
        if !hay.is_empty() {
            l.push(v("", titulo));
            l.extend(hay.into_iter().map(|s| v(s.0, s.1)));
        }
    }
    l
}
fn media() -> PathBuf {
    carpeta(&FOLDERID_Windows).join("Media")
}

fn avisar(mensaje: u32) {
    avisar_con(mensaje, 0)
}
fn avisar_con(mensaje: u32, dato: usize) {
    unsafe {
        if let Ok(v) = FindWindowW(w!("VitralVigia"), None) {
            let _ = PostMessageW(Some(v), mensaje, WPARAM(dato), LPARAM(0));
        }
    }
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

fn svg(t: String) -> Image {
    Image::load_from_svg_data(t.as_bytes()).unwrap_or_default()
}

/// Actualiza una lista fila a fila, para no perder el foco del teclado.
fn poner<T: Clone + PartialEq + 'static>(actual: ModelRc<T>, nuevas: Vec<T>, cambiar: impl FnOnce(ModelRc<T>)) {
    if actual.row_count() != nuevas.len() || nuevas.is_empty() {
        return cambiar(ModelRc::new(VecModel::from(nuevas)));
    }
    for (i, n) in nuevas.into_iter().enumerate() {
        if actual.row_data(i).as_ref() != Some(&n) {
            actual.set_row_data(i, n);
        }
    }
}

impl Estado {
    fn alto(&self, pagina: &str) -> f32 {
        match pagina {
            "widget" if matches!(self.cual, Cual::Clima | Cual::Limpieza | Cual::Proyectos) => 652.0,
            "widget" if self.cual == Cual::Musica => 702.0,
            "widget" => 602.0,
            "inicio" => 704.0,
            _ => 664.0,
        }
    }
    fn callar(&mut self) {
        if let Some((_, mut h)) = self.oyendo.take() {
            let _ = h.kill();
            let _ = h.wait();
        }
    }
    /// Suena una vez, en el mismo proceso aparte que usan las alarmas.
    fn escuchar(&mut self, id: &str) {
        let antes = self.oyendo.as_ref().map(|o| o.0.clone());
        self.callar();
        if antes.as_deref() == Some(id) {
            return;
        }
        let Some(ruta) = ruta_sonido(id, &self.ajustes.sonido_propio, &media()) else { return };
        let vitral = std::env::current_exe().unwrap_or_default().with_file_name("vitral.exe");
        let mut c = std::process::Command::new(vitral);
        c.arg("--sonar").arg(ruta).arg(self.ajustes.volumen.to_string());
        c.arg(std::process::id().to_string()).arg("una");
        match c.spawn() {
            Ok(h) => self.oyendo = Some((id.into(), h)),
            Err(_) => self.pendiente.set(Some("No se ha podido escuchar.".into())),
        }
    }
    fn anotar(&self, roto: Option<PathBuf>) {
        if let Some(r) = roto {
            let nombre = r.file_name().unwrap_or_default().to_string_lossy().into_owned();
            self.pendiente.set(Some(format!("Un archivo de ajustes estaba dañado. Se guardó como {nombre}.")));
        }
    }
    fn releer(&mut self) {
        self.windows = color_de_windows();
        if let Ok((a, roto)) = Ajustes::leer(&self.datos) {
            self.ajustes = a;
            self.anotar(roto);
        }
        if let Ok((g, roto)) = Grupos::leer(&self.datos) {
            self.grupos = g;
            self.anotar(roto);
        }
        if let Ok((w, roto)) = Widgets::leer(&self.datos) {
            self.otros = w;
            self.anotar(roto);
        }
        if let Ok((p, roto)) = Pendientes::leer(&self.datos) {
            self.tareas = p.tareas;
            self.anotar(roto);
        }
        if let Ok((f, roto)) = Fechas::leer(&self.datos, hoy()) {
            self.fechas = f;
            self.anotar(roto);
        }
    }
    fn cambiar_otros(&mut self, f: impl FnOnce(&mut Widgets)) {
        match Widgets::cambiar(&self.datos, f) {
            Ok((w, roto)) => {
                self.otros = w;
                self.anotar(roto);
                avisar(MSJ_RELEER);
            }
            Err(_) => self.pendiente.set(Some("No se ha podido guardar el cambio.".into())),
        }
    }
    /// `reloj`, `widget` (el de la página abierta), `todos` o `windows`, que es todos y seguir al de Windows.
    /// Elegir cualquier otro color a mano deja de seguirlo.
    fn guardar_color(&mut self, destino: &str, c: u32) {
        let sigue = destino == "windows";
        let c = if sigue { color_de_windows().unwrap_or(c) } else { c };
        if destino != "widget" || self.ajustes.color_windows {
            self.cambiar_ajustes(|a| {
                a.color_windows = sigue;
                if destino != "widget" {
                    a.detalle = c;
                }
            });
        }
        let cuales = match destino {
            "widget" => vec![self.cual],
            "todos" | "windows" => Cual::TODOS.into(),
            _ => return,
        };
        self.cambiar_otros(|w| cuales.into_iter().for_each(|x| w.de_mut(x).detalle = c));
    }
    /// El reloj también escribe estos archivos: se parte siempre de lo último guardado.
    fn cambiar_ajustes(&mut self, f: impl FnOnce(&mut Ajustes)) {
        match Ajustes::cambiar(&self.datos, f) {
            Ok((a, roto)) => {
                self.ajustes = a;
                self.anotar(roto);
                avisar(MSJ_RELEER);
            }
            Err(_) => self.pendiente.set(Some("No se ha podido guardar el cambio.".into())),
        }
    }
    fn guardar_ciudad(&mut self) {
        self.escribiendo.stop();
        if let Some(c) = self.ciudad.take()
            && c.trim() != self.ajustes.ciudad
        {
            self.cambiar_ajustes(|a| a.ciudad = c.trim().to_string());
        }
    }
    fn cambiar_grupos(&mut self, f: impl FnOnce(&mut Grupos)) {
        match Grupos::cambiar(&self.datos, f) {
            Ok((g, roto)) => {
                self.grupos = g;
                self.anotar(roto);
                avisar(MSJ_RELEER);
            }
            Err(_) => self.pendiente.set(Some("No se ha podido guardar el cambio.".into())),
        }
    }

    /// Lo que se puede agrupar: lo visible y lo que ya está en un grupo. Accesos directos, si el grupo los acepta.
    fn en_escritorio(&self, lado: i32) -> Vec<Carpeta> {
        use std::os::windows::fs::MetadataExt;
        let Some(este) = self.grupos.de(self.grupo) else { return vec![] };
        let en = |n: &str| {
            self.grupos.grupos.iter().find(|g| g.carpetas.iter().any(|c| c.to_lowercase() == n.to_lowercase()))
        };
        let mut v: Vec<Carpeta> = (self.lugares.iter())
            .filter_map(|l| std::fs::read_dir(l).ok())
            .flatten()
            .flatten()
            .filter_map(|e| {
                let (nombre, ruta) = (e.file_name().into_string().ok()?, e.path());
                // Del escritorio común, solo accesos directos que no se llamen como uno propio
                if ubicar(&self.lugares, &nombre)? != ruta || (es_acceso(&nombre) && !este.accesos) {
                    return None;
                }
                let g = en(&nombre);
                if g.is_none() && std::fs::metadata(&ruta).ok()?.file_attributes() & 6 != 0 {
                    return None;
                }
                let otro = g.filter(|g| g.id != self.grupo).map(|g| g.nombre.as_str()).unwrap_or_default();
                Some(Carpeta {
                    dentro: g.is_some_and(|g| g.id == self.grupo),
                    otro: otro.into(),
                    texto: nombre_visible(&nombre).into(),
                    icono: self.icono(ruta, lado),
                    nombre: nombre.into(),
                })
            })
            .collect();
        v.sort_by_key(|c| c.nombre.to_lowercase());
        v
    }

    fn icono(&self, ruta: PathBuf, lado: i32) -> Image {
        let leer = |r: &PathBuf| {
            let (w, h, mut px) = imagen::de(r, lado).ok()?;
            px.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.swap(0, 2));
            // Según el tamaño, Windows da los colores multiplicados por la transparencia o sin multiplicar
            let sueltos = px.as_chunks::<4>().0.iter().any(|p| p[..3].iter().any(|c| *c > p[3]));
            let b = slint::SharedPixelBuffer::clone_from_slice(&px, w, h);
            Some(if sueltos { Image::from_rgba8(b) } else { Image::from_rgba8_premultiplied(b) })
        };
        self.iconos.borrow_mut().entry(ruta).or_insert_with_key(|r| leer(r).unwrap_or_default()).clone()
    }

    fn mostrar(&self, ui: &Principal) {
        if let Some(t) = self.pendiente.take() {
            ui.set_mensaje(t.into());
        }
        let a = &self.ajustes;
        let m = ahora();
        let propia = imagen_mascota(&a.mascota, m.actividad().into(), &self.datos);
        let cuco = |p| vitral_nucleo::cuco(p, false);
        let actual = cuco(m.actividad().into());
        let o = Opciones { h24: a.h24, fecha: a.fecha, mascota: a.mascota_visible };
        let e = componer(a.estilo, &m, &o);
        let c = e.caja;
        ui.set_forma(c.w / c.h);
        // Una mascota propia va encima, como imagen; Cuco es parte del dibujo
        let img = propia.filter(|_| a.mascota_visible);
        let img = img.and_then(|p| Some((Image::load_from_path(&p).ok()?, caja_mascota(&p))));
        if let (Some((i, m)), Some(s)) = (&img, e.mascota) {
            ui.set_muestra_mascota(i.clone());
            let k = s.escala;
            ui.set_sitio(Sitio {
                x: (s.x + m.x * k - c.x) / c.w,
                y: (s.y + m.y * k - c.y) / c.h,
                w: m.w * k / c.w,
                h: m.h * k / c.h,
            });
        } else {
            ui.set_muestra_mascota(Image::default());
        }
        let sin = Escena { mascota: e.mascota.filter(|_| img.is_none()), ..e };
        ui.set_muestra(svg(a_svg(&sin, a.detalle, &actual)));

        let vista =
            |id: String, nombre: &str, imagen, propia| Vista { id: id.into(), nombre: nombre.into(), imagen, propia };
        let estilos = Estilo::TODOS
            .iter()
            .map(|e| {
                let i = svg(a_svg(&componer(*e, &m, &o), a.detalle, &actual));
                vista(format!("{e:?}"), e.nombre(), i, false)
            })
            .collect();
        poner(ui.get_estilos(), estilos, |x| ui.set_estilos(x));
        ui.set_estilo(a.estilo as i32);
        let color = |c: u32| slint::Color::from_argb_encoded(0xff000000 | c);
        poner(ui.get_colores(), COLORES.map(color).into(), |x| ui.set_colores(x));
        ui.set_detalle(color(a.detalle));
        let iguales = Cual::TODOS.into_iter().all(|c| self.otros.de(c).detalle == a.detalle);
        ui.set_detalle_comun(iguales);
        let suyo = self.windows;
        ui.set_hay_windows(suyo.is_some());
        ui.set_color_windows(color(suyo.unwrap_or_default()));
        // Blanco como en Windows, salvo sobre un color muy claro
        ui.set_logo_windows(color(if luz(suyo.unwrap_or_default()) > 0.35 { 0x14110f } else { 0xffffff }));
        ui.set_sigue_windows(a.color_windows);

        let datos = ejemplo(&self.tareas, &self.fechas, &a.ciudad);
        let bordes = |e, compacto| if compacto { con_bordes(e, a.bordes) } else { e };
        let dibujo = |c, a: &AjusteWidget| {
            svg(a_svg(&bordes(componer_widget(c, a, false, &datos).0, a.compacto), a.detalle, &[]))
        };
        let otros = Cual::TODOS
            .into_iter()
            .map(|c| {
                let a = self.otros.de(c);
                let compacto = if a.compacto { ", compacto" } else { "" };
                OtroVista {
                    pagina: c.clave().into(),
                    nombre: c.nombre().into(),
                    nota: format!("Estilo {}{compacto}", c.estilos()[a.estilo as usize].0).into(),
                    imagen: dibujo(c, a),
                    visible: a.visible,
                }
            })
            .collect();
        poner(ui.get_otros(), otros, |x| ui.set_otros(x));
        let w = self.otros.de(self.cual);
        let estilos = (self.cual.estilos().iter().zip(0..))
            .map(|((nombre, nota), estilo)| {
                let i = dibujo(self.cual, &AjusteWidget { estilo, compacto: false, ..w.clone() });
                EstiloVista { nombre: (*nombre).into(), nota: (*nota).into(), imagen: i }
            })
            .collect();
        poner(ui.get_otro_estilos(), estilos, |x| ui.set_otro_estilos(x));
        ui.set_pagina_otro(self.cual.clave().into());
        ui.set_ciudad(self.ciudad.as_ref().unwrap_or(&a.ciudad).as_str().into());
        let carpeta = match a.carpeta_proyectos.as_str() {
            "" => "El escritorio".to_string(),
            c if c.chars().count() <= 34 => c.into(),
            c => format!("…{}", c.chars().skip(c.chars().count() - 33).collect::<String>()),
        };
        ui.set_carpeta(carpeta.into());
        ui.set_funciones(a.funciones);
        ui.set_lado(a.lado as i32);
        ui.set_pila(a.pila);
        ui.set_volumen(a.volumen.into());
        ui.set_bordes(a.bordes.into());
        ui.set_posponer(a.posponer.into());
        let (alarma, cuenta) = (a.nombre_sonido(Funcion::Alarma), a.nombre_sonido(Funcion::Temporizador));
        ui.set_sonidos_nota(format!("{alarma} y {cuenta}").into());
        let elegidos = [a.sonido_alarma.as_str(), &a.sonido_temporizador].map(Into::into).into();
        poner(ui.get_sonidos_elegidos(), elegidos, |x| ui.set_sonidos_elegidos(x));
        poner(ui.get_sonidos(), sonidos(a), |x| ui.set_sonidos(x));
        ui.set_animaciones(a.animaciones);
        ui.set_movimiento(a.movimiento as i32);
        ui.set_otro_nombre(self.cual.nombre().into());
        ui.set_otro_estilo(w.estilo.into());
        ui.set_otro_visible(w.visible);
        ui.set_otro_compacto(w.compacto);
        ui.set_otro_caratula(w.caratula);
        ui.set_otro_pausa(w.pausa);
        ui.set_otro_detalle(color(w.detalle));
        ui.set_tamano(a.tamano.into());
        ui.set_h24(a.h24);
        ui.set_fecha(a.fecha);
        ui.set_mascota_visible(a.mascota_visible);
        ui.set_bloqueado(a.bloqueado);
        ui.set_visible_reloj(a.visible);
        ui.set_arranque(arranque::activo("Vitral"));

        let sola = Escena {
            trazos: vec![],
            mascota: Some(SitioMascota { x: 0.0, y: 0.0, giro: 0.0, escala: 1.0 }),
            caja: Rect::new(-12.0, -15.0, 26.0, 16.0),
        };
        let mut mascotas = vec![vista(CUCO.into(), "Cuco", svg(a_svg(&sola, 0, &actual)), false)];
        for id in importar::lista(&self.datos) {
            let i = imagen_mascota(&id, m.actividad().into(), &self.datos);
            let i = i.and_then(|p| Image::load_from_path(&p).ok()).unwrap_or_default();
            mascotas.push(vista(id.clone(), &id, i, true));
        }
        let elegida = if mascotas.iter().any(|v| v.id == a.mascota) { a.mascota.as_str() } else { CUCO };
        ui.set_mascota(elegida.into());
        let suya = elegida != CUCO;
        let poses = Pose::TODAS
            .into_iter()
            .map(|p| {
                let (nombre, nota) = horario(p);
                let archivo = self.datos.join("mascotas").join(elegida).join(format!("{}.png", p.archivo()));
                let imagen = if suya {
                    imagen_mascota(elegida, p, &self.datos)
                        .and_then(|r| Image::load_from_path(&r).ok())
                        .unwrap_or_default()
                } else {
                    svg(a_svg(&sola, 0, &cuco(p)))
                };
                PoseVista { nombre: nombre.into(), nota: nota.into(), imagen, propia: suya && archivo.is_file() }
            })
            .collect();
        poner(ui.get_poses(), poses, |x| ui.set_poses(x));
        poner(ui.get_mascotas(), mascotas, |x| ui.set_mascotas(x));

        let color = self.ajustes.detalle;
        let grupos = (self.grupos.grupos.iter())
            .map(|g| GrupoVista {
                id: g.id as i32,
                nombre: g.nombre.as_str().into(),
                nota: match (g.carpetas.len(), g.carpetas.iter().any(|c| es_acceso(c))) {
                    (0, _) => "Vacío: no se ve en el escritorio".into(),
                    (1, true) => "1 acceso directo".into(),
                    (1, _) => "1 carpeta".into(),
                    (n, true) => format!("{n} elementos").into(),
                    (n, _) => format!("{n} carpetas").into(),
                },
                imagen: svg(a_svg(&bordes(componer_cerrado(g, &g.carpetas).0, g.compacto), color, &[])),
            })
            .collect();
        poner(ui.get_grupos(), grupos, |x| ui.set_grupos(x));
        let ejemplo: Vec<String> = ["Fotos", "Notas", "Clases", "Música", "Viajes"].map(String::from).into();
        let g = self.grupos.de(self.grupo);
        let suyas = g.map(|g| g.carpetas.clone()).filter(|c| !c.is_empty()).unwrap_or(ejemplo);
        let nombre = g.map_or("Grupo", |g| g.nombre.as_str());
        let linea = g.is_some_and(|g| g.linea);
        let mini = |e| svg(a_svg(&componer_grupo(e, nombre, &suyas, linea).0, color, &[]));
        let estilos = EstiloGrupo::TODOS.iter().map(|e| vista(format!("{e:?}"), e.nombre(), mini(*e), false)).collect();
        poner(ui.get_grupo_estilos(), estilos, |x| ui.set_grupo_estilos(x));
        ui.set_grupo_nombre(nombre.into());
        ui.set_grupo_estilo(g.map_or(0, |g| g.estilo as i32));
        ui.set_grupo_compacto(g.is_some_and(|g| g.compacto));
        ui.set_grupo_con_nombre(g.is_none_or(|g| !g.sin_nombre));
        ui.set_grupo_linea(linea);
        // Las dos mismas que se ven en el círculo, sin el círculo
        for (linea, poner) in
            [(false, Principal::set_grupo_icono as fn(&Principal, Image)), (true, Principal::set_grupo_icono_linea)]
        {
            let mut e = componer_grupo_compacto(None, &["A".into()], linea);
            e.trazos.retain(|t| matches!(t, Trazo::Imagen { .. } | Trazo::Camino { .. }));
            e.caja = Rect::new(14.0, 22.0, 44.0, 44.0);
            poner(ui, svg(a_svg(&e, color, &[])));
        }
        ui.set_grupo_accesos(g.is_some_and(|g| g.accesos));
        let lado = (18.0 * ui.window().scale_factor()).round() as i32;
        let (accesos, carpetas) = self.en_escritorio(lado).into_iter().partition(|c| es_acceso(&c.nombre));
        poner(ui.get_accesos(), accesos, |x| ui.set_accesos(x));
        poner(ui.get_carpetas(), carpetas, |x| ui.set_carpetas(x));
    }
}

fn horario(p: Pose) -> (&'static str, &'static str) {
    match p {
        Pose::Base => ("Por defecto", "En todo lo que no tenga dibujo propio"),
        Pose::Duerme => ("Duerme", "11 p. m. a 7 a. m."),
        Pose::Cafe => ("Café", "7 a 9 a. m."),
        Pose::Trabaja => ("Trabaja", "9 a. m. a 6 p. m."),
        Pose::Come => ("Come", "1 a 2 p. m."),
        Pose::Musica => ("Música", "6 a 11 p. m."),
        Pose::Camina => ("Camina", "Al cambiar el minuto"),
        Pose::Alarma => ("Alarma", "Cuando suena"),
    }
}
/// `#rrggbb`, con o sin almohadilla.
fn leer_color(t: &str) -> Option<u32> {
    let t = t.trim().trim_start_matches('#');
    (t.len() == 6 && t.bytes().all(|b| b.is_ascii_hexdigit())).then(|| u32::from_str_radix(t, 16).ok())?
}

fn ventana() -> Option<HWND> {
    unsafe { FindWindowW(None, TITULO).ok() }
}

/// Abajo a la derecha, sobre la barra de tareas, manteniendo el borde de abajo al cambiar de alto.
fn sitio_en_pantalla(alto: f32) -> PhysicalPosition {
    let mut r = RECT::default();
    let k = unsafe {
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&raw mut r).cast()), Default::default());
        GetDpiForSystem() as f32 / 96.0
    };
    let x = r.right - ((400.0 + 12.0) * k) as i32;
    PhysicalPosition::new(x.max(r.left), (r.bottom - ((alto + 12.0) * k) as i32).max(r.top))
}

/// Tras cambiar de alto, el borde de abajo se queda donde estaba.
fn acomodar(ui: &Principal, antes: f32, ahora: f32) {
    let cambio = (antes - ahora) * ui.window().scale_factor();
    let p = ui.window().position();
    if cambio != 0.0 {
        ui.window().set_position(PhysicalPosition::new(p.x, (p.y + cambio as i32).max(0)));
    }
}
fn de_clave(t: &str) -> Option<Cual> {
    Cual::TODOS.into_iter().find(|c| c.clave() == t)
}

fn ir(ui: &Principal, estado: &Comun, pagina: &str) {
    estado.borrow_mut().guardar_ciudad();
    estado.borrow_mut().callar();
    ui.set_oyendo("".into());
    let antes = estado.borrow().alto(&ui.get_pagina());
    ui.set_mensaje("".into());
    ui.set_eligiendo("".into());
    if let Some(c) = de_clave(pagina) {
        estado.borrow_mut().cual = c;
        ui.set_pagina("widget".into());
    } else {
        ui.set_pagina(pagina.into());
    }
    acomodar(ui, antes, estado.borrow().alto(&ui.get_pagina()));
    estado.borrow_mut().releer();
    estado.borrow().mostrar(ui);
}

fn conectar(ui: &Principal, estado: &Comun) {
    let debil = ui.as_weak();
    ui.on_cerrar(|| {
        let _ = slint::quit_event_loop();
    });
    // `drag_window` devuelve el «soltar» a Slint; con WM_NCLBUTTONDOWN a mano se perdería
    let de_arrastre = debil.clone();
    ui.on_arrastrar(move || {
        let ui = de_arrastre.unwrap();
        ui.window().with_winit_window(|v| {
            let _ = v.drag_window();
        });
    });

    macro_rules! al {
        ($poner:ident, |$ui:ident, $e:ident $(, $p:ident)*| $cuerpo:expr) => {{
            let (debil, estado) = (debil.clone(), estado.clone());
            ui.$poner(move |$($p),*| {
                let $ui = debil.unwrap();
                let $e = &estado;
                $cuerpo;
            });
        }};
    }

    al!(on_ir, |ui, e, p| ir(&ui, e, &p));
    al!(on_cambiar, |ui, e, clave, valor| {
        ui.set_mensaje("".into());
        let si = valor == "1";
        let n: usize = valor.parse().unwrap_or(0);
        match clave.as_str() {
            // Se arrastra: guarda como mucho cada 50 ms
            "tamano" | "volumen" | "bordes" => {
                match clave.as_str() {
                    "tamano" => ui.set_tamano(n as i32),
                    "volumen" => ui.set_volumen(n as i32),
                    _ => ui.set_bordes(n as i32),
                }
                let e2 = e.clone();
                let e = e.borrow();
                if !e.aviso.running() {
                    let debil = ui.as_weak();
                    e.aviso.start(TimerMode::SingleShot, Duration::from_millis(50), move || {
                        let ui = debil.unwrap();
                        let (t, v, b) = (ui.get_tamano() as u8, ui.get_volumen() as u8, ui.get_bordes() as u8);
                        let antes = e2.borrow().ajustes.bordes;
                        e2.borrow_mut().cambiar_ajustes(|a| (a.tamano, a.volumen, a.bordes) = (t, v, b));
                        // Las miniaturas de lo compacto cambian de forma
                        if antes != b {
                            e2.borrow().mostrar(&ui);
                        }
                    });
                }
                return;
            }
            "carpeta" => {
                let d = rfd::FileDialog::new().set_title("Elige la carpeta de tus proyectos").pick_folder();
                let Some(ruta) = d.and_then(|r| r.to_str().map(String::from)) else { return };
                e.borrow_mut().cambiar_ajustes(|a| a.carpeta_proyectos = ruta);
            }
            "ciudad" => {
                ui.set_ciudad(valor.clone());
                let (debil, e2) = (ui.as_weak(), e.clone());
                let mut e = e.borrow_mut();
                e.ciudad = Some(valor.to_string());
                e.escribiendo.start(TimerMode::SingleShot, Duration::from_millis(900), move || {
                    e2.borrow_mut().guardar_ciudad();
                    if let Some(ui) = debil.upgrade() {
                        e2.borrow().mostrar(&ui);
                    }
                });
                return;
            }
            "sitio" => {
                avisar(MSJ_SITIO);
                return;
            }
            "probar" => {
                e.borrow_mut().callar();
                ui.set_oyendo("".into());
                avisar(MSJ_PROBAR);
                return;
            }
            "arranque" => {
                let yo = std::env::current_exe().unwrap_or_default().with_file_name("vitral.exe");
                if arranque::poner("Vitral", si.then_some(yo.as_path())).is_err() {
                    ui.set_mensaje("Windows no ha dejado cambiar el arranque.".into());
                }
            }
            _ => e.borrow_mut().cambiar_ajustes(|a| match clave.as_str() {
                "estilo" => a.estilo = Estilo::TODOS[n.min(4)],
                "h24" => a.h24 = si,
                "fecha" => a.fecha = si,
                "funciones" => a.funciones = si,
                "visible" => a.visible = si,
                "lado" => {
                    let nuevo = Lado::TODOS[n.min(4)];
                    // La primera vez en Libre sigue como estaba
                    if nuevo == Lado::Libre && a.libre.is_none() {
                        a.pila = a.en_pila();
                    }
                    a.lado = nuevo;
                }
                "pila" => a.pila = si,
                "posponer" => a.posponer = n as u8,
                "bloqueado" => a.bloqueado = si,
                "animaciones" => a.animaciones = si,
                "movimiento" => a.movimiento = Movimiento::TODOS[n.min(2)],
                "mascota-visible" => a.mascota_visible = si,
                "mascota" => a.mascota = valor.to_string(),
                _ => {}
            }),
        }
        e.borrow().mostrar(&ui)
    });
    al!(on_elegir_sonido, |ui, e, id| {
        ui.set_mensaje("".into());
        if id == "propio" && e.borrow().ajustes.sonido_propio.is_empty() {
            return ui.invoke_oir(id);
        }
        let de_alarma = ui.get_sonido_de() == 0;
        e.borrow_mut().cambiar_ajustes(|a| {
            *(if de_alarma { &mut a.sonido_alarma } else { &mut a.sonido_temporizador }) = id.to_string();
        });
        e.borrow().mostrar(&ui)
    });
    al!(on_oir, |ui, e, id| {
        ui.set_mensaje("".into());
        if id != "propio" {
            e.borrow_mut().escuchar(&id);
            let oyendo = e.borrow().oyendo.as_ref().map(|o| o.0.clone()).unwrap_or_default();
            ui.set_oyendo(oyendo.into());
            return e.borrow().mostrar(&ui);
        }
        let d = rfd::FileDialog::new()
            .set_title("Elige un archivo de audio")
            .add_filter("Audio", &["wav", "mp3", "m4a", "wma", "flac", "aac"])
            .pick_file();
        let Some(ruta) = d.and_then(|r| r.to_str().map(String::from)) else { return };
        let de_alarma = ui.get_sonido_de() == 0;
        e.borrow_mut().cambiar_ajustes(|a| {
            a.sonido_propio = ruta;
            *(if de_alarma { &mut a.sonido_alarma } else { &mut a.sonido_temporizador }) = "propio".into();
        });
        // Se oye enseguida, para saber que es el que se quería
        e.borrow_mut().callar();
        e.borrow_mut().escuchar("propio");
        e.borrow().mostrar(&ui)
    });
    al!(on_cambiar_otro, |ui, e, pagina, clave, valor| {
        let Some(c) = de_clave(&pagina) else { return };
        if clave == "sitio" {
            return avisar_con(MSJ_SITIO, c as usize + 1);
        }
        e.borrow_mut().cambiar_otros(|w| {
            let a = w.de_mut(c);
            match clave.as_str() {
                "visible" => a.visible = valor == "1",
                "compacto" => a.compacto = valor == "1",
                "caratula" => a.caratula = valor == "1",
                "pausa" => a.pausa = valor == "1",
                _ => a.estilo = valor.parse().unwrap_or(0).min(3),
            }
        });
        e.borrow().mostrar(&ui)
    });
    // Se arrastra: guarda como mucho cada 60 ms
    al!(on_pintar, |ui, e, destino, c| {
        let c = c.as_argb_encoded() & 0xffffff;
        let mut m = e.borrow_mut();
        m.color = Some((destino.to_string(), c));
        if !m.aviso.running() {
            let (debil, e) = (ui.as_weak(), e.clone());
            m.aviso.start(TimerMode::SingleShot, Duration::from_millis(60), move || {
                let Some((d, c)) = e.borrow_mut().color.take() else { return };
                e.borrow_mut().guardar_color(&d, c);
                if let Some(ui) = debil.upgrade() {
                    e.borrow().mostrar(&ui);
                }
            });
        }
    });
    ui.on_leer_color(|t| match leer_color(&t) {
        Some(c) => Leido { vale: true, color: slint::Color::from_argb_encoded(0xff000000 | c) },
        None => Leido::default(),
    });
    ui.on_codigo(|c| slint::format!("#{:06X}", c.as_argb_encoded() & 0xffffff));
    al!(on_poner_dibujo, |ui, e, i| {
        let Some(p) = Pose::TODAS.get(i as usize).copied() else { return };
        let (id, datos) = (e.borrow().ajustes.mascota.clone(), e.borrow().datos.clone());
        let titulo = format!("Dibujo para «{}»", horario(p).0);
        let d = rfd::FileDialog::new().set_title(&titulo).add_filter("Dibujos SVG", &["svg"]).pick_file();
        let Some(ruta) = d else { return };
        ui.set_mensaje("".into());
        if importar::poner_dibujo(&id, p, &ruta, &datos).is_err() {
            ui.set_mensaje("Ese dibujo no se puede leer o pesa más de 1 MB.".into());
        }
        avisar(MSJ_RELEER);
        e.borrow().mostrar(&ui)
    });
    al!(on_quitar_dibujo, |ui, e, i| {
        let Some(p) = Pose::TODAS.get(i as usize).copied() else { return };
        let (id, datos) = (e.borrow().ajustes.mascota.clone(), e.borrow().datos.clone());
        ui.set_mensaje("".into());
        if importar::quitar_dibujo(&id, p, &datos).is_err() {
            ui.set_mensaje("No se ha podido quitar el dibujo.".into());
        }
        avisar(MSJ_RELEER);
        e.borrow().mostrar(&ui)
    });
    al!(on_anadir_mascota, |ui, e| {
        let elegidos = rfd::FileDialog::new()
            .set_title("Elige los dibujos de tu mascota")
            .add_filter("Dibujos SVG", &["svg"])
            .pick_files();
        let Some(v) = elegidos else { return };
        let datos = e.borrow().datos.clone();
        match importar::importar(&v, &datos) {
            Ok(i) => {
                e.borrow_mut().cambiar_ajustes(|a| a.mascota = i.id.clone());
                ir(&ui, e, "mascota");
                ui.set_mensaje(match (i.descartados.len(), i.poses) {
                    (0, 1) => "Mascota añadida.".into(),
                    (0, n) => format!("Mascota añadida con {n} dibujos.").into(),
                    _ => format!("Añadida, pero no se han podido usar: {}.", i.descartados.join(", ")).into(),
                });
            }
            Err(x) => ui.set_mensaje(x.to_string().into()),
        }
        e.borrow().mostrar(&ui)
    });
    al!(on_quitar_mascota, |ui, e, id| {
        let datos = e.borrow().datos.clone();
        if importar::quitar(&id, &datos).is_err() {
            ui.set_mensaje("No se ha podido quitar la mascota.".into());
        } else if e.borrow().ajustes.mascota == id.as_str() {
            e.borrow_mut().cambiar_ajustes(|a| a.mascota = CUCO.into());
        }
        e.borrow().mostrar(&ui)
    });
    al!(on_nuevo_grupo, |ui, e| {
        let mut id = 0;
        e.borrow_mut().cambiar_grupos(|g| {
            let n = g.grupos.len() + 1;
            id = g.crear(&format!("Grupo {n}"), &[]);
        });
        e.borrow_mut().grupo = id;
        ir(&ui, e, "grupo")
    });
    al!(on_editar_grupo, |ui, e, id| {
        e.borrow_mut().grupo = id as u32;
        ir(&ui, e, "grupo")
    });
    al!(on_cambiar_grupo, |ui, e, clave, valor| {
        let id = e.borrow().grupo;
        e.borrow_mut().cambiar_grupos(|g| {
            let Some(g) = g.de_mut(id) else { return };
            match clave.as_str() {
                "nombre" => g.nombre = valor.to_string(),
                "compacto" => g.compacto = !g.compacto,
                "nombre-a-la-vista" => g.sin_nombre = !g.sin_nombre,
                "linea" => g.linea = valor == "1",
                _ => g.estilo = EstiloGrupo::TODOS[valor.parse::<usize>().unwrap_or(0).min(3)],
            }
        });
        e.borrow().mostrar(&ui)
    });
    al!(on_aceptar_accesos, |ui, e, si| {
        let id = e.borrow().grupo;
        e.borrow_mut().cambiar_grupos(|g| g.aceptar(id, si));
        e.borrow().mostrar(&ui)
    });
    al!(on_marcar, |ui, e, nombre, dentro| {
        let id = e.borrow().grupo;
        // Fuera de su escritorio, Windows puede exigir permiso de administrador para esconderlo
        let ruta = ubicar(&e.borrow().lugares, &nombre).filter(|r| dentro && es_acceso(&nombre) && !permiso::hay(r));
        if let Some(r) = ruta
            && !permiso::pedir(&r)
        {
            let t = format!("Sin el permiso de Windows, «{}» se queda en el escritorio.", nombre_visible(&nombre));
            e.borrow().pendiente.set(Some(t));
            return e.borrow().mostrar(&ui);
        }
        e.borrow_mut().cambiar_grupos(|g| {
            let mut c = g.de(id).map(|g| g.carpetas.clone()).unwrap_or_default();
            c.retain(|n| n.to_lowercase() != nombre.to_lowercase());
            if dentro {
                c.push(nombre.to_string());
            }
            g.poner(id, &c);
        });
        e.borrow().mostrar(&ui)
    });
    al!(on_deshacer_grupo, |ui, e| {
        let id = e.borrow().grupo;
        e.borrow_mut().cambiar_grupos(|g| g.quitar(id));
        ir(&ui, e, "grupos")
    });
}

/// Con control remoto puede llegar una pulsación sin su movimiento previo, y Slint la pondría donde
/// vio el cursor por última vez. En ese caso se usa la posición real.
fn seguir_cursor(ui: &Principal) {
    let visto = Cell::new((-1.0, -1.0));
    ui.window().on_winit_window_event(move |v, e| {
        let (estado, boton) = match e {
            WindowEvent::CursorMoved { position, .. } => {
                visto.set((position.x, position.y));
                return EventResult::Propagate;
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => (*state, PointerEventButton::Left),
            _ => return EventResult::Propagate,
        };
        let mut p = POINT::default();
        unsafe {
            let Some(h) = ventana() else { return EventResult::Propagate };
            if GetCursorPos(&mut p).is_err() || !ScreenToClient(h, &mut p).as_bool() {
                return EventResult::Propagate;
            }
        }
        let (x, y) = visto.get();
        if (x - p.x as f64).abs() < 3.0 && (y - p.y as f64).abs() < 3.0 {
            return EventResult::Propagate;
        }
        let position = slint::PhysicalPosition::new(p.x, p.y).to_logical(v.scale_factor());
        v.dispatch_event(slint::platform::WindowEvent::PointerMoved { position });
        v.dispatch_event(match estado {
            ElementState::Pressed => slint::platform::WindowEvent::PointerPressed { position, button: boton },
            ElementState::Released => slint::platform::WindowEvent::PointerReleased { position, button: boton },
        });
        EventResult::PreventDefault
    });
}

fn main() -> Result<(), slint::PlatformError> {
    let args: Vec<String> = std::env::args().collect();
    let pide = |p: &str| args.iter().any(|a| a == p);
    // Solo un panel: el nuevo sustituye al anterior si pide otra página; si no, lo trae al frente
    if let Some(v) = ventana() {
        unsafe {
            if args.iter().skip(1).any(|a| a.starts_with("--") && a != "--en") {
                let _ = PostMessageW(Some(v), WM_CLOSE, WPARAM(0), LPARAM(0));
                for _ in 0..20 {
                    if ventana().is_none() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            } else {
                let _ = SetForegroundWindow(v);
                return Ok(());
            }
        }
    }
    slint::BackendSelector::new().with_winit_window_attributes_hook(|a| a.with_skip_taskbar(true)).select()?;
    let datos = std::env::var_os("VITRAL_DATOS")
        .map_or_else(|| carpeta(&FOLDERID_RoamingAppData).join("Vitral"), PathBuf::from);
    let estado = Rc::new(RefCell::new(Estado {
        datos,
        lugares: vec![carpeta(&FOLDERID_Desktop), carpeta(&FOLDERID_PublicDesktop)],
        iconos: Default::default(),
        ajustes: Ajustes::default(),
        grupos: Grupos::default(),
        otros: Widgets::default(),
        tareas: vec![],
        fechas: Fechas::default(),
        ciudad: None,
        escribiendo: Timer::default(),
        cual: Cual::Pendientes,
        color: None,
        windows: None,
        grupo: 0,
        aviso: Timer::default(),
        pendiente: Cell::new(None),
        oyendo: None,
    }));
    let ui = Principal::new()?;
    let otra = Cual::TODOS.into_iter().find(|c| pide(&format!("--{}", c.clave())));
    if let Some(c) = otra {
        estado.borrow_mut().cual = c;
    }
    let pagina = if otra.is_some() {
        "widget"
    } else if pide("--reloj") {
        "reloj"
    } else if pide("--grupos") {
        "grupos"
    } else {
        "inicio"
    };
    ui.set_pagina(pagina.into());
    estado.borrow_mut().releer();
    estado.borrow().mostrar(&ui);
    conectar(&ui, &estado);
    ui.window().set_position(sitio_en_pantalla(estado.borrow().alto(pagina)));
    ui.show()?;
    seguir_cursor(&ui);

    // La ventana de Windows no existe hasta que arranca el bucle
    let al_abrir = Rc::new(Timer::default());
    let propio = Rc::downgrade(&al_abrir);
    al_abrir.start(TimerMode::Repeated, Duration::from_millis(10), move || unsafe {
        let Some(v) = ventana() else { return };
        let c = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(v, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const c).cast(), 4);
        let _ = SetForegroundWindow(v);
        if let Some(t) = propio.upgrade() {
            t.stop();
        }
    });
    // Lo que se cambie desde el escritorio (arrastrar, menús) se ve aquí enseguida
    let vigilar = Timer::default();
    let (debil, comun) = (ui.as_weak(), estado.clone());
    vigilar.start(TimerMode::Repeated, Duration::from_millis(500), move || {
        let mut e = comun.borrow_mut();
        // Lo que se escuchaba ha terminado solo
        if e.oyendo.as_mut().is_some_and(|o| !matches!(o.1.try_wait(), Ok(None))) {
            e.oyendo = None;
            if let Some(ui) = debil.upgrade() {
                ui.set_oyendo("".into());
            }
        }
        if e.aviso.running() {
            return;
        }
        let foto = |e: &Estado| {
            (e.ajustes.clone(), e.grupos.clone(), e.otros.clone(), e.tareas.clone(), e.fechas.clone(), e.windows)
        };
        let antes = foto(&e);
        e.releer();
        if antes != foto(&e)
            && let Some(ui) = debil.upgrade()
        {
            e.mostrar(&ui);
        }
    });
    let fin = ui.run();
    estado.borrow_mut().guardar_ciudad();
    estado.borrow_mut().callar();
    fin
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn codigo_de_color() {
        assert_eq!(leer_color(" #7C3aed "), Some(0x7c3aed));
        assert_eq!(leer_color("000000"), Some(0));
        for mal in ["", "#fff", "#12345g", "+12345", "#1234567", "ñññ"] {
            assert_eq!(leer_color(mal), None, "{mal}");
        }
    }
}
