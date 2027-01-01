//! Limpieza, Proyectos, Sonido y Bandeja.
use super::{nuevos::arco, widget::*};
use crate::{
    Alinear, Borra, Canal, Color, Cual, Datos, Escena, Lenguaje, Letra, Paso, Proyecto, Rect, Resto, Trazo,
    escena::camino, hace, tamano, trabajo::TIRADOR,
};
use Alinear::{Centro, Derecha, Izquierda};

/// Dibujos a línea de 24 x 24.
pub(super) const ESCOBA: &str = "M14 3L11 11M6.5 11H16.5L18.5 20.5H4.5ZM9 20V16.5M13.5 20V16.5";
pub(super) const ALTAVOZ: &str = "M4 9.5V14.5H7.5L12 18.5V5.5L7.5 9.5ZM15.5 9A4 4 0 0 1 15.5 15M18 6A8 8 0 0 1 18 18";
const MUDO: &str = "M4 9.5V14.5H7.5L12 18.5V5.5L7.5 9.5ZM16 9.5L21 14.5M21 9.5L16 14.5";
const IMAGEN: &str = "M4 5H20V19H4ZM4 16L9 11L13 15L16 12L20 16M15.5 9H15.6";
const PAQUETE: &str = "M4 8H20V20H4ZM3 4H21V8H3ZM10 12H14";
pub(super) const CARPETA: &str = "M3.5 6.5A1.5 1.5 0 0 1 5 5H9.5L11.5 7.5H19A1.5 1.5 0 0 1 20.5 9V17.5A1.5 1.5 0 0 1 19 19H5A1.5 1.5 0 0 1 3.5 17.5Z";
const DOCUMENTO: &str = "M6 3H14L19 8V21H6ZM14 3V8H19M9 13H16M9 17H14";

const ANCHO: f32 = 340.0;
const FILA: f32 = 42.0;
/// Filas que se enseñan como mucho.
const FILAS: usize = 8;
/// Casillas del Cajón, con la de soltar.
const CASILLAS: usize = 12;
const COLUMNAS: usize = 6;
const FICHA: Color = Color::Fijo(0xffffff14);
const PUNTOS: Color = Color::Fijo(0xffffff50);

/// Lo que ocupa un texto, a ojo y de sobra.
fn ancho_de(t: &str, alto: f32) -> f32 {
    t.chars().count() as f32 * alto * 0.57
}

fn girar(pasos: Vec<Paso>, cx: f32, cy: f32, grados: f32) -> Vec<Paso> {
    let (s, c) = grados.to_radians().sin_cos();
    let g = |x: f32, y: f32| (cx + (x - cx) * c - (y - cy) * s, cy + (x - cx) * s + (y - cy) * c);
    let uno = |p| match p {
        Paso::Mover(x, y) => {
            let (x, y) = g(x, y);
            Paso::Mover(x, y)
        }
        Paso::Linea(x, y) => {
            let (x, y) = g(x, y);
            Paso::Linea(x, y)
        }
        Paso::Arco { rx, ry, grande, horario, x, y } => {
            let (x, y) = g(x, y);
            Paso::Arco { rx, ry, grande, horario, x, y }
        }
        Paso::Curva { x1, y1, x2, y2, x, y } => {
            let ((x1, y1), (x2, y2), (x, y)) = (g(x1, y1), g(x2, y2), g(x, y));
            Paso::Curva { x1, y1, x2, y2, x, y }
        }
        Paso::Cerrar => Paso::Cerrar,
    };
    pasos.into_iter().map(uno).collect()
}

/// Contorno redondeado a rayas.
fn rayas(r: Rect, q: f32, color: Color) -> Trazo {
    let mut pasos = vec![];
    let mut lado = |x0: f32, y0: f32, x1: f32, y1: f32| {
        let largo = (x1 - x0).abs() + (y1 - y0).abs();
        let n = (largo / 11.0).round().max(1.0);
        let (dx, dy) = ((x1 - x0) / n, (y1 - y0) / n);
        for i in 0..n as usize {
            let i = i as f32;
            pasos.push(Paso::Mover(x0 + dx * (i + 0.25), y0 + dy * (i + 0.25)));
            pasos.push(Paso::Linea(x0 + dx * (i + 0.75), y0 + dy * (i + 0.75)));
        }
    };
    let (a, b, c, d) = (r.x + 1.0, r.y + 1.0, r.x + r.w - 1.0, r.y + r.h - 1.0);
    lado(a + q, b, c - q, b);
    lado(c, b + q, c, d - q);
    lado(c - q, d, a + q, d);
    lado(a, d - q, a, b + q);
    // De cada esquina, el trozo del medio
    for (cx, cy, g) in [(c - q, b + q, -45.0f32), (c - q, d - q, 45.0), (a + q, d - q, 135.0), (a + q, b + q, 225.0)] {
        let p = |g: f32| (cx + q * g.to_radians().cos(), cy + q * g.to_radians().sin());
        let ((x0, y0), (x, y)) = (p(g - 22.0), p(g + 22.0));
        pasos.push(Paso::Mover(x0, y0));
        pasos.push(Paso::Arco { rx: q, ry: q, grande: false, horario: true, x, y });
    }
    Trazo::Camino { pasos, relleno: false, grosor: 2.0, color }
}

