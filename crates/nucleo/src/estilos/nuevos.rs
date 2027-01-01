//! Calendario, Música, Clima y Cuenta atrás.
use super::widget::*;
use crate::{Alinear, Cielo, Color, Cual, Datos, Escena, Letra, Paso, Rect, Trazo, escena::camino};

use Alinear::{Centro, Derecha, Izquierda};

const BLANCO: Color = Color::Fijo(0xffffffff);
const SIN_FECHAS: &str = "Sin fechas. Añade una con +.";

/// Iconos a línea de 24 x 24.
pub(super) const LINEA_CLAROS: &str = "M12.5 9A3.5 3.5 0 1 1 5.5 9A3.5 3.5 0 1 1 12.5 9M9 2.5V3M2.5 9H3M4.5 4.5L4.8 4.8M13.5 4.5L13.2 4.8M9 20.5A3.5 3.5 0 1 1 10 13.7A5 5 0 0 1 19 15.5A2.5 2.5 0 0 1 18.5 20.5Z";
const LINEA_SOL: &str = "M16 12A4 4 0 1 1 8 12A4 4 0 1 1 16 12M12 3V5M12 19V21M3 12H5M19 12H21M5.6 5.6L7 7M17 17L18.4 18.4M18.4 5.6L17 7M7 17L5.6 18.4";
const LINEA_LUNA: &str = "M15 3.5A9 9 0 1 0 20.5 15A7.5 7.5 0 0 1 15 3.5Z";
const LINEA_NUBE: &str = "M7 15A4 4 0 1 1 8 7.1A5.5 5.5 0 0 1 18 8.5A3.3 3.3 0 0 1 17.5 15Z";

fn mayuscula(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |p| p.to_uppercase().chain(c).collect())
}
fn en_dias(d: i32) -> String {
    match d {
        0 => "Hoy".into(),
        1 => "Mañana".into(),
        _ => format!("{d} días"),
    }
}
fn grados(n: i32) -> String {
    format!("{n}°")
}
/// Lo que ocupa un número con sus signos, a ojo.
fn ancho_de(t: &str, alto: f32) -> f32 {
    t.chars()
        .map(|c| {
            if c.is_ascii_digit() {
                0.56
            } else if c == '°' || c == '-' {
                0.42
            } else {
                0.62
            }
        })
        .sum::<f32>()
        * alto
}
pub(super) fn arco(x: f32, y: f32, r: f32, parte: f32, grosor: f32) -> Trazo {
    if parte >= 1.0 {
        return Trazo::Circulo { x, y, r, relleno: false, grosor, color: Color::Detalle };
    }
    let (s, k) = (parte * std::f32::consts::TAU).sin_cos();
    let fin = Paso::Arco { rx: r, ry: r, grande: parte > 0.5, horario: true, x: x + r * s, y: y - r * k };
    Trazo::Camino { pasos: vec![Paso::Mover(x, y - r), fin], relleno: false, grosor, color: Color::Detalle }
}
fn disco(x: f32, y: f32, r: f32, color: Color) -> Trazo {
    Trazo::Circulo { x, y, r, relleno: true, grosor: 0.0, color }
}

