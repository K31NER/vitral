//! La cápsula que sale al tocar el reloj, su ventana y la tarjeta que suena.
use super::aviso::{BOTON, escena, mide, texto};
use super::widget::{BORDE, CRUZ, FONDO, M, RIEL, TENUE, tarjeta};
use crate::funciones::{LETRAS, Temporizador, hora_completa, mitad, nombre_dias};
use crate::{
    Alinear, Color, Escena, Funcion, Funciones, Letra, MAX_ALARMAS, Rect, SitioMascota, Trazo, escena::camino,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toque {
    Ver(Funcion),
    Activar(usize),
    Quitar(usize),
    Dia(usize),
    Hora(i8),
    Minuto(i8),
    Anadir,
    /// Minutos.
    Empezar(u16),
    Minutos(i8),
    Cancelar,
    Pausar,
    Cronometro,
    Vuelta,
    Reiniciar,
}
impl Toque {
    /// Se repite mientras se mantiene pulsado.
    pub fn repite(self) -> bool {
        matches!(self, Toque::Hora(_) | Toque::Minuto(_) | Toque::Minutos(_))
    }
}

/// Lo que se está preparando en la ventana.
#[derive(Clone, Debug, PartialEq)]
pub struct Editor {
    pub ver: Funcion,
    pub hora: u8,
    pub minuto: u8,
    pub dias: [bool; 7],
    pub minutos: u16,
}
impl Default for Editor {
    fn default() -> Self {
        let dias = [true, true, true, true, true, false, false];
        Editor { ver: Funcion::Alarma, hora: 8, minuto: 0, dias, minutos: 15 }
    }
}
impl Editor {
    /// Aplica lo que solo cambia el editor.
    pub fn mover(&mut self, t: Toque) {
        match t {
            Toque::Ver(f) => self.ver = f,
            Toque::Hora(n) => self.hora = (self.hora as i16 + n as i16).rem_euclid(24) as u8,
            Toque::Minuto(n) => self.minuto = (self.minuto as i16 + n as i16).rem_euclid(60) as u8,
            Toque::Minutos(n) => self.minutos = (self.minutos as i32 + n as i32).clamp(1, 1440) as u16,
            Toque::Dia(i) => self.dias[i] = !self.dias[i],
            _ => {}
        }
    }
}

fn icono(f: Funcion, k: f32, x: f32, y: f32, color: Color) -> Trazo {
    let d = match f {
        Funcion::Alarma => "M6 16.5V11A6 6 0 0 1 18 11V16.5L19.5 18.5H4.5ZM10 21.5H14M12 3V5",
        Funcion::Temporizador => "M6 3H18M6 21H18M7.5 3C7.5 9 16.5 15 16.5 21M16.5 3C16.5 9 7.5 15 7.5 21",
        Funcion::Cronometro => {
            "M19.5 13.5A7.5 7.5 0 1 1 4.5 13.5A7.5 7.5 0 1 1 19.5 13.5M12 9.5V13.5M10 3H14M18.5 6.5L19.5 7.5"
        }
    };
    Trazo::Camino { pasos: camino(d, k, x, y), relleno: false, grosor: 1.5, color }
}

/// Lo que se ve junto al reloj, en fila o en pila. Cada parte lleva su texto; vacío es solo el icono.
pub fn componer_capsula(partes: &[(Funcion, String)], pila: bool) -> (Escena, Vec<(Rect, Funcion)>) {
    let (mut t, mut zonas) = (vec![], vec![]);
    let (mut x, mut y) = (M + 5.0, M + 5.0);
    // En pila todas miden lo mismo de ancho y el texto va debajo del icono
    let comun = partes.iter().filter(|p| !p.1.is_empty()).map(|p| mide(&p.1, 13.0) + 14.0).fold(34.0, f32::max);
    for (f, dice) in partes {
        let solo = dice.is_empty();
        let r = match (pila, solo) {
            (true, _) => Rect::new(x, y, comun, if solo { 34.0 } else { 50.0 }),
            (_, true) => Rect::new(x, y, 34.0, 34.0),
            _ => Rect::new(x, y, mide(dice, 17.0) + 52.0, 34.0),
        };
        let medio = r.x + r.w / 2.0;
        if !solo {
            t.push(Trazo::Rect { r, radio: 17.0, color: Color::Fijo(0xffffff14) });
            t.push(if pila {
                texto(medio, r.y + 43.0, 13.0, Alinear::Centro, 0.0, Letra::Media, Color::Tinta, dice)
            } else {
                texto(r.x + 37.0, r.y + 23.0, 17.0, Alinear::Izquierda, 0.0, Letra::Media, Color::Tinta, dice)
            });
        }
        let color = if solo { Color::Fijo(0xc9c7c2ff) } else { Color::Detalle };
        t.push(icono(*f, 20.0 / 24.0, if pila || solo { medio - 10.0 } else { r.x + 9.0 }, r.y + 7.0, color));
        zonas.push((r, *f));
        if pila {
            y += r.h + 4.0;
        } else {
            x += r.w + 4.0;
        }
    }
    let r = if pila { Rect::new(M, M, comun + 10.0, y + 1.0 - M) } else { Rect::new(M, M, x + 1.0 - M, 44.0) };
    let mut trazos = tarjeta(r, 22.0, BORDE, FONDO);
    trazos.append(&mut t);
    (Escena { trazos, mascota: None, caja: Rect::new(0.0, 0.0, r.w + 2.0 * M, r.h + 2.0 * M) }, zonas)
}

fn cuenta(ms: u64) -> String {
    let s = ms / 1000;
    match s / 3600 {
        0 => format!("{}:{:02}", s / 60, s % 60),
        h => format!("{h}:{:02}:{:02}", s / 60 % 60, s % 60),
    }
}

/// Va apilando trazos y zonas de arriba abajo.
struct Hoja {
    t: Vec<Trazo>,
    z: Vec<(Rect, Toque)>,
    sobre: Option<usize>,
}
const X: f32 = M + 16.0;
const W: f32 = 324.0;

impl Hoja {
    /// Da de alta una zona y dice si está elegida.
    fn zona(&mut self, r: Rect, q: Toque) -> bool {
        self.z.push((r, q));
        self.sobre == Some(self.z.len() - 1)
    }
    fn fondo(&mut self, r: Rect, radio: f32, color: Color) {
        self.t.push(Trazo::Rect { r, radio, color });
    }
    #[allow(clippy::too_many_arguments)]
    fn centrado(&mut self, r: Rect, base: f32, alto: f32, letra: Letra, color: Color, dice: &str) {
        self.t.push(texto(r.x + r.w / 2.0, r.y + base, alto, Alinear::Centro, 0.0, letra, color, dice));
    }
    fn linea(&mut self, d: &str, x: f32, y: f32, color: Color) {
        self.t.push(Trazo::Camino { pasos: camino(d, 1.0, x, y), relleno: false, grosor: 1.8, color });
    }
    fn boton(&mut self, r: Rect, q: Toque, principal: bool, dice: &str) {
        let elegido = self.zona(r, q);
        self.fondo(r, 12.0, if principal { Color::Detalle } else { BOTON });
        if elegido {
            self.fondo(r, 12.0, Color::Fijo(0xffffff24));
        }
        let (letra, color) = if principal { (Letra::Semi, Color::Sobre) } else { (Letra::Normal, Color::Tinta) };
        self.centrado(r, r.h / 2.0 + 5.5, 16.0, letra, color, dice);
    }
    /// Uno o dos botones a lo ancho.
    fn botones(&mut self, y: f32, otro: Option<(Toque, &str)>, q: Toque, dice: &str) {
        let mitad = (W - 8.0) / 2.0;
        match otro {
            Some((o, nombre)) => {
                self.boton(Rect::new(X, y, mitad, 42.0), o, false, nombre);
                self.boton(Rect::new(X + mitad + 8.0, y, mitad, 42.0), q, true, dice);
            }
            None => self.boton(Rect::new(X, y, W, 42.0), q, true, dice),
        }
    }
    fn flecha(&mut self, r: Rect, q: Toque, d: &str) {
        let elegida = self.zona(r, q);
        if elegida {
            self.fondo(r, 9.0, BOTON);
        }
        let color = if elegida { Color::Tinta } else { TENUE };
        self.linea(d, r.x + r.w / 2.0, r.y + r.h / 2.0, color);
    }
}
const ARRIBA: &str = "M-6 3L0 -3L6 3";
const ABAJO: &str = "M-6 -3L0 3L6 -3";

fn pagina_alarma(h: &mut Hoja, e: &Editor, f: &Funciones, h24: bool, mut y: f32) -> f32 {
    for (i, a) in f.alarmas.iter().enumerate() {
        let tinta = if a.activa { Color::Tinta } else { TENUE };
        let hora = hora_completa(a.hora, a.minuto, h24);
        h.t.push(texto(X, y + 28.0, 27.0, Alinear::Izquierda, 0.0, Letra::Fina, tinta, &hora));
        h.t.push(texto(X, y + 47.0, 14.0, Alinear::Izquierda, 220.0, Letra::Normal, TENUE, &nombre_dias(&a.dias)));
        let r = Rect::new(X + W - 82.0, y + 14.0, 46.0, 30.0);
        if h.zona(r, Toque::Activar(i)) {
            h.fondo(r, 15.0, BOTON);
        }
        let s = Rect::new(r.x + 4.0, r.y + 4.0, 38.0, 22.0);
        h.fondo(s, 11.0, if a.activa { Color::Detalle } else { Color::Fijo(0x5a595eff) });
        let bola = Rect::new(s.x + if a.activa { 19.0 } else { 3.0 }, s.y + 3.0, 16.0, 16.0);
        h.fondo(bola, 8.0, Color::Fijo(0xffffffff));
        let r = Rect::new(X + W - 28.0, y + 15.0, 28.0, 28.0);
        let elegida = h.zona(r, Toque::Quitar(i));
        if elegida {
            h.fondo(r, 8.0, BOTON);
        }
        h.linea(CRUZ, r.x, r.y, if elegida { Color::Tinta } else { TENUE });
        h.fondo(Rect::new(X, y + 57.0, W, 1.0), 0.0, RIEL);
        y += 58.0;
    }
    if f.alarmas.is_empty() {
        h.centrado(Rect::new(X, y, W, 28.0), 18.0, 14.0, Letra::Normal, TENUE, "Sin alarmas.");
        y += 28.0;
    }
    if f.alarmas.len() >= MAX_ALARMAS {
        let dice = format!("Caben {MAX_ALARMAS} alarmas. Quita una para añadir otra.");
        h.centrado(Rect::new(X, y, W, 34.0), 24.0, 14.0, Letra::Normal, TENUE, &dice);
        return y + 34.0;
    }
    y += 8.0;
    let centro = X + W / 2.0;
    let (izq, der) = (Rect::new(centro - 80.0, y, 64.0, 26.0), Rect::new(centro + 16.0, y, 64.0, 26.0));
    h.flecha(izq, Toque::Hora(1), ARRIBA);
    h.flecha(der, Toque::Minuto(1), ARRIBA);
    let n = Rect::new(0.0, y + 26.0, 0.0, 0.0);
    let hora = match e.hora % 12 {
        _ if h24 => format!("{:02}", e.hora),
        0 => "12".into(),
        x => x.to_string(),
    };
    let en = |r: Rect| Rect { x: r.x, w: r.w, ..n };
    h.centrado(en(izq), 41.0, 42.0, Letra::Fina, Color::Tinta, &hora);
    h.centrado(Rect::new(centro, n.y, 0.0, 0.0), 38.0, 38.0, Letra::Fina, Color::Detalle, ":");
    h.centrado(en(der), 41.0, 42.0, Letra::Fina, Color::Tinta, &format!("{:02}", e.minuto));
    if !h24 {
        let x = der.x + der.w + 6.0;
        h.t.push(texto(x, n.y + 39.0, 17.0, Alinear::Izquierda, 0.0, Letra::Normal, TENUE, mitad(e.hora)));
    }
    y += 80.0;
    h.flecha(Rect { y, ..izq }, Toque::Hora(-1), ABAJO);
    h.flecha(Rect { y, ..der }, Toque::Minuto(-1), ABAJO);
    y += 26.0 + 12.0;
    let ancho = (W - 30.0) / 7.0;
    for (i, si) in e.dias.into_iter().enumerate() {
        let r = Rect::new(X + i as f32 * (ancho + 5.0), y, ancho, 36.0);
        let elegido = h.zona(r, Toque::Dia(i));
        h.fondo(r, 18.0, if si { Color::Detalle } else { Color::Fijo(0xffffff14) });
        if elegido {
            h.fondo(r, 18.0, Color::Fijo(0xffffff24));
        }
        let (letra, color) = if si { (Letra::Semi, Color::Sobre) } else { (Letra::Normal, Color::Tinta) };
        h.centrado(r, 23.5, 15.0, letra, color, LETRAS[i]);
    }
    y += 36.0 + 12.0;
    h.botones(y, None, Toque::Anadir, "Añadir alarma");
    y + 42.0
}

fn pagina_temporizador(h: &mut Hoja, e: &Editor, x: Option<&Temporizador>, t: u64, y: f32) -> f32 {
    if let Some(x) = x {
        let queda = x.queda(t);
        // Hacia arriba: empieza en el total y suena al llegar a cero
        h.centrado(Rect::new(X, y, W, 72.0), 58.0, 58.0, Letra::Fina, Color::Tinta, &cuenta(queda + 999));
        let riel = Rect::new(X, y + 84.0, W, 7.0);
        h.fondo(riel, 3.5, RIEL);
        let parte = queda as f32 / x.total.max(1) as f32;
        h.fondo(Rect { w: (W * parte).max(7.0), ..riel }, 3.5, Color::Detalle);
        let dice = if x.pausa.is_some() { "Reanudar" } else { "Pausar" };
        h.botones(y + 105.0, Some((Toque::Cancelar, "Cancelar")), Toque::Pausar, dice);
        return y + 147.0;
    }
    let ancho = (W - 24.0) / 4.0;
    for (i, n) in [5, 10, 25, 45].into_iter().enumerate() {
        let r = Rect::new(X + i as f32 * (ancho + 8.0), y, ancho, 58.0);
        let elegido = h.zona(r, Toque::Empezar(n));
        h.fondo(r, 14.0, Color::Fijo(if elegido { 0xffffff2b } else { 0xffffff14 }));
        h.centrado(r, 29.0, 20.0, Letra::Normal, Color::Tinta, &n.to_string());
        h.centrado(r, 46.0, 12.0, Letra::Normal, TENUE, "min");
    }
    let y = y + 70.0;
    let caja = Rect::new(X, y, 190.0, 42.0);
    h.fondo(caja, 12.0, Color::Fijo(0xffffff12));
    h.flecha(Rect::new(X + 5.0, y + 5.0, 34.0, 32.0), Toque::Minutos(-1), "M-6 0H6");
    h.flecha(Rect::new(X + 151.0, y + 5.0, 34.0, 32.0), Toque::Minutos(1), "M-6 0H6M0 -6V6");
    h.centrado(caja, 27.0, 17.0, Letra::Normal, Color::Tinta, &format!("{} min", e.minutos));
    h.boton(Rect::new(X + 198.0, y, W - 198.0, 42.0), Toque::Empezar(e.minutos), true, "Empezar");
    y + 42.0
}

fn pagina_cronometro(h: &mut Hoja, f: &Funciones, t: u64, y: f32) -> f32 {
    let c = &f.cronometro;
    let va = c.va(t);
    let dice = format!("{},{}", cuenta(va), va / 100 % 10);
    h.centrado(Rect::new(X, y, W, 72.0), 58.0, 56.0, Letra::Fina, Color::Tinta, &dice);
    let (otro, dice) = match (c.desde.is_some(), c.empezado()) {
        (true, _) => (Some((Toque::Vuelta, "Vuelta")), "Pausar"),
        (_, true) => (Some((Toque::Reiniciar, "Reiniciar")), "Seguir"),
        _ => (None, "Empezar"),
    };
    h.botones(y + 84.0, otro, Toque::Cronometro, dice);
    let mut y = y + 126.0;
    if !c.vueltas.is_empty() {
        y += 12.0;
    }
    for (i, v) in c.vueltas.iter().enumerate().rev().take(4) {
        let antes = if i > 0 { c.vueltas[i - 1] } else { 0 };
        h.fondo(Rect::new(X, y, W, 1.0), 0.0, RIEL);
        let base = y + 21.0;
        let normal = |x, alinear, t: &str| texto(x, base, 15.0, alinear, 0.0, Letra::Normal, TENUE, t);
        h.t.push(normal(X + 2.0, Alinear::Izquierda, &format!("Vuelta {}", i + 1)));
        h.t.push(normal(X + W / 2.0, Alinear::Centro, &cuenta(v.saturating_sub(antes))));
        h.t.push(normal(X + W - 2.0, Alinear::Derecha, &cuenta(*v)));
        y += 31.0;
    }
    y
}

/// La ventana de las tres funciones. `sobre` es la zona elegida con el ratón o el teclado.
pub fn componer_funciones(
    e: &Editor,
    f: &Funciones,
    t: u64,
    h24: bool,
    sobre: Option<usize>,
) -> (Escena, Vec<(Rect, Toque)>) {
    let mut h = Hoja { t: vec![], z: vec![], sobre };
    h.fondo(Rect::new(X, M + 16.0, W, 38.0), 9.0, Color::Fijo(0xffffff14));
    let ancho = (W - 6.0) / 3.0;
    for (i, x) in Funcion::TODAS.into_iter().enumerate() {
        let r = Rect::new(X + 3.0 + i as f32 * ancho, M + 19.0, ancho, 32.0);
        let elegida = h.zona(r, Toque::Ver(x));
        if e.ver == x || elegida {
            h.fondo(r, 7.0, Color::Fijo(if e.ver == x { 0x6b6a70ff } else { 0xffffff14 }));
        }
        h.centrado(r, 21.5, 15.0, Letra::Normal, Color::Tinta, x.nombre());
    }
    let y = M + 68.0;
    let fin = match e.ver {
        Funcion::Alarma => pagina_alarma(&mut h, e, f, h24, y),
        Funcion::Temporizador => pagina_temporizador(&mut h, e, f.temporizador.as_ref(), t, y),
        Funcion::Cronometro => pagina_cronometro(&mut h, f, t, y),
    };
    (escena(Rect::new(M, M, W + 32.0, fin + 16.0 - M), 22.0, h.t), h.z)
}

/// Lo que sale al sonar. Los botones son posponer (o repetir) y parar. Sin mascota, el texto ocupa su sitio.
pub fn componer_suena(
    titulo: &str,
    dice: &str,
    otro: &str,
    mascota: bool,
    sobre: Option<usize>,
) -> (Escena, [Rect; 2]) {
    const ANCHO: f32 = 372.0;
    let (x, w) = (M + 18.0, ANCHO - 36.0);
    let mut h = Hoja { t: vec![], z: vec![], sobre };
    let hueco = if mascota { 108.0 } else { 0.0 };
    h.t.push(texto(x + hueco, M + 46.0, 21.0, Alinear::Izquierda, w - hueco, Letra::Semi, Color::Tinta, titulo));
    h.t.push(texto(x + hueco, M + 69.0, 16.0, Alinear::Izquierda, w - hueco, Letra::Normal, TENUE, dice));
    let mitad = (w - 8.0) / 2.0;
    let botones = [Rect::new(x, M + 94.0, mitad, 42.0), Rect::new(x + mitad + 8.0, M + 94.0, mitad, 42.0)];
    h.boton(botones[0], Toque::Pausar, false, otro);
    h.boton(botones[1], Toque::Cancelar, true, "Parar");
    let mut e = escena(Rect::new(M, M, ANCHO, 152.0), 20.0, h.t);
    e.mascota = mascota.then_some(SitioMascota { x: x + 46.0, y: M + 80.0, giro: 0.0, escala: 3.9 });
    (e, botones)
}
