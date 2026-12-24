use super::{DERECHA, cifras::cifras, fecha};
use crate::{Alinear, Color, Escena, Momento, Rect, SitioMascota, Trazo};

/// La mascota recorre 60 marcas: va en las horas pares y vuelve en las impares.
pub fn escena(m: &Momento, hora: &str) -> Escena {
    const X0: f32 = 1290.0;
    let marca = |i: u8| X0 + i as f32 * 480.0 / 59.0;
    let vuelve = m.hora % 2 == 1;
    let p = if vuelve { 59 - m.minuto } else { m.minuto };
    let (mut trazos, _) = cifras(hora, DERECHA, 58.0, 150.0, 4.0, false);
    for i in 0..60 {
        let pasada = if vuelve { i >= p } else { i <= p };
        trazos.push(Trazo::Rect {
            r: Rect::new(marca(i) - 1.0, 286.0, 2.0, if i % 5 == 0 || i == 59 { 16.0 } else { 9.0 }),
            radio: 0.0,
            color: if pasada { Color::Detalle } else { Color::Fijo(0x6b6964ff) },
        });
    }
    trazos.push(fecha(DERECHA, 336.0, 24.0, Alinear::Derecha, m.fecha_larga()));
    Escena {
        trazos,
        mascota: Some(SitioMascota { x: marca(p), y: 284.0, giro: 0.0, escala: 5.0 }),
        caja: Rect::new(1246.0, 42.0, 594.0, 306.0),
    }
}
