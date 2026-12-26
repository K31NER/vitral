use vitral_nucleo::*;

const TODOS: [Estilo; 5] = [Estilo::Pixel, Estilo::Paseo, Estilo::Orbita, Estilo::Cornisa, Estilo::Ventana];
const TODO: Opciones = Opciones { h24: false, fecha: true, mascota: true };

fn a_las(hora: u8, minuto: u8) -> Momento {
    Momento { hora, minuto, dia_semana: 4, dia: 24, mes: 12 }
}
fn sitio(e: Estilo, h: u8, m: u8) -> SitioMascota {
    componer(e, &a_las(h, m), &TODO).mascota.unwrap()
}

#[test]
fn hora_en_texto() {
    assert_eq!(a_las(0, 5).hora_texto(false), "12:05");
    assert_eq!(a_las(0, 5).hora_texto(true), "0:05");
    assert_eq!(a_las(13, 7).hora_texto(false), "1:07");
    assert_eq!(a_las(13, 7).hora_texto(true), "13:07");
}

#[test]
fn fechas_en_espanol() {
    assert_eq!(a_las(9, 0).fecha_larga(), "jueves, 24 de diciembre");
    assert_eq!(a_las(9, 0).fecha_corta(), "jue, 24 dic");
}

#[test]
fn actividad_en_los_bordes() {
    use Actividad::*;
    for (h, a) in
        [(6, Duerme), (7, Cafe), (9, Trabaja), (13, Come), (14, Trabaja), (18, Musica), (22, Musica), (23, Duerme)]
    {
        assert_eq!(a_las(h, 0).actividad(), a, "a las {h}");
    }
}

#[test]
fn pixel_tiene_35_celdas_por_cifra() {
    let e = componer(Estilo::Pixel, &a_las(10, 19), &TODO);
    let celdas: Vec<_> =
        e.trazos.iter().filter_map(|t| if let Trazo::Rect { color, .. } = t { Some(color) } else { None }).collect();
    assert_eq!(celdas.len(), 4 * 35 + 2);
    assert_eq!(celdas.iter().filter(|c| ***c == Color::Detalle).count(), 2);
}

#[test]
fn sin_fecha_ni_mascota() {
    for e in TODOS {
        let x = componer(e, &a_las(10, 19), &Opciones { h24: false, fecha: false, mascota: false });
        assert!(x.mascota.is_none());
        assert!(!x.trazos.iter().any(|t| matches!(t, Trazo::Texto { .. })), "{e:?}");
    }
}

/// Extremos de un trazo; el texto se estima con letra ancha.
fn extremos(t: &Trazo) -> Vec<(f32, f32)> {
    match t {
        Trazo::Rect { r, .. } | Trazo::Degradado { r, .. } | Trazo::Imagen { r, .. } => {
            vec![(r.x, r.y), (r.x + r.w, r.y + r.h)]
        }
        Trazo::Circulo { x, y, r, grosor, .. } => {
            vec![(x - r - grosor, y - r - grosor), (x + r + grosor, y + r + grosor)]
        }
        Trazo::Camino { pasos, .. } => pasos
            .iter()
            .filter_map(|p| match *p {
                Paso::Mover(x, y) | Paso::Linea(x, y) | Paso::Arco { x, y, .. } | Paso::Curva { x, y, .. } => {
                    Some((x, y))
                }
                Paso::Cerrar => None,
            })
            .collect(),
        Trazo::Texto { x, y, alto, alinear, texto, .. } => {
            let w = texto.chars().count() as f32 * alto * 0.56;
            let x0 = match alinear {
                Alinear::Izquierda => *x,
                Alinear::Centro => x - w / 2.0,
                Alinear::Derecha => x - w,
            };
            vec![(x0, y - alto), (x0 + w, y + alto * 0.3)]
        }
    }
}

#[test]
fn todo_cabe_en_la_caja_todo_el_dia() {
    for e in TODOS {
        for h24 in [false, true] {
            for t in 0..1440u16 {
                let m = Momento { hora: (t / 60) as u8, minuto: (t % 60) as u8, dia_semana: 3, dia: 30, mes: 9 };
                let x = componer(e, &m, &Opciones { h24, ..TODO });
                let c = x.caja;
                let mut p: Vec<_> = x.trazos.iter().flat_map(extremos).collect();
                let s = x.mascota.unwrap();
                let (sen, cos) = s.giro.to_radians().sin_cos();
                for (a, b) in [(-7.0, 0.0), (12.5, 0.0), (-7.0, -14.0), (12.5, -14.0)] {
                    p.push((s.x + (a * cos - b * sen) * s.escala, s.y + (a * sen + b * cos) * s.escala));
                }
                for (a, b) in p {
                    let dentro = a >= c.x && a <= c.x + c.w && b >= c.y && b <= c.y + c.h;
                    assert!(dentro, "{e:?} {t} h24={h24}: ({a}, {b}) fuera de {c:?}");
                }
            }
        }
    }
}

