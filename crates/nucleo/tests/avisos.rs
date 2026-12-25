use vitral_nucleo::*;

fn textos(e: &Escena) -> Vec<String> {
    (e.trazos.iter())
        .filter_map(|t| if let Trazo::Texto { texto, .. } = t { Some(texto.clone()) } else { None })
        .collect()
}
fn dentro(r: &Rect, c: &Rect) -> bool {
    r.x >= c.x && r.y >= c.y && r.x + r.w <= c.x + c.w && r.y + r.h <= c.y + c.h
}

#[test]
fn la_pregunta_dice_que_se_cierra() {
    let datos = [("Puerto", "8008".to_string()), ("Proyecto", "api".into())];
    let (e, [no, si]) = componer_pregunta("python", &datos, None, None);
    let t = textos(&e);
    for x in ["¿Cerrar python?", "Puerto", "8008", "Proyecto", "api", "Cancelar", "Cerrar programa"] {
        assert!(t.iter().any(|t| t == x), "{x} en {t:?}");
    }
    assert!(dentro(&no, &e.caja) && dentro(&si, &e.caja) && no.x + no.w <= si.x);
    // El botón señalado y el del teclado se notan
    assert_ne!(componer_pregunta("python", &datos, Some(1), None).0, e);
    assert_ne!(componer_pregunta("python", &datos, None, Some(0)).0, e);
}

#[test]
fn la_pregunta_crece_con_muchos_datos() {
    let pocos = [("Puerto", "1".to_string())];
    let largo = "un-proyecto-con-un-nombre-larguísimo-que-no-cabe-en-ninguna-parte-de-la-ventana";
    let muchos =
        [("Puerto", "65535".to_string()), ("Proyecto", largo.into()), ("También usa", "3000, 3001, 3002, 3003".into())];
    let (a, b) = (componer_pregunta("p", &pocos, None, None), componer_pregunta(largo, &muchos, None, None));
    assert!(b.0.caja.h > a.0.caja.h);
    assert_eq!(a.0.caja.w, b.0.caja.w);
    for t in &b.0.trazos {
        if let Trazo::Rect { r, .. } = t {
            assert!(dentro(r, &b.0.caja), "{r:?}");
        }
    }
}

#[test]
fn el_aviso_reparte_el_texto() {
    let (corto, x) = componer_aviso("No se ha podido abrir «Trabajos».", false);
    assert_eq!(textos(&corto), ["No se ha podido abrir «Trabajos»."]);
    assert!(dentro(&x, &corto.caja));
    let frase = "Un archivo de ajustes estaba dañado. Se guardó como ajustes.roto.toml.";
    let (largo, _) = componer_aviso(frase, false);
    assert!(textos(&largo).len() > 1 && largo.caja.h >= corto.caja.h);
    assert_eq!(textos(&largo).join(" "), frase);
    // Una palabra sin espacios también se parte, y nunca pasa de cuatro líneas
    assert_eq!(textos(&componer_aviso(&"a".repeat(80), false).0).concat(), "a".repeat(80));
    assert_eq!(textos(&componer_aviso(&"palabra ".repeat(80), false).0).len(), 4);
    assert_ne!(componer_aviso("x", true).0, componer_aviso("x", false).0);
}
