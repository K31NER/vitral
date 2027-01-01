//! Cómo se abre y se cierra algo: una funda redondeada que crece de un sitio a otro.
use crate::{Color, Escena, Paso, Rect, Trazo};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Movimiento {
    #[default]
    Rebote,
    Suave,
    Fundido,
}
impl Movimiento {
    pub const TODOS: [Movimiento; 3] = [Movimiento::Rebote, Movimiento::Suave, Movimiento::Fundido];
}

/// Rectángulo y radio de sus esquinas.
pub type Forma = (Rect, f32);

/// Lo que se ve en un instante.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cuadro {
    pub r: Rect,
    pub radio: f32,
    /// Escala del contenido grande, pegado a la esquina de arriba a la izquierda de `r`.
    pub k: f32,
    /// Opacidad de la funda, del contenido grande y del pequeño.
    pub funda: f32,
    pub grande: f32,
    pub chico: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Vuelo {
    de: Forma,
    a: Forma,
    ancho: f32,
    abre: bool,
    como: Movimiento,
    /// Opacidad del contenido grande al empezar.
    desde: f32,
}

/// Sobra que da el rebote, en partes de lo que crece.
const REBOTE: f32 = 0.07;

fn entre(a: f32, b: f32, t: f32) -> f32 {
    if t == 1.0 { b } else { a + (b - a) * t }
}
fn entre_rect(a: Rect, b: Rect, t: f32) -> Rect {
    Rect::new(entre(a.x, b.x, t), entre(a.y, b.y, t), entre(a.w, b.w, t), entre(a.h, b.h, t))
}

/// La `cubic-bezier` de CSS.
fn curva(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let b = |a: f32, c: f32, t: f32| 3.0 * a * t * (1.0 - t) * (1.0 - t) + 3.0 * c * t * t * (1.0 - t) + t * t * t;
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..18 {
        let m = (lo + hi) / 2.0;
        if b(x1, x2, m) < x { lo = m } else { hi = m }
    }
    b(y1, y2, (lo + hi) / 2.0)
}

impl Vuelo {
    pub fn nuevo(chico: Forma, grande: Forma, abre: bool, como: Movimiento) -> Self {
        let (de, a) = if abre { (chico, grande) } else { (grande, chico) };
        Vuelo { de, a, ancho: grande.0.w, abre, como, desde: if abre { 0.0 } else { 1.0 } }
    }
    /// Otro que sale de donde está este a los `ms`.
    pub fn vuelta(&self, ms: f32, chico: Forma, grande: Forma, abre: bool) -> Self {
        let q = self.cuadro(ms);
        let v = Self::nuevo(chico, grande, abre, self.como);
        if self.como == Movimiento::Fundido {
            return Vuelo { desde: q.grande, ..v };
        }
        Vuelo { de: (q.r, q.radio), desde: q.grande, ..v }
    }
    /// En milisegundos.
    pub fn dura(&self) -> f32 {
        match (self.como, self.abre) {
            (Movimiento::Fundido, _) => 160.0,
            (_, false) => 220.0,
            (Movimiento::Rebote, _) => 420.0,
            (Movimiento::Suave, _) => 300.0,
        }
    }
    pub fn cuadro(&self, ms: f32) -> Cuadro {
        let t = (ms / self.dura()).clamp(0.0, 1.0);
        let sale = |t: f32| curva(0.0, 0.0, 0.58, 1.0, t.clamp(0.0, 1.0));
        let fin = if self.abre { 1.0 } else { 0.0 };
        if self.como == Movimiento::Fundido {
            let grande = entre(self.desde, fin, sale(t));
            let (r, radio) = if self.abre { self.a } else { self.de };
            let k = 0.94 + 0.06 * grande;
            let (w, h) = (r.w * k, r.h * k);
            let r = if grande == 1.0 { r } else { Rect::new(r.x + (r.w - w) / 2.0, r.y + (r.h - h) / 2.0, w, h) };
            return Cuadro { r, radio, k, funda: grande, grande, chico: 1.0 - grande };
        }
        let s = match (self.abre, self.como) {
            _ if t >= 1.0 => 1.0,
            _ if t <= 0.0 => 0.0,
            (false, _) => curva(0.4, 0.0, 0.2, 1.0, t),
            (_, Movimiento::Rebote) => 1.0 - (-6.5 * t).exp() * ((7.5 * t).cos() + 0.87 * (7.5 * t).sin()),
            _ => curva(0.16, 1.0, 0.3, 1.0, t),
        };
        let r = entre_rect(self.de.0, self.a.0, s);
        let (grande, chico) = if self.abre {
            (entre(self.desde, fin, sale((t - 0.12) / 0.45)), 1.0 - (t / 0.4).min(1.0))
        } else {
            (entre(self.desde, fin, sale(t / 0.55)), ((t - 0.55) / 0.4).clamp(0.0, 1.0))
        };
        let radio = entre(self.de.1, self.a.1, s).max(0.0);
        Cuadro { r, radio, k: (r.w / self.ancho).min(1.0), funda: 1.0, grande, chico }
    }
    /// Todo el sitio por el que pasa.
    pub fn caja(&self) -> Rect {
        let (a, b) = (self.de.0, self.a.0);
        let m = if self.abre && self.como == Movimiento::Rebote { REBOTE } else { 0.0 };
        let borde = |a: f32, b: f32| (a.min(b) - (a - b).abs() * m, a.max(b) + (a - b).abs() * m);
        let ((x0, _), (y0, _)) = (borde(a.x, b.x), borde(a.y, b.y));
        // La esquina y el tamaño rebotan a la vez
        let ((_, x1), (_, y1)) = (borde(a.x + a.w, b.x + b.w), borde(a.y + a.h, b.y + b.h));
        Rect::new(x0.floor() - 1.0, y0.floor() - 1.0, (x1 - x0).ceil() + 3.0, (y1 - y0).ceil() + 3.0)
    }
}

