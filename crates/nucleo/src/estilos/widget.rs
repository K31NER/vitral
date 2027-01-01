//! Las tarjetas de los widgets, su forma compacta y los aspectos de Pendientes, Puertos y Equipo.
use super::{nuevos, trabajo};
use crate::{
    AjusteWidget, Alinear, Borra, Color, Cual, Datos, Escena, Letra, Paso, Puerto, Rect, Tarea, Trazo, escena::camino,
    insignia,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accion {
    Tarea(usize),
    Nueva,
    Limpiar,
    AbrirPuerto(u16),
    CerrarPuerto(u16),
    /// Meses que avanza el calendario.
    Mes(i8),
    NuevaFecha,
    /// Sitio en la lista guardada.
    QuitarFecha(usize),
    Musica(Orden),
    /// Vuelve a medir lo que ocupan las carpetas de compilación.
    Medir,
    /// Abre la carpeta del proyecto.
    VerResto(usize),
    /// Pregunta; solo `BorrarSi` borra.
    Borrar(Borra),
    BorrarSi,
    BorrarNo,
    /// Enseña o esconde los botones de un proyecto.
    Proyecto(usize),
    Ir(usize, Ir),
    /// El siguiente proyecto en Retomar.
    Otro,
    /// Se arrastra; el canal 0 es el general.
    Volumen {
        canal: usize,
        de_pie: bool,
    },
    Subir(i8),
    Silenciar(usize),
    Salida(usize),
    /// Se abre o se arrastra a otro sitio.
    Archivo(usize),
    /// Todos a la vez.
    Archivos,
    QuitarArchivo(usize),
    Vaciar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ir {
    Editor,
    Terminal,
    Carpeta,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orden {
    Anterior,
    Alternar,
    Siguiente,
}

/// Filas que se enseñan como mucho; el resto se cuenta.
pub(super) const MAX_FILAS: usize = 12;
/// Aire alrededor de la tarjeta.
pub(super) const M: f32 = 4.0;

pub(super) const FONDO: Color = Color::Fijo(0x262628d8);
pub(super) const BORDE: Color = Color::Fijo(0xffffff2e);
pub(super) const TENUE: Color = Color::Fijo(0xaaa8a4ff);
pub(super) const RIEL: Color = Color::Fijo(0xffffff1c);

/// Colores y letra de una tarjeta.
pub(super) struct Papel {
    pub tinta: Color,
    pub tenue: Color,
    casilla: Color,
    marca: Color,
    palomita: Color,
    pub letra: Letra,
    titulo: Letra,
    pub alto: f32,
}
pub(super) const MAS: &str = "M8 14H20M14 8V20";
pub(super) const CRUZ: &str = "M10 10L18 18M18 10L10 18";

pub(super) const OSCURO: Papel = Papel {
    tinta: Color::Tinta,
    tenue: TENUE,
    casilla: Color::Fijo(0x8b8a88ff),
    marca: Color::Detalle,
    palomita: Color::Sobre,
    letra: Letra::Normal,
    titulo: Letra::Semi,
    alto: 18.0,
};
const TINTA_NOTA: Color = Color::Fijo(0x2b2415ff);
const PAPEL_NOTA: u32 = 0xf1d27aff;
const NOTA: Papel = Papel {
    tinta: TINTA_NOTA,
    tenue: Color::Fijo(0x6a5a2cff),
    casilla: Color::Fijo(0x7a6a3aff),
    marca: TINTA_NOTA,
    palomita: Color::Fijo(PAPEL_NOTA),
    letra: Letra::Nota,
    titulo: Letra::Nota,
    alto: 17.0,
};
pub(super) const TERMINAL: Papel = Papel { letra: Letra::Mono, titulo: Letra::Mono, alto: 16.0, ..OSCURO };

/// Va colocando cosas de arriba abajo entre `x` y `x + w`.
pub(super) struct Hoja<'a> {
    pub t: Vec<Trazo>,
    pub z: Vec<(Rect, Accion)>,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub p: &'a Papel,
}

impl Hoja<'_> {
    #[allow(clippy::too_many_arguments)]
    pub fn texto(
        &mut self,
        x: f32,
        y: f32,
        alto: f32,
        alinear: Alinear,
        ancho: f32,
        letra: Letra,
        color: Color,
        t: &str,
    ) {
        self.t.push(Trazo::Texto { x, y, alto, alinear, texto: t.into(), ancho, letra, color, tachado: false });
    }
    pub fn linea(&mut self, d: &str, k: f32, x: f32, y: f32, grosor: f32, color: Color) {
        self.t.push(Trazo::Camino { pasos: camino(d, k, x, y), relleno: false, grosor, color });
    }
    /// Un botón de 28 x 28 con un dibujo a línea.
    pub fn boton(&mut self, d: &str, x: f32, y: f32, a: Accion) {
        self.linea(d, 1.0, x, y, 1.8, self.p.tinta);
        self.z.push((Rect::new(x, y, 28.0, 28.0), a));
    }
    fn mas(&mut self, x: f32, y: f32) {
        self.boton(MAS, x, y, Accion::Nueva);
    }
    pub fn titulo(&mut self, t: &str, con_mas: bool) {
        self.texto(self.x, self.y + 20.0, 16.0, Alinear::Izquierda, self.w - 40.0, self.p.titulo, self.p.tenue, t);
        if con_mas {
            self.mas(self.x + self.w - 28.0, self.y);
        }
        self.y += 34.0;
    }
    pub fn nota_al_pie(&mut self, t: &str) {
        self.texto(self.x, self.y + 25.0, 16.0, Alinear::Izquierda, self.w, self.p.letra, self.p.tenue, t);
        self.y += 38.0;
    }
    pub fn quedan(&mut self, n: usize) {
        if n > MAX_FILAS {
            self.nota_al_pie(&format!("y {} más", n - MAX_FILAS));
        }
    }

    fn tareas(&mut self, v: &[Tarea]) {
        if v.is_empty() {
            self.nota_al_pie("Nada pendiente.");
        }
        for (i, t) in v.iter().enumerate().take(MAX_FILAS) {
            let r = Rect::new(self.x, self.y + 8.0, 22.0, 22.0);
            if t.hecha {
                self.t.push(Trazo::Rect { r, radio: 7.0, color: self.p.marca });
                self.linea("M1.5 5.5L4 8L8.5 2.5", 1.3, r.x + 4.5, r.y + 4.5, 2.3, self.p.palomita);
            } else {
                self.t.push(marco(r, 7.0, self.p.casilla));
            }
            self.t.push(Trazo::Texto {
                x: self.x + 34.0,
                y: self.y + 25.0,
                alto: self.p.alto,
                alinear: Alinear::Izquierda,
                texto: t.texto.clone(),
                ancho: self.w - 34.0,
                letra: self.p.letra,
                color: if t.hecha { self.p.tenue } else { self.p.tinta },
                tachado: t.hecha,
            });
            self.z.push((Rect::new(self.x, self.y, self.w, 38.0), Accion::Tarea(i)));
            self.y += 38.0;
        }
        self.quedan(v.len());
        if v.iter().any(|t| t.hecha) {
            let r = Rect::new(self.x, self.y, 170.0, 38.0);
            self.nota_al_pie("Quitar las hechas");
            self.z.push((r, Accion::Limpiar));
        }
    }

    /// La línea de una cápsula: icono, texto y flecha. `sobra` es lo que ocupan los botones de la derecha.
    pub fn capsula(&mut self, c: Cual, texto: &str, abierto: bool, sobra: f32) {
        let (x, y, w) = (self.x, self.y, self.w);
        self.t.extend(icono(c, 26.0 / 24.0, x, y + 1.0, Color::Detalle));
        let ancho = w - 38.0 - sobra;
        self.texto(x + 38.0, y + 20.5, 18.0, Alinear::Izquierda, ancho, Letra::Normal, Color::Tinta, texto);
        let flecha = if abierto { "M1.5 6.5L5 3L8.5 6.5" } else { "M1.5 3.5L5 7L8.5 3.5" };
        self.linea(flecha, 1.4, x + w - 21.0, y + 7.0, 1.8, Color::Tinta);
        self.y += if abierto { 36.0 } else { 28.0 };
    }

    fn cruz(&mut self, x: f32, y: f32, p: &Puerto) {
        if p.cerrable {
            self.linea(CRUZ, 1.0, x, y, 1.6, self.p.tinta);
            self.z.push((Rect::new(x, y, 28.0, 28.0), Accion::CerrarPuerto(p.puerto)));
        }
    }
    fn puertos(&mut self, v: &[Puerto], alto: f32) {
        if v.is_empty() {
            self.nota_al_pie("Ningún servidor abierto.");
        }
        let (letra, a, base) = (self.p.letra, self.p.alto, self.y + alto / 2.0 + 6.0);
        for (i, p) in v.iter().enumerate().take(MAX_FILAS) {
            let y = base + i as f32 * alto;
            let numero = if letra == Letra::Mono { Letra::Mono } else { Letra::Semi };
            self.texto(self.x, y, a, Alinear::Izquierda, 58.0, numero, self.p.tinta, &p.puerto.to_string());
            let fin = self.x + self.w - 34.0;
            let programa = if p.proyecto.is_empty() { 0.0 } else { 92.0 };
            self.texto(
                self.x + 68.0,
                y,
                a,
                Alinear::Izquierda,
                fin - programa - self.x - 72.0,
                letra,
                self.p.tinta,
                nombre(p),
            );
            if programa > 0.0 {
                self.texto(fin, y, 16.0, Alinear::Derecha, programa - 6.0, letra, self.p.tenue, &p.programa);
            }
            self.cruz(self.x + self.w - 28.0, self.y + (alto - 28.0) / 2.0, p);
            if p.web {
                self.z.push((Rect::new(self.x, self.y, self.w - 28.0, alto), Accion::AbrirPuerto(p.puerto)));
            }
            self.y += alto;
        }
        self.quedan(v.len());
    }

    pub fn barra(&mut self, parte: f32) {
        let r = Rect::new(self.x, self.y, self.w, 7.0);
        self.t.push(Trazo::Rect { r, radio: 3.5, color: RIEL });
        if parte > 0.0 {
            let r = Rect { w: (self.w * parte.min(1.0)).max(7.0), ..r };
            self.t.push(Trazo::Rect { r, radio: 3.5, color: Color::Detalle });
        }
    }
    fn medida(&mut self, n: &str, v: u8) {
        self.texto(self.x, self.y + 19.0, 18.0, Alinear::Izquierda, self.w - 70.0, Letra::Normal, Color::Tinta, n);
        let fin = self.x + self.w;
        self.texto(fin, self.y + 19.0, 16.0, Alinear::Derecha, 66.0, Letra::Normal, TENUE, &format!("{v} %"));
    }
}

fn nombre(p: &Puerto) -> &str {
    if p.proyecto.is_empty() { &p.programa } else { &p.proyecto }
}

/// Contorno redondeado hacia dentro.
pub(super) fn marco(r: Rect, q: f32, color: Color) -> Trazo {
    let (x, y, a, b) = (r.x + 1.0, r.y + 1.0, r.x + r.w - 1.0, r.y + r.h - 1.0);
    let c = |x, y| Paso::Arco { rx: q, ry: q, grande: false, horario: true, x, y };
    let pasos = vec![
        Paso::Mover(x + q, y),
        Paso::Linea(a - q, y),
        c(a, y + q),
        Paso::Linea(a, b - q),
        c(a - q, b),
        Paso::Linea(x + q, b),
        c(x, b - q),
        Paso::Linea(x, y + q),
        c(x + q, y),
        Paso::Cerrar,
    ];
    Trazo::Camino { pasos, relleno: false, grosor: 2.0, color }
}

/// Icono de 24 x 24.
pub(super) fn icono(c: Cual, k: f32, x: f32, y: f32, color: Color) -> Vec<Trazo> {
    let d = match c {
        Cual::Pendientes => "M3 6.5L5 8.5L8.5 4.5M3 16L5 18L8.5 14M12.5 6.5H21M12.5 16H21",
        Cual::Equipo => "M4.5 18.5A9 9 0 1 1 19.5 18.5M12 13.5L16 9",
        Cual::Puertos => {
            "M5 3.5H19A2 2 0 0 1 21 5.5V8.5A2 2 0 0 1 19 10.5H5A2 2 0 0 1 3 8.5V5.5A2 2 0 0 1 5 3.5ZM5 13.5H19A2 2 0 0 1 21 15.5V18.5A2 2 0 0 1 19 20.5H5A2 2 0 0 1 3 18.5V15.5A2 2 0 0 1 5 13.5ZM7 7H7.1M7 17H7.1M11 7H17M11 17H17"
        }
        Cual::Calendario => {
            "M6.5 5H17.5A3 3 0 0 1 20.5 8V17.5A3 3 0 0 1 17.5 20.5H6.5A3 3 0 0 1 3.5 17.5V8A3 3 0 0 1 6.5 5ZM3.5 10H20.5M8 3V6.5M16 3V6.5"
        }
        Cual::Musica => {
            "M9 17.5V5.5L19 3.5V15.5M9 17.5A2.5 2.5 0 1 1 4 17.5A2.5 2.5 0 1 1 9 17.5M19 15.5A2.5 2.5 0 1 1 14 15.5A2.5 2.5 0 1 1 19 15.5"
        }
        Cual::Clima => nuevos::LINEA_CLAROS,
        Cual::Cuenta => "M6 3H18M6 21H18M7.5 3C7.5 9 16.5 15 16.5 21M16.5 3C16.5 9 7.5 15 7.5 21",
        Cual::Limpieza => trabajo::ESCOBA,
        Cual::Proyectos => {
            "M6 8.5V15.5M6 8.5A2.5 2.5 0 1 0 6 3.5A2.5 2.5 0 0 0 6 8.5ZM6 20.5A2.5 2.5 0 1 0 6 15.5A2.5 2.5 0 0 0 6 20.5ZM18 8.5A2.5 2.5 0 1 0 18 3.5A2.5 2.5 0 0 0 18 8.5ZM18 8.5C18 13 6 11 6 15.5"
        }
        Cual::Sonido => trabajo::ALTAVOZ,
        Cual::Bandeja => "M3 13V18A2 2 0 0 0 5 20H19A2 2 0 0 0 21 18V13M3 13H8L9.5 16H14.5L16 13H21M3 13L6 5H18L21 13",
    };
    vec![Trazo::Camino { pasos: camino(d, k, x, y), relleno: false, grosor: 2.0 * k, color }]
}

fn circulo_en(x: f32, y: f32, r: f32) -> Trazo {
    Trazo::Circulo { x, y, r, relleno: true, grosor: 0.0, color: Color::Detalle }
}

fn compacto(c: Cual, nota: bool, caratula: bool, pausa: bool, d: &Datos) -> Escena {
    let (x, y) = (36.0, 44.0);
    let circulo = |r, color| Trazo::Circulo { x, y, r, relleno: true, grosor: 0.0, color };
    let (fondo, tinta) = if nota { (Color::Fijo(PAPEL_NOTA), TINTA_NOTA) } else { (FONDO, Color::Detalle) };
    let mut t = vec![circulo(32.0, BORDE), circulo(31.0, fondo)];
    if c == Cual::Musica && caratula && d.musica.caratula {
        t.push(Trazo::Imagen { r: Rect::new(x - 32.0, y - 32.0, 64.0, 64.0), giro: 0.0, cual: 0 });
        t.push(Trazo::Circulo { x, y, r: 31.5, relleno: false, grosor: 1.0, color: Color::Fijo(0xffffff38) });
    } else {
        t.extend(icono(c, 1.25, x - 15.0, y - 15.0, tinta));
    }
    if c == Cual::Musica && !d.musica.titulo.is_empty() {
        // Con el ratón encima enseña lo que va a hacer, no cómo está
        let sobre = pausa && d.sobre_pausa;
        let r = if sobre { 16.0 } else { 14.0 };
        t.push(circulo_en(62.0, 18.0, r));
        let dibujo = if d.musica.suena != sobre { "M1 0V11L10 5.5Z" } else { "M0 0H3.5V11H0ZM6.5 0H10V11H6.5Z" };
        let k = r / 14.0;
        let pasos = camino(dibujo, k, 62.0 - 5.0 * k, 18.0 - 5.5 * k);
        t.push(Trazo::Camino { pasos, relleno: true, grosor: 0.0, color: Color::Sobre });
    }
    if let Some(n) = insignia(c, d) {
        let w = (n.chars().count() as f32 * 9.5 + 14.0).max(28.0);
        let r = Rect::new(76.0 - w, 4.0, w, 28.0);
        t.push(Trazo::Rect { r, radio: 14.0, color: Color::Detalle });
        t.push(Trazo::Texto {
            x: r.x + w / 2.0,
            y: 23.5,
            alto: 16.0,
            alinear: Alinear::Centro,
            texto: n,
            ancho: w,
            letra: Letra::Semi,
            color: Color::Sobre,
            tachado: false,
        });
    }
    Escena { trazos: t, mascota: None, caja: Rect::new(0.0, 0.0, 80.0, 80.0) }
}

/// Reparte un texto en líneas de `largo` letras como mucho; la última se queda con lo que sobre.
fn lineas(t: &str, largo: usize, maximo: usize) -> Vec<String> {
    let mut v: Vec<String> = vec![String::new()];
    for p in t.split_whitespace() {
        let u = v.last().map_or(0, |u| u.chars().count());
        if u > 0 && u + 1 + p.chars().count() > largo && v.len() < maximo {
            v.push(String::new());
        }
        if let Some(u) = v.last_mut() {
            if !u.is_empty() {
                u.push(' ');
            }
            u.push_str(p);
        }
    }
    v
}

/// Borde y relleno.
pub(super) fn tarjeta(r: Rect, radio: f32, borde: Color, fondo: Color) -> Vec<Trazo> {
    let dentro = Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0);
    vec![Trazo::Rect { r, radio, color: borde }, Trazo::Rect { r: dentro, radio: radio - 1.0, color: fondo }]
}

