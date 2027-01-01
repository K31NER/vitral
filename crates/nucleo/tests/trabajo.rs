//! Limpieza, Proyectos, Sonido y Bandeja.
use vitral_nucleo::*;

const GB: u64 = 1 << 30;
const MB: u64 = 1 << 20;

fn ajuste(estilo: u8, compacto: bool) -> AjusteWidget {
    AjusteWidget { estilo, compacto, ..Default::default() }
}
fn acciones(c: Cual, estilo: u8, abierto: bool, d: &Datos) -> Vec<Accion> {
    componer_widget(c, &ajuste(estilo, false), abierto, d).1.into_iter().map(|z| z.1).collect()
}
fn textos(c: Cual, estilo: u8, abierto: bool, d: &Datos) -> Vec<String> {
    let t = componer_widget(c, &ajuste(estilo, false), abierto, d).0.trazos;
    t.into_iter().filter_map(|t| if let Trazo::Texto { texto, .. } = t { Some(texto) } else { None }).collect()
}
fn resto(nombre: &str, lenguaje: Lenguaje, bytes: u64) -> Resto {
    Resto { nombre: nombre.into(), ruta: format!(r"C:\p\{nombre}\target"), lenguaje, bytes }
}
fn sucio() -> Datos {
    Datos {
        restos: vec![
            resto("tienda", Lenguaje::Rust, 6 * GB + 205 * MB),
            resto("api", Lenguaje::JavaScript, 2 * GB),
            resto("tesis", Lenguaje::Python, 0),
        ],
        ..Default::default()
    }
}

#[test]
fn tamanos_como_se_leen() {
    assert_eq!(tamano(6 * GB + 205 * MB), "6,2 GB");
    assert_eq!(tamano(12 * GB + 700 * MB), "13 GB");
    assert_eq!(tamano(740 * MB), "740 MB");
    assert_eq!(tamano(1), "1 MB");
    assert_eq!(tamano(1023 * MB + MB / 2), "1,0 GB");
}

#[test]
fn limpieza_pregunta_antes_de_borrar() {
    let mut d = sucio();
    for (estilo, abierto) in [(0, false), (2, false), (3, true)] {
        let a = acciones(Cual::Limpieza, estilo, abierto, &d);
        assert!(a.contains(&Accion::Borrar(Borra::Uno(0))) && a.contains(&Accion::Borrar(Borra::Uno(1))), "{estilo}");
        // Lo ya limpio no tiene escoba
        assert!(!a.contains(&Accion::Borrar(Borra::Uno(2))));
        assert!(a.contains(&Accion::Medir));
        assert!(!a.iter().any(|a| matches!(a, Accion::BorrarSi | Accion::BorrarNo)));
    }
    d.borra = Some(Borra::Uno(0));
    for (estilo, abierto) in [(0, false), (2, false), (3, true)] {
        let a = acciones(Cual::Limpieza, estilo, abierto, &d);
        assert!(a.contains(&Accion::BorrarSi) && a.contains(&Accion::BorrarNo), "{estilo}");
        assert!(!a.contains(&Accion::Borrar(Borra::Uno(0))));
        assert!(textos(Cual::Limpieza, estilo, abierto, &d).contains(&"¿Borrar 6,2 GB?".into()));
    }
    assert!(textos(Cual::Limpieza, 0, false, &d).contains(&"limpio".into()));
}

#[test]
fn limpieza_total() {
    let mut d = sucio();
    let ver = [Accion::VerResto(0), Accion::VerResto(1)];
    assert_eq!(acciones(Cual::Limpieza, 1, false, &d), [Accion::Medir, ver[0], ver[1], Accion::Borrar(Borra::Todo)]);
    assert!(textos(Cual::Limpieza, 1, false, &d).contains(&"8,2 GB".into()));
    d.borra = Some(Borra::Todo);
    assert_eq!(
        acciones(Cual::Limpieza, 1, false, &d),
        [Accion::Medir, ver[0], ver[1], Accion::BorrarSi, Accion::BorrarNo]
    );
    // Una pregunta hecha desde otro estilo no puede confundirse con borrarlo todo
    d.borra = Some(Borra::Uno(0));
    assert_eq!(acciones(Cual::Limpieza, 1, false, &d), [Accion::Medir, ver[0], ver[1], Accion::Borrar(Borra::Todo)]);
    d.borra = None;
    d.restos.iter_mut().for_each(|r| r.bytes = 0);
    assert_eq!(acciones(Cual::Limpieza, 1, false, &d), [Accion::Medir]);
    assert!(textos(Cual::Limpieza, 1, false, &d).contains(&"Todo limpio".into()));
}