#[test]
fn paseo_va_y_vuelve() {
    assert_eq!(sitio(Estilo::Paseo, 10, 0).x, 1290.0);
    assert_eq!(sitio(Estilo::Paseo, 10, 59).x, 1770.0);
    assert_eq!(sitio(Estilo::Paseo, 11, 0).x, 1770.0);
}

#[test]
fn paseo_marca_el_minuto_sin_mascota() {
    for h in [10, 11] {
        for m in 0..60 {
            let e = componer(Estilo::Paseo, &a_las(h, m), &Opciones { mascota: false, ..TODO });
            let marcas = |c| e.trazos.iter().filter(|t| matches!(t, Trazo::Rect { color, .. } if *color == c)).count();
            assert_eq!((marcas(Color::Detalle), marcas(Color::Fijo(0x6b6964ff))), (m as usize + 1, 59 - m as usize));
            assert!(e.mascota.is_none());
        }
    }
}

#[test]
fn cornisa_avanza_de_cifra() {
    let x: Vec<_> = [0, 15, 30, 45].iter().map(|m| sitio(Estilo::Cornisa, 10, *m).x).collect();
    assert!(x.windows(2).all(|p| p[0] < p[1]), "{x:?}");
}

#[test]
fn ventana_sol_de_dia_y_luna_de_noche() {
    let sol = |h, m| {
        componer(Estilo::Ventana, &a_las(h, m), &TODO)
            .trazos
            .iter()
            .any(|t| matches!(t, Trazo::Circulo { color: Color::Fijo(0xf0bd5aff), .. }))
    };
    assert!(!sol(5, 59) && sol(6, 0) && sol(17, 59) && !sol(18, 0));
}

#[test]
fn entre_minutos_la_orbita_gira_por_el_lado_corto() {
    let (a, b) = (sitio(Estilo::Orbita, 10, 59), sitio(Estilo::Orbita, 11, 0));
    let medio = SitioMascota::entre(a, b, 0.5);
    assert!((medio.giro.rem_euclid(360.0) - 357.0).abs() < 0.1, "{medio:?}");
    let (a, b) = (sitio(Estilo::Orbita, 23, 59), sitio(Estilo::Orbita, 0, 0));
    assert!((SitioMascota::entre(a, b, 0.5).giro.rem_euclid(360.0) - 357.0).abs() < 0.1);
    assert_eq!(SitioMascota::entre(a, b, 1.0).x, b.x);
}

#[test]
fn claude_cambia_con_la_actividad_y_el_paso() {
    use Actividad::*;
    let v: Vec<_> = [Duerme, Cafe, Trabaja, Come, Musica].map(|a| format!("{:?}", claude(a, false))).into();
    for i in 0..5 {
        for j in 0..i {
            assert_ne!(v[i], v[j]);
        }
    }
    assert_ne!(format!("{:?}", claude(Cafe, true)), v[1]);
}

#[test]
fn svg_completo() {
    let e = componer(Estilo::Pixel, &a_las(10, 19), &TODO);
    let s = a_svg(&e, 0x8fc7e8, &claude(Actividad::Trabaja, false));
    assert!(
        s.starts_with("<svg")
            && s.ends_with("</svg>")
            && s.contains("#8fc7e8")
            && s.contains("jueves, 24 de diciembre")
    );
    let mal = componer(Estilo::Pixel, &a_las(10, 19), &TODO);
    let mal = Escena {
        trazos: vec![Trazo::Texto {
            x: 0.0,
            y: 0.0,
            alto: 9.0,
            alinear: Alinear::Centro,
            texto: "a<b&c".into(),
            ancho: 0.0,
            letra: Letra::Fina,
            color: Color::Tinta,
            tachado: false,
        }],
        ..mal
    };
    assert!(a_svg(&mal, 0, &[]).contains("a&lt;b&amp;c"));
}