/// Si tocarlo lo despliega y lo recoge.
pub fn se_despliega(c: Cual, a: &AjusteWidget) -> bool {
    a.compacto || (a.estilo == 3 && c != Cual::Equipo)
}

/// Escena del widget y sus botones. `abierto` solo cuenta en lo que `se_despliega`.
pub fn componer_widget(c: Cual, a: &AjusteWidget, abierto: bool, d: &Datos) -> (Escena, Vec<(Rect, Accion)>) {
    let nota = c == Cual::Pendientes && a.estilo == 1;
    if a.compacto && !abierto {
        let e = match c {
            Cual::Calendario | Cual::Clima | Cual::Cuenta => nuevos::etiqueta(c, d),
            _ => compacto(c, nota, a.caratula, a.pausa, d),
        };
        let pausa = c == Cual::Musica && a.pausa && !d.musica.titulo.is_empty();
        return (
            e,
            if pausa { vec![(Rect::new(46.0, 2.0, 32.0, 32.0), Accion::Musica(Orden::Alternar))] } else { vec![] },
        );
    }
    if let Cual::Calendario | Cual::Musica | Cual::Clima | Cual::Cuenta = c {
        return nuevos::componer(c, a.estilo, abierto, d);
    }
    if let Cual::Limpieza | Cual::Proyectos | Cual::Sonido | Cual::Bandeja = c {
        return trabajo::componer(c, a.estilo, abierto, d);
    }
    let medidas = d.equipo.medidas();
    let n = medidas.len() as f32;
    let ancho = match (c, a.estilo) {
        (Cual::Pendientes, 0) => 330.0,
        (Cual::Pendientes, 1) => 300.0,
        (Cual::Pendientes, 2) => 360.0,
        (Cual::Pendientes, _) => 270.0,
        (Cual::Puertos, 0) => 360.0,
        (Cual::Puertos, 1) => 340.0,
        (Cual::Puertos, 2) => 380.0,
        (Cual::Puertos, _) => 340.0,
        (Cual::Equipo, 0) => 300.0,
        (Cual::Equipo, 1) => 36.0 + n * 104.0,
        (Cual::Equipo, 2) => 333.0,
        _ => 40.0 + n * 146.0 - 22.0,
    };
    let pastilla = a.estilo == 3;
    let terminal = c == Cual::Puertos && a.estilo == 2;
    let p = if nota {
        &NOTA
    } else if terminal {
        &TERMINAL
    } else {
        &OSCURO
    };
    let (mx, my) = if pastilla { (20.0, 14.0) } else { (18.0, 16.0) };
    let mut h = Hoja { t: vec![], z: vec![], x: M + mx, y: M + my, w: ancho - 2.0 * mx, p };
    match (c, a.estilo) {
        (Cual::Pendientes, 0 | 1) => {
            h.titulo("Pendientes", true);
            h.tareas(&d.tareas);
        }
        (Cual::Pendientes, 2) => {
            let hechas = d.tareas.iter().filter(|t| t.hecha).count();
            h.titulo(&format!("{hechas} de {} hechas", d.tareas.len()), true);
            let (x, y) = (h.x, h.y);
            let sig = d.tareas.iter().position(|t| !t.hecha);
            let texto = match sig {
                Some(i) => lineas(&d.tareas[i].texto, 21, 3),
                None if d.tareas.is_empty() => vec!["Nada pendiente".into()],
                None => vec!["Todo hecho".into()],
            };
            let alto = (texto.len() as f32 * 33.0).max(66.0);
            let sangria = if sig.is_some() { 50.0 } else { 0.0 };
            for (i, l) in texto.iter().enumerate() {
                let y = y + (alto - texto.len() as f32 * 33.0) / 2.0 + 25.0 + i as f32 * 33.0;
                h.texto(x + sangria, y, 26.0, Alinear::Izquierda, h.w - sangria, Letra::Fina, Color::Tinta, l);
            }
            if let Some(i) = sig {
                let (cx, cy) = (x + 17.0, y + alto / 2.0);
                h.t.push(Trazo::Circulo { x: cx, y: cy, r: 16.0, relleno: false, grosor: 2.0, color: p.casilla });
                h.z.push((Rect::new(x, y, h.w, alto), Accion::Tarea(i)));
            }
            h.y += alto + 8.0;
            h.barra(hechas as f32 / d.tareas.len().max(1) as f32);
            h.y += 9.0;
        }
        (Cual::Pendientes | Cual::Puertos, 3) => {
            let (x, y, w) = (h.x, h.y, h.w);
            let texto = match (c, d.tareas.iter().filter(|t| !t.hecha).count(), d.puertos.len()) {
                (Cual::Pendientes, 0, _) if d.tareas.is_empty() => "Nada pendiente".into(),
                (Cual::Pendientes, 0, _) => "Todo hecho".into(),
                (Cual::Pendientes, 1, _) => "1 pendiente".into(),
                (Cual::Pendientes, n, _) => format!("{n} pendientes"),
                (_, _, 0) => "Sin servidores".into(),
                (_, _, 1) => "1 servidor".into(),
                (_, _, n) => format!("{n} servidores"),
            };
            h.capsula(c, &texto, abierto, 66.0);
            if abierto && c == Cual::Pendientes {
                h.mas(x + w - 64.0, y);
            }
            if abierto {
                match c {
                    Cual::Pendientes => h.tareas(&d.tareas),
                    _ => h.puertos(&d.puertos, 38.0),
                }
            }
        }
        (Cual::Puertos, 0) => {
            h.titulo("Puertos en uso", false);
            let (x, y) = (h.x + h.w, h.y - 14.0);
            h.texto(x, y, 16.0, Alinear::Derecha, 38.0, Letra::Normal, TENUE, &d.puertos.len().to_string());
            h.puertos(&d.puertos, 38.0);
        }
        (Cual::Puertos, 1) => {
            h.titulo("Puertos en uso", false);
            if d.puertos.is_empty() {
                h.nota_al_pie("Ningún servidor abierto.");
            }
            for (i, p) in d.puertos.iter().enumerate().take(MAX_FILAS) {
                let (w, a) = ((h.w - 8.0) / 2.0, 70.0);
                let r = Rect::new(h.x + (i % 2) as f32 * (w + 8.0), h.y + (i / 2) as f32 * (a + 8.0), w, a);
                h.t.push(Trazo::Rect { r, radio: 12.0, color: Color::Fijo(0xffffff14) });
                let numero = p.puerto.to_string();
                h.texto(r.x + 12.0, r.y + 32.0, 23.0, Alinear::Izquierda, w - 46.0, Letra::Semi, Color::Tinta, &numero);
                h.texto(r.x + 12.0, r.y + 56.0, 16.0, Alinear::Izquierda, w - 24.0, Letra::Normal, TENUE, nombre(p));
                h.cruz(r.x + w - 33.0, r.y + 5.0, p);
                if p.web {
                    h.z.push((r, Accion::AbrirPuerto(p.puerto)));
                }
            }
            if !d.puertos.is_empty() {
                h.y += d.puertos.len().min(MAX_FILAS).div_ceil(2) as f32 * 78.0 - 8.0;
            }
            h.quedan(d.puertos.len());
        }
        (Cual::Puertos, _) => {
            let y = h.y + 21.0;
            h.texto(h.x, y, 16.0, Alinear::Izquierda, 16.0, Letra::Mono, Color::Detalle, ">");
            h.texto(h.x + 24.0, y, 16.0, Alinear::Izquierda, 200.0, Letra::Mono, Color::Tinta, "puertos");
            h.y += 30.0;
            h.puertos(&d.puertos, 30.0);
        }
        (Cual::Equipo, 0) => {
            h.titulo("Equipo", false);
            for (i, (n, v)) in medidas.iter().enumerate() {
                h.y += if i > 0 { 11.0 } else { 0.0 };
                h.medida(n, *v);
                h.y += 31.0;
                h.barra(*v as f32 / 100.0);
                h.y += 7.0;
            }
        }
        (Cual::Equipo, 1) => {
            for (i, (n, v)) in medidas.iter().enumerate() {
                let (x, y) = (h.x + 52.0 + i as f32 * 104.0, h.y + 44.0);
                let aro = |color| Trazo::Circulo { x, y, r: 38.0, relleno: false, grosor: 7.0, color };
                h.t.push(aro(RIEL));
                if *v >= 100 {
                    h.t.push(aro(Color::Detalle));
                } else if *v > 0 {
                    let (s, k) = (*v as f32 / 100.0 * std::f32::consts::TAU).sin_cos();
                    let fin = (x + 38.0 * s, y - 38.0 * k);
                    let arco = Paso::Arco { rx: 38.0, ry: 38.0, grande: *v > 50, horario: true, x: fin.0, y: fin.1 };
                    let pasos = vec![Paso::Mover(x, y - 38.0), arco];
                    h.t.push(Trazo::Camino { pasos, relleno: false, grosor: 7.0, color: Color::Detalle });
                }
                h.texto(x, y + 7.5, 21.0, Alinear::Centro, 60.0, Letra::Normal, Color::Tinta, &v.to_string());
                h.texto(x, y + 65.0, 16.0, Alinear::Centro, 100.0, Letra::Normal, TENUE, n);
            }
            h.y += 114.0;
        }
        (Cual::Equipo, 2) => {
            for (i, (n, v)) in medidas.iter().enumerate() {
                h.y += if i > 0 { 13.0 } else { 0.0 };
                h.medida(n, *v);
                h.y += 31.0;
                let llenas = (*v as usize + 2) / 5;
                for q in 0..20 {
                    let r = Rect::new(h.x + q as f32 * 15.0, h.y, 11.0, 11.0);
                    let color = match q + 1 {
                        u if u == llenas => Color::Detalle,
                        u if u < llenas => Color::Tinta,
                        _ => Color::Fijo(0xffffff16),
                    };
                    h.t.push(Trazo::Rect { r, radio: 2.0, color });
                }
                h.y += 11.0;
            }
        }
        (Cual::Equipo, _) => {
            for (i, (n, v)) in medidas.iter().enumerate() {
                let (x, y) = (h.x + i as f32 * 146.0, h.y + 20.5);
                h.texto(x, y, 18.0, Alinear::Izquierda, 76.0, Letra::Normal, TENUE, n);
                let v = format!("{v} %");
                h.texto(x + 124.0, y, 18.0, Alinear::Derecha, 54.0, Letra::Normal, Color::Tinta, &v);
            }
            h.y += 28.0;
        }
        _ => {}
    }
    let r = Rect::new(M, M, ancho, h.y + my - M);
    let mut t = if nota {
        // Una esquina más redonda, como si se levantara
        let (a, b) = (r.x + r.w, r.y + r.h);
        let c = |q, x, y| Paso::Arco { rx: q, ry: q, grande: false, horario: true, x, y };
        let pasos = vec![
            Paso::Mover(r.x + 6.0, r.y),
            Paso::Linea(a - 6.0, r.y),
            c(6.0, a, r.y + 6.0),
            Paso::Linea(a, b - 26.0),
            c(26.0, a - 26.0, b),
            Paso::Linea(r.x + 6.0, b),
            c(6.0, r.x, b - 6.0),
            Paso::Linea(r.x, r.y + 6.0),
            c(6.0, r.x + 6.0, r.y),
            Paso::Cerrar,
        ];
        vec![Trazo::Camino { pasos, relleno: true, grosor: 0.0, color: Color::Fijo(PAPEL_NOTA) }]
    } else {
        let radio = if pastilla {
            28.0
        } else if terminal {
            12.0
        } else {
            22.0
        };
        let fondo = if terminal { Color::Fijo(0x0a0a0bea) } else { FONDO };
        tarjeta(r, radio, BORDE, fondo)
    };
    t.append(&mut h.t);
    (Escena { trazos: t, mascota: None, caja: Rect::new(0.0, 0.0, r.w + 2.0 * M, r.h + 2.0 * M) }, h.z)
}