#[test]
fn limpieza_ocupada_no_deja_borrar() {
    let d = Datos { limpiando: Some("Midiendo…"), borra: Some(Borra::Uno(0)), ..sucio() };
    for (estilo, abierto) in [(0, false), (1, false), (2, false), (3, true)] {
        assert!(acciones(Cual::Limpieza, estilo, abierto, &d).is_empty(), "{estilo}");
        assert!(textos(Cual::Limpieza, estilo, abierto, &d).contains(&"Midiendo…".into()), "{estilo}");
    }
}

#[test]
fn iconos_de_lenguaje_con_el_color_de_detalle() {
    let n = |d: &Datos| {
        let t = componer_widget(Cual::Limpieza, &ajuste(0, false), false, d).0.trazos;
        t.iter().filter(|t| matches!(t, Trazo::Camino { color: Color::Detalle, .. })).count()
    };
    for l in [Lenguaje::Rust, Lenguaje::JavaScript, Lenguaje::Python] {
        let d = Datos { restos: vec![resto("a", l, GB)], ..Default::default() };
        assert!(n(&d) > 0, "{l:?}");
    }
}

#[test]
fn que_carpetas_se_pueden_borrar() {
    let l = |carpeta: &str, junto: &[&str]| Lenguaje::de_resto(carpeta, |f| junto.contains(&f));
    assert_eq!(l("target", &["Cargo.toml"]), Some(Lenguaje::Rust));
    assert_eq!(l("target", &["pom.xml"]), None);
    assert_eq!(l("node_modules", &["package.json"]), Some(Lenguaje::JavaScript));
    assert_eq!(l("node_modules", &[]), None);
    for f in ["requirements.txt", "pyproject.toml", "Pipfile"] {
        assert_eq!(l(".venv", &[f]), Some(Lenguaje::Python));
        assert_eq!(l("venv", &[f]), Some(Lenguaje::Python));
    }
    // Sin la lista de paquetes no se podría volver a crear
    assert_eq!(l(".venv", &["main.py"]), None);
    assert_eq!(l("src", &["Cargo.toml", "package.json"]), None);
}

fn repos() -> Datos {
    let p = |nombre: &str, rama: &str, cambios, minutos| Proyecto {
        nombre: nombre.into(),
        ruta: format!(r"C:\p\{nombre}"),
        rama: rama.into(),
        cambios,
        minutos,
    };
    Datos {
        proyectos: vec![p("tienda", "main", 3, 20), p("api", "pagos", 0, 1500), p("tesis", "main", 1, 6000)],
        ..Default::default()
    }
}

#[test]
fn proyectos_abre_sus_botones() {
    let mut d = repos();
    let filas = [Accion::Proyecto(0), Accion::Proyecto(1), Accion::Proyecto(2)];
    for (estilo, abierto) in [(0, false), (2, false), (3, true)] {
        assert_eq!(acciones(Cual::Proyectos, estilo, abierto, &d), filas, "{estilo}");
    }
    d.proyecto = Some(1);
    let con = [Ir::Editor, Ir::Terminal, Ir::Carpeta].map(|i| Accion::Ir(1, i));
    for (estilo, abierto) in [(0, false), (2, false), (3, true)] {
        let a = acciones(Cual::Proyectos, estilo, abierto, &d);
        assert_eq!(a, [&filas[..2], &con[..], &filas[2..]].concat(), "{estilo}");
    }
    let t = textos(Cual::Proyectos, 0, false, &d);
    for x in ["3 cambios", "al día", "1 cambio", "pagos"] {
        assert!(t.contains(&x.into()), "{x}");
    }
    assert!(textos(Cual::Proyectos, 2, false, &d).contains(&"+3".into()));
    assert!(textos(Cual::Proyectos, 3, false, &d).contains(&"2 proyectos a medias".into()));
}

