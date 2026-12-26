use vitral_nucleo::*;

const VIERNES: Fecha = Fecha::new(2026, 12, 25);
fn alarma(hora: u8, minuto: u8, dias: [bool; 7]) -> Alarma {
    Alarma { hora, minuto, dias, activa: true }
}
const LABORABLES: [bool; 7] = [true, true, true, true, true, false, false];
const NINGUNO: [bool; 7] = [false; 7];

fn textos(e: &Escena) -> Vec<String> {
    e.trazos
        .iter()
        .filter_map(|t| if let Trazo::Texto { texto, .. } = t { Some(texto.clone()) } else { None })
        .collect()
}

#[test]
fn suena_en_su_minuto_y_su_dia() {
    let f = Funciones { alarmas: vec![alarma(7, 0, LABORABLES)], ..Default::default() };
    let a = |d: Fecha, h, m| minuto_de(d, h, m);
    assert_eq!(f.tocan(a(VIERNES, 6, 59), a(VIERNES, 7, 0)), Some((0, a(VIERNES, 7, 0))));
    assert_eq!(f.tocan(a(VIERNES, 7, 0), a(VIERNES, 7, 1)), None, "no repite");
    let sabado = VIERNES.sumar(1);
    assert_eq!(f.tocan(a(sabado, 6, 59), a(sabado, 7, 0)), None);
    // Al volver de una suspensión
    assert_eq!(f.tocan(a(VIERNES, 3, 0), a(VIERNES, 7, 4)), Some((0, a(VIERNES, 7, 0))));
    // Si el reloj se atrasa no vuelve a sonar nada
    assert_eq!(f.tocan(a(VIERNES, 8, 0), a(VIERNES, 7, 0)), None);
    let apagada =
        Funciones { alarmas: vec![Alarma { activa: false, ..alarma(7, 0, LABORABLES) }], ..Default::default() };
    assert_eq!(apagada.tocan(a(VIERNES, 6, 59), a(VIERNES, 7, 0)), None);
}

#[test]
fn sin_dias_suena_una_vez() {
    let mut f = Funciones { alarmas: vec![alarma(9, 30, NINGUNO), alarma(9, 30, LABORABLES)], ..Default::default() };
    f.anadir(alarma(9, 0, NINGUNO));
    f.anadir(alarma(10, 0, NINGUNO));
    f.apagar_pasadas(minuto_de(VIERNES, 8, 0), minuto_de(VIERNES, 9, 45));
    assert_eq!(f.alarmas.iter().map(|a| a.activa).collect::<Vec<_>>(), [false, false, true, true]);
}

#[test]
fn la_proxima_puede_ser_otro_dia() {
    let f = Funciones { alarmas: vec![alarma(7, 0, LABORABLES)], ..Default::default() };
    assert_eq!(f.proxima(minuto_de(VIERNES, 6, 0)).map(|(_, m)| m), Some(60));
    assert_eq!(f.proxima(minuto_de(VIERNES, 7, 0)).map(|(_, m)| m), Some(3 * 1440));
    assert_eq!(Funciones::default().proxima(0), None);
}

#[test]
fn las_alarmas_van_en_orden_y_tienen_tope() {
    let mut f = Funciones::default();
    assert!(f.anadir(alarma(9, 0, NINGUNO)) && f.anadir(alarma(7, 30, NINGUNO)));
    assert_eq!(f.alarmas[0].hora, 7);
    while f.anadir(alarma(1, 0, NINGUNO)) {}
    assert_eq!(f.alarmas.len(), MAX_ALARMAS);
    f.quitar(99);
    f.quitar(0);
    assert_eq!(f.alarmas.len(), MAX_ALARMAS - 1);
}

#[test]
fn el_temporizador_se_pausa_y_sigue() {
    let mut t = Temporizador::nuevo(60_000, 1000);
    assert_eq!(t.queda(11_000), 50_000);
    t.alternar(11_000);
    assert_eq!(t.queda(500_000), 50_000);
    t.alternar(500_000);
    assert_eq!(t.queda(510_000), 40_000);
    assert_eq!(t.queda(900_000), 0);
}

#[test]
fn el_cronometro_guarda_vueltas() {
    let mut c = Cronometro::default();
    assert!(!c.empezado());
    c.alternar(0);
    c.vuelta(5000);
    c.alternar(9000);
    assert_eq!((c.va(99_000), c.vueltas.clone()), (9000, vec![5000]));
    c.alternar(100_000);
    assert_eq!(c.va(101_000), 10_000);
    // Si alguien atrasa la hora no se vuelve negativo
    assert_eq!(c.va(1), 9000);
}

