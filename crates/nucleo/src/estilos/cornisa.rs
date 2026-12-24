use super::{DERECHA, cifras::cifras, fecha};
use crate::{Alinear, Escena, Momento, Rect, SitioMascota};

/// Números enormes; la mascota salta de cifra en cifra a lo largo de la hora.
pub fn escena(m: &Momento, hora: &str) -> Escena {
    let (mut trazos, cimas) = cifras(hora, DERECHA, 100.0, 210.0, 5.0, false);
    trazos.push(fecha(DERECHA, 362.0, 26.0, Alinear::Derecha, m.fecha_larga()));
    let x = cimas[m.minuto as usize * cimas.len() / 60];
    Escena {
        trazos,
        mascota: Some(SitioMascota { x, y: 101.0, giro: 0.0, escala: 6.0 }),
        caja: Rect::new(1070.0, 12.0, 770.0, 364.0),
    }
}