#[test]
fn retomar_ensena_uno_y_pasa_al_siguiente() {
    let mut d = repos();
    assert_eq!(acciones(Cual::Proyectos, 1, false, &d), [Accion::Otro, Accion::Ir(0, Ir::Editor)]);
    assert!(textos(Cual::Proyectos, 1, false, &d).contains(&"Lo último, hace 20 min".into()));
    d.retomar = 4;
    assert_eq!(acciones(Cual::Proyectos, 1, false, &d), [Accion::Otro, Accion::Ir(1, Ir::Editor)]);
    d.proyectos.truncate(1);
    assert_eq!(acciones(Cual::Proyectos, 1, false, &d), [Accion::Ir(0, Ir::Editor)]);
    d.proyectos.clear();
    assert!(acciones(Cual::Proyectos, 1, false, &d).is_empty());
}

#[test]
fn cuanto_hace() {
    let casos = [(0, "ahora"), (1, "hace 1 min"), (59, "hace 59 min"), (60, "hace 1 h"), (1439, "hace 23 h")];
    for (m, t) in casos.into_iter().chain([(1440, "ayer"), (2880, "hace 2 días"), (90 * 1440, "hace 90 días")]) {
        assert_eq!(hace(m), t);
    }
}

fn suena() -> Datos {
    let c = |nombre: &str, volumen, mudo| Canal { nombre: nombre.into(), volumen, mudo };
    Datos {
        sonido: Sonido {
            canales: vec![c("General", 70, false), c("Música", 45, true), c("Navegador", 80, false)],
            salidas: vec!["Altavoces".into(), "Auriculares".into()],
            salida: 0,
        },
        ..Default::default()
    }
}

#[test]
fn sonido_mueve_silencia_y_cambia_de_salida() {
    let d = suena();
    for (estilo, abierto, de_pie) in [(0, false, false), (1, false, true), (3, true, false)] {
        let a = acciones(Cual::Sonido, estilo, abierto, &d);
        for i in 0..3 {
            assert!(a.contains(&Accion::Volumen { canal: i, de_pie }), "{estilo} {i}");
            assert!(a.contains(&Accion::Silenciar(i)), "{estilo} {i}");
        }
    }
    let a = acciones(Cual::Sonido, 0, false, &d);
    assert!(a.contains(&Accion::Salida(1)) && !a.contains(&Accion::Salida(0)));
    let a = acciones(Cual::Sonido, 2, false, &d);
    assert_eq!(a, [Accion::Subir(-5), Accion::Salida(1), Accion::Subir(5)]);
    assert_eq!(acciones(Cual::Sonido, 3, false, &d), [Accion::Volumen { canal: 0, de_pie: false }]);
}

#[test]
fn volumen_segun_donde_se_toca() {
    let r = Rect::new(100.0, 50.0, 220.0, 30.0);
    // El tirador mide 18: en los extremos su centro no llega al borde
    assert_eq!(volumen_en(&r, 90.0, 0.0, false), 0);
    assert_eq!(volumen_en(&r, 109.0, 0.0, false), 0);
    assert_eq!(volumen_en(&r, 210.0, 0.0, false), 50);
    assert_eq!(volumen_en(&r, 400.0, 0.0, false), 100);
    let r = Rect::new(0.0, 100.0, 30.0, 118.0);
    assert_eq!(volumen_en(&r, 0.0, 109.0, true), 100);
    assert_eq!(volumen_en(&r, 0.0, 209.0, true), 0);
}

#[test]
fn sin_sonido_no_hay_botones() {
    for (estilo, abierto) in [(0, false), (1, false), (2, false), (3, false), (3, true)] {
        assert!(acciones(Cual::Sonido, estilo, abierto, &Datos::default()).is_empty());
    }
}

fn llena() -> Datos {
    let b = [r"C:\u\informe.pdf", r"C:\u\foto.png", r"D:\logo.zip"];
    Datos { bandeja: b.map(Into::into).into(), ..Default::default() }
}

#[test]
fn bandeja_ensena_nombres_y_quita() {
    let d = llena();
    for (estilo, abierto) in [(0, false), (1, false), (3, true)] {
        let t = textos(Cual::Bandeja, estilo, abierto, &d);
        assert!(t.contains(&"informe.pdf".into()) && t.contains(&"logo.zip".into()), "{estilo}");
        let a = acciones(Cual::Bandeja, estilo, abierto, &d);
        assert!(a.contains(&Accion::Archivo(0)) && a.contains(&Accion::QuitarArchivo(2)), "{estilo}");
        assert!(a.contains(&Accion::Vaciar), "{estilo}");
    }
    assert_eq!(acciones(Cual::Bandeja, 2, false, &d), [Accion::Archivos]);
    assert!(textos(Cual::Bandeja, 3, false, &d).contains(&"3 archivos".into()));
    let vacia = Datos::default();
    for estilo in 0..4 {
        assert!(acciones(Cual::Bandeja, estilo, false, &vacia).is_empty());
    }
    assert!(textos(Cual::Bandeja, 3, false, &vacia).contains(&"Bandeja vacía".into()));
}

