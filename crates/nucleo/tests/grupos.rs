use std::{fs, path::PathBuf};
use vitral_nucleo::*;

fn carpeta(n: &str) -> PathBuf {
    let c = std::env::temp_dir().join(format!("vitral-grupos-{n}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&c);
    c
}
fn nombres(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("Carpeta con un nombre larguísimo número {i}")).collect()
}

#[test]
fn guardar_y_leer() {
    let c = carpeta("ida");
    let mut g = Grupos::default();
    let id = g.crear("Proyectos «2026»", &["uno".into(), "dos".into()]);
    g.grupos[0].posicion = Some((1640.0, 40.0));
    g.grupos[0].estilo = EstiloGrupo::Pila;
    g.guardar(&c).unwrap();
    assert_eq!(Grupos::leer(&c).unwrap().0, g);
    assert_eq!(g.crear("Otro", &["tres".into()]), id + 1);
}

#[test]
fn danado_se_aparta() {
    let c = carpeta("roto");
    fs::create_dir_all(&c).unwrap();
    fs::write(c.join("grupos.toml"), "[[[").unwrap();
    let (g, roto) = Grupos::leer(&c).unwrap();
    assert!(g.grupos.is_empty());
    assert!(roto.unwrap().ends_with("grupos.roto.toml"));
}

#[test]
fn una_carpeta_en_un_solo_grupo() {
    let mut g = Grupos::default();
    let a = g.crear("A", &["uno".into(), "dos".into()]);
    let b = g.crear("B", &["DOS".into(), "tres".into()]);
    assert_eq!(g.de(a).unwrap().carpetas, ["uno"]);
    assert_eq!(g.de(b).unwrap().carpetas, ["DOS", "tres"]);
    g.poner(a, &["uno".into(), "tres".into(), "Uno".into()]);
    assert_eq!(g.de(a).unwrap().carpetas, ["uno", "tres"]);
    assert_eq!(g.de(b).unwrap().carpetas, ["DOS"]);
    g.quitar(a);
    assert!(g.de(a).is_none());
}

#[test]
fn solo_carpetas_directas_del_escritorio() {
    let c = carpeta("fuera");
    let mut g = Grupos::default();
    let malas = ["", ".", "..", r"a\b", "a/b", "C:", r"C:\Windows"].map(String::from);
    let a = g.crear("A", &malas);
    assert!(g.de(a).unwrap().carpetas.is_empty());
    // También si alguien edita el archivo a mano
    fs::create_dir_all(&c).unwrap();
    fs::write(c.join("grupos.toml"), "[[grupos]]\nid = 1\nnombre = 'x'\ncarpetas = ['..\\Documents', 'bien']").unwrap();
    assert_eq!(Grupos::leer(&c).unwrap().0.grupos[0].carpetas, ["bien"]);
}

#[test]
fn todos_los_estilos_caben_en_su_caja() {
    for e in EstiloGrupo::TODOS {
        for n in [0, 1, 2, 3, 4, 5, 9, 20] {
            let (x, zonas) = componer_grupo(e, "Un nombre de grupo bastante largo", &nombres(n), false);
            revisar(&x, &format!("{e:?} con {n}"));
            assert_eq!(zonas.len(), if e == EstiloGrupo::Repisa { n } else { 0 });
        }
    }
}

#[test]
fn compacto_con_nombre_y_cuantas_hay() {
    let textos = |x: &Escena| -> Vec<String> {
        x.trazos
            .iter()
            .filter_map(|t| if let Trazo::Texto { texto, .. } = t { Some(texto.clone()) } else { None })
            .collect()
    };
    for (n, numero) in [(1, "1"), (11, "11"), (MAX_CARPETAS, "40")] {
        let x = componer_grupo_compacto(Some("Proyectos varios"), &nombres(n), false);
        revisar(&x, &format!("compacto con {n}"));
        assert_eq!(textos(&x), [numero, "Proyectos varios"]);
        let imagenes = x.trazos.iter().filter(|t| matches!(t, Trazo::Imagen { .. })).count();
        assert_eq!(imagenes, 1, "una sola carpeta dibujada");
    }
    let vacio = componer_grupo_compacto(Some("Vacío"), &[], false);
    assert_eq!(textos(&vacio), ["Vacío"]);
}

#[test]
fn el_compacto_se_guarda_y_de_fabrica_esta_apagado() {
    let d = carpeta("compacto");
    let (g, _) = Grupos::cambiar(&d, |g| {
        g.crear("A", &nombres(2));
        g.crear("B", &nombres(1));
        g.de_mut(2).unwrap().compacto = true;
    })
    .unwrap();
    assert!(!g.de(1).unwrap().compacto);
    assert_eq!(Grupos::leer(&d).unwrap().0, g);
}

fn revisar(x: &Escena, que: &str) {
    for t in &x.trazos {
        let r = match t {
            Trazo::Rect { r, .. } => *r,
            Trazo::Imagen { r, giro, .. } => {
                let m = if *giro == 0.0 { 0.0 } else { r.h * 0.42 };
                Rect::new(r.x - m, r.y, r.w + 2.0 * m, r.h)
            }
            Trazo::Texto { x, y, alto, alinear, ancho, .. } => {
                assert!(*ancho > 0.0, "{que}: texto sin límite");
                let x0 = match alinear {
                    Alinear::Izquierda => *x,
                    Alinear::Centro => x - ancho / 2.0,
                    Alinear::Derecha => x - ancho,
                };
                Rect::new(x0, y - alto, *ancho, alto * 1.3)
            }
            _ => continue,
        };
        let c = x.caja;
        assert!(
            r.x >= c.x && r.y >= c.y && r.x + r.w <= c.x + c.w && r.y + r.h <= c.y + c.h,
            "{que}: {r:?} fuera de {c:?}"
        );
    }
}

#[test]
fn ventana_de_carpetas() {
    for n in [1, 2, 6, 9, 20, MAX_CARPETAS] {
        let (x, zonas) = componer_abierto("Proyectos", &nombres(n));
        revisar(&x, &format!("abierto con {n}"));
        assert_eq!(zonas.len(), n);
        for (i, a) in zonas.iter().enumerate() {
            assert!(zonas[..i].iter().all(|b| !a.toca(b)), "zonas solapadas con {n}");
        }
        assert!(x.caja.w <= 1200.0 && x.caja.h <= 640.0, "con {n}: {:?}", x.caja);
    }
}

#[test]
fn maximo_de_carpetas() {
    let mut g = Grupos::default();
    let a = g.crear("A", &nombres(MAX_CARPETAS + 5));
    assert_eq!(g.de(a).unwrap().carpetas.len(), MAX_CARPETAS);
}

#[test]
fn abierto_al_lado_y_entero() {
    let area = Rect::new(0.0, 0.0, 1920.0, 1032.0);
    let junto = |g, w, h| junto_a(g, (w, h), area);
    // Lo normal en este escritorio: a la izquierda del grupo
    assert_eq!(junto(Rect::new(1640.0, 40.0, 120.0, 130.0), 330.0, 270.0), (1298.0, 40.0));
    // Pegado a la izquierda, se abre a la derecha
    assert_eq!(junto(Rect::new(10.0, 40.0, 120.0, 130.0), 330.0, 270.0), (142.0, 40.0));
    // Abajo del todo, sube lo necesario
    assert_eq!(junto(Rect::new(1640.0, 900.0, 120.0, 130.0), 330.0, 270.0).1, 762.0);
    let (x, y) = junto(Rect::new(300.0, 40.0, 1400.0, 130.0), 1000.0, 500.0);
    assert!(x >= 0.0 && x + 1000.0 <= 1920.0 && y >= 0.0);
}

#[test]
fn imagen_de_la_mascota() {
    let c = carpeta("masc");
    let m = c.join("mascotas").join("gato");
    fs::create_dir_all(&m).unwrap();
    assert_eq!(imagen_mascota("gato", Pose::Cafe, &c), None); // sin PNG: se usa Cuco
    fs::write(m.join("base.png"), "x").unwrap();
    assert_eq!(imagen_mascota("gato", Pose::Cafe, &c), Some(m.join("base.png")));
    fs::write(m.join("cafe.png"), "x").unwrap();
    assert_eq!(imagen_mascota("gato", Pose::Cafe, &c), Some(m.join("cafe.png")));
    assert_eq!(imagen_mascota(CUCO, Pose::Base, &c), None);
    // Quien tenía la mascota de antes de la 0.3.0 pasa a Cuco, sin perder el resto de ajustes
    assert_eq!(imagen_mascota("claude", Pose::Base, &c), None);
    assert_eq!(imagen_mascota(r"..\mascotas\gato", Pose::Base, &c), None);
}

#[test]
fn miniatura_del_grupo_en_svg() {
    let s = a_svg(&componer_grupo(EstiloGrupo::Pila, "A", &nombres(5), false).0, 0, &[]);
    assert_eq!(s.matches("#ffd45e").count(), 3);
}

#[test]
fn accesos_directos_solo_si_el_grupo_los_acepta() {
    let mut g = Grupos::default();
    let id = g.crear("A", &["uno".into()]);
    assert!(!g.de(id).unwrap().accesos, "apagado de serie");
    g.aceptar(id, true);
    g.poner(id, &["uno".into(), "GIA.lnk".into(), "Juego.URL".into()]);
    assert_eq!(g.de(id).unwrap().carpetas, ["uno", "GIA.lnk", "Juego.URL"]);
    g.aceptar(id, false);
    assert!(!g.de(id).unwrap().accesos);
    assert_eq!(g.de(id).unwrap().carpetas, ["uno"], "al apagarlo salen del grupo");
}

#[test]
fn el_nombre_de_un_acceso_va_sin_extension() {
    for (n, v) in
        [("GIA.lnk", "GIA"), ("Juego.URL", "Juego"), ("v1.2", "v1.2"), ("nota.txt", "nota.txt"), (".lnk", ".lnk")]
    {
        assert_eq!(nombre_visible(n), v);
        assert_eq!(es_acceso(n), n != v, "{n}");
    }
    let (x, _) = componer_abierto("A", &["GIA.lnk".into()]);
    assert!(x.trazos.iter().any(|t| matches!(t, Trazo::Texto { texto, .. } if texto == "GIA")));
}

#[test]
fn donde_esta_cada_cosa() {
    let c = carpeta("ubicar");
    let (mio, comun) = (c.join("mio"), c.join("comun"));
    for d in [mio.join("uno"), comun.join("ajena")] {
        fs::create_dir_all(d).unwrap();
    }
    for f in
        [mio.join("nota"), mio.join("GIA.lnk"), comun.join("GIA.lnk"), comun.join("Steam.lnk"), comun.join("nota2")]
    {
        fs::write(f, "x").unwrap();
    }
    let l = [mio.clone(), comun.clone()];
    assert_eq!(ubicar(&l, "uno"), Some(mio.join("uno")));
    assert_eq!(ubicar(&l, "GIA.lnk"), Some(mio.join("GIA.lnk")), "primero el propio");
    assert_eq!(ubicar(&l, "Steam.lnk"), Some(comun.join("Steam.lnk")));
    for n in ["nota", "nota2", "ajena", "no.lnk"] {
        assert_eq!(ubicar(&l, n), None, "{n}");
    }
}

/// Cuántas imágenes y cuántas carpetas de línea se dibujan.
fn dibujos(x: &Escena) -> (usize, usize) {
    let cuenta = |f: fn(&Trazo) -> bool| x.trazos.iter().filter(|t| f(t)).count();
    let linea = |t: &Trazo| matches!(t, Trazo::Camino { relleno: false, color: Color::Detalle, .. });
    (cuenta(|t| matches!(t, Trazo::Imagen { .. })), cuenta(linea))
}

#[test]
fn compacto_sin_nombre_mide_como_los_demas_widgets() {
    let g = Grupo { nombre: "Proyectos".into(), compacto: true, sin_nombre: true, ..Default::default() };
    let x = componer_cerrado(&g, &nombres(11)).0;
    let a = AjusteWidget { compacto: true, ..Default::default() };
    assert_eq!(x.caja, componer_widget(Cual::Limpieza, &a, false, &Datos::default()).0.caja);
    revisar(&x, "compacto sin nombre");
    let textos = x.trazos.iter().filter(|t| matches!(t, Trazo::Texto { .. })).count();
    assert_eq!(textos, 1, "solo el número");
    // Con nombre sigue como estaba, y fuera del compacto el nombre no se esconde
    let con = componer_cerrado(&Grupo { sin_nombre: false, ..g.clone() }, &nombres(11)).0;
    assert!(con.caja.w > x.caja.w && con.caja.h > x.caja.h);
    let normal = componer_cerrado(&Grupo { compacto: false, ..g }, &nombres(11)).0;
    assert!(normal.trazos.iter().any(|t| matches!(t, Trazo::Texto { texto, .. } if texto == "Proyectos")));
}

#[test]
fn icono_de_linea_en_todos_los_modos() {
    let dentro: Vec<String> = ["Clases", "GIA.lnk", "Otros", "Tesis"].map(String::from).into();
    let hacer = |estilo, compacto, linea| {
        dibujos(&componer_cerrado(&Grupo { estilo, compacto, linea, ..Default::default() }, &dentro).0)
    };
    // Lo de dentro que no es una carpeta conserva su icono
    for (e, normal, linea) in [
        (EstiloGrupo::Cuadricula, 4, (1, 3)),
        (EstiloGrupo::Pila, 3, (1, 2)),
        (EstiloGrupo::Capsula, 1, (0, 1)),
        (EstiloGrupo::Repisa, 4, (1, 3)),
    ] {
        assert_eq!(hacer(e, false, false), (normal, 0), "{e:?}");
        assert_eq!(hacer(e, false, true), linea, "{e:?}");
        assert_eq!(hacer(e, true, false), (1, 0));
        assert_eq!(hacer(e, true, true), (0, 1));
    }
    // Aunque lo primero sea un programa, el icono que representa al grupo es una carpeta
    let g = Grupo { linea: true, estilo: EstiloGrupo::Capsula, ..Default::default() };
    assert_eq!(dibujos(&componer_cerrado(&g, &["GIA.lnk".into()]).0), (0, 1));
    assert_eq!(dibujos(&componer_cerrado(&g, &[]).0), (0, 0));
}
