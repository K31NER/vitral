//! Dibujo independiente de la ventana: el reloj lo pinta con Direct2D y el panel lo pasa a SVG.
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Rect { x, y, w, h }
    }
    pub fn contiene(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    pub fn toca(&self, o: &Rect) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color {
    Tinta,
    Detalle,
    /// Claro u oscuro, el que mejor se lea encima del de detalle.
    Sobre,
    /// 0xRRGGBBAA
    Fijo(u32),
}

pub const TINTA: u32 = 0xf3f1ec;
pub const TEXTO: u32 = 0xd0cec9;

impl Color {
    /// 0xRRGGBBAA, con el color de detalle elegido por el usuario (0xRRGGBB).
    pub fn rgba(self, detalle: u32) -> u32 {
        match self {
            Color::Tinta => TINTA << 8 | 0xff,
            Color::Detalle => detalle << 8 | 0xff,
            Color::Sobre if luz(detalle) > 0.18 => 0x14110fff,
            Color::Sobre => 0xffffffff,
            Color::Fijo(c) => c,
        }
    }
}

/// Luminancia relativa, de 0 a 1.
pub fn luz(c: u32) -> f32 {
    let v = |d: u32| {
        let v = (c >> d & 0xff) as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * v(16) + 0.7152 * v(8) + 0.0722 * v(0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Letra {
    Fina,
    Normal,
    Media,
    Semi,
    Mono,
    Nota,
}

impl Letra {
    pub fn familia(self) -> &'static str {
        match self {
            Letra::Mono => "Consolas",
            Letra::Nota => "Segoe Print",
            _ => "Segoe UI Variable Text",
        }
    }
    pub fn peso(self) -> i32 {
        match self {
            Letra::Fina => 300,
            Letra::Media => 500,
            Letra::Semi => 600,
            _ => 400,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paso {
    Mover(f32, f32),
    Linea(f32, f32),
    Arco { rx: f32, ry: f32, grande: bool, horario: bool, x: f32, y: f32 },
    Curva { x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32 },
    Cerrar,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Alinear {
    Izquierda,
    Centro,
    Derecha,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Trazo {
    Rect {
        r: Rect,
        radio: f32,
        color: Color,
    },
    Circulo {
        x: f32,
        y: f32,
        r: f32,
        relleno: bool,
        grosor: f32,
        color: Color,
    },
    Camino {
        pasos: Vec<Paso>,
        relleno: bool,
        grosor: f32,
        color: Color,
    },
    /// `y` es la línea base. Con `ancho` mayor que 0, lo que no cabe acaba en puntos suspensivos.
    Texto {
        x: f32,
        y: f32,
        alto: f32,
        alinear: Alinear,
        texto: String,
        ancho: f32,
        letra: Letra,
        color: Color,
        tachado: bool,
    },
    /// De `de` a `a` (0xRRGGBBAA), de arriba a la izquierda a abajo a la derecha.
    Degradado {
        r: Rect,
        radio: f32,
        de: u32,
        a: u32,
    },
    /// Imagen número `cual` de las que lleve la ventana, girada `giro` grados desde el centro de su base.
    Imagen {
        r: Rect,
        giro: f32,
        cual: usize,
    },
}

/// Los pies de la mascota: sus trazos se dibujan alrededor de (0, 0), hacia arriba.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SitioMascota {
    pub x: f32,
    pub y: f32,
    pub giro: f32,
    pub escala: f32,
}

impl SitioMascota {
    /// Punto intermedio entre dos sitios, con `t` de 0 a 1 y salida y llegada suaves.
    pub fn entre(a: Self, b: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        if t == 1.0 {
            return b;
        }
        let t = t * t * (3.0 - 2.0 * t);
        let giro = (b.giro - a.giro + 180.0).rem_euclid(360.0) - 180.0;
        SitioMascota {
            x: a.x + (b.x - a.x) * t,
            y: a.y + (b.y - a.y) * t,
            giro: a.giro + giro * t,
            escala: a.escala + (b.escala - a.escala) * t,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Escena {
    pub trazos: Vec<Trazo>,
    pub mascota: Option<SitioMascota>,
    /// Tamaño de la ventana; no cambia con la hora, para que el reloj no baile.
    pub caja: Rect,
}

/// Lee el atributo `d` de un SVG (M, L, H, V, A, C y Z en mayúscula), escalado y desplazado.
pub(crate) fn camino(d: &str, k: f32, dx: f32, dy: f32) -> Vec<Paso> {
    let mut pasos = Vec::new();
    let (mut cx, mut cy) = (0.0, 0.0);
    let mut resto = d;
    while let Some(letra) = resto.chars().next() {
        let fin = resto[1..].find(|c: char| c.is_ascii_alphabetic()).map_or(resto.len(), |i| i + 1);
        let n: Vec<f32> = resto[1..fin].split_whitespace().filter_map(|v| v.parse().ok()).collect();
        resto = &resto[fin..];
        match letra {
            'H' => cx = n[0],
            'V' => cy = n[0],
            'Z' => {}
            _ => (cx, cy) = (n[n.len() - 2], n[n.len() - 1]),
        }
        let (x, y) = (dx + cx * k, dy + cy * k);
        pasos.push(match letra {
            'M' => Paso::Mover(x, y),
            'A' => Paso::Arco { rx: n[0] * k, ry: n[1] * k, grande: n[3] != 0.0, horario: n[4] != 0.0, x, y },
            'C' => Paso::Curva { x1: dx + n[0] * k, y1: dy + n[1] * k, x2: dx + n[2] * k, y2: dy + n[3] * k, x, y },
            'Z' => Paso::Cerrar,
            _ => Paso::Linea(x, y),
        });
    }
    pasos
}

fn trazos_svg(s: &mut String, trazos: &[Trazo], detalle: u32) {
    let pinta = |c: Color| {
        let v = c.rgba(detalle);
        (format!("#{:06x}", v >> 8), (v & 0xff) as f32 / 255.0)
    };
    let estilo = |relleno: bool, grosor: f32, c: Color| {
        let (c, a) = pinta(c);
        if relleno {
            format!(r#"fill="{c}" fill-opacity="{a}" fill-rule="evenodd""#)
        } else {
            format!(
                r#"fill="none" stroke="{c}" stroke-opacity="{a}" stroke-width="{grosor}" stroke-linecap="round" stroke-linejoin="round""#
            )
        }
    };
    for t in trazos {
        let _ = match t {
            Trazo::Rect { r, radio, color } => write!(
                s,
                r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{radio}" {}/>"#,
                r.x,
                r.y,
                r.w,
                r.h,
                estilo(true, 0.0, *color)
            ),
            Trazo::Circulo { x, y, r, relleno, grosor, color } => {
                write!(s, r#"<circle cx="{x}" cy="{y}" r="{r}" {}/>"#, estilo(*relleno, *grosor, *color))
            }
            Trazo::Camino { pasos, relleno, grosor, color } => {
                let d: String = pasos
                    .iter()
                    .map(|p| match *p {
                        Paso::Mover(x, y) => format!("M{x} {y}"),
                        Paso::Linea(x, y) => format!("L{x} {y}"),
                        Paso::Arco { rx, ry, grande, horario, x, y } => {
                            format!("A{rx} {ry} 0 {} {} {x} {y}", grande as u8, horario as u8)
                        }
                        Paso::Curva { x1, y1, x2, y2, x, y } => format!("C{x1} {y1} {x2} {y2} {x} {y}"),
                        Paso::Cerrar => "Z".into(),
                    })
                    .collect();
                write!(s, r#"<path d="{d}" {}/>"#, estilo(*relleno, *grosor, *color))
            }
            Trazo::Texto { x, y, alto, alinear, texto, ancho, letra, color, tachado } => {
                let ancla = match alinear {
                    Alinear::Izquierda => "start",
                    Alinear::Centro => "middle",
                    Alinear::Derecha => "end",
                };
                // Aquí no se puede medir: se recorta a ojo
                let caben = (ancho / (alto * 0.5)) as usize;
                let texto = if *ancho > 0.0 && texto.chars().count() > caben + 1 {
                    texto.chars().take(caben).collect::<String>() + "…"
                } else {
                    texto.clone()
                };
                let raya = if *tachado { r#" text-decoration="line-through""# } else { "" };
                let texto = texto.replace('&', "&amp;").replace('<', "&lt;");
                write!(
                    s,
                    r##"<text x="{x}" y="{y}" font-size="{alto}" text-anchor="{ancla}" font-family="{}" font-weight="{}"{raya} {}>{texto}</text>"##,
                    if letra.familia().starts_with("Segoe UI") { "Segoe UI" } else { letra.familia() },
                    letra.peso(),
                    estilo(true, 0.0, *color)
                )
            }
            Trazo::Degradado { r, radio, de, a } => {
                let id = s.len();
                write!(
                    s,
                    r##"<linearGradient id="g{id}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#{:06x}"/><stop offset="1" stop-color="#{:06x}"/></linearGradient><rect x="{}" y="{}" width="{}" height="{}" rx="{radio}" fill="url(#g{id})"/>"##,
                    de >> 8,
                    a >> 8,
                    r.x,
                    r.y,
                    r.w,
                    r.h
                )
            }
            // En las miniaturas del panel, una carpeta genérica
            Trazo::Imagen { r, giro, .. } => write!(
                s,
                r##"<g transform="translate({} {}) rotate({giro}) scale({})"><path d="M-27 -48V-8H27V-42H0L-6 -48Z" fill="#e0a526"/><path d="M-27 -36H27V-6H-27Z" fill="#ffd45e"/></g>"##,
                r.x + r.w / 2.0,
                r.y + r.h,
                r.w / 60.0
            ),
        };
    }
}

pub fn a_svg(e: &Escena, detalle: u32, mascota: &[Trazo]) -> String {
    let c = e.caja;
    let mut s = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}">"#, c.x, c.y, c.w, c.h);
    trazos_svg(&mut s, &e.trazos, detalle);
    if let Some(m) = e.mascota {
        let _ = write!(s, r#"<g transform="translate({} {}) rotate({}) scale({})">"#, m.x, m.y, m.giro, m.escala);
        trazos_svg(&mut s, mascota, detalle);
        s.push_str("</g>");
    }
    s.push_str("</svg>");
    s
}
