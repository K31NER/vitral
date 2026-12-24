use super::{cifras::cifras, fecha};
use crate::{Alinear, Color, Escena, Momento, Paso, Rect, SitioMascota, Trazo};

/// La mascota rodea un anillo y marca el minuto; el punto interior marca la hora.
pub fn escena(m: &Momento, hora: &str) -> Escena {
    const X: f32 = 1590.0;
    const Y: f32 = 250.0;
    const R: f32 = 160.0;
    let minuto = m.minuto as f32 * 6.0;
    let en = |grados: f32, r: f32| {
        let (s, c) = grados.to_radians().sin_cos();
        (X + r * s, Y - r * c)
    };
    let anillo = Color::Fijo(0x4b4a47ff);
    let mut trazos = vec![Trazo::Circulo { x: X, y: Y, r: R, relleno: false, grosor: 2.0, color: anillo }];
    if m.minuto > 0 {
        let (x, y) = en(minuto, R);
        trazos.push(Trazo::Camino {
            pasos: vec![Paso::Mover(X, Y - R), Paso::Arco { rx: R, ry: R, grande: m.minuto > 30, horario: true, x, y }],
            relleno: false,
            grosor: 4.0,
            color: Color::Detalle,
        });
    }
    let (hx, hy) = en((m.hora % 12) as f32 * 30.0 + m.minuto as f32 / 2.0, R - 18.0);
    trazos.push(Trazo::Circulo { x: hx, y: hy, r: 6.0, relleno: true, grosor: 0.0, color: Color::Tinta });
    trazos.extend(cifras(hora, X, Y - 52.0, 80.0, 3.0, true).0);
    trazos.push(fecha(X, Y + 66.0, 20.0, Alinear::Centro, m.fecha_corta()));
    let (x, y) = en(minuto, R + 3.0);
    Escena {
        trazos,
        mascota: Some(SitioMascota { x, y, giro: minuto, escala: 4.0 }),
        caja: Rect::new(X - 226.0, Y - 226.0, 452.0, 452.0),
    }
}
