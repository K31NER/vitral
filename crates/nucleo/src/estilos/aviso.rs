//! La pregunta antes de cerrar un programa y los avisos cortos, con el icono de Vitral.
use super::widget::{BORDE, CRUZ, M, TENUE, marco, tarjeta};
use crate::{Alinear, Color, Escena, Letra, Paso, Rect, Trazo, escena::camino};

const FONDO: Color = Color::Fijo(0x232325f7);
pub(super) const BOTON: Color = Color::Fijo(0xffffff1a);
const LUZ: Color = Color::Fijo(0xffffff24);
const BLANCO: Color = Color::Fijo(0xffffffff);

/// Lo que ocupa un texto, más o menos y tirando a largo.
pub(super) fn mide(t: &str, alto: f32) -> f32 {
    let letra = |c: char| match c {
        'i' | 'l' | 'j' | 'I' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' | ' ' => 0.3,
        'f' | 't' | 'r' | '-' | '(' | ')' | '/' | '\\' => 0.4,
        'm' | 'w' | 'M' | 'W' | '@' => 0.92,
        c if c.is_uppercase() => 0.7,
        _ => 0.57,
    };
    t.chars().map(letra).sum::<f32>() * alto
}

/// Parte un texto en líneas que caben en `ancho`; la última se queda con lo que sobre.
fn reparte(t: &str, ancho: f32, alto: f32, maximo: usize) -> Vec<String> {
    let mut v = vec![String::new()];
    for p in t.split_whitespace() {
        let u = v.last().map_or(0.0, |u| mide(u, alto));
        if u > 0.0 && u + mide(p, alto) + 0.3 * alto > ancho && v.len() < maximo {
            v.push(String::new());
        } else if u > 0.0 {
            v.last_mut().unwrap_or(&mut String::new()).push(' ');
        }
        for c in p.chars() {
            let lleno = v.last().is_some_and(|u| !u.is_empty() && mide(u, alto) + mide(&c.to_string(), alto) > ancho);
            if lleno && v.len() < maximo {
                v.push(String::new());
            }
            if let Some(u) = v.last_mut() {
                u.push(c);
            }
        }
    }
    v
}

#[allow(clippy::too_many_arguments)]
pub(super) fn texto(
    x: f32,
    y: f32,
    alto: f32,
    alinear: Alinear,
    ancho: f32,
    letra: Letra,
    color: Color,
    t: &str,
) -> Trazo {
    Trazo::Texto { x, y, alto, alinear, texto: t.into(), ancho, letra, color, tachado: false }
}

/// El icono de Vitral: tres paneles y un pincel.
pub(super) fn logo(ox: f32, oy: f32, lado: f32) -> Vec<Trazo> {
    let k = lado / 256.0;
    let cuadro = |x: f32, y: f32, l: f32, q: f32, color| Trazo::Rect {
        r: Rect::new(ox + x * k, oy + y * k, l * k, l * k),
        radio: q * k,
        color: Color::Fijo(color),
    };
    let relleno = |pasos, color| Trazo::Camino { pasos, relleno: true, grosor: 0.0, color: Color::Fijo(color) };
    // El pincel está girado 45 grados
    let g = std::f32::consts::FRAC_1_SQRT_2;
    let p = |x: f32, y: f32| (ox + (132.0 + (x - y) * g) * k, oy + (132.0 + (x + y) * g) * k);
    let ir = |x, y| Paso::Mover(p(x, y).0, p(x, y).1);
    let a = |x, y| Paso::Linea(p(x, y).0, p(x, y).1);
    let curva = |b: (f32, f32), c: (f32, f32), d: (f32, f32)| {
        let ((x1, y1), (x2, y2), (x, y)) = (p(b.0, b.1), p(c.0, c.1), p(d.0, d.1));
        Paso::Curva { x1, y1, x2, y2, x, y }
    };
    let punta = Paso::Arco {
        rx: 10.0 * k,
        ry: 10.0 * k,
        grande: false,
        horario: true,
        x: p(106.0, 10.0).0,
        y: p(106.0, 10.0).1,
    };
    let pelo = vec![
        ir(0.0, 0.0),
        curva((16.0, -3.0), (20.0, -19.0), (44.0, -19.0)),
        a(44.0, 19.0),
        curva((20.0, 19.0), (16.0, 3.0), (0.0, 0.0)),
        Paso::Cerrar,
    ];
    let aro = vec![ir(49.0, -19.0), a(61.0, -19.0), a(61.0, 19.0), a(49.0, 19.0), Paso::Cerrar];
    let mango = vec![ir(66.0, -15.0), a(106.0, -10.0), punta, a(66.0, 15.0), Paso::Cerrar];
    vec![
        cuadro(0.0, 0.0, 256.0, 58.0, 0x1f1f21ff),
        cuadro(46.0, 46.0, 70.0, 14.0, 0x3b9effff),
        cuadro(128.0, 46.0, 70.0, 14.0, 0xf2f2f0ff),
        cuadro(46.0, 128.0, 70.0, 14.0, 0xf2f2f0ff),
        relleno(pelo, 0x3b9effff),
        relleno(aro, 0xa9a9aeff),
        relleno(mango, 0xf2f2f0ff),
    ]
}

