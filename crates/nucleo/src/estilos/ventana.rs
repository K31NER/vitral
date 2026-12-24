use super::{cifras::cifras, fecha};
use crate::{Alinear, Color, Escena, Momento, Rect, SitioMascota, Trazo, escena::camino};

/// Un paisaje en una cápsula: sol o luna según la hora y la mascota por el suelo.
pub fn escena(m: &Momento, hora: &str) -> Escena {
    let t = m.hora as f32 * 60.0 + m.minuto as f32;
    let dia = (360.0..1080.0).contains(&t);
    let u = if dia { (t - 360.0) / 720.0 } else { ((t + 360.0) % 1440.0) / 720.0 };
    let (x, y) = (1510.0 + u * 220.0, 178.0 - (u * std::f32::consts::PI).sin() * 88.0);
    let capsula = Rect::new(1210.0, 58.0, 560.0, 190.0);
    let dentro = Rect::new(1211.5, 59.5, 557.0, 187.0);
    let mut trazos = vec![
        Trazo::Rect { r: capsula, radio: 34.0, color: Color::Fijo(0x4b4a47ff) },
        Trazo::Rect { r: dentro, radio: 32.5, color: Color::Fijo(0x0d0d0fff) },
    ];
    trazos.extend(cifras(hora, 1470.0, 104.0, 68.0, 3.0, false).0);
    trazos.push(fecha(1470.0, 222.0, 19.0, Alinear::Derecha, m.fecha_corta()));
    if dia {
        trazos.push(Trazo::Circulo { x, y, r: 13.0, relleno: true, grosor: 0.0, color: Color::Fijo(0xf0bd5aff) });
    } else {
        for (ex, ey) in [(1530., 96.), (1575., 120.), (1622., 88.), (1668., 130.), (1716., 98.), (1740., 140.)] {
            trazos.push(Trazo::Rect { r: Rect::new(ex, ey, 3.0, 3.0), radio: 0.0, color: Color::Fijo(0xcfd8eaff) });
        }
        trazos.push(Trazo::Camino {
            pasos: camino("M3 -13A13 13 0 1 0 13 5A10.5 10.5 0 0 1 3 -13Z", 1.0, x, y),
            relleno: true,
            grosor: 0.0,
            color: Color::Fijo(0xdfe6f3ff),
        });
    }
    trazos.push(Trazo::Rect { r: Rect::new(1510.0, 216.0, 228.0, 2.0), radio: 0.0, color: Color::Detalle });
    Escena {
        trazos,
        mascota: Some(SitioMascota { x: 1535.0 + t / 1440.0 * 165.0, y: 216.0, giro: 0.0, escala: 3.4 }),
        caja: Rect::new(1204.0, 52.0, 572.0, 202.0),
    }
}
