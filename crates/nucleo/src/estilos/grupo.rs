//! Los cuatro aspectos de un grupo de carpetas y la ventana que se abre al tocarlo.
use super::trabajo::CARPETA;
use crate::escena::camino;
use crate::{Alinear, Color, Escena, EstiloGrupo, Grupo, Letra, Paso, Rect, Trazo, es_acceso, nombre_visible};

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

/// Una carpeta de línea centrada en (x, y), del tamaño de un icono de `lado`.
fn carpeta(x: f32, y: f32, lado: f32, grosor: f32) -> Trazo {
    let k = lado / 24.0;
    let pasos = camino(CARPETA, k, x - 12.0 * k, y - 12.0 * k);
    Trazo::Camino { pasos, relleno: false, grosor, color: Color::Detalle }
}
/// Gira un dibujo sobre (cx, cy). Sus arcos son de círculo, así que no cambian.
fn girar(pasos: Vec<Paso>, (cx, cy): (f32, f32), grados: f32) -> Vec<Paso> {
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
/// El icono de lo que hay en el lugar `i`: de línea solo si se pide y es una carpeta.
fn icono(r: Rect, i: usize, nombre: &str, linea: bool) -> Trazo {
    if linea && !es_acceso(nombre) {
        return carpeta(r.x + r.w / 2.0, r.y + r.h / 2.0, r.w, (r.w * 0.07).clamp(1.7, 2.6));
    }
    Trazo::Imagen { r, giro: 0.0, cual: i }
}

/// Carpetas en rejilla a partir de (x, y). Devuelve la zona que ocupa cada una.
fn rejilla(x: f32, y: f32, columnas: usize, carpetas: &[String], linea: bool, trazos: &mut Vec<Trazo>) -> Vec<Rect> {
    let mut zonas = Vec::new();
    for (i, n) in carpetas.iter().enumerate() {
        let r = Rect::new(x + (i % columnas) as f32 * CELDA.0, y + (i / columnas) as f32 * CELDA.1, CELDA.0, CELDA.1);
        trazos.push(icono(Rect::new(r.x + (r.w - ICONO) / 2.0, r.y + 6.0, ICONO, ICONO), i, n, linea));
        trazos.push(texto(r.x + r.w / 2.0, r.y + 86.0, 15.0, Alinear::Centro, r.w - 8.0, nombre_visible(n)));
        zonas.push(r);
    }
    zonas
}

/// El grupo cerrado como lo pide su ajuste, con lo que hay `dentro`. Las zonas son las de `componer_grupo`.
pub fn componer_cerrado(g: &Grupo, dentro: &[String]) -> (Escena, Vec<Rect>) {
    if g.compacto {
        let nombre = (!g.sin_nombre).then_some(g.nombre.as_str());
        return (componer_grupo_compacto(nombre, dentro, g.linea), vec![]);
    }
    componer_grupo(g.estilo, &g.nombre, dentro, g.linea)
}

/// Escena del grupo cerrado y, si es Repisa, la zona de cada carpeta.
pub fn componer_grupo(e: EstiloGrupo, nombre: &str, carpetas: &[String], linea: bool) -> (Escena, Vec<Rect>) {
    let mut t = Vec::new();
    let mut zonas = Vec::new();
    let caja_total = match e {
        EstiloGrupo::Cuadricula => {
            caja(Rect::new(19.0, 6.0, 92.0, 92.0), 24.0, &mut t);
            let c = if carpetas.len() > 4 { 3 } else { 2 };
            let (lado, paso) = if c == 3 { (20.0, 25.0) } else { (31.0, 37.0) };
            let margen = (92.0 - paso * (c as f32 - 1.0) - lado) / 2.0;
            for (i, n) in carpetas.iter().enumerate().take(c * c) {
                let (x, y) = (19.0 + margen + (i % c) as f32 * paso, 6.0 + margen + (i / c) as f32 * paso);
                t.push(icono(Rect::new(x, y, lado, lado), i, n, linea));
            }
            t.push(texto(65.0, 118.0, 16.0, Alinear::Centro, 122.0, nombre));
            Rect::new(0.0, 0.0, 130.0, 128.0)
        }
        EstiloGrupo::Pila => {
            let n = carpetas.len().min(3);
            for (i, nombre) in carpetas.iter().enumerate().take(n) {
                let giro = (i as f32 - (n as f32 - 1.0) / 2.0) * 14.0;
                let r = Rect::new(35.0, 22.0, ICONO, ICONO);
                match icono(r, i, nombre, linea) {
                    Trazo::Camino { pasos, relleno, grosor, color } => {
                        let pasos = girar(pasos, (65.0, 52.0), giro);
                        // Con fondo, para que no se transparente la de detrás
                        let fondo = Color::Fijo(0x262628ff);
                        t.push(Trazo::Camino { pasos: pasos.clone(), relleno: true, grosor: 0.0, color: fondo });
                        t.push(Trazo::Camino { pasos, relleno, grosor, color });
                    }
                    _ => t.push(Trazo::Imagen { r, giro, cual: i }),
                }
            }
            t.push(texto(65.0, 108.0, 16.0, Alinear::Centro, 122.0, nombre));
            Rect::new(0.0, 0.0, 130.0, 118.0)
        }
        EstiloGrupo::Capsula => {
            caja(Rect::new(4.0, 4.0, 244.0, 60.0), 30.0, &mut t);
            if !carpetas.is_empty() {
                t.push(if linea { carpeta(38.0, 34.0, 32.0, 2.2) } else { imagen(20.0, 16.0, 36.0, 0) });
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
            zonas = rejilla(14.0, 14.0, columnas, carpetas, linea, &mut t);
            if carpetas.is_empty() {
                t.push(texto(4.0 + w / 2.0, 66.0, 15.0, Alinear::Centro, w - 12.0, nombre));
            }
            Rect::new(0.0, 0.0, w + 8.0, h + 8.0)
        }
    };
    (Escena { trazos: t, mascota: None, caja: caja_total }, zonas)
}

/// El grupo en pequeño: un círculo con su primera carpeta, cuántas hay y, si se da, el nombre debajo.
pub fn componer_grupo_compacto(nombre: Option<&str>, carpetas: &[String], linea: bool) -> Escena {
    const LADO: f32 = 36.0;
    // Sin nombre mide como los demás widgets
    let (x, y) = (if nombre.is_some() { 65.0 } else { 36.0 }, 44.0);
    let circulo = |r, color| Trazo::Circulo { x, y, r, relleno: true, grosor: 0.0, color };
    let mut t = vec![circulo(32.0, Color::Fijo(0xffffff2e)), circulo(31.0, FONDO)];
    if !carpetas.is_empty() {
        t.push(if linea { carpeta(x, y, 30.0, 2.5) } else { imagen(x - LADO / 2.0, y - LADO / 2.0, LADO, 0) });
        let n = carpetas.len().to_string();
        let w = (n.len() as f32 * 9.5 + 14.0).max(28.0);
        let r = Rect::new(x + 40.0 - w, 4.0, w, 28.0);
        t.push(Trazo::Rect { r, radio: 14.0, color: Color::Detalle });
        t.push(Trazo::Texto {
            x: r.x + w / 2.0,
            y: 23.5,
            alto: 16.0,
            alinear: Alinear::Centro,
            texto: n,
            ancho: w,
            letra: Letra::Semi,
            color: Color::Sobre,
            tachado: false,
        });
    }
    let caja = match nombre {
        Some(nombre) => {
            t.push(texto(x, 98.0, 16.0, Alinear::Centro, 122.0, nombre));
            Rect::new(0.0, 0.0, 130.0, 108.0)
        }
        None => Rect::new(0.0, 0.0, 80.0, 80.0),
    };
    Escena { trazos: t, mascota: None, caja }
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
    let zonas = rejilla(14.0, 48.0, columnas, carpetas, false, &mut t);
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