/// Windows deja pasar los clics, y lo que se suelta, por donde no hay nada pintado.
#[test]
fn la_pila_se_puede_tocar_entera() {
    let e = componer_widget(Cual::Bandeja, &ajuste(2, false), false, &Datos::default()).0;
    let Trazo::Rect { color: Color::Fijo(c), .. } = e.trazos[0] else { panic!() };
    assert!(c & 0xff > 0);
}

#[test]
fn bandeja_se_guarda_sin_repetir() {
    let c = std::env::temp_dir().join(format!("vitral-bandeja-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&c);
    let (b, _) = Bandeja::cambiar(&c, |b| {
        b.anadir([r"C:\a\uno.txt".into(), r"C:\A\UNO.txt".into(), r"C:\a\dos.txt".into()]);
        b.anadir((0..100).map(|i| format!(r"C:\{i}")));
    })
    .unwrap();
    assert_eq!(b.archivos[..2], [r"C:\a\uno.txt", r"C:\a\dos.txt"]);
    assert_eq!(b.archivos.len(), MAX_BANDEJA);
    assert_eq!(Bandeja::leer(&c).unwrap().0, b);
    let _ = std::fs::remove_dir_all(&c);
}

#[test]
fn numeros_del_compacto() {
    let t = Datos { bandeja: llena().bandeja, proyectos: repos().proyectos, sonido: suena().sonido, ..sucio() };
    let i = |c, d: &Datos| insignia(c, d);
    assert_eq!(i(Cual::Limpieza, &t).as_deref(), Some("8 GB"));
    assert_eq!(i(Cual::Proyectos, &t).as_deref(), Some("2"));
    assert_eq!(i(Cual::Sonido, &t).as_deref(), Some("70"));
    assert_eq!(i(Cual::Bandeja, &t).as_deref(), Some("3"));
    let poco = Datos { restos: vec![resto("a", Lenguaje::Rust, 40 * MB)], ..Default::default() };
    assert_eq!(i(Cual::Limpieza, &poco).as_deref(), Some("40 MB"));
    for c in [Cual::Limpieza, Cual::Proyectos, Cual::Sonido, Cual::Bandeja] {
        assert_eq!(i(c, &Datos::default()), None);
    }
}

#[test]
fn tamano_del_circulo_compacto() {
    let t = |mb: u64| vitral_nucleo::tamano_corto(mb << 20);
    assert_eq!([t(0), t(77), t(1010), t(6350), t(5_000_000)], ["1 MB", "77 MB", "999 MB", "6 GB", "999 GB"]);
}

#[test]
fn el_icono_o_el_nombre_abren_el_proyecto() {
    let d = sucio();
    for (estilo, abierto) in [(0, false), (1, false), (2, false), (3, true)] {
        let z = componer_widget(Cual::Limpieza, &ajuste(estilo, false), abierto, &d).1;
        let (ver, _) = z.iter().find(|z| z.1 == Accion::VerResto(1)).expect("se puede abrir");
        // Ni pisa la escoba ni ocupa toda la fila, que sirve para mover el widget
        assert!(ver.w > 40.0 && ver.w < 200.0, "{estilo} {ver:?}");
        for (otra, _) in z.iter().filter(|z| matches!(z.1, Accion::Borrar(_))) {
            let aparte = ver.x + ver.w <= otra.x || ver.y + ver.h <= otra.y || otra.y + otra.h <= ver.y;
            assert!(aparte, "{estilo} {ver:?} {otra:?}");
        }
    }
    // Lo ya limpio también se abre; en Total no sale
    assert!(acciones(Cual::Limpieza, 0, false, &d).contains(&Accion::VerResto(2)));
    assert!(!acciones(Cual::Limpieza, 1, false, &d).contains(&Accion::VerResto(2)));
}
