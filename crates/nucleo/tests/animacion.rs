use vitral_nucleo::*;

const CHICO: (Rect, f32) = (Rect::new(100.0, 50.0, 64.0, 64.0), 32.0);
const GRANDE: (Rect, f32) = (Rect::new(100.0, 50.0, 320.0, 400.0), 22.0);

#[test]
fn empieza_y_acaba_en_su_sitio() {
    for m in Movimiento::TODOS {
        for abre in [true, false] {
            let v = Vuelo::nuevo(CHICO, GRANDE, abre, m);
            let fin = v.cuadro(v.dura());
            let b = if abre { GRANDE } else { CHICO };
            if m != Movimiento::Fundido {
                let a = if abre { CHICO } else { GRANDE };
                assert_eq!((v.cuadro(0.0).r, v.cuadro(0.0).radio), a, "{m:?} {abre}");
                assert_eq!((fin.r, fin.radio), b, "{m:?} {abre}");
            }
            assert_eq!((fin.grande, fin.chico), if abre { (1.0, 0.0) } else { (0.0, 1.0) });
            assert_eq!(v.cuadro(v.dura() * 9.0), fin);
        }
    }
    assert_eq!(Vuelo::nuevo(CHICO, GRANDE, true, Movimiento::Rebote).dura(), 420.0);
    assert_eq!(Vuelo::nuevo(CHICO, GRANDE, true, Movimiento::Suave).dura(), 300.0);
    assert_eq!(Vuelo::nuevo(CHICO, GRANDE, false, Movimiento::Rebote).dura(), 220.0);
}

#[test]
fn nunca_se_sale_de_su_caja() {
    for m in Movimiento::TODOS {
        for abre in [true, false] {
            let v = Vuelo::nuevo(CHICO, GRANDE, abre, m);
            let c = v.caja();
            let mut pasa = false;
            for i in 0..=100 {
                let q = v.cuadro(v.dura() * i as f32 / 100.0);
                assert!(
                    q.r.x >= c.x && q.r.y >= c.y && q.r.x + q.r.w <= c.x + c.w && q.r.y + q.r.h <= c.y + c.h,
                    "{m:?} {i}"
                );
                assert!((0.0..=1.0).contains(&q.grande) && (0.0..=1.0).contains(&q.chico) && q.k <= 1.0 && q.k > 0.0);
                pasa |= q.r.w > GRANDE.0.w;
            }
            assert_eq!(pasa, abre && m == Movimiento::Rebote);
        }
    }
}

#[test]
fn a_medio_abrir_da_la_vuelta_desde_donde_esta() {
    let v = Vuelo::nuevo(CHICO, GRANDE, true, Movimiento::Suave);
    let q = v.cuadro(60.0);
    let w = v.vuelta(60.0, CHICO, GRANDE, false);
    let p = w.cuadro(0.0);
    assert_eq!((p.r, p.radio, p.grande), (q.r, q.radio, q.grande));
    assert_eq!(w.cuadro(w.dura()).r, CHICO.0);
}

#[test]
fn la_funda_sale_del_dibujo() {
    let d = Datos::default();
    for c in Cual::TODOS {
        for estilo in 0..4 {
            for (compacto, abierto) in [(false, false), (true, false), (true, true)] {
                let a = AjusteWidget { estilo, compacto, ..Default::default() };
                let e = componer_widget(c, &a, abierto, &d).0;
                let f = funda(&e).unwrap_or_else(|| panic!("{c:?} {estilo} {compacto}"));
                assert!(f.r.w >= 60.0 && f.radio > 0.0 && f.radio <= f.r.h / 2.0 + 0.1);
                let otra = Rect::new(5.0, 6.0, 90.0, 70.0);
                assert!(!vestir(&e, otra, 10.0, 1.0).is_empty());
            }
        }
    }
    for e in EstiloGrupo::TODOS {
        let g = componer_grupo(e, "x", &["a".into()], false).0;
        assert_eq!(funda(&g).is_some(), e != EstiloGrupo::Pila);
    }
    assert!(funda(&componer_abierto("x", &["a".into()]).0).is_some());
}

#[test]
fn los_bordes_de_lo_compacto_se_regulan() {
    let a = AjusteWidget { compacto: true, caratula: true, ..Default::default() };
    let d = Datos { musica: Musica { caratula: true, ..Default::default() }, ..Default::default() };
    let g = Grupo { compacto: true, ..Default::default() };
    let mut todo: Vec<Escena> = Cual::TODOS.into_iter().map(|c| componer_widget(c, &a, false, &d).0).collect();
    todo.push(componer_cerrado(&g, &["a".into()]).0);
    for e in todo {
        let antes = funda(&e).unwrap();
        assert_eq!(con_bordes(e.clone(), REDONDO), e, "el círculo no cambia");
        for radio in [0, 1, 15, 31] {
            let x = con_bordes(e.clone(), radio);
            let f = funda(&x).unwrap();
            // Solo cambian las esquinas, y nada se redondea más de lo que estaba
            assert_eq!((f.r, f.radio), (antes.r, antes.radio.min(radio.into())));
            assert_eq!((x.caja, x.trazos.len()), (e.caja, e.trazos.len()));
            let Trazo::Rect { radio: dentro, .. } = x.trazos[1] else { panic!("sin relleno") };
            assert_eq!(dentro, (f.radio - 1.0).max(0.0));
            // Ni el filo de la carátula se queda redondo
            assert!(!x.trazos.iter().any(|t| matches!(t, Trazo::Circulo { r, .. } if *r > 31.0)));
        }
    }
}