/// El icono del lenguaje, de un solo color y 24 x 24.
fn logo(l: Lenguaje, x: f32, y: f32) -> Vec<Trazo> {
    let color = Color::Detalle;
    let linea = |d, grosor| Trazo::Camino { pasos: camino(d, 1.0, x, y), relleno: false, grosor, color };
    match l {
        Lenguaje::Rust => {
            let mut dientes = vec![];
            for i in 0..14 {
                let (s, c) = (i as f32 * std::f32::consts::TAU / 14.0).sin_cos();
                dientes.push(Paso::Mover(x + 12.0 + 9.4 * c, y + 12.0 + 9.4 * s));
                dientes.push(Paso::Linea(x + 12.0 + 10.4 * c, y + 12.0 + 10.4 * s));
            }
            vec![
                Trazo::Camino { pasos: dientes, relleno: false, grosor: 2.0, color },
                Trazo::Circulo { x: x + 12.0, y: y + 12.0, r: 8.2, relleno: false, grosor: 2.0, color },
                linea("M9 16V8H13A2.3 2.3 0 0 1 13 12.6H9M12.6 12.6L15.4 16", 1.9),
            ]
        }
        Lenguaje::JavaScript => vec![
            marco(Rect::new(x + 1.0, y + 1.0, 22.0, 22.0), 4.0, color),
            linea(
                "M10.3 10.5V16.3A1.9 1.9 0 0 1 6.7 17M17.8 11.9C16.9 10.1 13.6 10.4 13.7 12.4C13.8 14.3 18 13.8 18 16C18 18.1 14.3 18.2 13.3 16.3",
                1.8,
            ),
        ],
        Lenguaje::Python => {
            let d = "M12 1.5C8.3 1.5 7.5 2.9 7.5 4.6V7H12.3V8H5C2.8 8 1.5 9.7 1.5 12.2C1.5 14.7 2.8 16.3 4.6 16.3H6.4V13.9C6.4 12.2 7.8 11 9.4 11H14.3C15.7 11 16.6 9.9 16.6 8.6V4.6C16.6 2.6 15 1.5 12 1.5ZM9.8 3.3A0.95 0.95 0 1 1 9.8 5.2A0.95 0.95 0 0 1 9.8 3.3Z";
            let una = camino(d, 1.0, x, y);
            let otra = girar(una.clone(), x + 12.0, y + 12.0, 180.0);
            [una, otra].map(|pasos| Trazo::Camino { pasos, relleno: true, grosor: 0.0, color }).into()
        }
    }
}

fn nombre_archivo(ruta: &str) -> &str {
    ruta.trim_end_matches('\\').rsplit('\\').next().unwrap_or(ruta)
}
fn dibujo_archivo(ruta: &str) -> &'static str {
    let n = nombre_archivo(ruta).to_lowercase();
    match n.rsplit_once('.').map(|p| p.1) {
        Some("png" | "jpg" | "jpeg" | "webp" | "svg" | "gif" | "bmp" | "ico") => IMAGEN,
        Some("zip" | "rar" | "7z" | "exe" | "msi" | "gz" | "tar") => PAQUETE,
        None => CARPETA,
        _ => DOCUMENTO,
    }
}
fn contar(n: usize, uno: &str, varios: &str) -> String {
    if n == 1 { format!("1 {uno}") } else { format!("{n} {varios}") }
}