#[test]
fn en_pequeno_va_por_minutos() {
    let f = Funciones { temporizador: Some(Temporizador::nuevo(25 * 60_000, 0)), ..Default::default() };
    let ahora = minuto_de(VIERNES, 8, 0);
    let ve = |t| f.en_marcha(t).into_iter().map(|x| x.1).collect::<Vec<_>>();
    assert_eq!(ve(0), ["25 min"]);
    assert_eq!(ve(1), ["25 min"]);
    assert_eq!(ve(60_000), ["24 min"]);
    assert_eq!(ve(24 * 60_000 + 15_500), ["45 s"]);
    // Cuándo hay que volver a pintar
    assert_eq!(f.cambia_en(0), Some(60_000));
    assert_eq!(f.cambia_en(24 * 60_000 + 15_500), Some(500));
    assert_eq!(Funciones::default().cambia_en(0), None);
    let todas = f.todas(0, ahora, false);
    assert_eq!(todas.iter().map(|x| x.1.as_str()).collect::<Vec<_>>(), ["", "25 min", ""]);
    let mut g = Funciones { alarmas: vec![alarma(20, 5, NINGUNO)], ..Default::default() };
    g.cronometro.alternar(0);
    let t: Vec<_> = g.todas(61 * 60_000, ahora, false).into_iter().map(|x| x.1).collect();
    assert_eq!(t, ["8:05 p. m.", "", "1 h 1 min"]);
    assert_eq!(g.todas(0, ahora, true)[0].1, "20:05");
}

#[test]
fn se_escribe_la_hora_con_el_teclado() {
    assert_eq!(hora_tecleada("7"), Some((7, 0)));
    assert_eq!(hora_tecleada("745"), Some((7, 45)));
    assert_eq!(hora_tecleada("2130"), Some((21, 30)));
    assert_eq!(hora_tecleada("99"), None);
    assert_eq!(hora_tecleada("2570"), None);
}

#[test]
fn nombres_de_los_dias() {
    assert_eq!(nombre_dias(&NINGUNO), "Una vez");
    assert_eq!(nombre_dias(&LABORABLES), "De lunes a viernes");
    assert_eq!(nombre_dias(&[true; 7]), "Todos los días");
    assert_eq!(nombre_dias(&[false, false, false, false, false, true, true]), "Fines de semana");
    assert_eq!(nombre_dias(&[true, false, true, false, false, false, false]), "L, X");
}