/// El dato en grande y debajo qué es.
pub(super) fn etiqueta(c: Cual, d: &Datos) -> Escena {
    let r = Rect::new(M, M, 80.0, 80.0);
    let mut h = Hoja { t: tarjeta(r, 20.0, BORDE, FONDO), z: vec![], x: M, y: M, w: 80.0, p: &OSCURO };
    let falta = d.fechas.proximas(d.hoy).first().map(|x| x.2);
    let (dato, pie) = match c {
        Cual::Calendario => {
            let dia: String = d.hoy.nombre_dia().chars().take(3).collect();
            (d.hoy.dia.to_string(), dia.to_uppercase())
        }
        Cual::Clima => {
            (d.clima.as_ref().filter(|c| !c.desconocida).map_or("–".into(), |c| grados(c.ahora)), String::new())
        }
        _ => match falta {
            None => ("–".into(), String::new()),
            Some(0) => ("Hoy".into(), String::new()),
            Some(1) => ("1".into(), "DÍA".into()),
            Some(n) => (n.to_string(), "DÍAS".into()),
        },
    };
    let palabra = dato == "Hoy" || dato.chars().count() > 3;
    let (alto, base) = if palabra { (25.0, 40.0) } else { (36.0, 44.5) };
    h.texto(44.0, M + base, alto, Centro, 78.0, Letra::Media, Color::Tinta, &dato);
    if pie.is_empty() {
        let dibujo = match (c, &d.clima) {
            (Cual::Clima, Some(k)) if !k.desconocida => linea_cielo(Cielo::de(k.codigo), k.de_dia),
            _ => vec![],
        };
        if dibujo.is_empty() {
            h.t.extend(icono(c, 22.0 / 24.0, 33.0, M + 50.0, Color::Detalle));
        }
        for d in dibujo {
            h.linea(d, 22.0 / 24.0, 33.0, M + 50.0, 1.9, Color::Detalle);
        }
    } else {
        h.texto(44.0, M + 66.0, 15.0, Centro, 74.0, Letra::Semi, Color::Detalle, &pie);
    }
    Escena { trazos: h.t, mascota: None, caja: Rect::new(0.0, 0.0, 88.0, 88.0) }
}

fn linea_cielo(c: Cielo, de_dia: bool) -> Vec<&'static str> {
    match c {
        Cielo::Despejado if de_dia => vec![LINEA_SOL],
        Cielo::Despejado => vec![LINEA_LUNA],
        Cielo::Claros => vec![LINEA_CLAROS],
        Cielo::Nublado => vec![LINEA_NUBE],
        Cielo::Niebla => vec![LINEA_NUBE, "M6 18.5H18M8 21.5H16"],
        Cielo::Lluvia => vec![LINEA_NUBE, "M8 18V21M12 18V21M16 18V21"],
        Cielo::Nieve => vec![LINEA_NUBE, "M8 18.5H8.1M12 21H12.1M16 18.5H16.1"],
        Cielo::Tormenta => vec![LINEA_NUBE, "M13 16.5L10.5 19.2H13.8L11.5 22"],
    }
}

/// El tiempo en color, de 64 x 64.
fn dibujo_cielo(h: &mut Hoja, c: Cielo, de_dia: bool, x: f32, y: f32) {
    const ORO: Color = Color::Fijo(0xffc83dff);
    const GOTA: Color = Color::Fijo(0x7cc0f0ff);
    let nube = |h: &mut Hoja, dy: f32| {
        let d = "M24 54A10 10 0 1 1 27 34.5A13 13 0 0 1 52 38A8 8 0 0 1 51 54Z";
        let color = Color::Fijo(0xdfe5ecff);
        h.t.push(Trazo::Camino { pasos: camino(d, 1.0, x, y + dy), relleno: true, grosor: 0.0, color });
    };
    let luna = |h: &mut Hoja, k: f32, dx: f32, dy: f32| {
        let pasos = camino("M36 8A24 24 0 1 0 56 40A19 19 0 0 1 36 8Z", k, x + dx, y + dy);
        h.t.push(Trazo::Camino { pasos, relleno: true, grosor: 0.0, color: Color::Fijo(0xffe9a8ff) });
    };
    match c {
        Cielo::Despejado if de_dia => {
            h.t.push(disco(x + 32.0, y + 32.0, 13.0, ORO));
            let rayos =
                "M32 5V10M32 54V59M5 32H10M54 32H59M13 13L16.5 16.5M47.5 47.5L51 51M51 13L47.5 16.5M16.5 47.5L13 51";
            h.linea(rayos, 1.0, x, y, 4.0, ORO);
        }
        Cielo::Despejado => luna(h, 1.0, 0.0, 0.0),
        Cielo::Claros => {
            if de_dia {
                h.t.push(disco(x + 24.0, y + 24.0, 11.0, ORO));
                let rayos = "M24 5V9M5 24H9M10.5 10.5L13.5 13.5M37.5 10.5L34.5 13.5M10.5 37.5L13.5 34.5";
                h.linea(rayos, 1.0, x, y, 4.0, ORO);
            } else {
                luna(h, 0.62, 2.0, 2.0);
            }
            nube(h, 0.0);
        }
        Cielo::Nublado => nube(h, -7.0),
        Cielo::Niebla => {
            nube(h, -15.0);
            h.linea("M14 47H50M20 56H44", 1.0, x, y, 4.0, Color::Fijo(0xb8c0caff));
        }
        Cielo::Lluvia => {
            nube(h, -15.0);
            h.linea("M22 47L19 56M34 47L31 56M46 47L43 56", 1.0, x, y, 4.0, GOTA);
        }
        Cielo::Nieve => {
            nube(h, -15.0);
            for (a, b) in [(21.0, 48.0), (33.0, 55.0), (45.0, 48.0)] {
                h.t.push(disco(x + a, y + b, 3.0, BLANCO));
            }
        }
        Cielo::Tormenta => {
            nube(h, -15.0);
            let pasos = camino("M36 36L25 50H33L29 61L43 45H35L39 36Z", 1.0, x, y);
            h.t.push(Trazo::Camino { pasos, relleno: true, grosor: 0.0, color: ORO });
        }
    }
}

