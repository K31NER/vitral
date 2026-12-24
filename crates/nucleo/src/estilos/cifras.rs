//! Cifras finas dibujadas a línea, de 100 de alto.
use crate::{Color, Trazo, escena::camino};

const CIFRAS: [(f32, f32, &str); 10] = [
    (60.0, 30.0, "M30 2A28 28 0 0 1 58 30V70A28 28 0 0 1 2 70V30A28 28 0 0 1 30 2Z"),
    (34.0, 28.0, "M4 20L30 2V98"),
    (60.0, 30.0, "M4 30A26 27 0 0 1 56 30C56 52 4 68 4 98H56"),
    (60.0, 30.0, "M6 2H54L29 40A28.5 29 0 1 1 3 78"),
    (62.0, 42.0, "M44 98V2L2 70H60"),
    (60.0, 30.0, "M52 2H13L8 45A28 28 0 1 1 4 82"),
    (60.0, 30.0, "M42 2L7 55M30 42A28 28 0 1 1 30 98A28 28 0 1 1 30 42Z"),
    (58.0, 29.0, "M4 2H56L20 98"),
    (60.0, 30.0, "M30 2A21 21 0 1 1 30 44A21 21 0 1 1 30 2ZM30 44A27 27 0 1 1 30 98A27 27 0 1 1 30 44Z"),
    (60.0, 30.0, "M18 98L53 45M30 2A28 28 0 1 1 30 58A28 28 0 1 1 30 2Z"),
];
const HUECO: f32 = 20.0;
const DOS_PUNTOS: f32 = 6.0;

/// Trazos de la hora y la x del centro superior de cada cifra. `x` es el borde derecho, o el centro si `centrado`.
pub fn cifras(texto: &str, x: f32, y: f32, alto: f32, grosor: f32, centrado: bool) -> (Vec<Trazo>, Vec<f32>) {
    let k = alto / 100.0;
    let cifra = |c: char| c.to_digit(10).map(|d| CIFRAS[d as usize]);
    let ancho: f32 = texto.chars().map(|c| cifra(c).map_or(DOS_PUNTOS, |c| c.0) + HUECO).sum::<f32>() - HUECO;
    let mut cx = if centrado { x - ancho * k / 2.0 } else { x - ancho * k };
    let (mut trazos, mut cimas) = (Vec::new(), Vec::new());
    for c in texto.chars() {
        if let Some((w, cima, d)) = cifra(c) {
            trazos.push(Trazo::Camino { pasos: camino(d, k, cx, y), relleno: false, grosor, color: Color::Tinta });
            cimas.push(cx + cima * k);
            cx += (w + HUECO) * k;
        } else {
            for py in [34.0, 70.0] {
                trazos.push(Trazo::Circulo {
                    x: cx + 3.0 * k,
                    y: y + py * k,
                    r: 4.5 * k,
                    relleno: true,
                    grosor: 0.0,
                    color: Color::Detalle,
                });
            }
            cx += (DOS_PUNTOS + HUECO) * k;
        }
    }
    (trazos, cimas)
}
