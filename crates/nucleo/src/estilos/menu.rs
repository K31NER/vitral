//! El menú del clic derecho: cabecera, opciones con su icono e interruptores.
use super::aviso::{BOTON, escena, logo, texto};
use super::widget::{M, TENUE, icono};
use crate::{Alinear, Color, Cual, Escena, Letra, Rect, Trazo, escena::camino};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconoMenu {
    Estilo,
    Compacto,
    Ajustes,
    Candado,
    Ver,
    Ocultar,
    Mas,
    Deshacer,
    Salir,
}

impl IconoMenu {
    pub const TODOS: [IconoMenu; 9] = [
        Self::Estilo,
        Self::Compacto,
        Self::Ajustes,
        Self::Candado,
        Self::Ver,
        Self::Ocultar,
        Self::Mas,
        Self::Deshacer,
        Self::Salir,
    ];
    fn linea(self) -> &'static str {
        match self {
            Self::Estilo => "M4 9A8 8 0 0 1 18 6L20 8M20 4V8H16M20 15A8 8 0 0 1 6 18L4 16M4 20V16H8",
            Self::Compacto => {
                "M20 12A8 8 0 1 1 4 12A8 8 0 1 1 20 12M14.5 12A2.5 2.5 0 1 1 9.5 12A2.5 2.5 0 1 1 14.5 12"
            }
            Self::Ajustes => {
                "M4 7H13.5M18.5 7H20M4 17H5.5M10.5 17H20M18.5 7A2.5 2.5 0 1 1 13.5 7A2.5 2.5 0 1 1 18.5 7M10.5 17A2.5 2.5 0 1 1 5.5 17A2.5 2.5 0 1 1 10.5 17"
            }
            Self::Candado => {
                "M7.5 11H16.5A2.5 2.5 0 0 1 19 13.5V17.5A2.5 2.5 0 0 1 16.5 20H7.5A2.5 2.5 0 0 1 5 17.5V13.5A2.5 2.5 0 0 1 7.5 11ZM8 11V8A4 4 0 0 1 16 8V11"
            }
            Self::Ver => {
                "M3 12C3 12 6.5 6 12 6C17.5 6 21 12 21 12C21 12 17.5 18 12 18C6.5 18 3 12 3 12ZM14.5 12A2.5 2.5 0 1 1 9.5 12A2.5 2.5 0 1 1 14.5 12"
            }
            Self::Ocultar => "M3 12C3 12 6.5 6 12 6C17.5 6 21 12 21 12C21 12 17.5 18 12 18C6.5 18 3 12 3 12ZM4 4L20 20",
            Self::Mas => "M12 5V19M5 12H19",
            Self::Deshacer => "M4 4H10V10H4ZM14 4H20V10H14ZM4 14H10V20H4ZM14 14H20V20H14Z",
            Self::Salir => "M12 4V12M7 6.5A8 8 0 1 0 17 6.5",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cabecera {
    Vitral,
    Reloj,
    Grupo,
    Otro(Cual),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Opcion {
    pub icono: IconoMenu,
    pub texto: String,
    pub nota: &'static str,
    /// Con algo, la opción es un interruptor.
    pub marcado: Option<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    pub cabecera: Cabecera,
    pub titulo: String,
    pub nota: String,
    /// Nada es una línea de separación.
    pub opciones: Vec<Option<Opcion>>,
}

fn linea(d: &str, k: f32, x: f32, y: f32, grosor: f32, color: Color) -> Trazo {
    Trazo::Camino { pasos: camino(d, k, x, y), relleno: false, grosor, color }
}

fn dibujo(c: Cabecera, x: f32, y: f32) -> Vec<Trazo> {
    let fondo = Trazo::Rect { r: Rect::new(x, y, 38.0, 38.0), radio: 11.0, color: Color::Fijo(0xffffff12) };
    let k = 22.0 / 24.0;
    let (ix, iy) = (x + 8.0, y + 8.0);
    let mut t = vec![fondo];
    match c {
        Cabecera::Vitral => return logo(x, y, 38.0),
        Cabecera::Otro(c) => t.extend(icono(c, k, ix, iy, Color::Detalle)),
        Cabecera::Reloj => {
            let d = "M20.5 12A8.5 8.5 0 1 1 3.5 12A8.5 8.5 0 1 1 20.5 12M12 7V12L15.5 14";
            t.push(linea(d, k, ix, iy, 1.8, Color::Detalle));
        }
        Cabecera::Grupo => {
            let cara = |r, color| Trazo::Rect { r, radio: 2.5, color: Color::Fijo(color) };
            t.push(cara(Rect::new(x + 8.0, y + 10.0, 11.0, 10.0), 0xe0a526ff));
            t.push(cara(Rect::new(x + 8.0, y + 13.0, 22.0, 16.0), 0xffd05cff));
        }
    }
    t
}

/// Devuelve también la zona de cada opción, sin contar los separadores. `sobre` es la elegida.
pub fn componer_menu(m: &Menu, sobre: Option<usize>) -> (Escena, Vec<Rect>) {
    const ANCHO: f32 = 296.0;
    let (x, w) = (M + 8.0, ANCHO - 16.0);
    let izquierda =
        |x, y, alto, ancho, letra, color, t: &str| texto(x, y, alto, Alinear::Izquierda, ancho, letra, color, t);
    let mut t = dibujo(m.cabecera, x + 10.0, M + 16.0);
    let (tx, tw) = (x + 60.0, w - 70.0);
    let base = if m.nota.is_empty() { 40.5 } else { 31.0 };
    t.push(izquierda(tx, M + base, 16.0, tw, Letra::Semi, Color::Tinta, &m.titulo));
    if !m.nota.is_empty() {
        t.push(izquierda(tx, M + 50.0, 14.0, tw, Letra::Normal, TENUE, &m.nota));
    }
    let mut y = M + 66.0;
    let mut zonas: Vec<Rect> = vec![];
    for o in &m.opciones {
        let Some(o) = o else {
            t.push(Trazo::Rect { r: Rect::new(x, y + 5.0, w, 1.0), radio: 0.0, color: Color::Fijo(0xffffff1c) });
            y += 11.0;
            continue;
        };
        let r = Rect::new(x, y, w, if o.nota.is_empty() { 40.0 } else { 48.0 });
        let elegida = sobre == Some(zonas.len());
        if elegida {
            t.push(Trazo::Rect { r, radio: 11.0, color: BOTON });
        }
        let medio = y + r.h / 2.0;
        let color = if elegida { Color::Detalle } else { TENUE };
        t.push(linea(o.icono.linea(), 20.0 / 24.0, x + 10.0, medio - 10.0, 1.5, color));
        let ancho = w - 52.0 - if o.marcado.is_some() { 50.0 } else { 0.0 };
        let base = if o.nota.is_empty() { medio + 5.5 } else { medio - 2.0 };
        t.push(izquierda(x + 42.0, base, 16.0, ancho, Letra::Normal, Color::Tinta, &o.texto));
        if !o.nota.is_empty() {
            t.push(izquierda(x + 42.0, medio + 15.0, 13.0, ancho, Letra::Normal, TENUE, o.nota));
        }
        if let Some(si) = o.marcado {
            let s = Rect::new(x + w - 48.0, medio - 11.0, 38.0, 22.0);
            let color = if si { Color::Detalle } else { Color::Fijo(0x5a595eff) };
            t.push(Trazo::Rect { r: s, radio: 11.0, color });
            let bola = Rect::new(s.x + if si { 19.0 } else { 3.0 }, s.y + 3.0, 16.0, 16.0);
            t.push(Trazo::Rect { r: bola, radio: 8.0, color: Color::Fijo(0xffffffff) });
        }
        zonas.push(r);
        y += r.h;
    }
    (escena(Rect::new(M, M, ANCHO, y + 8.0 - M), 18.0, t), zonas)
}