/// Fondo de la tarjeta Cielo; siempre lo bastante oscuro para leer en blanco.
fn colores_cielo(c: Cielo, de_dia: bool) -> (u32, u32) {
    match c {
        Cielo::Despejado | Cielo::Claros if !de_dia => (0x0e1a3aff, 0x2c4270ff),
        Cielo::Despejado => (0x1c62bcff, 0x5a9fdbff),
        Cielo::Claros => (0x2b6cb0ff, 0x6fa3cfff),
        Cielo::Nublado => (0x46535fff, 0x7b8894ff),
        Cielo::Niebla => (0x535d67ff, 0x828c96ff),
        Cielo::Lluvia => (0x2d4155ff, 0x5d7389ff),
        Cielo::Nieve => (0x4a6682ff, 0x86a0b8ff),
        Cielo::Tormenta => (0x23283cff, 0x4d5676ff),
    }
}

fn titulo(h: &mut Hoja, t: &str, botones: &[(&str, Accion)]) {
    let ocupan = botones.len() as f32 * 28.0;
    h.texto(h.x, h.y + 20.0, 16.0, Izquierda, h.w - ocupan - 8.0, Letra::Semi, TENUE, t);
    for (i, (d, a)) in botones.iter().enumerate() {
        h.boton(d, h.x + h.w - ocupan + i as f32 * 28.0, h.y, *a);
    }
    h.y += 34.0;
}

fn mes(h: &mut Hoja, d: &Datos) {
    let z = d.hoy.mes_a(d.mes);
    let t = format!("{} de {}", mayuscula(z.nombre_mes()), z.ano);
    titulo(h, &t, &[("M16 9L11 14L16 19", Accion::Mes(-1)), ("M12 9L17 14L12 19", Accion::Mes(1))]);
    let paso = (h.w + 2.0) / 7.0;
    let casilla = |i: usize| (h.x + (i % 7) as f32 * paso + paso / 2.0 - 1.0, h.y + (i / 7) as f32 * 36.0);
    let sitios: Vec<_> = (0..49).map(casilla).collect();
    for (i, l) in ["L", "M", "X", "J", "V", "S", "D"].iter().enumerate() {
        h.texto(sitios[i].0, sitios[i].1 + 22.5, 16.0, Centro, 34.0, Letra::Normal, TENUE, l);
    }
    let q = z.dia_semana() as usize;
    let n = z.dias_del_mes() as usize;
    for i in 1..=n {
        let (x, y) = sitios[6 + q + i];
        let hoy = d.mes == 0 && i == d.hoy.dia as usize;
        if hoy {
            h.t.push(disco(x, y + 17.0, 17.0, Color::Detalle));
        }
        let (letra, color) = if hoy { (Letra::Semi, Color::Sobre) } else { (Letra::Normal, Color::Tinta) };
        h.texto(x, y + 22.5, 16.0, Centro, 34.0, letra, color, &i.to_string());
    }
    h.y += (1 + (q + n).div_ceil(7)) as f32 * 36.0 - 2.0;
}

