use super::{DERECHA, fecha};
use crate::{Alinear, Color, Escena, Momento, Rect, SitioMascota, Trazo};

/// Cada cifra, 7 filas de 5 celdas.
const CIFRAS: [&str; 10] = [
    "01110100011000110001100011000101110",
    "00100011000010000100001000010001110",
    "01110100010000100010001000100011111",
    "11110000010000101110000010000111110",
    "00010001100101010010111110001000010",
    "11111100001111000001000011000101110",
    "01110100001000011110100011000101110",
    "11111000010001000100010000100001000",
    "01110100011000101110100011000101110",
    "01110100011000101111000010000101110",
];
const PASO: f32 = 17.0;

pub fn escena(m: &Momento, hora: &str) -> Escena {
    let columnas: i32 = hora.chars().map(|c| if c == ':' { 2 } else { 6 }).sum::<i32>() - 1;
    let x0 = DERECHA - columnas as f32 * PASO;
    let mut trazos = Vec::new();
    let mut col = 0;
    let mut celda = |x: usize, y: usize, color| {
        let r = Rect::new(x0 + x as f32 * PASO, 64.0 + y as f32 * PASO, 13.0, 13.0);
        trazos.push(Trazo::Rect { r, radio: 2.0, color });
    };
    for c in hora.chars() {
        if let Some(d) = c.to_digit(10) {
            for (i, b) in CIFRAS[d as usize].bytes().enumerate() {
                celda(col + i % 5, i / 5, if b == b'1' { Color::Tinta } else { Color::Fijo(0xffffff12) });
            }
            col += 6;
        } else {
            celda(col, 2, Color::Detalle);
            celda(col, 4, Color::Detalle);
            col += 2;
        }
    }
    trazos.push(fecha(DERECHA - 130.0, 252.0, 24.0, Alinear::Derecha, m.fecha_larga()));
    Escena {
        trazos,
        mascota: Some(SitioMascota { x: DERECHA - 72.0, y: 260.0, giro: 0.0, escala: 6.0 }),
        caja: Rect::new(1240.0, 48.0, 550.0, 224.0),
    }
}