#[test]
fn se_guarda_y_se_recupera() {
    let d = std::env::temp_dir().join(format!("vitral-funciones-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(Funciones::leer(&d).unwrap().0, Funciones::default());
    let (f, _) = Funciones::cambiar(&d, |f| {
        f.anadir(alarma(7, 0, LABORABLES));
        f.temporizador = Some(Temporizador::nuevo(60_000, 1_800_000_000_000));
        f.cronometro.alternar(1_800_000_000_000);
        f.pospuesta = Some(1_800_000_000_000);
    })
    .unwrap();
    assert_eq!(Funciones::leer(&d).unwrap().0, f);
    std::fs::write(d.join("funciones.toml"), "[[alarmas]]\nhora = 77\nminuto = 99\n").unwrap();
    let a = &Funciones::leer(&d).unwrap().0.alarmas[0];
    assert!(a.hora < 24 && a.minuto < 60);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn viene_apagado_y_con_sonidos() {
    let a = Ajustes::default();
    assert!(!a.funciones);
    assert_eq!((a.volumen, a.posponer), (70, 5));
    assert_eq!(a.nombre_sonido(Funcion::Alarma), "Alarma 1");
    assert_eq!(a.nombre_sonido(Funcion::Temporizador), "Tono 5");
}

#[test]
fn el_sonido_siempre_acaba_en_un_archivo_que_existe() {
    let media = std::env::temp_dir().join(format!("vitral-media-{}", std::process::id()));
    std::fs::create_dir_all(&media).unwrap();
    for n in ["Alarm01.wav", "tada.wav", "mía.mp3"] {
        std::fs::write(media.join(n), "").unwrap();
    }
    let ve = |s: &str, propio: &str| {
        let a = Ajustes { sonido_alarma: s.into(), sonido_propio: propio.into(), ..Default::default() };
        a.ruta_sonido(Funcion::Alarma, &media).map(|r| r.file_name().unwrap().to_string_lossy().into_owned())
    };
    assert_eq!(ve("no", ""), None);
    assert_eq!(ve("tada", "").as_deref(), Some("tada.wav"));
    assert_eq!(ve("Ring09", "").as_deref(), Some("Alarm01.wav"), "si falta");
    assert_eq!(ve("..\\tada", "").as_deref(), Some("Alarm01.wav"));
    let mia = media.join("mía.mp3");
    assert_eq!(ve("propio", mia.to_str().unwrap()).as_deref(), Some("mía.mp3"));
    assert_eq!(ve("propio", "C:/no/existe.mp3").as_deref(), Some("Alarm01.wav"));
    let _ = std::fs::remove_dir_all(&media);
}

#[test]
fn la_capsula_solo_ensena_lo_que_le_dan() {
    let (tres, z3) = componer_capsula(
        &[
            (Funcion::Alarma, String::new()),
            (Funcion::Temporizador, "25 min".into()),
            (Funcion::Cronometro, String::new()),
        ],
        false,
    );
    assert_eq!(z3.iter().map(|z| z.1).collect::<Vec<_>>(), Funcion::TODAS);
    let (una, z1) = componer_capsula(&[(Funcion::Temporizador, "25 min".into())], false);
    assert_eq!((z1.len(), textos(&una)), (1, vec!["25 min".to_string()]));
    assert!(una.caja.w < tres.caja.w);
}

#[test]
fn cada_pagina_tiene_sus_botones() {
    let mut e = Editor::default();
    let mut f = Funciones::default();
    let botones = |e: &Editor, f: &Funciones, t| -> Vec<Toque> {
        componer_funciones(e, f, t, false, None).1.into_iter().map(|z| z.1).collect()
    };
    let b = botones(&e, &f, 0);
    assert!(b.contains(&Toque::Anadir) && b.contains(&Toque::Hora(1)) && b.contains(&Toque::Dia(6)));
    assert!(!b.contains(&Toque::Quitar(0)));
    f.anadir(alarma(7, 0, LABORABLES));
    let (escena, zonas) = componer_funciones(&e, &f, 0, false, None);
    assert!(zonas.iter().any(|z| z.1 == Toque::Activar(0)) && zonas.iter().any(|z| z.1 == Toque::Quitar(0)));
    assert!(textos(&escena).contains(&"7:00 a. m.".to_string()));
    let dentro = |r: &Rect, c: &Rect| r.x >= c.x && r.y >= c.y && r.x + r.w <= c.x + c.w && r.y + r.h <= c.y + c.h;
    assert!(zonas.iter().all(|z| dentro(&z.0, &escena.caja)));
    for (i, a) in zonas.iter().enumerate() {
        assert!(zonas[i + 1..].iter().all(|b| !a.0.toca(&b.0)), "{:?} se pisa", a.1);
    }
    e.ver = Funcion::Temporizador;
    assert!(botones(&e, &f, 0).contains(&Toque::Empezar(25)));
    f.temporizador = Some(Temporizador::nuevo(90_000, 0));
    let (escena, _) = componer_funciones(&e, &f, 30_500, false, None);
    assert!(textos(&escena).contains(&"1:00".to_string()), "{:?}", textos(&escena));
    assert!(botones(&e, &f, 0).contains(&Toque::Cancelar));
    e.ver = Funcion::Cronometro;
    assert!(!botones(&e, &f, 0).contains(&Toque::Vuelta));
    f.cronometro.alternar(0);
    assert!(botones(&e, &f, 0).contains(&Toque::Vuelta));
    let (escena, _) = componer_funciones(&e, &f, 3_661_900, false, None);
    assert!(textos(&escena).contains(&"1:01:01,9".to_string()));
}

#[test]
fn el_editor_da_la_vuelta() {
    let mut e = Editor { hora: 23, minuto: 59, minutos: 1, ..Default::default() };
    e.mover(Toque::Hora(1));
    e.mover(Toque::Minuto(1));
    e.mover(Toque::Minutos(-1));
    e.mover(Toque::Dia(6));
    assert_eq!((e.hora, e.minuto, e.minutos, e.dias[6]), (0, 0, 1, true));
}

#[test]
fn la_tarjeta_lleva_mascota_y_dos_botones() {
    let (e, b) = componer_suena("Alarma", "7:00 a. m.", "Posponer 5 min", true, None);
    assert!(e.mascota.is_some() && !b[0].toca(&b[1]));
    assert_eq!(textos(&e), ["Alarma", "7:00 a. m.", "Posponer 5 min", "Parar"]);
    assert!(cuco(Pose::Alarma, false).len() > 10);
    assert_eq!(Pose::Alarma.archivo(), "alarma");
    // Oculta, no sale, y el texto no deja su hueco
    let (sin, c) = componer_suena("Alarma", "7:00 a. m.", "Posponer 5 min", false, None);
    let x = |e: &Escena| e.trazos.iter().find_map(|t| if let Trazo::Texto { x, .. } = t { Some(*x) } else { None });
    assert!(sin.mascota.is_none() && x(&sin) == Some(c[0].x) && x(&sin) < x(&e));
    assert_eq!((textos(&sin), sin.caja, c), (textos(&e), e.caja, b));
}

#[test]
fn la_capsula_sale_donde_se_elige() {
    let area = Rect::new(0.0, 0.0, 1920.0, 1032.0);
    let reloj = Rect::new(1300.0, 300.0, 400.0, 200.0);
    let en = |reloj, lado| {
        let r = sitio_capsula(reloj, (200.0, 50.0), lado, area);
        (r.x, r.y)
    };
    assert_eq!(en(reloj, Lado::Arriba), (1500.0, 250.0));
    assert_eq!(en(reloj, Lado::Abajo), (1500.0, 500.0));
    assert_eq!(en(reloj, Lado::Izquierda), (1100.0, 375.0));
    assert_eq!(en(reloj, Lado::Derecha), (1700.0, 375.0));
    // Pegado arriba no cabe encima
    assert_eq!(en(Rect { y: 10.0, ..reloj }, Lado::Arriba), (1500.0, 210.0));
    assert_eq!(en(Rect { x: 1500.0, ..reloj }, Lado::Derecha).0, 1300.0);
}

#[test]
fn la_ventana_no_tapa_ni_la_capsula_ni_el_reloj() {
    let area = Rect::new(0.0, 0.0, 1920.0, 1032.0);
    for y in [10.0, 60.0, 400.0, 800.0] {
        for x in [0.0, 700.0, 1500.0] {
            let reloj = Rect::new(x, y, 400.0, 200.0);
            for lado in Lado::TODOS {
                let c = sitio_capsula(reloj, (200.0, 50.0), lado, area);
                let v = sitio_funciones(c, reloj, (360.0, 420.0), 6.0, area, lado.lateral());
                assert!(!v.toca(&c) && !v.toca(&reloj), "{lado:?} {x} {y}: {v:?}");
                assert!(v.x >= 0.0 && v.y >= 0.0 && v.x + v.w <= area.w && v.y + v.h <= area.h);
            }
        }
    }
}

#[test]
fn la_capsula_se_puede_animar() {
    let (e, _) = componer_capsula(&[(Funcion::Alarma, String::new())], false);
    let f = funda(&e).unwrap();
    assert_eq!((f.r.h, f.radio), (44.0, 22.0));
}

#[test]
fn a_los_lados_va_en_pila() {
    let partes = [
        (Funcion::Alarma, "9:30 p. m.".to_string()),
        (Funcion::Temporizador, "25 min".into()),
        (Funcion::Cronometro, String::new()),
    ];
    let (fila, _) = componer_capsula(&partes, false);
    let (pila, z) = componer_capsula(&partes, true);
    assert!(pila.caja.h > pila.caja.w && pila.caja.w < 100.0 && fila.caja.w > 200.0);
    assert_eq!(textos(&pila), textos(&fila));
    assert_eq!(z.iter().map(|z| z.1).collect::<Vec<_>>(), Funcion::TODAS);
    for p in z.windows(2) {
        assert!(p[0].0.y + p[0].0.h <= p[1].0.y && p[0].0.x == p[1].0.x);
    }
    let u = z[2].0;
    assert!(u.y + u.h < pila.caja.h && u.x + u.w < pila.caja.w);
    let vacia: Vec<_> = Funcion::TODAS.into_iter().map(|f| (f, String::new())).collect();
    let (a, b) = (componer_capsula(&vacia, false).0.caja, componer_capsula(&vacia, true).0.caja);
    assert_eq!((a.w, a.h), (b.h, b.w));
    assert_eq!(Lado::TODOS.map(Lado::lateral), [false, false, true, true, false]);
}

#[test]
fn en_libre_se_queda_donde_se_suelta() {
    let area = Rect::new(0.0, 0.0, 1920.0, 1032.0);
    let reloj = Rect::new(1300.0, 300.0, 400.0, 200.0);
    let tam = (200.0, 50.0);
    let suelta = Rect::new(1350.0, 360.0, tam.0, tam.1);
    let d = desfase(reloj, suelta, 1.25);
    assert_eq!(sitio_libre(reloj, tam, d, 1.25, area), suelta);
    // Va con el reloj y no se sale de la pantalla
    let r = sitio_libre(Rect { x: 1000.0, ..reloj }, tam, d, 1.25, area);
    assert_eq!((r.x, r.y), (1050.0, 360.0));
    assert_eq!(sitio_libre(Rect { x: 0.0, y: 0.0, w: 100.0, h: 50.0 }, tam, d, 1.25, area).x, 0.0);
}

#[test]
fn la_ventana_de_una_pila_se_abre_al_lado() {
    let area = Rect::new(0.0, 0.0, 1920.0, 1032.0);
    let (c, reloj) = (Rect::new(1200.0, 300.0, 90.0, 200.0), Rect::new(1300.0, 300.0, 400.0, 200.0));
    let v = sitio_funciones(c, reloj, (360.0, 300.0), 6.0, area, true);
    assert_eq!((v.x, v.y), (834.0, 300.0));
}
