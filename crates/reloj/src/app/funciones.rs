//! Alarma, temporizador y cronómetro: la cápsula junto al reloj, lo que hace cada botón y lo que suena.
use super::*;
use crate::sonido;
use std::process::Child;

/// Más tarde que esto, por una suspensión, una alarma ya no dice nada.
const TARDE_MIN: i64 = 10;
/// Hueco entre la cápsula y su ventana.
const AIRE: f32 = 6.0;

pub struct Sonando {
    sonido: Option<Child>,
    desde: Instant,
}
impl Drop for Sonando {
    fn drop(&mut self) {
        if let Some(h) = &mut self.sonido {
            let _ = h.kill();
            let _ = h.wait();
        }
    }
}

pub fn ms() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}
pub fn minuto_local() -> i64 {
    let h = unsafe { GetLocalTime() };
    minuto_de(Fecha::new(h.wYear as i32, h.wMonth as u8, h.wDay as u8), h.wHour as u8, h.wMinute as u8)
}

fn capsula() -> Option<HWND> {
    con(|a| a.de(Que::Capsula).map(|w| w.v)).flatten()
}

impl App {
    fn de(&self, que: Que) -> Option<&Widget> {
        self.widgets.iter().find(|w| w.que == que)
    }
    /// Lo que enseña la cápsula: todo si se ha tocado el reloj; si no, solo lo que está en marcha.
    pub fn partes(&self) -> Vec<(Funcion, String)> {
        if self.capsula {
            self.funciones.todas(ms(), minuto_local(), self.ajustes.h24)
        } else {
            self.funciones.en_marcha(ms())
        }
    }
    pub fn hay_capsula(&self) -> bool {
        self.ajustes.visible && self.ajustes.funciones && !self.partes().is_empty()
    }
    pub fn guardar_funciones(&mut self, cambio: impl FnOnce(&mut Funciones)) {
        if let Ok((f, roto)) = Funciones::cambiar(&self.datos, cambio) {
            self.funciones = f;
            self.roto = roto.or(self.roto.take());
        }
    }

