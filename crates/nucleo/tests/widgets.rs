use std::{fs, path::PathBuf};
use vitral_nucleo::*;

fn carpeta(n: &str) -> PathBuf {
    let c = std::env::temp_dir().join(format!("vitral-widgets-{n}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&c);
    c
}
fn datos(tareas: usize, puertos: usize) -> Datos {
    let largo = "Un nombre larguísimo que no cabe de ninguna manera en una sola línea";
    Datos {
        tareas: (0..tareas).map(|i| Tarea { texto: format!("{i} {largo}"), hecha: i % 2 == 1 }).collect(),
        puertos: (0..puertos)
            .map(|i| Puerto {
                puerto: 3000 + i as u16,
                pid: i as u32,
                programa: "node".into(),
                proyecto: if i % 2 == 0 { largo.into() } else { String::new() },
                web: true,
                cerrable: true,
            })
            .collect(),
        equipo: Equipo { bateria: Some(76), memoria: 52, disco: 100 },
    }
}
fn ajuste(estilo: u8, compacto: bool) -> AjusteWidget {
    AjusteWidget { estilo, compacto, ..Default::default() }
}
fn acciones(c: Cual, a: &AjusteWidget, abierto: bool, d: &Datos) -> Vec<Accion> {
    componer_widget(c, a, abierto, d).1.into_iter().map(|z| z.1).collect()
}

#[test]
fn iniciales_ocultos_y_naranjas() {
    let (w, roto) = Widgets::leer(&carpeta("vacia")).unwrap();
    assert!(roto.is_none());
    for c in Cual::TODOS {
        assert_eq!(
            *w.de(c),
            AjusteWidget { visible: false, estilo: 0, detalle: 0xe07a55, compacto: false, posicion: None }
        );
    }
}

#[test]
fn widgets_se_guardan_y_se_corrigen() {
    let c = carpeta("ida");
    let w = Widgets::cambiar(&c, |w| {
        w.de_mut(Cual::Puertos).posicion = Some((420.0, 370.5));
        w.de_mut(Cual::Equipo).estilo = 200;
        w.de_mut(Cual::Equipo).detalle = 0xff123456;
    });
    assert!(w.is_ok());
    let w = Widgets::leer(&c).unwrap().0;
    assert_eq!(w.de(Cual::Puertos).posicion, Some((420.0, 370.5)));
    assert_eq!((w.de(Cual::Equipo).estilo, w.de(Cual::Equipo).detalle), (3, 0x123456));
}

#[test]
fn pendientes_anadir_marcar_y_limpiar() {
    let c = carpeta("pendientes");
    let (p, _) = Pendientes::cambiar(&c, |p| {
        assert!(!p.anadir("   \r\n"));
        assert!(p.anadir("  Llamar\r\nal «banco»  "));
        assert!(p.anadir(&"ñ".repeat(300)));
        p.alternar(0);
        p.alternar(9);
    })
    .unwrap();
    assert_eq!(p.tareas[0], Tarea { texto: "Llamar al «banco»".into(), hecha: true });
    assert_eq!(p.tareas[1].texto.chars().count(), 60);
    assert_eq!(p.faltan(), 1);
    assert_eq!(Pendientes::leer(&c).unwrap().0, p);
    let (p, _) = Pendientes::cambiar(&c, |p| p.limpiar()).unwrap();
    assert_eq!((p.tareas.len(), p.faltan()), (1, 1));
}

#[test]
fn todo_cabe_en_su_caja() {
    for c in Cual::TODOS {
        for estilo in 0..4 {
            for (compacto, abierto) in [(false, false), (false, true), (true, false), (true, true)] {
                for n in [0, 1, 2, 5, 40] {
                    let (e, zonas) = componer_widget(c, &ajuste(estilo, compacto), abierto, &datos(n, n));
                    let caja = e.caja;
                    let caso = format!("{c:?} {estilo} {compacto} {abierto} {n}");
                    assert!(caja.h < 800.0, "{caso}: {caja:?}");
                    let dentro = |r: &Rect| {
                        r.x >= caja.x && r.y >= caja.y && r.x + r.w <= caja.x + caja.w && r.y + r.h <= caja.y + caja.h
                    };
                    for t in &e.trazos {
                        let r = match t {
                            Trazo::Rect { r, .. } => *r,
                            Trazo::Circulo { x, y, r, .. } => Rect::new(x - r, y - r, 2.0 * r, 2.0 * r),
                            Trazo::Texto { x, y, alto, ancho, alinear, .. } => {
                                assert!(*ancho > 0.0, "{caso}: texto sin límite");
                                let x = match alinear {
                                    Alinear::Izquierda => *x,
                                    Alinear::Centro => x - ancho / 2.0,
                                    Alinear::Derecha => x - ancho,
                                };
                                Rect::new(x, y - alto, *ancho, *alto)
                            }
                            _ => continue,
                        };
                        assert!(dentro(&r), "{caso}: {t:?} fuera de {caja:?}");
                    }
                    for (i, (z, a)) in zonas.iter().enumerate() {
                        assert!(dentro(z), "{caso}: {a:?}");
                        // La primera zona que contiene el punto gana: la × va antes que su fila
                        assert!(zonas[..i].iter().all(|o| !(o.0.contiene(z.x, z.y))), "{caso}: {a:?} tapada");
                    }
                }
            }
        }
    }
}

#[test]
fn recogido_no_tiene_botones_y_lleva_numero() {
    let d = datos(3, 4);
    for c in Cual::TODOS {
        assert!(acciones(c, &ajuste(0, true), false, &d).is_empty());
    }
    assert_eq!(insignia(Cual::Pendientes, &d).as_deref(), Some("2"));
    assert_eq!(insignia(Cual::Puertos, &d).as_deref(), Some("4"));
    assert_eq!(insignia(Cual::Equipo, &d).as_deref(), Some("76%"));
    assert_eq!(insignia(Cual::Puertos, &datos(0, 120)).as_deref(), Some("99+"));
    assert_eq!(insignia(Cual::Pendientes, &datos(0, 0)), None);
    let sin = Datos { equipo: Equipo { bateria: None, memoria: 52, disco: 1 }, ..Default::default() };
    assert_eq!(insignia(Cual::Equipo, &sin).as_deref(), Some("52%"));
}

#[test]
fn acciones_de_cada_estilo() {
    let d = datos(3, 2);
    let p = Cual::Pendientes;
    let lista = [Accion::Nueva, Accion::Tarea(0), Accion::Tarea(1), Accion::Tarea(2), Accion::Limpiar];
    for (estilo, abierto) in [(0, false), (1, false), (3, true)] {
        assert_eq!(acciones(p, &ajuste(estilo, false), abierto, &d), lista, "{estilo}");
    }
    // Siguiente enseña la primera sin hacer
    let mut e = d.clone();
    e.tareas[0].hecha = true;
    assert_eq!(acciones(p, &ajuste(2, false), false, &e), [Accion::Nueva, Accion::Tarea(2)]);
    assert!(acciones(p, &ajuste(3, false), false, &d).is_empty());
    // Desplegado desde el círculo, la cápsula sale ya abierta
    assert_eq!(acciones(p, &ajuste(3, true), true, &d), lista);

    let mut d = d;
    (d.puertos[1].web, d.puertos[1].cerrable) = (false, false);
    for (estilo, abierto) in [(0, false), (1, false), (2, false), (3, true)] {
        let a = acciones(Cual::Puertos, &ajuste(estilo, false), abierto, &d);
        assert_eq!(a, [Accion::CerrarPuerto(3000), Accion::AbrirPuerto(3000)], "{estilo}");
    }
    assert!(acciones(Cual::Equipo, &ajuste(0, false), false, &d).is_empty());
}

#[test]
fn se_despliega_solo_lo_que_se_puede() {
    assert!(se_despliega(Cual::Pendientes, &ajuste(3, false)));
    assert!(se_despliega(Cual::Puertos, &ajuste(3, false)));
    assert!(!se_despliega(Cual::Equipo, &ajuste(3, false)));
    assert!(!se_despliega(Cual::Pendientes, &ajuste(0, false)));
    for c in Cual::TODOS {
        assert!(se_despliega(c, &ajuste(0, true)));
    }
}

#[test]
fn que_es_un_servidor() {
    let s = |n: &str, r: Option<&str>, p| servidor(n, r, p).map(|s| (s.web, s.propio));
    assert_eq!(s("node.exe", Some(r"C:\Program Files\nodejs\node.exe"), 5173), Some((true, true)));
    assert_eq!(s("Python.exe", Some(r"C:\Users\x\AppData\Local\Programs\Python\python.exe"), 8000), Some((true, true)));
    assert_eq!(s("api.exe", Some(r"C:\Users\x\Desktop\api\target\debug\api.exe"), 3000), Some((true, true)));
    assert_eq!(s("postgres.exe", None, 5433), Some((false, true)));
    // Cerrar el proceso de Docker pararía todos los contenedores
    assert_eq!(s("com.docker.backend.exe", None, 8080), Some((true, false)));
    assert_eq!(s("com.docker.backend.exe", None, 5432), Some((false, false)));
    assert_eq!(s("svchost.exe", None, 135), None);
    assert_eq!(s("lsass.exe", Some(r"C:\Windows\System32\lsass.exe"), 49664), None);
    assert_eq!(s("steam.exe", Some(r"c:\program files (x86)\Steam\steam.exe"), 27036), None);
    assert_eq!(s("Discord.exe", Some(r"C:\Users\x\AppData\Local\Discord\Discord.exe"), 6463), None);
}

#[test]
fn numero_legible_sobre_el_color() {
    assert_eq!(Color::Sobre.rgba(0xffc83d), 0x14110fff);
    assert_eq!(Color::Sobre.rgba(0xf3f1ec), 0x14110fff);
    assert_eq!(Color::Sobre.rgba(0x1030a0), 0xffffffff);
    assert_eq!(Color::Sobre.rgba(0x000000), 0xffffffff);
}

#[test]
fn los_puertos_al_azar_no_son_servidores() {
    // Windows reparte desde el 49152 a quien no pide uno concreto: herramientas, no servidores
    let ruta = Some(r"C:\Users\x\Desktop\tienda\server.exe");
    assert!(servidor("server.exe", ruta, 49151).is_some());
    assert_eq!(servidor("server.exe", ruta, 49152), None);
    assert_eq!(servidor("python.exe", None, 57424), None);
}