pub struct Funda {
    pub r: Rect,
    pub radio: f32,
    /// Con cuántos trazos empieza la escena que son solo fondo.
    pub trazos: usize,
}

/// El fondo con el que empieza una escena: borde y relleno, o una sola pieza.
pub fn funda(e: &Escena) -> Option<Funda> {
    match &e.trazos[..] {
        [Trazo::Rect { r, radio, .. }, Trazo::Rect { r: d, .. } | Trazo::Degradado { r: d, .. }, ..]
            if d.x == r.x + 1.0 && d.w == r.w - 2.0 =>
        {
            Some(Funda { r: *r, radio: *radio, trazos: 2 })
        }
        [Trazo::Circulo { x, y, r, .. }, Trazo::Circulo { r: d, .. }, ..] if *d == r - 1.0 => {
            Some(Funda { r: Rect::new(x - r, y - r, 2.0 * r, 2.0 * r), radio: *r, trazos: 2 })
        }
        // El papel de una nota
        [Trazo::Camino { relleno: true, .. }, ..] => {
            let c = e.caja;
            Some(Funda { r: Rect::new(c.x + 4.0, c.y + 4.0, c.w - 8.0, c.h - 8.0), radio: 6.0, trazos: 1 })
        }
        _ => None,
    }
}

/// Algo compacto con las esquinas de `radio`; con `REDONDO` se queda como está.
pub fn con_bordes(mut e: Escena, radio: u8) -> Escena {
    let Some(f) = funda(&e).filter(|f| f32::from(radio) < f.radio) else { return e };
    for t in &mut e.trazos {
        match *t {
            Trazo::Circulo { x, y, r, relleno, grosor, color } if r > f.radio - 1.5 => {
                // Lo que se mete hacia dentro cada trazo se le quita a su esquina
                let q = (f32::from(radio) - (f.radio - r)).max(0.0);
                let d = Rect::new(x - r, y - r, 2.0 * r, 2.0 * r);
                *t = if relleno {
                    Trazo::Rect { r: d, radio: q, color }
                } else {
                    Trazo::Camino { pasos: marco(d, q), relleno, grosor, color }
                };
            }
            _ => {}
        }
    }
    for (t, menos) in e.trazos.iter_mut().zip([0.0, 1.0]) {
        if let Trazo::Rect { radio: q, .. } = t {
            *q = (f32::from(radio) - menos).max(0.0);
        }
    }
    e
}
/// El contorno de un rectángulo con las esquinas de `q`.
fn marco(r: Rect, q: f32) -> Vec<Paso> {
    let (x, y, x2, y2) = (r.x, r.y, r.x + r.w, r.y + r.h);
    let arco = |x, y| Paso::Arco { rx: q, ry: q, grande: false, horario: true, x, y };
    let mut p = vec![Paso::Mover(x + q, y)];
    for (linea, esquina) in
        [((x2 - q, y), (x2, y + q)), ((x2, y2 - q), (x2 - q, y2)), ((x + q, y2), (x, y2 - q)), ((x, y + q), (x + q, y))]
    {
        p.push(Paso::Linea(linea.0, linea.1));
        if q > 0.0 {
            p.push(arco(esquina.0, esquina.1));
        }
    }
    p.push(Paso::Cerrar);
    p
}

/// El mismo fondo con otra forma. `borde` es lo que mide la línea de fuera.
pub fn vestir(e: &Escena, r: Rect, radio: f32, borde: f32) -> Vec<Trazo> {
    let dentro = Rect::new(r.x + borde, r.y + borde, (r.w - 2.0 * borde).max(0.0), (r.h - 2.0 * borde).max(0.0));
    let q = (radio - borde).max(0.0);
    let color = |t: Option<&Trazo>| match t {
        Some(Trazo::Rect { color, .. } | Trazo::Circulo { color, .. } | Trazo::Camino { color, .. }) => *color,
        _ => Color::Fijo(0),
    };
    match funda(e).map_or(0, |f| f.trazos) {
        0 => vec![],
        1 => vec![Trazo::Rect { r, radio, color: color(e.trazos.first()) }],
        _ => vec![
            Trazo::Rect { r, radio, color: color(e.trazos.first()) },
            match e.trazos[1] {
                Trazo::Degradado { de, a, .. } => Trazo::Degradado { r: dentro, radio: q, de, a },
                _ => Trazo::Rect { r: dentro, radio: q, color: color(e.trazos.get(1)) },
            },
        ],
    }
}