    /// Lo que ocupa de verdad el reloj en la pantalla, sin el aire de alrededor.
    pub fn cuerpo(&self) -> Option<Rect> {
        let w = self.de(Que::Reloj)?;
        let c = self.cuerpo.unwrap_or(Rect::new(0.0, 0.0, w.lienzo.ancho as f32, w.lienzo.alto as f32));
        Some(Rect { x: w.x as f32 + c.x, y: w.y as f32 + c.y, ..c })
    }
    /// Mide lo dibujado. Se llama con el reloj recién pintado y quieto.
    pub fn medir_cuerpo(&mut self, i: usize) {
        if !self.ajustes.funciones {
            return;
        }
        let l = &mut self.widgets[i].lienzo;
        let ancho = l.ancho as usize;
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        for (n, p) in l.copia().as_chunks::<4>().0.iter().enumerate() {
            // Las sombras y los puntos apagados no cuentan
            if p[3] > 60 {
                let (x, y) = (n % ancho, n / ancho);
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
        if x1 == 0 {
            return;
        }
        let r = Rect::new(x0 as f32, y0 as f32, (x1 - x0) as f32, (y1 - y0) as f32);
        // Con la hora cambian unos píxeles: por tan poco no se mueve la cápsula
        let casi = |c: Rect| {
            let cerca = |a: f32, b: f32| (a - b).abs() < 8.0;
            cerca(c.x, r.x) && cerca(c.y, r.y) && cerca(c.x + c.w, r.x + r.w) && cerca(c.y + c.h, r.y + r.h)
        };
        if !self.cuerpo.is_some_and(casi) {
            self.cuerpo = Some(r);
        }
    }

    /// Tamaño y sitio de la cápsula según lo que enseña. No pinta.
    fn encajar(&mut self) -> Option<HWND> {
        let k = self.escala(Que::Capsula);
        let caja = componer_capsula(&self.partes(), self.ajustes.en_pila()).0.caja;
        let (an, al) = ((caja.w * k).ceil(), (caja.h * k).ceil());
        let (reloj, a) = (self.cuerpo()?, &self.ajustes);
        let r = match a.libre.filter(|_| a.lado == Lado::Libre) {
            Some(d) => sitio_libre(reloj, (an, al), d, k, area()),
            None => sitio_capsula(reloj, (an, al), a.lado, area()),
        };
        let w = self.widgets.iter_mut().find(|w| w.que == Que::Capsula)?;
        if (w.lienzo.ancho, w.lienzo.alto) != (an as i32, al as i32) {
            w.lienzo = Lienzo::nuevo(an as i32, al as i32).ok()?;
        }
        (w.x, w.y, w.escala) = (r.x as i32, r.y as i32, k);
        Some(w.v)
    }
    /// De donde sale la cápsula: un círculo en el extremo que toca el reloj.
    fn semilla(&self, f: Forma) -> Forma {
        let (r, d) = (f.0, f.0.w.min(f.0.h));
        let x = if self.ajustes.lado == Lado::Derecha { r.x } else { r.x + r.w - d };
        let y = if self.ajustes.lado.lateral() { r.y + (r.h - d) / 2.0 } else { r.y };
        (Rect::new(x, y, d, d), f.1)
    }
    /// Mientras se arrastra la cápsula: pasa a Libre y apunta por dónde va. Se guarda al soltarla.
    pub fn llevar_capsula(&mut self) {
        let k = self.escala(Que::Capsula);
        let (Some(reloj), Some(w)) = (self.cuerpo(), self.de(Que::Capsula)) else { return };
        let r = Rect::new(w.x as f32, w.y as f32, w.lienzo.ancho as f32, w.lienzo.alto as f32);
        let d = desfase(reloj, r, k);
        self.ajustes.pila = self.ajustes.en_pila();
        self.ajustes.lado = Lado::Libre;
        self.ajustes.libre = Some(d);
    }

    pub fn giro_alarma(&self) -> Option<f32> {
        let s = self.sonando.as_ref()?;
        Some(if (s.desde.elapsed().as_millis() / 320).is_multiple_of(2) { -7.0 } else { 7.0 })
    }
}

/// Pone la cápsula al día: la crea, la quita o la mueve.
pub fn poner_capsula() {
    let Some((quiere, hay)) = con(|a| (a.hay_capsula(), a.de(Que::Capsula).map(|w| w.v))) else { return };
    match (quiere, hay) {
        (true, None) => {
            crear_widget(Que::Capsula);
        }
        (false, Some(v)) => {
            // Si se está yendo, ya se quita al llegar
            if con(|a| a.volando(v)) == Some(false) {
                con(|a| a.widgets.retain(|w| w.v != v));
                let _ = unsafe { DestroyWindow(v) };
            }
            return programar();
        }
        (false, None) => return programar(),
        _ => {}
    }
    con(|a| {
        if let Some(v) = a.encajar() {
            let _ = a.pintar(v);
        }
    });
    if hay.is_none() {
        ensenar();
    }
    programar();
}

/// La cápsula, por encima de los demás.
pub fn ensenar() {
    if let Some(v) = capsula() {
        let como = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
        let _ = unsafe { SetWindowPos(v, Some(HWND_TOP), 0, 0, 0, 0, como) };
    }
}

/// Mientras se arrastra el reloj.
pub fn seguir() {
    let sitio = con(|a| {
        let v = a.encajar()?;
        a.vuelos.retain(|x| x.v != v);
        a.de(Que::Capsula).map(|w| (v, w.x, w.y))
    });
    if let Some(Some((v, x, y))) = sitio {
        let (x, y) = en_madre(v, x, y);
        let _ = unsafe { SetWindowPos(v, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
    }
}

/// Al soltar la cápsula: si se salía de la pantalla vuelve al borde, y se guarda.
pub fn soltar_capsula() {
    poner_capsula();
    con(|a| {
        a.llevar_capsula();
        let (pila, libre) = (a.ajustes.pila, a.ajustes.libre);
        a.guardar_ajustes(|x| (x.lado, x.pila, x.libre) = (Lado::Libre, pila, libre));
    });
}

/// Saca las tres funciones al tocar el reloj, o las recoge.
pub fn ver(si: bool) {
    if con(|a| a.capsula) != Some(!si) {
        return;
    }
    if !si {
        avisos::cerrar_funciones();
    }
    let habia = capsula();
    let antes = con(|a| {
        let r = habia.and_then(|v| a.retrato(v)).filter(|_| a.anima());
        a.capsula = si;
        r
    });
    if !si && con(|a| a.hay_capsula()) == Some(false) {
        // Se recoge hacia el reloj; `paso_de_vuelo` la quita al llegar
        con(|a| {
            if let (Some(v), Some(Some(g))) = (habia, antes) {
                let (chica, k) = (a.semilla(g.forma), a.escala(Que::Capsula));
                a.despegar(v, false, g, (chica, None), k, a.ajustes.detalle);
            }
        });
        poner_capsula();
        return vigilar_fuera();
    }
    con(|a| a.callado = a.anima());
    poner_capsula();
    con(|a| {
        if !std::mem::take(&mut a.callado) {
            return;
        }
        let Some(v) = a.de(Que::Capsula).map(|w| w.v) else { return };
        if let Some(ahora) = a.retrato(v) {
            let (k, detalle) = (a.escala(Que::Capsula), a.ajustes.detalle);
            let (grande, chica) = match antes.flatten() {
                Some(x) if si => (ahora, (x.forma, Some(x.foto))),
                Some(x) => (x, (ahora.forma, Some(ahora.foto))),
                None => {
                    let chica = a.semilla(ahora.forma);
                    (ahora, (chica, None))
                }
            };
            a.despegar(v, si, grande, chica, k, detalle);
        }
        if !a.volando(v) {
            let _ = a.pintar(v);
        }
    });
    vigilar_fuera();
}

/// Un clic en la cápsula: abre esa función, o cierra la ventana si ya se veía.
pub fn tocar_capsula(v: HWND, x: f32, y: f32) {
    let f = con(|a| {
        let w = a.widget(v)?;
        let i = w.zonas.iter().position(|z| z.contiene(x / w.escala, y / w.escala))?;
        a.partes().get(i).map(|p| p.0)
    });
    let Some(Some(f)) = f else { return };
    ver(true);
    avisos::funciones(f);
}

/// Sitio para una ventana junto al reloj, en píxeles.
pub fn sitio(tam: (f32, f32)) -> Option<(f32, f32)> {
    con(|a| {
        let reloj = a.cuerpo()?;
        let junto = |w: &Widget| Rect::new(w.x as f32, w.y as f32, w.lienzo.ancho as f32, w.lienzo.alto as f32);
        let c = a.de(Que::Capsula).map_or(reloj, junto);
        let r = sitio_funciones(c, reloj, tam, AIRE * a.escala(Que::Capsula), area(), a.ajustes.en_pila());
        Some((r.x, r.y))
    })?
}

/// Lo que cambia algo más que la propia ventana.
pub fn tocar(e: &Editor, q: Toque) {
    let t = ms();
    con(|a| {
        a.guardar_funciones(|f| match q {
            Toque::Activar(i) => f.alarmas.get_mut(i).into_iter().for_each(|a| a.activa = !a.activa),
            Toque::Quitar(i) => f.quitar(i),
            Toque::Anadir => {
                f.anadir(Alarma { hora: e.hora, minuto: e.minuto, dias: e.dias, activa: true });
            }
            Toque::Empezar(n) => f.temporizador = Some(Temporizador::nuevo(n as u64 * 60_000, t)),
            Toque::Cancelar => f.temporizador = None,
            Toque::Pausar => f.temporizador.iter_mut().for_each(|x| x.alternar(t)),
            Toque::Cronometro => f.cronometro.alternar(t),
            Toque::Vuelta => f.cronometro.vuelta(t),
            Toque::Reiniciar => f.cronometro = Cronometro::default(),
            _ => {}
        })
    });
    poner_capsula();
}

/// Dos avisos de Windows como mucho: el próximo cambio de texto y lo próximo que suena.
fn programar() {
    con(|a| unsafe {
        let (t, si) = (ms(), a.ajustes.funciones);
        let poner = |id, falta: Option<u64>| match falta.filter(|_| si) {
            // Se vuelve a mirar cada hora, por si cambia la del equipo
            Some(n) => _ = SetTimer(Some(a.vigia), id, n.min(3_600_000) as u32 + 15, None),
            None => _ = KillTimer(Some(a.vigia), id),
        };
        poner(T_CAPSULA, a.funciones.cambia_en(t).filter(|_| a.ajustes.visible));
        let cuenta = a.funciones.temporizador.as_ref().filter(|x| x.pausa.is_none()).map(|x| x.queda(t));
        let otra = a.funciones.pospuesta.map(|p| p.saturating_sub(t));
        poner(T_SUENA, cuenta.into_iter().chain(otra).min());
    });
}

/// Mira si toca que suene algo.
pub fn revisar() {
    let t = ms();
    let ahora = minuto_local();
    let toca = con(|a| {
        let desde = std::mem::replace(&mut a.visto, ahora);
        if !a.ajustes.funciones {
            return None;
        }
        if let Some(x) = a.funciones.temporizador.as_ref().filter(|x| x.pausa.is_none() && x.queda(t) == 0) {
            let total = x.total;
            a.guardar_funciones(|f| f.temporizador = None);
            // Lo que quede por mirar, en la próxima
            a.visto = desde;
            return Some((Funcion::Temporizador, duracion(total), total));
        }
        let h24 = a.ajustes.h24;
        let hora = |m: i64| hora_completa((m.rem_euclid(1440) / 60) as u8, m.rem_euclid(60) as u8, h24);
        if let Some(p) = a.funciones.pospuesta.filter(|p| *p <= t) {
            a.guardar_funciones(|f| f.pospuesta = None);
            a.visto = desde;
            let tarde = (t - p) as i64 / 60_000 > TARDE_MIN;
            return (!tarde).then(|| (Funcion::Alarma, hora(ahora), 0));
        }
        let (_, m) = a.funciones.tocan(desde, ahora)?;
        a.guardar_funciones(|f| f.apagar_pasadas(desde, ahora));
        (ahora - m <= TARDE_MIN).then(|| (Funcion::Alarma, hora(m), 0))
    });
    if let Some(Some((f, dice, total))) = toca {
        suena(f, dice, total);
    }
    poner_capsula();
}

/// Al arrancar, un temporizador que acabó hace rato ya no interesa.
pub fn al_arrancar() {
    let t = ms();
    con(|a| {
        let viejo = |fin: u64| t.saturating_sub(fin) > TARDE_MIN as u64 * 60_000;
        let f = &a.funciones;
        let cuenta = f.temporizador.as_ref().is_some_and(|x| x.pausa.is_none() && viejo(x.fin));
        if cuenta || f.pospuesta.is_some_and(viejo) {
            a.guardar_funciones(|f| {
                f.temporizador = f.temporizador.take().filter(|_| !cuenta);
                f.pospuesta = f.pospuesta.filter(|p| !viejo(*p));
            });
        }
    });
    revisar();
}

pub fn suena(f: Funcion, dice: String, total: u64) {
    callar();
    ver(false);
    let otro = con(|a| {
        let sonido = a.ajustes.ruta_sonido(f, &sonido::carpeta_de_windows()).and_then(|r| {
            let mut c = Command::new(std::env::current_exe().ok()?);
            c.arg("--sonar").arg(r).arg(a.ajustes.volumen.to_string()).arg(std::process::id().to_string());
            c.spawn().ok()
        });
        a.sonando = Some(Sonando { sonido, desde: Instant::now() });
        a.paseo = None;
        if let Some(v) = a.de(Que::Reloj).map(|w| w.v) {
            let _ = a.pintar(v);
        }
        unsafe {
            let _ = KillTimer(Some(a.vigia), T_PASEO);
            SetTimer(Some(a.vigia), T_MECE, 320, None);
        }
        if f == Funcion::Alarma { format!("Posponer {} min", a.ajustes.posponer) } else { "Repetir".into() }
    });
    let titulo = if f == Funcion::Alarma { "Alarma" } else { "Tiempo cumplido" };
    avisos::suena(f, titulo, dice, otro.unwrap_or_default(), total);
}

/// La mascota del reloj y la de la tarjeta, al otro lado.
pub fn mecer() {
    con(|a| {
        if let Some(v) = a.de(Que::Reloj).map(|w| w.v) {
            let _ = a.pintar(v);
        }
    });
    avisos::repintar_suena();
}

/// Para el sonido y quita la tarjeta.
pub fn callar() {
    avisos::cerrar_suena();
    con(|a| {
        if a.sonando.take().is_none() {
            return;
        }
        let _ = unsafe { KillTimer(Some(a.vigia), T_MECE) };
        if let Some(v) = a.de(Que::Reloj).map(|w| w.v) {
            let _ = a.pintar(v);
        }
    });
}

/// Botón de la tarjeta: 0 pospone o repite, lo demás para.
pub fn responder(f: Funcion, total: u64, boton: usize) {
    callar();
    if boton != 0 {
        return;
    }
    let t = ms();
    let n = con(|a| {
        let n = a.ajustes.posponer;
        a.guardar_funciones(|x| match f {
            Funcion::Alarma => x.pospuesta = Some(t + n as u64 * 60_000),
            _ => x.temporizador = Some(Temporizador::nuevo(total, t)),
        });
        n
    });
    poner_capsula();
    if let (Funcion::Alarma, Some(n)) = (f, n) {
        let minutos = if n == 1 { "minuto" } else { "minutos" };
        aviso(&format!("La alarma vuelve a sonar en {n} {minutos}."));
    }
}