impl Hoja<'_> {
    fn izquierda(&mut self, x: f32, y: f32, ancho: f32, color: Color, t: &str) {
        let (letra, alto) = (self.p.letra, self.p.alto);
        self.texto(x, y, alto, Izquierda, ancho.max(1.0), letra, color, t);
    }
    /// Título y, a la derecha, algo que se puede pulsar o solo leer.
    fn cabecera(&mut self, t: &str, otro: &str, a: Option<Accion>) {
        let y = self.y;
        self.titulo(t, false);
        if !otro.is_empty() {
            let w = ancho_de(otro, 16.0) + 4.0;
            let color = if a.is_some() { Color::Tinta } else { TENUE };
            self.texto(self.x + self.w, y + 20.0, 16.0, Derecha, w, Letra::Normal, color, otro);
            if let Some(a) = a {
                self.z.push((Rect::new(self.x + self.w - w, y, w, 30.0), a));
            }
        }
    }
    fn enlace(&mut self, t: &str, a: Accion) {
        let r = Rect::new(self.x, self.y, ancho_de(t, 18.0), 38.0);
        self.nota_al_pie(t);
        self.z.push((r, a));
    }
    fn resto(&mut self, n: usize, maximo: usize) {
        if n > maximo {
            self.nota_al_pie(&format!("y {} más", n - maximo));
        }
    }
    fn pastilla(&mut self, r: Rect, t: &str, principal: bool, a: Option<Accion>) {
        let (fondo, tinta) =
            if principal { (Color::Detalle, Color::Sobre) } else { (Color::Fijo(0xffffff1f), Color::Tinta) };
        self.t.push(Trazo::Rect { r, radio: 9.0, color: fondo });
        let letra = if principal { Letra::Semi } else { Letra::Normal };
        self.texto(r.x + r.w / 2.0, r.y + r.h / 2.0 + 5.5, 16.0, Centro, r.w - 8.0, letra, tinta, t);
        if let Some(a) = a {
            self.z.push((r, a));
        }
    }
    fn pregunta(&mut self, t: &str) {
        let (x, y, w) = (self.x, self.y, self.w);
        self.izquierda(x, y + 27.0, w - 134.0, Color::Tinta, t);
        self.pastilla(Rect::new(x + w - 126.0, y + 5.0, 76.0, 32.0), "Borrar", true, Some(Accion::BorrarSi));
        self.pastilla(Rect::new(x + w - 44.0, y + 5.0, 44.0, 32.0), "No", false, Some(Accion::BorrarNo));
        self.y += FILA;
    }

    fn restos(&mut self, d: &Datos, barras: bool) {
        if d.restos.is_empty() && d.limpiando.is_none() {
            self.nota_al_pie("Nada que limpiar.");
        }
        let mayor = d.restos.iter().map(|r| r.bytes).max().unwrap_or(0).max(1);
        for (i, r) in d.restos.iter().enumerate().take(FILAS) {
            if d.borra == Some(Borra::Uno(i)) && r.bytes > 0 && d.limpiando.is_none() {
                self.pregunta(&format!("¿Borrar {}?", tamano(r.bytes)));
            } else {
                self.fila_resto(i, r, d.limpiando.is_none());
            }
            if barras {
                self.barra(r.bytes as f32 / mayor as f32);
                self.y += 13.0;
            }
        }
        self.resto(d.restos.len(), FILAS);
    }
    fn fila_resto(&mut self, i: usize, r: &Resto, libre: bool) {
        let (x, y, fin) = (self.x, self.y, self.x + self.w);
        self.t.extend(logo(r.lenguaje, x, y + 9.0));
        self.izquierda(x + 34.0, y + 27.0, self.w - 34.0 - 112.0, Color::Tinta, &r.nombre);
        if libre {
            let w = (38.0 + ancho_de(&r.nombre, 18.0)).min(self.w - 112.0);
            self.z.push((Rect::new(x, y, w, FILA), Accion::VerResto(i)));
        }
        let (t, color) = if r.bytes > 0 { (tamano(r.bytes), Color::Detalle) } else { ("limpio".to_string(), TENUE) };
        self.texto(fin - 36.0, y + 27.0, 16.0, Derecha, 72.0, Letra::Normal, color, &t);
        if r.bytes > 0 {
            self.linea(ESCOBA, 1.0, fin - 26.0, y + 9.0, 1.8, if libre { Color::Tinta } else { TENUE });
            if libre {
                self.z.push((Rect::new(fin - 32.0, y, 32.0, FILA), Accion::Borrar(Borra::Uno(i))));
            }
        }
        self.y += FILA;
    }

    fn proyectos(&mut self, d: &Datos, alto: f32) {
        if d.proyectos.is_empty() {
            self.nota_al_pie("Ningún repositorio todavía.");
        }
        let terminal = self.p.letra == Letra::Mono;
        for (i, p) in d.proyectos.iter().enumerate().take(FILAS) {
            let (x, base, fin) = (self.x, self.y + alto / 2.0 + 6.0, self.x + self.w);
            let (cambios, hueco) = match p.cambios {
                0 if terminal => ("ok".into(), 54.0),
                n if terminal => (format!("+{n}"), 54.0),
                _ => (cambios(p), 98.0),
            };
            let ancho = if terminal { 124.0 } else { (ancho_de(&p.nombre, 18.0) + 10.0).min(132.0) };
            self.izquierda(x, base, ancho, Color::Tinta, &p.nombre);
            let letra = self.p.letra;
            let sobra = fin - hueco - x - ancho - 10.0;
            self.texto(x + ancho + 10.0, base, 16.0, Izquierda, sobra.max(1.0), letra, TENUE, &p.rama);
            let color = if p.cambios > 0 { Color::Detalle } else { TENUE };
            self.texto(fin, base, 16.0, Derecha, hueco - 6.0, letra, color, &cambios);
            self.z.push((Rect::new(x, self.y, self.w, alto), Accion::Proyecto(i)));
            self.y += alto;
            if d.proyecto == Some(i) {
                let w = (self.w - 12.0) / 3.0;
                let botones = [("Editor", Ir::Editor), ("Terminal", Ir::Terminal), ("Carpeta", Ir::Carpeta)];
                for (q, (t, ir)) in botones.into_iter().enumerate() {
                    let r = Rect::new(x + q as f32 * (w + 6.0), self.y + 2.0, w, 34.0);
                    self.pastilla(r, t, false, Some(Accion::Ir(i, ir)));
                }
                self.y += 44.0;
            }
        }
        self.resto(d.proyectos.len(), FILAS);
    }

    fn deslizador(&mut self, r: Rect, canal: usize, c: &Canal, de_pie: bool) {
        let parte = c.volumen.min(100) as f32 / 100.0;
        let (ancho, t) = (7.0, TIRADOR);
        let color = if c.mudo { Color::Fijo(0xffffff50) } else { Color::Detalle };
        let (riel, lleno, px, py) = if de_pie {
            let (x, h) = (r.x + (r.w - ancho) / 2.0, r.h - 2.0 * t);
            let y = r.y + t + h * (1.0 - parte);
            (Rect::new(x, r.y + t, ancho, h), Rect::new(x, y, ancho, h * parte), r.x + r.w / 2.0, y)
        } else {
            let (y, w) = (r.y + (r.h - ancho) / 2.0, r.w - 2.0 * t);
            (
                Rect::new(r.x + t, y, w, ancho),
                Rect::new(r.x + t, y, w * parte, ancho),
                r.x + t + w * parte,
                r.y + r.h / 2.0,
            )
        };
        self.t.push(Trazo::Rect { r: riel, radio: ancho / 2.0, color: RIEL });
        if parte > 0.0 {
            self.t.push(Trazo::Rect { r: lleno, radio: (ancho / 2.0).min(lleno.h.min(lleno.w) / 2.0), color });
        }
        let tinta = if c.mudo { TENUE } else { Color::Tinta };
        self.t.push(Trazo::Circulo { x: px, y: py, r: t, relleno: true, grosor: 0.0, color: tinta });
        self.z.push((r, Accion::Volumen { canal, de_pie }));
    }
    fn mudo(&mut self, x: f32, y: f32, i: usize, c: &Canal) {
        let (d, color) = if c.mudo { (MUDO, TENUE) } else { (ALTAVOZ, Color::Tinta) };
        self.linea(d, 1.0, x + 4.0, y + 4.0, 1.8, color);
        self.z.push((Rect::new(x, y, 32.0, 32.0), Accion::Silenciar(i)));
    }
    fn sonido(&mut self, d: &Datos) {
        let s = &d.sonido;
        for (i, c) in s.canales.iter().enumerate().take(FILAS) {
            let (x, y, fin) = (self.x, self.y, self.x + self.w);
            let tinta = if c.mudo { TENUE } else { Color::Tinta };
            self.mudo(x - 4.0, y + 5.0, i, c);
            self.izquierda(x + 36.0, y + 27.0, 88.0, tinta, &c.nombre);
            self.deslizador(Rect::new(x + 128.0, y + 3.0, self.w - 168.0, 36.0), i, c, false);
            self.texto(fin, y + 27.0, 16.0, Derecha, 34.0, Letra::Normal, TENUE, &c.volumen.to_string());
            self.y += FILA;
        }
        self.resto(s.canales.len(), FILAS);
        if s.canales.is_empty() {
            self.nota_al_pie("Ninguna salida de audio.");
        } else if s.salidas.len() > 1 {
            self.y += 6.0;
            let w = (self.w - 8.0) / 2.0;
            for (i, t) in s.salidas.iter().enumerate().take(6) {
                let r = Rect::new(self.x + (i % 2) as f32 * (w + 8.0), self.y + (i / 2) as f32 * 42.0, w, 34.0);
                self.pastilla(r, t, i == s.salida, (i != s.salida).then_some(Accion::Salida(i)));
            }
            self.y += s.salidas.len().min(6).div_ceil(2) as f32 * 42.0 - 8.0;
        }
    }

    fn zona(&mut self, soltando: bool) {
        let r = Rect::new(self.x, self.y + 4.0, self.w, 52.0);
        let color = if soltando { Color::Detalle } else { PUNTOS };
        self.t.push(rayas(r, 12.0, color));
        let tinta = if soltando { Color::Tinta } else { TENUE };
        self.texto(r.x + r.w / 2.0, r.y + 31.5, 16.0, Centro, r.w - 20.0, Letra::Normal, tinta, "Suelta archivos aquí");
        self.y += 58.0;
    }
    fn archivos(&mut self, d: &Datos) {
        for (i, a) in d.bandeja.iter().enumerate().take(FILAS) {
            let (x, y, fin) = (self.x, self.y, self.x + self.w);
            self.linea(dibujo_archivo(a), 1.0, x, y + 9.0, 1.8, Color::Detalle);
            self.izquierda(x + 34.0, y + 27.0, self.w - 70.0, Color::Tinta, nombre_archivo(a));
            self.linea(CRUZ, 1.0, fin - 28.0, y + 7.0, 1.6, Color::Tinta);
            self.z.push((Rect::new(fin - 32.0, y, 32.0, FILA), Accion::QuitarArchivo(i)));
            self.z.push((Rect::new(x, y, self.w - 32.0, FILA), Accion::Archivo(i)));
            self.y += FILA;
        }
        self.resto(d.bandeja.len(), FILAS);
        self.zona(d.soltando);
    }
}