pub(super) fn escena(r: Rect, radio: f32, dentro: Vec<Trazo>) -> Escena {
    let mut trazos = tarjeta(r, radio, BORDE, FONDO);
    trazos.extend(dentro);
    Escena { trazos, mascota: None, caja: Rect::new(0.0, 0.0, r.w + 2.0 * M, r.h + 2.0 * M) }
}

/// Pregunta si se cierra `programa`. Devuelve también los botones: Cancelar y Cerrar programa.
/// `sobre` es el que tiene el ratón encima y `foco`, el elegido con el teclado.
pub fn componer_pregunta(
    programa: &str,
    datos: &[(&str, String)],
    sobre: Option<usize>,
    foco: Option<usize>,
) -> (Escena, [Rect; 2]) {
    const ANCHO: f32 = 470.0;
    let (x, w) = (M + 22.0, ANCHO - 44.0);
    let mut t = logo(x, M + 22.0, 52.0);
    let titulo = format!("¿Cerrar {programa}?");
    t.push(texto(x + 68.0, M + 55.0, 20.0, Alinear::Izquierda, w - 68.0, Letra::Semi, Color::Tinta, &titulo));
    let (mut cx, mut y) = (x, M + 92.0);
    for (nombre, valor) in datos {
        let n = mide(nombre, 16.0);
        let ancho = (n + mide(valor, 16.0) + 34.0).min(w);
        if cx > x && cx + ancho > x + w {
            (cx, y) = (x, y + 43.0);
        }
        t.push(Trazo::Rect { r: Rect::new(cx, y, ancho, 35.0), radio: 10.0, color: Color::Fijo(0xffffff12) });
        t.push(texto(cx + 13.0, y + 23.0, 16.0, Alinear::Izquierda, n + 4.0, Letra::Normal, TENUE, nombre));
        let hueco = ancho - n - 32.0;
        t.push(texto(cx + ancho - 13.0, y + 23.0, 16.0, Alinear::Derecha, hueco, Letra::Normal, Color::Tinta, valor));
        cx += ancho + 8.0;
    }
    y += 35.0 + 14.0;
    for l in ["El programa termina al momento y lo que no haya", "guardado se pierde."] {
        t.push(texto(x, y + 17.0, 16.0, Alinear::Izquierda, w, Letra::Normal, TENUE, l));
        y += 23.0;
    }
    y += 20.0;
    let mitad = (w - 10.0) / 2.0;
    let botones = [Rect::new(x, y, mitad, 44.0), Rect::new(x + mitad + 10.0, y, mitad, 44.0)];
    let caras = [
        ("Cancelar", BOTON, Letra::Normal, Color::Tinta),
        ("Cerrar programa", Color::Detalle, Letra::Semi, Color::Sobre),
    ];
    for (i, (r, (nombre, fondo, letra, tinta))) in botones.into_iter().zip(caras).enumerate() {
        t.push(Trazo::Rect { r, radio: 12.0, color: fondo });
        if sobre == Some(i) {
            t.push(Trazo::Rect { r, radio: 12.0, color: LUZ });
        }
        if foco == Some(i) {
            t.push(marco(Rect::new(r.x - 4.0, r.y - 4.0, r.w + 8.0, r.h + 8.0), 15.0, BLANCO));
        }
        t.push(texto(r.x + mitad / 2.0, y + 27.5, 16.0, Alinear::Centro, mitad - 16.0, letra, tinta, nombre));
    }
    (escena(Rect::new(M, M, ANCHO, y + 44.0 + 22.0 - M), 20.0, t), botones)
}

/// Un aviso corto con su botón de cerrar.
pub fn componer_aviso(t: &str, sobre: bool) -> (Escena, Rect) {
    const ANCHO: f32 = 430.0;
    const TEXTO: f32 = 296.0;
    let lineas = reparte(t, TEXTO, 16.0, 4);
    let alto = lineas.len() as f32 * 22.0;
    let h = alto.max(40.0) + 32.0;
    let mut v = logo(M + 18.0, M + h / 2.0 - 20.0, 40.0);
    for (i, l) in lineas.iter().enumerate() {
        let y = M + (h - alto) / 2.0 + 16.5 + i as f32 * 22.0;
        v.push(texto(M + 74.0, y, 16.0, Alinear::Izquierda, TEXTO + 8.0, Letra::Normal, Color::Tinta, l));
    }
    let r = Rect::new(M + ANCHO - 46.0, M + h / 2.0 - 16.0, 32.0, 32.0);
    if sobre {
        v.push(Trazo::Rect { r, radio: 9.0, color: BOTON });
    }
    let pasos = camino(CRUZ, 1.0, r.x + 2.0, r.y + 2.0);
    v.push(Trazo::Camino { pasos, relleno: false, grosor: 1.8, color: if sobre { Color::Tinta } else { TENUE } });
    (escena(Rect::new(M, M, ANCHO, h), 18.0, v), r)
}
