//! Los cuatro aspectos de un grupo de carpetas y la ventana que se abre al tocarlo.
use crate::{Alinear, Color, Escena, EstiloGrupo, Letra, Rect, Trazo, nombre_visible};

const ICONO: f32 = 60.0;
const CELDA: (f32, f32) = (104.0, 100.0);
const FONDO: Color = Color::Fijo(0x262628d8);
const BORDE: Color = Color::Fijo(0x57575aff);

fn caja(r: Rect, radio: f32, trazos: &mut Vec<Trazo>) {
    let dentro = Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0);
    trazos.push(Trazo::Rect { r, radio, color: Color::Fijo(0xffffff2e) });
    trazos.push(Trazo::Rect { r: dentro, radio: radio - 1.0, color: FONDO });
}
fn texto(x: f32, y: f32, alto: f32, alinear: Alinear, ancho: f32, t: &str) -> Trazo {
    Trazo::Texto {
        x,
        y,
        alto,
        alinear,
        texto: t.into(),
        ancho,
        letra: Letra::Normal,
        color: Color::Tinta,
        tachado: false,
    }
}
fn imagen(x: f32, y: f32, lado: f32, cual: usize) -> Trazo {
    Trazo::Imagen { r: Rect::new(x, y, lado, lado), giro: 0.0, cual }
}

/// Carpetas en rejilla a partir de (x, y). Devuelve la zona que ocupa cada una.
fn rejilla(x: f32, y: f32, columnas: usize, carpetas: &[String], trazos: &mut Vec<Trazo>) -> Vec<Rect> {
    let mut zonas = Vec::new();
    for (i, n) in carpetas.iter().enumerate() {
        let r = Rect::new(x + (i % columnas) as f32 * CELDA.0, y + (i / columnas) as f32 * CELDA.1, CELDA.0, CELDA.1);
        trazos.push(imagen(r.x + (r.w - ICONO) / 2.0, r.y + 6.0, ICONO, i));
        trazos.push(texto(r.x + r.w / 2.0, r.y + 86.0, 15.0, Alinear::Centro, r.w - 8.0, nombre_visible(n)));
        zonas.push(r);
    }
    zonas
}

/// Escena del grupo cerrado y, si es Repisa, la zona de cada carpeta.
pub fn componer_grupo(e: EstiloGrupo, nombre: &str, carpetas: &[String]) -> (Escena, Vec<Rect>) {
    let mut t = Vec::new();
    let mut zonas = Vec::new();
    let caja_total = match e {
        EstiloGrupo::Cuadricula => {
            caja(Rect::new(19.0, 6.0, 92.0, 92.0), 24.0, &mut t);
            let c = if carpetas.len() > 4 { 3 } else { 2 };
            let (lado, paso) = if c == 3 { (20.0, 25.0) } else { (31.0, 37.0) };
            let margen = (92.0 - paso * (c as f32 - 1.0) - lado) / 2.0;
            for i in 0..carpetas.len().min(c * c) {
                t.push(imagen(19.0 + margen + (i % c) as f32 * paso, 6.0 + margen + (i / c) as f32 * paso, lado, i));
            }
            t.push(texto(65.0, 118.0, 16.0, Alinear::Centro, 122.0, nombre));
            Rect::new(0.0, 0.0, 130.0, 128.0)
        }
        EstiloGrupo::Pila => {
            let n = carpetas.len().min(3);
            for i in 0..n {
                let giro = (i as f32 - (n as f32 - 1.0) / 2.0) * 14.0;
                t.push(Trazo::Imagen { r: Rect::new(35.0, 22.0, ICONO, ICONO), giro, cual: i });
            }
            t.push(texto(65.0, 108.0, 16.0, Alinear::Centro, 122.0, nombre));
            Rect::new(0.0, 0.0, 130.0, 118.0)
        }
        EstiloGrupo::Capsula => {
            caja(Rect::new(4.0, 4.0, 244.0, 60.0), 30.0, &mut t);
            if !carpetas.is_empty() {
                t.push(imagen(20.0, 16.0, 36.0, 0));
            }
            t.push(texto(70.0, 40.0, 17.0, Alinear::Izquierda, 130.0, nombre));
            t.push(texto(230.0, 40.0, 17.0, Alinear::Derecha, 28.0, &carpetas.len().to_string()));
            Rect::new(0.0, 0.0, 252.0, 68.0)
        }
        EstiloGrupo::Repisa => {
            let columnas = carpetas.len().clamp(1, if carpetas.len() > 16 { 8 } else { 4 });
            let filas = carpetas.len().div_ceil(columnas).max(1);
            let (w, h) = (columnas as f32 * CELDA.0 + 20.0, filas as f32 * CELDA.1 + 20.0);
            caja(Rect::new(4.0, 4.0, w, h), 22.0, &mut t);
            zonas = rejilla(14.0, 14.0, columnas, carpetas, &mut t);
            if carpetas.is_empty() {
                t.push(texto(4.0 + w / 2.0, 66.0, 15.0, Alinear::Centro, w - 12.0, nombre));
            }
            Rect::new(0.0, 0.0, w + 8.0, h + 8.0)
        }
    };
    (Escena { trazos: t, mascota: None, caja: caja_total }, zonas)
}

/// Ventana que se abre al tocar el grupo, con la zona de cada carpeta.
pub fn componer_abierto(nombre: &str, carpetas: &[String]) -> (Escena, Vec<Rect>) {
    let n = carpetas.len().max(1);
    let columnas = ((n as f32 * 1.6).sqrt().ceil() as usize).clamp(2.min(n), 8);
    let filas = n.div_ceil(columnas);
    let (w, h) = (columnas as f32 * CELDA.0 + 28.0, filas as f32 * CELDA.1 + 62.0);
    let mut t = Vec::new();
    let r = Rect::new(0.0, 0.0, w, h);
    t.push(Trazo::Rect { r, radio: 24.0, color: BORDE });
    t.push(Trazo::Rect { r: Rect::new(1.0, 1.0, w - 2.0, h - 2.0), radio: 23.0, color: Color::Fijo(0x262628ff) });
    t.push(texto(24.0, 34.0, 17.0, Alinear::Izquierda, w - 48.0, nombre));
    let zonas = rejilla(14.0, 48.0, columnas, carpetas, &mut t);
    (Escena { trazos: t, mascota: None, caja: r }, zonas)
}

/// Dónde abrir la ventana: a la izquierda del grupo; si no cabe, a la derecha. Siempre entera en el área.
pub fn junto_a(grupo: Rect, (w, h): (f32, f32), area: Rect) -> (f32, f32) {
    const AIRE: f32 = 12.0;
    let mut x = grupo.x - w - AIRE;
    if x < area.x {
        x = grupo.x + grupo.w + AIRE;
    }
    let (x1, y1) = ((area.x + area.w - w).max(area.x), (area.y + area.h - h).max(area.y));
    (x.clamp(area.x, x1), grupo.y.clamp(area.y, y1))
}