fn cambios(p: &Proyecto) -> String {
    if p.cambios == 0 { "al día".into() } else { contar(p.cambios, "cambio", "cambios") }
}

/// Un papel girado, con su dibujo.
fn papel(h: &mut Hoja, cx: f32, cy: f32, giro: f32, dibujo: Option<&str>) {
    let r = Rect::new(cx - 58.0, cy - 66.0, 116.0, 132.0);
    let Some(d) = dibujo else {
        return h.t.push(rayas(r, 12.0, PUNTOS));
    };
    for (r, color) in
        [(r, Color::Fijo(0x00000040)), (Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), Color::Fijo(0xf3f1ecff))]
    {
        let Trazo::Camino { pasos, .. } = marco(r, 12.0, color) else { return };
        h.t.push(Trazo::Camino { pasos: girar(pasos, cx, cy, giro), relleno: true, grosor: 0.0, color });
    }
    let pasos = girar(camino(d, 1.9, cx - 22.8, cy - 22.8), cx, cy, giro);
    h.t.push(Trazo::Camino { pasos, relleno: false, grosor: 3.2, color: Color::Fijo(0x8a4a34ff) });
}

pub(super) fn componer(c: Cual, estilo: u8, abierto: bool, d: &Datos) -> (Escena, Vec<(Rect, Accion)>) {
    let columnas = d.sonido.canales.len().min(COLUMNAS);
    let ancho = match (c, estilo) {
        (Cual::Sonido, 1) => 36.0 + 81.0 * columnas.max(3) as f32,
        (Cual::Sonido | Cual::Bandeja, 2) => 230.0,
        (Cual::Sonido | Cual::Proyectos, 3) if !abierto => 300.0,
        (_, 3) if !abierto => 270.0,
        _ => ANCHO,
    };
    let terminal = c == Cual::Proyectos && estilo == 2;
    let capsula = estilo == 3;
    let (mx, my) = if capsula { (20.0, 14.0) } else { (18.0, 16.0) };
    let p = if terminal { &TERMINAL } else { &OSCURO };
    let mut h = Hoja { t: vec![], z: vec![], x: M + mx, y: M + my, w: ancho - 2.0 * mx, p };
    let suma: u64 = d.restos.iter().map(|r| r.bytes).sum();
    let medir = d.limpiando.map_or(("Medir otra vez", Some(Accion::Medir)), |t| (t, None));
    let vaciar = if d.bandeja.is_empty() { ("", None) } else { ("Vaciar", Some(Accion::Vaciar)) };
    match (c, estilo) {
        (Cual::Limpieza, 0) => {
            h.cabecera("Limpieza", medir.0, medir.1);
            h.restos(d, false);
        }
        (Cual::Limpieza, 1) => {
            h.cabecera("Puedes recuperar", medir.0, medir.1);
            let (x, y, w) = (h.x, h.y, h.w);
            if suma == 0 {
                h.texto(x, y + 36.0, 30.0, Izquierda, w, Letra::Fina, Color::Tinta, "Todo limpio");
                h.y += 54.0;
            } else {
                h.texto(x, y + 46.0, 46.0, Izquierda, w, Letra::Fina, Color::Tinta, &tamano(suma));
                h.y += 66.0;
                let sucios: Vec<_> = d.restos.iter().enumerate().filter(|(_, r)| r.bytes > 0).collect();
                let n = sucios.len().min(3);
                let hueco = w / n as f32;
                for (i, (cual, r)) in sucios.into_iter().take(n).enumerate() {
                    let x = x + i as f32 * hueco;
                    h.t.extend(logo(r.lenguaje, x, h.y));
                    h.texto(x + 30.0, h.y + 17.5, 16.0, Izquierda, hueco - 36.0, Letra::Normal, TENUE, &r.nombre);
                    if d.limpiando.is_none() {
                        let w = (34.0 + ancho_de(&r.nombre, 16.0)).min(hueco - 4.0);
                        h.z.push((Rect::new(x, h.y - 6.0, w, 36.0), Accion::VerResto(cual)));
                    }
                }
                h.y += 40.0;
                if d.borra == Some(Borra::Todo) && d.limpiando.is_none() {
                    h.pregunta("¿Borrar todo?");
                } else {
                    let a = d.limpiando.is_none().then_some(Accion::Borrar(Borra::Todo));
                    h.pastilla(Rect::new(x, h.y, w, FILA), "Limpiar todo", a.is_some(), a);
                    h.y += FILA;
                }
            }
        }
        (Cual::Limpieza, 2) => {
            h.cabecera("Limpieza", &if suma > 0 { tamano(suma) } else { String::new() }, None);
            h.restos(d, true);
            match medir {
                (t, Some(a)) => h.enlace(t, a),
                (t, None) => h.nota_al_pie(t),
            }
        }
        (Cual::Limpieza, _) => {
            let t = match d.limpiando {
                Some(t) => t.into(),
                None if suma > 0 => format!("{} por limpiar", tamano(suma)),
                None => "Todo limpio".into(),
            };
            h.capsula(c, &t, abierto, 30.0);
            if abierto {
                h.restos(d, false);
                if let (t, Some(a)) = medir {
                    h.enlace(t, a);
                }
            }
        }

        (Cual::Proyectos, 0) => {
            h.titulo("Proyectos", false);
            h.proyectos(d, FILA);
        }
        (Cual::Proyectos, 1) => match d.proyectos.len() {
            0 => {
                h.titulo("Proyectos", false);
                h.proyectos(d, FILA);
            }
            n => {
                let i = d.retomar % n;
                let p = &d.proyectos[i];
                let cuando = hace(p.minutos);
                let t = if i == 0 { format!("Lo último, {cuando}") } else { format!("Tocado {cuando}") };
                h.cabecera(&t, if n > 1 { "Otro" } else { "" }, (n > 1).then_some(Accion::Otro));
                let (x, y, w) = (h.x, h.y, h.w);
                h.texto(x, y + 32.0, 30.0, Izquierda, w, Letra::Fina, Color::Tinta, &p.nombre);
                h.texto(x, y + 62.0, 16.0, Izquierda, w - 112.0, Letra::Normal, TENUE, &format!("Rama {}", p.rama));
                let color = if p.cambios > 0 { Color::Detalle } else { TENUE };
                h.texto(x + w, y + 62.0, 16.0, Derecha, 106.0, Letra::Normal, color, &cambios(p));
                h.pastilla(
                    Rect::new(x, y + 80.0, w, FILA),
                    "Seguir en el editor",
                    true,
                    Some(Accion::Ir(i, Ir::Editor)),
                );
                h.y += 122.0;
            }
        },
        (Cual::Proyectos, 2) => {
            let y = h.y + 21.0;
            h.texto(h.x, y, 16.0, Izquierda, 16.0, Letra::Mono, Color::Detalle, ">");
            h.texto(h.x + 24.0, y, 16.0, Izquierda, 200.0, Letra::Mono, Color::Tinta, "proyectos");
            h.y += 30.0;
            h.proyectos(d, 32.0);
        }
        (Cual::Proyectos, _) => {
            let t = match d.proyectos.iter().filter(|p| p.cambios > 0).count() {
                0 => "Todo al día".into(),
                n => contar(n, "proyecto a medias", "proyectos a medias"),
            };
            h.capsula(c, &t, abierto, 30.0);
            if abierto {
                h.proyectos(d, FILA);
            }
        }

        (Cual::Sonido, _) if d.sonido.canales.is_empty() && !capsula => {
            h.titulo("Sonido", false);
            h.nota_al_pie(if ancho < 300.0 { "Sin salida de audio." } else { "Ninguna salida de audio." });
        }
        (Cual::Sonido, 0) => {
            h.titulo("Sonido", false);
            h.sonido(d);
        }
        (Cual::Sonido, 1) => {
            h.titulo("Sonido", false);
            let w = h.w / columnas.max(1) as f32;
            for (i, c) in d.sonido.canales.iter().enumerate().take(columnas) {
                let (x, y) = (h.x + (i as f32 + 0.5) * w, h.y);
                let tinta = if c.mudo { TENUE } else { Color::Tinta };
                h.texto(x, y + 16.0, 16.0, Centro, w - 4.0, Letra::Normal, TENUE, &c.volumen.to_string());
                h.deslizador(Rect::new(x - 18.0, y + 24.0, 36.0, 148.0), i, c, true);
                h.mudo(x - 16.0, y + 176.0, i, c);
                h.texto(x, y + 226.0, 16.0, Centro, w - 6.0, Letra::Normal, tinta, &c.nombre);
            }
            h.y += 232.0;
        }
        (Cual::Sonido, 2) => {
            let c = &d.sonido.canales[0];
            let (x, y) = (h.x + h.w / 2.0, h.y + 75.0);
            h.t.push(Trazo::Circulo { x, y, r: 68.0, relleno: false, grosor: 9.0, color: RIEL });
            if c.volumen > 0 && !c.mudo {
                h.t.push(arco(x, y, 68.0, c.volumen as f32 / 100.0, 9.0));
            }
            let tinta = if c.mudo { TENUE } else { Color::Tinta };
            h.texto(x, y + 15.5, 44.0, Centro, 110.0, Letra::Fina, tinta, &c.volumen.to_string());
            let (x, y, w) = (h.x, h.y + 160.0, h.w);
            h.boton("M8 14H20", x, y, Accion::Subir(-5));
            let s = &d.sonido;
            if let Some(t) = s.salidas.get(s.salida) {
                h.texto(x + w / 2.0, y + 19.5, 16.0, Centro, w - 68.0, Letra::Normal, TENUE, t);
                if s.salidas.len() > 1 {
                    let a = Accion::Salida((s.salida + 1) % s.salidas.len());
                    h.z.push((Rect::new(x + 32.0, y, w - 64.0, 28.0), a));
                }
            }
            h.boton(MAS, x + w - 28.0, y, Accion::Subir(5));
            h.y += 188.0;
        }
        (Cual::Sonido, _) => match d.sonido.canales.first() {
            Some(k) if !abierto => {
                let (x, y, w) = (h.x, h.y, h.w);
                h.capsula(c, "", false, 30.0);
                h.deslizador(Rect::new(x + 34.0, y - 4.0, w - 106.0, 36.0), 0, k, false);
                h.texto(x + w - 32.0, y + 20.0, 16.0, Derecha, 34.0, Letra::Normal, TENUE, &k.volumen.to_string());
            }
            k => {
                h.capsula(c, if k.is_some() { "Sonido" } else { "Sin sonido" }, abierto, 30.0);
                if abierto {
                    h.sonido(d);
                }
            }
        },

        (_, 0) => {
            h.cabecera("Bandeja", vaciar.0, vaciar.1);
            h.archivos(d);
        }
        (_, 1) => {
            h.cabecera("Bandeja", vaciar.0, vaciar.1);
            let (w, alto) = ((h.w - 16.0) / 3.0, 92.0);
            let n = d.bandeja.len().min(CASILLAS - 1);
            let sitio =
                |i: usize| Rect::new(M + mx + (i % 3) as f32 * (w + 8.0), h.y + (i / 3) as f32 * (alto + 8.0), w, alto);
            let sitios: Vec<Rect> = (0..=n).map(sitio).collect();
            for (i, a) in d.bandeja.iter().enumerate().take(n) {
                let r = sitios[i];
                let sobre = d.sobre_ficha == Some(i);
                h.t.push(Trazo::Rect { r, radio: 12.0, color: if sobre { Color::Fijo(0xffffff26) } else { FICHA } });
                h.linea(dibujo_archivo(a), 1.16, r.x + w / 2.0 - 14.0, r.y + 18.0, 1.9, Color::Detalle);
                let t = nombre_archivo(a);
                h.texto(r.x + w / 2.0, r.y + 73.0, 16.0, Centro, w - 12.0, Letra::Normal, Color::Tinta, t);
                let x = Rect::new(r.x + w - 30.0, r.y + 2.0, 28.0, 28.0);
                if sobre {
                    h.linea(CRUZ, 1.0, x.x, x.y, 1.6, Color::Tinta);
                }
                h.z.push((x, Accion::QuitarArchivo(i)));
                h.z.push((r, Accion::Archivo(i)));
            }
            let r = sitios[n];
            h.t.push(rayas(r, 12.0, if d.soltando { Color::Detalle } else { PUNTOS }));
            let tinta = if d.soltando { Color::Tinta } else { TENUE };
            h.texto(r.x + w / 2.0, r.y + 51.5, 16.0, Centro, w - 12.0, Letra::Normal, tinta, "Soltar");
            h.y += (n / 3 + 1) as f32 * (alto + 8.0) - 8.0;
            h.resto(d.bandeja.len(), n);
        }
        (_, 2) => {
            let (x, y) = (h.x + h.w / 2.0, h.y + 82.0);
            let ultimos = &d.bandeja[d.bandeja.len().saturating_sub(3)..];
            if ultimos.is_empty() {
                papel(&mut h, x, y, 0.0, None);
            }
            for (i, a) in ultimos.iter().enumerate() {
                papel(&mut h, x, y, (i as f32 + 1.0 - ultimos.len() as f32) * -7.0, Some(dibujo_archivo(a)));
            }
            if !ultimos.is_empty() {
                h.z.push((Rect::new(x - 72.0, y - 78.0, 144.0, 156.0), Accion::Archivos));
            }
            let t = match d.bandeja.len() {
                0 => "Suelta archivos aquí".into(),
                n => contar(n, "archivo", "archivos"),
            };
            h.texto(x, h.y + 190.0, 18.0, Centro, h.w, Letra::Normal, Color::Tinta, &t);
            h.y += 196.0;
        }
        _ => {
            let t = match d.bandeja.len() {
                _ if d.soltando => "Suéltalo aquí".into(),
                0 => "Bandeja vacía".into(),
                n => contar(n, "archivo", "archivos"),
            };
            h.capsula(c, &t, abierto, 30.0);
            if abierto {
                h.archivos(d);
                if let (t, Some(a)) = vaciar {
                    h.enlace(t, a);
                }
            }
        }
    }
    let r = Rect::new(M, M, ancho, h.y + my - M);
    let suelta = c == Cual::Bandeja && d.soltando;
    let mut t = match (c, estilo) {
        // Casi transparente: por donde no hay nada pintado, Windows deja pasar lo que se suelta
        (Cual::Bandeja, 2) => tarjeta(r, 20.0, Color::Fijo(0x00000002), Color::Fijo(0x00000002)),
        (_, 2) if terminal => tarjeta(r, 12.0, BORDE, Color::Fijo(0x0a0a0bea)),
        _ => tarjeta(r, if capsula { 28.0 } else { 22.0 }, if suelta { Color::Detalle } else { BORDE }, FONDO),
    };
    if suelta && estilo == 2 {
        t.push(rayas(r, 20.0, Color::Detalle));
    }
    t.append(&mut h.t);
    (Escena { trazos: t, mascota: None, caja: Rect::new(0.0, 0.0, r.w + 2.0 * M, r.h + 2.0 * M) }, h.z)
}