fn botones(h: &mut Hoja, x: f32, suena: bool) {
    let alternar = if suena { "M4 3H7.5V15H4ZM10.5 3H14V15H10.5Z" } else { "M4.5 2.5V15.5L15.5 9Z" };
    let v = [
        ("M3 3H5.5V15H3ZM15.5 3V15L6.5 9Z", Orden::Anterior),
        (alternar, Orden::Alternar),
        ("M12.5 3H15V15H12.5ZM2.5 3V15L11.5 9Z", Orden::Siguiente),
    ];
    for (i, (d, o)) in v.into_iter().enumerate() {
        let (x, y) = (x + i as f32 * 42.0, h.y);
        let centro = o == Orden::Alternar;
        if centro {
            h.t.push(disco(x + 18.0, y + 18.0, 18.0, Color::Detalle));
        }
        let color = if centro { Color::Sobre } else { Color::Tinta };
        h.t.push(Trazo::Camino { pasos: camino(d, 1.0, x + 9.0, y + 9.0), relleno: true, grosor: 0.0, color });
        h.z.push((Rect::new(x, y, 36.0, 36.0), Accion::Musica(o)));
    }
    h.y += 36.0;
}
fn caratula(d: &Datos, r: Rect, radio: f32) -> Trazo {
    if d.musica.caratula {
        return Trazo::Imagen { r, giro: 0.0, cual: 0 };
    }
    Trazo::Degradado { r, radio, de: 0x3c5a80ff, a: 0xa8546aff }
}
/// Título, artista y botones en una columna de 85 de alto; más corta si no suena nada.
fn cancion(h: &mut Hoja, d: &Datos, x: f32, w: f32, centrada: bool) {
    let m = &d.musica;
    let hay = !m.titulo.is_empty();
    let (cx, alinear) = if centrada { (x + w / 2.0, Centro) } else { (x, Izquierda) };
    if !hay {
        h.y += if centrada { 0.0 } else { 20.0 };
    }
    let (t, a) =
        if hay { (m.titulo.as_str(), m.artista.as_str()) } else { ("No suena nada", "Pon algo y saldrá aquí") };
    h.texto(cx, h.y + 18.5, 18.0, alinear, w, Letra::Normal, Color::Tinta, t);
    h.texto(cx, h.y + 40.0, 16.0, alinear, w, Letra::Normal, TENUE, a);
    h.y += 45.0;
    if hay {
        h.y += 4.0;
        botones(h, if centrada { cx - 60.0 } else { x }, m.suena);
    }
}

fn proximos(h: &mut Hoja, dias: &[(u8, i32)]) {
    let w = h.w / 4.0;
    for (i, (dia, g)) in dias.iter().enumerate().take(4) {
        let x = h.x + (i as f32 + 0.5) * w;
        let letra = ["L", "M", "X", "J", "V", "S", "D"][*dia as usize % 7];
        h.texto(x, h.y + 16.5, 16.0, Centro, w, Letra::Normal, TENUE, letra);
        h.texto(x, h.y + 37.5, 16.0, Centro, w, Letra::Normal, Color::Tinta, &grados(*g));
    }
    h.y += 43.0;
}
fn horas(h: &mut Hoja, v: &[(u8, i32)]) {
    let k = h.w / 311.0;
    let (min, max) = v.iter().fold((i32::MAX, i32::MIN), |(a, b), (_, g)| (a.min(*g), b.max(*g)));
    let alto = 45.5 / (max - min).max(4) as f32;
    let p = |i: usize| (h.x + (18.0 + i as f32 * 55.0) * k, h.y + (78.0 - (v[i].1 - min) as f32 * alto) * k);
    let puntos: Vec<_> = (0..v.len()).map(p).collect();
    let pasos = (puntos.iter().enumerate())
        .map(|(i, (x, y))| if i == 0 { Paso::Mover(*x, *y) } else { Paso::Linea(*x, *y) })
        .collect();
    h.t.push(Trazo::Camino { pasos, relleno: false, grosor: 3.0, color: Color::Detalle });
    for (i, ((x, y), (hora, g))) in puntos.into_iter().zip(v).enumerate() {
        h.t.push(disco(x, y, if i == 0 { 6.0 } else { 4.0 }, Color::Detalle));
        h.texto(x, y - 13.0, 16.0, Centro, 48.0, Letra::Normal, Color::Tinta, &grados(*g));
        let t = if i == 0 { "Ahora".into() } else { format!("{hora} h") };
        // «Ahora» es más ancho que su hueco
        let (x, w) = if i == 0 { (h.x + 24.0, 50.0) } else { (x, 48.0) };
        h.texto(x, h.y + 118.0 * k, 15.5, Centro, w, Letra::Normal, TENUE, &t);
    }
    h.y += 124.0 * k;
}

