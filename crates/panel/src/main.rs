//! Panel de Vitral: guarda los ajustes y avisa al reloj. Termina al cerrarse.
#![windows_subsystem = "windows"]
mod arranque;
mod importar;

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
const PAGINAS: [&str; 3] = ["pendientes", "puertos", "equipo"];
const MSJ_SITIO: u32 = WM_APP + 7;

struct Estado {
    datos: PathBuf,
    escritorio: PathBuf,
    ajustes: Ajustes,
    grupos: Grupos,
    otros: Widgets,
    tareas: Vec<Tarea>,
    /// El widget de la página abierta.
    cual: Cual,
    /// Color elegido que falta por guardar, con su destino.
    color: Option<(String, u32)>,
    grupo: u32,
    aviso: Timer,
    /// Mensaje para enseñar la próxima vez que se repinte.
    pendiente: Cell<Option<String>>,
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

/// Para enseñar cada widget sin tener que preguntar a Windows.
fn ejemplo(tareas: &[Tarea]) -> Datos {
    let t = |texto: &str, hecha| Tarea { texto: texto.into(), hecha };
    let p = |puerto, programa: &str, proyecto: &str| Puerto {
        puerto,
        programa: programa.into(),
        proyecto: proyecto.into(),
        cerrable: true,
        ..Default::default()
    };
    let inventadas = [t("Revisar el informe", false), t("Llamar al banco", false), t("Regar las plantas", true)];
    Datos {
        tareas: if tareas.is_empty() { inventadas.into() } else { tareas.into() },
        puertos: vec![p(5173, "node", "tienda"), p(8000, "python", "api"), p(5432, "postgres", "")],
        equipo: Equipo { bateria: Some(76), memoria: 52, disco: 81 },
    }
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
    fn anotar(&self, roto: Option<PathBuf>) {
        if let Some(r) = roto {
            let nombre = r.file_name().unwrap_or_default().to_string_lossy().into_owned();
            self.pendiente.set(Some(format!("Un archivo de ajustes estaba dañado. Se guardó como {nombre}.")));
        }
    }
    fn releer(&mut self) {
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
    /// `reloj`, `widget` (el de la página abierta) o `todos`.
    fn guardar_color(&mut self, destino: &str, c: u32) {
        if destino != "widget" {
            self.cambiar_ajustes(|a| a.detalle = c);
        }
        let cuales = match destino {
            "widget" => vec![self.cual],
            "todos" => Cual::TODOS.into(),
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

    /// Carpetas del escritorio: las visibles y las que ya están en un grupo.
    fn carpetas(&self) -> Vec<Carpeta> {
        use std::os::windows::fs::MetadataExt;
        let en = |n: &str| {
            self.grupos.grupos.iter().find(|g| g.carpetas.iter().any(|c| c.to_lowercase() == n.to_lowercase()))
        };
        let mut v: Vec<Carpeta> = std::fs::read_dir(&self.escritorio)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let nombre = e.file_name().into_string().ok()?;
                let m = std::fs::metadata(e.path()).ok()?;
                let g = en(&nombre);
                if !m.is_dir() || (g.is_none() && m.file_attributes() & 6 != 0) {
                    return None;
                }
                let otro = g.filter(|g| g.id != self.grupo).map(|g| g.nombre.as_str()).unwrap_or_default();
                Some(Carpeta {
                    dentro: g.is_some_and(|g| g.id == self.grupo),
                    otro: otro.into(),
                    nombre: nombre.into(),
                })
            })
            .collect();
        v.sort_by_key(|c| c.nombre.to_lowercase());
        v
    }

    fn mostrar(&self, ui: &Principal) {
        if let Some(t) = self.pendiente.take() {
            ui.set_mensaje(t.into());
        }
        let a = &self.ajustes;
        let m = ahora();
        let propia = imagen_mascota(&a.mascota, m.actividad().into(), &self.datos);
        let claude = claude(m.actividad(), false);
        let o = Opciones { h24: a.h24, fecha: a.fecha, mascota: a.mascota_visible };
        let e = componer(a.estilo, &m, &o);
        let c = e.caja;
        ui.set_forma(c.w / c.h);
        // Una mascota propia va encima, como imagen; Claude es parte del dibujo
        let img = propia.filter(|_| a.mascota_visible).and_then(|p| Image::load_from_path(&p).ok());
        if let (Some(i), Some(s)) = (&img, e.mascota) {
            ui.set_muestra_mascota(i.clone());
            let k = s.escala;
            ui.set_sitio(Sitio {
                x: (s.x - 9.0 * k - c.x) / c.w,
                y: (s.y - 14.0 * k - c.y) / c.h,
                w: 18.0 * k / c.w,
                h: 14.0 * k / c.h,
            });
        } else {
            ui.set_muestra_mascota(Image::default());
        }
        let sin = Escena { mascota: e.mascota.filter(|_| img.is_none()), ..e };
        ui.set_muestra(svg(a_svg(&sin, a.detalle, &claude)));

        let vista =
            |id: String, nombre: &str, imagen, propia| Vista { id: id.into(), nombre: nombre.into(), imagen, propia };
        let estilos = Estilo::TODOS
            .iter()
            .map(|e| {
                let i = svg(a_svg(&componer(*e, &m, &o), a.detalle, &claude));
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

        let datos = ejemplo(&self.tareas);
        let dibujo = |c, a: &AjusteWidget| svg(a_svg(&componer_widget(c, a, false, &datos).0, a.detalle, &[]));
        let otros = Cual::TODOS
            .into_iter()
            .map(|c| {
                let a = self.otros.de(c);
                let compacto = if a.compacto { ", compacto" } else { "" };
                OtroVista {
                    pagina: PAGINAS[c as usize].into(),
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
        ui.set_otro_nombre(self.cual.nombre().into());
        ui.set_otro_estilo(w.estilo.into());
        ui.set_otro_visible(w.visible);
        ui.set_otro_compacto(w.compacto);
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
        let mut mascotas = vec![vista("claude".into(), "Claude", svg(a_svg(&sola, 0, &claude)), false)];
        for id in importar::lista(&self.datos) {
            let i = imagen_mascota(&id, m.actividad().into(), &self.datos);
            let i = i.and_then(|p| Image::load_from_path(&p).ok()).unwrap_or_default();
            mascotas.push(vista(id.clone(), &id, i, true));
        }
        let elegida = if mascotas.iter().any(|v| v.id == a.mascota) { a.mascota.as_str() } else { "claude" };
        ui.set_mascota(elegida.into());
        let suya = elegida != "claude";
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
                    let (a, paso) = de_claude(p);
                    svg(a_svg(&sola, 0, &vitral_nucleo::claude(a, paso)))
                };
                PoseVista { nombre: nombre.into(), nota: nota.into(), imagen, propia: suya && archivo.is_file() }
            })
            .collect();
        poner(ui.get_poses(), poses, |x| ui.set_poses(x));
        poner(ui.get_mascotas(), mascotas, |x| ui.set_mascotas(x));

        let mini = |e: EstiloGrupo, nombre: &str, c: &[String]| svg(a_svg(&componer_grupo(e, nombre, c).0, 0, &[]));
        let grupos = (self.grupos.grupos.iter())
            .map(|g| GrupoVista {
                id: g.id as i32,
                nombre: g.nombre.as_str().into(),
                cuantas: g.carpetas.len() as i32,
                imagen: mini(g.estilo, &g.nombre, &g.carpetas),
            })
            .collect();
        poner(ui.get_grupos(), grupos, |x| ui.set_grupos(x));
        let ejemplo: Vec<String> = ["Fotos", "Notas", "Clases", "Música", "Viajes"].map(String::from).into();
        let g = self.grupos.de(self.grupo);
        let suyas = g.map(|g| g.carpetas.clone()).filter(|c| !c.is_empty()).unwrap_or(ejemplo);
        let nombre = g.map_or("Grupo", |g| g.nombre.as_str());
        let estilos = EstiloGrupo::TODOS
            .iter()
            .map(|e| vista(format!("{e:?}"), e.nombre(), mini(*e, nombre, &suyas), false))
            .collect();
        poner(ui.get_grupo_estilos(), estilos, |x| ui.set_grupo_estilos(x));
        ui.set_grupo_nombre(nombre.into());
        ui.set_grupo_estilo(g.map_or(0, |g| g.estilo as i32));
        poner(ui.get_carpetas(), self.carpetas(), |x| ui.set_carpetas(x));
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
    }
}
fn de_claude(p: Pose) -> (Actividad, bool) {
    match p {
        Pose::Duerme => (Actividad::Duerme, false),
        Pose::Cafe => (Actividad::Cafe, false),
        Pose::Come => (Actividad::Come, false),
        Pose::Musica => (Actividad::Musica, false),
        Pose::Base | Pose::Trabaja => (Actividad::Trabaja, false),
        Pose::Camina => (ahora().actividad(), true),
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

fn alto(pagina: &str) -> f32 {
    match pagina {
        "inicio" => 556.0,
        p if p == "widget" || PAGINAS.contains(&p) => 602.0,
        _ => 664.0,
    }
}

fn ir(ui: &Principal, estado: &Comun, pagina: &str) {
    let antes = alto(&ui.get_pagina());
    ui.set_mensaje("".into());
    ui.set_eligiendo("".into());
    if let Some(i) = PAGINAS.iter().position(|p| *p == pagina) {
        estado.borrow_mut().cual = Cual::TODOS[i];
        ui.set_pagina("widget".into());
    } else {
        ui.set_pagina(pagina.into());
    }
    let cambio = (antes - alto(pagina)) * ui.window().scale_factor();
    let p = ui.window().position();
    if cambio != 0.0 {
        ui.window().set_position(PhysicalPosition::new(p.x, (p.y + cambio as i32).max(0)));
    }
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
            "tamano" => {
                ui.set_tamano(n as i32);
                let e2 = e.clone();
                let e = e.borrow();
                if !e.aviso.running() {
                    let debil = ui.as_weak();
                    e.aviso.start(TimerMode::SingleShot, Duration::from_millis(50), move || {
                        let t = debil.unwrap().get_tamano() as u8;
                        e2.borrow_mut().cambiar_ajustes(|a| a.tamano = t);
                    });
                }
                return;
            }
            "sitio" => {
                avisar(MSJ_SITIO);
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
                "visible" => a.visible = si,
                "bloqueado" => a.bloqueado = si,
                "mascota-visible" => a.mascota_visible = si,
                "mascota" => a.mascota = valor.to_string(),
                _ => {}
            }),
        }
        e.borrow().mostrar(&ui)
    });
    al!(on_cambiar_otro, |ui, e, pagina, clave, valor| {
        let Some(i) = PAGINAS.iter().position(|p| pagina == **p) else { return };
        if clave == "sitio" {
            return avisar_con(MSJ_SITIO, i + 1);
        }
        e.borrow_mut().cambiar_otros(|w| {
            let a = w.de_mut(Cual::TODOS[i]);
            match clave.as_str() {
                "visible" => a.visible = valor == "1",
                "compacto" => a.compacto = valor == "1",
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
            e.borrow_mut().cambiar_ajustes(|a| a.mascota = "claude".into());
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
                _ => g.estilo = EstiloGrupo::TODOS[valor.parse::<usize>().unwrap_or(0).min(3)],
            }
        });
        e.borrow().mostrar(&ui)
    });
    al!(on_marcar, |ui, e, nombre, dentro| {
        let id = e.borrow().grupo;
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
        escritorio: carpeta(&FOLDERID_Desktop),
        ajustes: Ajustes::default(),
        grupos: Grupos::default(),
        otros: Widgets::default(),
        tareas: vec![],
        cual: Cual::Pendientes,
        color: None,
        grupo: 0,
        aviso: Timer::default(),
        pendiente: Cell::new(None),
    }));
    let ui = Principal::new()?;
    let otra = PAGINAS.iter().position(|p| pide(&format!("--{p}")));
    if let Some(i) = otra {
        estado.borrow_mut().cual = Cual::TODOS[i];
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
    ui.window().set_position(sitio_en_pantalla(alto(pagina)));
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
        if e.aviso.running() {
            return;
        }
        let antes = (e.ajustes.clone(), e.grupos.clone(), e.otros.clone(), e.tareas.clone());
        e.releer();
        if antes != (e.ajustes.clone(), e.grupos.clone(), e.otros.clone(), e.tareas.clone())
            && let Some(ui) = debil.upgrade()
        {
            e.mostrar(&ui);
        }
    });
    ui.run()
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
