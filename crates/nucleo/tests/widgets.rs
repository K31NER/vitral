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
        hoy: HOY,
        mes: tareas as i32 % 5,
        fechas: Fechas {
            fechas: (0..tareas)
                .map(|i| Cuenta { nombre: format!("{i} {largo}"), fecha: HOY.sumar(i as i32 * 90).texto() })
                .collect(),
        },
        sobre_pausa: false,
        musica: match tareas {
            0 => Musica::default(),
            n => Musica { titulo: largo.into(), artista: largo.into(), suena: n % 2 == 0, caratula: n == 2 },
        },
        ciudad: if tareas == 0 { String::new() } else { largo.into() },
        clima: (tareas > 1).then(|| Clima {
            ciudad: largo.into(),
            ahora: -12,
            codigo: [0, 2, 3, 48, 61, 75, 95][tareas % 7],
            de_dia: tareas.is_multiple_of(2),
            horas: (0..6).map(|i| (i * 2, 40 - i as i32 * 9)).collect(),
            dias: (0..4).map(|i| (i, -12)).collect(),
            ..Default::default()
        }),
        proyectos: (0..puertos)
            .map(|i| Proyecto {
                nombre: format!("{i} {largo}"),
                ruta: largo.into(),
                rama: largo.into(),
                cambios: i * 400,
                minutos: i as u64 * 900,
            })
            .collect(),
        proyecto: (puertos > 1).then_some(1),
        retomar: 7,
        restos: (0..puertos)
            .map(|i| Resto {
                nombre: format!("{i} {largo}"),
                ruta: largo.into(),
                lenguaje: [Lenguaje::Rust, Lenguaje::JavaScript, Lenguaje::Python][i % 3],
                bytes: (i as u64) << 38,
            })
            .collect(),
        borra: [None, Some(Borra::Uno(0)), Some(Borra::Todo)][puertos % 3],
        limpiando: (puertos == 5).then_some("Midiendo…"),
        sonido: Sonido {
            canales: (0..puertos)
                .map(|i| Canal { nombre: largo.into(), volumen: (i * 40 % 101) as u8, mudo: i % 2 == 1 })
                .collect(),
            salidas: (0..puertos.min(7)).map(|_| largo.into()).collect(),
            salida: 0,
        },
        bandeja: (0..puertos).map(|i| format!(r"C:\{i} {largo}.png")).collect(),
        sobre_ficha: Some(0),
        soltando: puertos == 2,
    }
}
// Un viernes
const HOY: Fecha = Fecha::new(2026, 12, 25);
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
            AjusteWidget {
                visible: false,
                estilo: 0,
                detalle: 0xe07a55,
                compacto: false,
                caratula: true,
                pausa: true,
                posicion: None
            }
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
                            Trazo::Rect { r, .. } | Trazo::Degradado { r, .. } | Trazo::Imagen { r, .. } => *r,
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
fn recogido_solo_tiene_boton_en_musica_y_lleva_numero() {
    let d = datos(3, 4);
    for c in Cual::TODOS {
        assert_eq!(acciones(c, &ajuste(0, true), false, &d).is_empty(), c != Cual::Musica);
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

fn textos(c: Cual, a: &AjusteWidget, abierto: bool, d: &Datos) -> Vec<String> {
    let t = componer_widget(c, a, abierto, d).0.trazos;
    t.into_iter().filter_map(|t| if let Trazo::Texto { texto, .. } = t { Some(texto) } else { None }).collect()
}
fn con_fechas(dias: &[i32]) -> Datos {
    let c = |d: &i32| Cuenta { nombre: format!("En {d}"), fecha: HOY.sumar(*d).texto() };
    Datos { hoy: HOY, fechas: Fechas { fechas: dias.iter().map(c).collect() }, ..Default::default() }
}

#[test]
fn etiqueta_dice_el_dato_y_que_es() {
    let e = |c, d: &Datos| textos(c, &ajuste(0, true), false, d);
    assert_eq!(e(Cual::Calendario, &con_fechas(&[])), ["25", "VIE"]);
    assert_eq!(e(Cual::Cuenta, &con_fechas(&[7, 3])), ["3", "DÍAS"]);
    assert_eq!(e(Cual::Cuenta, &con_fechas(&[1])), ["1", "DÍA"]);
    assert_eq!(e(Cual::Cuenta, &con_fechas(&[0])), ["Hoy"]);
    assert_eq!(e(Cual::Cuenta, &con_fechas(&[-4])), ["–"]);
    assert_eq!(e(Cual::Clima, &datos(2, 0)), ["-12°"]);
    assert_eq!(e(Cual::Clima, &datos(0, 0)), ["–"]);
    // Es un cuadrado de 80; Música sigue siendo un círculo
    let caja = |c| funda(&componer_widget(c, &ajuste(0, true), false, &datos(2, 2)).0).map(|f| (f.r.w, f.radio));
    for c in [Cual::Calendario, Cual::Cuenta, Cual::Clima] {
        assert_eq!(caja(c), Some((80.0, 20.0)));
    }
    assert_eq!(caja(Cual::Musica), Some((64.0, 32.0)));
}

#[test]
fn calendario_pasa_de_mes() {
    let mut d = con_fechas(&[]);
    let t = |d: &Datos| textos(Cual::Calendario, &ajuste(0, false), false, d);
    let v = t(&d);
    assert_eq!((v[0].as_str(), v.last().unwrap().as_str(), v.len()), ("Diciembre de 2026", "31", 1 + 7 + 31));
    assert_eq!(acciones(Cual::Calendario, &ajuste(0, false), false, &d), [Accion::Mes(-1), Accion::Mes(1)]);
    // El 25 lleva su círculo; en otro mes no hay
    let hoy = |d: &Datos| {
        componer_widget(Cual::Calendario, &ajuste(0, false), false, d)
            .0
            .trazos
            .iter()
            .any(|t| matches!(t, Trazo::Circulo { color: Color::Detalle, .. }))
    };
    assert!(hoy(&d));
    d.mes = 1;
    assert_eq!(t(&d)[0], "Enero de 2027");
    assert!(!hoy(&d));
    d.mes = 0;
    let s = textos(Cual::Calendario, &ajuste(1, false), false, &d);
    assert_eq!(s, ["Diciembre", "L", "21", "M", "22", "X", "23", "J", "24", "V", "25", "S", "26", "D", "27"]);
    assert_eq!(textos(Cual::Calendario, &ajuste(2, false), false, &d), ["Diciembre", "25", "Viernes"]);
    assert_eq!(textos(Cual::Calendario, &ajuste(3, false), false, &d), ["Viernes 25"]);
}

#[test]
fn cuenta_atras_en_cada_estilo() {
    let c = Cual::Cuenta;
    let d = con_fechas(&[7, 0, 40, -1]);
    assert_eq!(textos(c, &ajuste(0, false), false, &d), ["En 0", "Hoy", "En 7", "7 días", "En 40", "40 días"]);
    let a = [Accion::QuitarFecha(1), Accion::NuevaFecha, Accion::QuitarFecha(0), Accion::QuitarFecha(2)];
    assert_eq!(acciones(c, &ajuste(0, false), false, &d), a);
    let anillo = |n: i32| textos(c, &ajuste(1, false), false, &con_fechas(&[n]))[2].clone();
    assert_eq!([0, 1, 7].map(anillo), ["es hoy", "es mañana", "faltan 7 días"]);
    let ancho = |n: i32| funda(&componer_widget(c, &ajuste(2, false), false, &con_fechas(&[n])).0).unwrap().r.w;
    assert_eq!([7, 99, 100].map(ancho), [204.0, 204.0, 268.0]);
    let capsula = |d: &Datos| textos(c, &ajuste(3, false), false, d)[0].clone();
    assert_eq!(capsula(&con_fechas(&[7])), "En 7: 7 días");
    assert_eq!(capsula(&con_fechas(&[1])), "En 1: mañana");
    assert_eq!(capsula(&con_fechas(&[])), "Sin fechas");
    for e in 0..3 {
        assert_eq!(acciones(c, &ajuste(e, false), false, &con_fechas(&[])), [Accion::NuevaFecha], "{e}");
        assert!(textos(c, &ajuste(e, false), false, &con_fechas(&[])).contains(&"Sin fechas. Añade una con +.".into()));
    }
}

#[test]
fn musica_solo_tiene_botones_si_hay_algo() {
    let a = [Accion::Musica(Orden::Anterior), Accion::Musica(Orden::Alternar), Accion::Musica(Orden::Siguiente)];
    for (e, abierto) in [(0, false), (1, false), (2, false), (3, true)] {
        assert_eq!(acciones(Cual::Musica, &ajuste(e, false), abierto, &datos(2, 0)), a, "{e}");
        assert!(acciones(Cual::Musica, &ajuste(e, false), abierto, &datos(0, 0)).is_empty());
        let t = textos(Cual::Musica, &ajuste(e, false), abierto, &datos(0, 0));
        assert_eq!(t[0], "No suena nada", "{e}");
    }
    let imagen = |n| {
        componer_widget(Cual::Musica, &ajuste(0, false), false, &datos(n, 0))
            .0
            .trazos
            .iter()
            .any(|t| matches!(t, Trazo::Imagen { .. }))
    };
    assert!(imagen(2) && !imagen(1));
}

#[test]
fn clima_dice_que_le_falta() {
    let t = |d: &Datos| textos(Cual::Clima, &ajuste(0, false), false, d);
    let mut d = Datos::default();
    assert_eq!(t(&d), ["Clima", "Escribe tu ciudad en el panel."]);
    d.ciudad = "Cali".into();
    assert_eq!(t(&d), ["Cali", "Esperando el dato…"]);
    d.clima = Some(Clima { ciudad: "Cali".into(), desconocida: true, ..Default::default() });
    assert_eq!(t(&d), ["Cali", "No se encuentra esa ciudad."]);
    let d = datos(2, 0);
    assert_eq!(textos(Cual::Clima, &ajuste(1, false), false, &d)[1..], ["-12°", "Nublado"]);
}

#[test]
fn claves_distintas() {
    let mut v = Cual::TODOS.map(Cual::clave).to_vec();
    v.dedup();
    assert_eq!(
        v,
        [
            "pendientes",
            "puertos",
            "equipo",
            "calendario",
            "musica",
            "clima",
            "cuenta",
            "limpieza",
            "proyectos",
            "sonido",
            "bandeja"
        ]
    );
}

#[test]
fn circulo_de_musica() {
    let con = |suena, caratula, titulo: &str| Datos {
        musica: Musica { titulo: titulo.into(), suena, caratula, ..Default::default() },
        ..Default::default()
    };
    let dibujo = |a: &AjusteWidget, d: &Datos| componer_widget(Cual::Musica, a, false, d).0.trazos;
    let imagen = |t: &[Trazo]| {
        t.iter().find_map(|t| if let Trazo::Imagen { r, .. } = t { Some((r.x, r.y, r.w, r.h)) } else { None })
    };
    let a = ajuste(0, true);
    let sin = AjusteWidget { caratula: false, ..a.clone() };
    // La carátula llena el círculo, y se puede quitar
    assert_eq!(imagen(&dibujo(&a, &con(true, true, "x"))), Some((4.0, 12.0, 64.0, 64.0)));
    assert_eq!(imagen(&dibujo(&sin, &con(true, true, "x"))), None);
    assert_eq!(dibujo(&a, &con(true, false, "x")), dibujo(&sin, &con(true, true, "x")));
    // Sonando, en pausa y nada son tres dibujos distintos, y nada no lleva aviso
    let (suena, pausa, nada) = (
        dibujo(&sin, &con(true, false, "x")),
        dibujo(&sin, &con(false, false, "x")),
        dibujo(&sin, &con(false, false, "")),
    );
    assert_ne!(suena, pausa);
    assert_eq!(suena.len(), pausa.len());
    assert_eq!(nada.len() + 2, pausa.len());
}

#[test]
fn la_caratula_viene_encendida_y_se_recuerda() {
    let c = carpeta("caratula");
    assert!(Widgets::leer(&c).unwrap().0.de(Cual::Musica).caratula);
    Widgets::cambiar(&c, |w| w.de_mut(Cual::Musica).caratula = false).unwrap();
    let w = Widgets::leer(&c).unwrap().0;
    assert!(!w.de(Cual::Musica).caratula && w.de(Cual::Clima).caratula);
}

#[test]
fn pausar_desde_el_circulo() {
    let con = |suena, titulo: &str, sobre_pausa| Datos {
        musica: Musica { titulo: titulo.into(), suena, ..Default::default() },
        sobre_pausa,
        ..Default::default()
    };
    let a = ajuste(0, true);
    let sin = AjusteWidget { pausa: false, ..a.clone() };
    let (_, z) = componer_widget(Cual::Musica, &a, false, &con(true, "x", false));
    // Solo el botón pequeño: el resto del círculo sigue desplegando
    let [(r, Accion::Musica(Orden::Alternar))] = z[..] else { panic!("{z:?}") };
    assert!(r.contiene(62.0, 18.0) && !r.contiene(30.0, 50.0));
    assert!(acciones(Cual::Musica, &sin, false, &con(true, "x", false)).is_empty());
    assert!(acciones(Cual::Musica, &a, false, &con(false, "", false)).is_empty());
    assert!(acciones(Cual::Puertos, &a, false, &con(true, "x", false)).is_empty());
    // Con el ratón encima cambia de dibujo, salvo que esté apagado
    let dibujo = |a: &AjusteWidget, s, e| componer_widget(Cual::Musica, a, false, &con(s, "x", e)).0.trazos;
    assert_ne!(dibujo(&a, true, false), dibujo(&a, true, true));
    assert_ne!(dibujo(&a, true, true), dibujo(&a, false, true));
    assert_eq!(dibujo(&sin, true, false), dibujo(&sin, true, true));
}

#[test]
fn la_pausa_viene_encendida_y_se_recuerda() {
    let c = carpeta("pausa");
    assert!(Widgets::leer(&c).unwrap().0.de(Cual::Musica).pausa);
    Widgets::cambiar(&c, |w| w.de_mut(Cual::Musica).pausa = false).unwrap();
    assert!(!Widgets::leer(&c).unwrap().0.de(Cual::Musica).pausa);
}