/// Las cuentas atrás, una por línea.
fn cuentas(h: &mut Hoja, v: &[(usize, String, i32)]) {
    for (i, nombre, n) in v.iter().take(MAX_FILAS) {
        let (y, fin) = (h.y + 25.0, h.x + h.w);
        h.texto(h.x, y, 18.0, Izquierda, h.w - 130.0, Letra::Normal, Color::Tinta, nombre);
        h.texto(fin - 36.0, y, 16.0, Derecha, 86.0, Letra::Normal, TENUE, &en_dias(*n));
        h.boton(CRUZ, fin - 28.0, h.y + 5.0, Accion::QuitarFecha(*i));
        h.y += 38.0;
    }
    h.quedan(v.len());
}

/// Cada fila de una cifra, tres celdas en tres bits.
const DIGITOS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 2, 2],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];

pub(super) fn componer(c: Cual, estilo: u8, abierto: bool, d: &Datos) -> (Escena, Vec<(Rect, Accion)>) {
    let fechas = d.fechas.proximas(d.hoy);
    let cerca = fechas.first();
    let clima = d.clima.as_ref().filter(|c| !c.desconocida);
    let cifras = cerca.map_or(1, |f| f.2.to_string().len()).max(2);
    let ancho = match (c, estilo) {
        (Cual::Calendario, 0) => 320.0,
        (Cual::Calendario, 1) => 370.0,
        (Cual::Calendario, 2) => 190.0,
        (Cual::Calendario, _) => {
            if abierto {
                320.0
            } else {
                236.0
            }
        }
        (Cual::Musica, 0) => 350.0,
        (Cual::Musica, 1) => 250.0,
        (Cual::Musica, 2) => 370.0,
        (Cual::Clima, 0) => 300.0,
        (Cual::Clima, 1) => 270.0,
        (Cual::Clima, 2) => 360.0,
        (Cual::Cuenta, 0) => 310.0,
        (Cual::Cuenta, 1) => 320.0,
        // Sin fechas hace falta sitio para decirlo
        (Cual::Cuenta, 2) if cerca.is_none() => 268.0,
        (Cual::Cuenta, 2) => 76.0 + cifras as f32 * 64.0,
        (Cual::Cuenta, _) => 330.0,
        _ => 310.0,
    };
    let (mx, my) = if estilo == 3 { (20.0, 14.0) } else { (18.0, 16.0) };
    let mut h = Hoja { t: vec![], z: vec![], x: M + mx, y: M + my, w: ancho - 2.0 * mx, p: &OSCURO };
    let mut fondo = (if estilo == 3 { 28.0 } else { 22.0 }, BORDE, FONDO);
    let mut cielo = None;
    let mas = [(MAS, Accion::NuevaFecha)];
    match (c, estilo) {
        (Cual::Calendario, 0) => mes(&mut h, d),
        (Cual::Calendario, 1) => {
            titulo(&mut h, &mayuscula(d.hoy.nombre_mes()), &[]);
            let (w, hoy) = (h.w / 7.0, d.hoy.dia_semana() as i32);
            for (i, l) in ["L", "M", "X", "J", "V", "S", "D"].into_iter().enumerate() {
                let x = h.x + (i as f32 + 0.5) * w;
                let dia = d.hoy.sumar(i as i32 - hoy).dia.to_string();
                let es = i as i32 == hoy;
                if es {
                    let r = Rect::new(x - w / 2.0, h.y, w, 66.0);
                    h.t.push(Trazo::Rect { r, radio: 14.0, color: Color::Detalle });
                }
                let (letra, a, b) =
                    if es { (Letra::Semi, Color::Sobre, Color::Sobre) } else { (Letra::Normal, TENUE, Color::Tinta) };
                h.texto(x, h.y + 24.5, 16.0, Centro, w, letra, a, l);
                h.texto(x, h.y + 51.0, 17.0, Centro, w, letra, b, &dia);
            }
            h.y += 66.0;
        }
        (Cual::Calendario, 2) => {
            fondo = (18.0, Color::Fijo(0xffffff88), Color::Fijo(0xf3f1ecff));
            let (x, y, a) = (M + 1.0, M + 1.0, M + ancho - 1.0);
            let cx = M + ancho / 2.0;
            let q = |x, y| Paso::Arco { rx: 17.0, ry: 17.0, grande: false, horario: true, x, y };
            let pasos = vec![
                Paso::Mover(x, y + 39.0),
                Paso::Linea(x, y + 17.0),
                q(x + 17.0, y),
                Paso::Linea(a - 17.0, y),
                q(a, y + 17.0),
                Paso::Linea(a, y + 39.0),
                Paso::Cerrar,
            ];
            h.t.push(Trazo::Camino { pasos, relleno: true, grosor: 0.0, color: Color::Detalle });
            let mes = mayuscula(d.hoy.nombre_mes());
            h.texto(cx, M + 27.0, 18.0, Centro, h.w, Letra::Semi, Color::Sobre, &mes);
            let dia = d.hoy.dia.to_string();
            h.texto(cx, M + 128.0, 92.0, Centro, h.w, Letra::Fina, Color::Fijo(0x1b1a19ff), &dia);
            let dia = mayuscula(d.hoy.nombre_dia());
            h.texto(cx, M + 159.0, 17.0, Centro, h.w, Letra::Normal, Color::Fijo(0x55524eff), &dia);
            h.y = M + 178.0 - my;
        }
        (Cual::Calendario, _) => {
            let t = format!("{} {}", mayuscula(d.hoy.nombre_dia()), d.hoy.dia);
            h.capsula(c, &t, abierto, 32.0);
            if abierto {
                mes(&mut h, d);
            }
        }
        (Cual::Musica, 0) => {
            let (x, y) = (h.x, h.y);
            h.t.push(caratula(d, Rect::new(x, y, 84.0, 84.0), 14.0));
            let w = h.w - 100.0;
            cancion(&mut h, d, x + 100.0, w, false);
            h.y = y + 85.0;
        }
        (Cual::Musica, 1) => {
            let (x, w) = (h.x, h.w);
            h.t.push(caratula(d, Rect::new(x, h.y, w, w), 14.0));
            h.y += w + 12.0;
            cancion(&mut h, d, x, w, true);
        }
        (Cual::Musica, 2) => {
            let (x, y) = (h.x, h.y);
            let (cx, cy) = (x + 52.0, y + 52.0);
            h.t.push(disco(cx, cy, 52.0, Color::Fijo(0xffffff24)));
            h.t.push(disco(cx, cy, 51.0, Color::Fijo(0x0c0c0dff)));
            for i in 4..10 {
                let r = 4.0 + i as f32 * 5.0;
                h.t.push(Trazo::Circulo {
                    x: cx,
                    y: cy,
                    r,
                    relleno: false,
                    grosor: 2.0,
                    color: Color::Fijo(0x242427ff),
                });
            }
            h.t.push(disco(cx, cy, 21.0, Color::Detalle));
            h.t.push(caratula(d, Rect::new(cx - 17.0, cy - 17.0, 34.0, 34.0), 17.0));
            h.y += 9.5;
            let w = h.w - 120.0;
            cancion(&mut h, d, x + 120.0, w, false);
            h.y = y + 104.0;
        }
        (Cual::Musica, _) => {
            let m = &d.musica;
            let t = if m.titulo.is_empty() { "No suena nada" } else { &m.titulo };
            h.capsula(c, t, abierto, 32.0);
            if abierto {
                let cx = h.x + h.w / 2.0;
                let hay = !m.titulo.is_empty();
                let a = if hay { m.artista.as_str() } else { "Pon algo y saldrá aquí" };
                h.texto(cx, h.y + 17.0, 16.0, Centro, h.w, Letra::Normal, TENUE, a);
                h.y += 26.0;
                if hay {
                    botones(&mut h, cx - 60.0, m.suena);
                }
            }
        }
        (Cual::Clima, _) if clima.is_none() => {
            let ciudad = if d.ciudad.is_empty() { "Clima" } else { &d.ciudad };
            if estilo == 3 {
                h.capsula(c, ciudad, abierto, 32.0);
            } else {
                titulo(&mut h, ciudad, &[]);
            }
            if estilo != 3 || abierto {
                h.nota_al_pie(match &d.clima {
                    _ if d.ciudad.is_empty() => "Escribe tu ciudad en el panel.",
                    Some(_) => "No se encuentra esa ciudad.",
                    None => "Esperando el dato…",
                });
            }
        }
        (Cual::Clima, _) => {
            let Some(k) = clima else { return Default::default() };
            let (x, y, w) = (h.x, h.y, h.w);
            let (que, g) = (Cielo::de(k.codigo), grados(k.ahora));
            match estilo {
                0 => {
                    dibujo_cielo(&mut h, que, k.de_dia, x, y);
                    let a = ancho_de(&g, 52.0);
                    h.texto(x + 80.0, y + 50.5, 52.0, Izquierda, a + 14.0, Letra::Fina, Color::Tinta, &g);
                    let cx = x + 96.0 + a;
                    h.texto(cx, y + 38.0, 18.0, Izquierda, x + w - cx, Letra::Normal, TENUE, &d.ciudad);
                    h.y += 76.0;
                    proximos(&mut h, &k.dias);
                }
                1 => {
                    cielo = Some(colores_cielo(que, k.de_dia));
                    h.texto(x, y + 18.5, 18.0, Izquierda, w, Letra::Normal, BLANCO, &d.ciudad);
                    h.texto(x, y + 93.0, 76.0, Izquierda, w - 66.0, Letra::Fina, BLANCO, &g);
                    dibujo_cielo(&mut h, que, k.de_dia, x + w - 64.0, y + 34.0);
                    h.texto(x, y + 126.0, 18.0, Izquierda, w, Letra::Normal, BLANCO, que.nombre());
                    h.y += 132.0;
                }
                2 => {
                    let t = format!("{g}, {}", que.nombre().to_lowercase());
                    h.texto(x, y + 20.0, 16.0, Izquierda, w - 176.0, Letra::Semi, TENUE, &d.ciudad);
                    h.texto(x + w, y + 20.0, 16.0, Derecha, 168.0, Letra::Normal, TENUE, &t);
                    h.y += 30.0;
                    let mut v = k.horas.clone();
                    if let Some(p) = v.first_mut() {
                        p.1 = k.ahora;
                    }
                    horas(&mut h, &v);
                }
                _ => {
                    h.capsula(c, &format!("{g} en {}", d.ciudad), abierto, 32.0);
                    if abierto {
                        proximos(&mut h, &k.dias);
                    }
                }
            }
        }
        (_, 3) => {
            let t = match cerca {
                Some((_, nombre, n)) => format!("{nombre}: {}", en_dias(*n).to_lowercase()),
                None => "Sin fechas".into(),
            };
            let (x, y) = (h.x + h.w - 64.0, h.y);
            h.capsula(c, &t, abierto, 66.0);
            if abierto {
                h.boton(MAS, x, y, Accion::NuevaFecha);
                cuentas(&mut h, &fechas);
                if fechas.is_empty() {
                    h.nota_al_pie(SIN_FECHAS);
                }
            }
        }
        _ => match cerca {
            None => {
                titulo(&mut h, "Cuenta atrás", &mas);
                h.nota_al_pie(SIN_FECHAS);
            }
            Some((i, nombre, n)) => match estilo {
                0 => {
                    titulo(&mut h, nombre, &[(CRUZ, Accion::QuitarFecha(*i)), mas[0]]);
                    let t = if *n == 0 { "Hoy".into() } else { n.to_string() };
                    let w = ancho_de(&t, 52.0);
                    h.texto(h.x, h.y + 45.0, 52.0, Izquierda, w + 20.0, Letra::Fina, Color::Tinta, &t);
                    if *n > 0 {
                        let t = if *n == 1 { "día" } else { "días" };
                        h.texto(h.x + w + 10.0, h.y + 45.0, 22.0, Izquierda, 80.0, Letra::Fina, Color::Tinta, t);
                    }
                    h.y += 57.0;
                    cuentas(&mut h, &fechas[1..]);
                }
                1 => {
                    let (x, y) = (h.x, h.y);
                    let aro =
                        Trazo::Circulo { x: x + 52.0, y: y + 52.0, r: 45.0, relleno: false, grosor: 8.0, color: RIEL };
                    h.t.push(aro);
                    h.t.push(arco(x + 52.0, y + 52.0, 45.0, (1.0 - *n as f32 / 30.0).max(0.02), 8.0));
                    h.texto(x + 52.0, y + 64.0, 34.0, Centro, 80.0, Letra::Fina, Color::Tinta, &n.to_string());
                    let w = h.w - 122.0;
                    h.texto(x + 122.0, y + 47.0, 18.0, Izquierda, w, Letra::Normal, Color::Tinta, nombre);
                    let t = match n {
                        0 => "es hoy".into(),
                        1 => "es mañana".into(),
                        n => format!("faltan {n} días"),
                    };
                    h.texto(x + 122.0, y + 69.0, 16.0, Izquierda, w, Letra::Normal, TENUE, &t);
                    h.y += 104.0;
                }
                _ => {
                    titulo(&mut h, nombre, &mas);
                    let (mut x, y) = (h.x, h.y + 4.0);
                    for c in n.to_string().bytes() {
                        for (f, fila) in DIGITOS[(c - b'0') as usize].iter().enumerate() {
                            for col in 0..3 {
                                let r = Rect::new(x + col as f32 * 18.0, y + f as f32 * 18.0, 14.0, 14.0);
                                let llena = fila & (4 >> col) != 0;
                                let color = if llena { Color::Tinta } else { Color::Fijo(0xffffff14) };
                                h.t.push(Trazo::Rect { r, radio: 3.0, color });
                            }
                        }
                        x += 64.0;
                    }
                    let t = if *n == 1 { "día" } else { "días" };
                    h.texto(x, y + 84.0, 20.0, Izquierda, 46.0, Letra::Normal, Color::Detalle, t);
                    h.y += 98.0;
                }
            },
        },
    }
    let r = Rect::new(M, M, ancho, h.y + my - M);
    let (radio, borde, relleno) = fondo;
    let mut t = tarjeta(r, radio, borde, relleno);
    if let Some((de, a)) = cielo {
        t[0] = Trazo::Rect { r, radio, color: Color::Fijo(0xffffff50) };
        let dentro = Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0);
        t[1] = Trazo::Degradado { r: dentro, radio: radio - 1.0, de, a };
    }
    t.append(&mut h.t);
    (Escena { trazos: t, mascota: None, caja: Rect::new(0.0, 0.0, r.w + 2.0 * M, r.h + 2.0 * M) }, h.z)
}
