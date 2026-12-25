use vitral_nucleo::*;

fn op(icono: IconoMenu, texto: &str, nota: &'static str, marcado: Option<bool>) -> Option<Opcion> {
    Some(Opcion { icono, texto: texto.into(), nota, marcado })
}
fn menu(marcado: bool) -> Menu {
    Menu {
        cabecera: Cabecera::Otro(Cual::Musica),
        titulo: "Música".into(),
        nota: "Estilo Vinilo".into(),
        opciones: vec![
            op(IconoMenu::Estilo, "Siguiente estilo", "", None),
            op(IconoMenu::Candado, "Bloquear", "Los clics lo atraviesan", Some(marcado)),
            None,
            op(IconoMenu::Ocultar, "Ocultar", "", None),
        ],
    }
}

#[test]
fn el_menu_tiene_una_zona_por_opcion_sin_contar_separadores() {
    let (e, z) = componer_menu(&menu(false), None);
    assert_eq!(z.len(), 3);
    for (i, r) in z.iter().enumerate() {
        assert!(r.x >= e.caja.x && r.x + r.w <= e.caja.w && r.y + r.h <= e.caja.h, "{i}");
        assert!(i == 0 || z[i - 1].y + z[i - 1].h <= r.y, "{i}");
    }
    let t: Vec<_> = e
        .trazos
        .iter()
        .filter_map(|t| if let Trazo::Texto { texto, .. } = t { Some(texto.as_str()) } else { None })
        .collect();
    let quiere = ["Música", "Estilo Vinilo", "Siguiente estilo", "Bloquear", "Los clics lo atraviesan", "Ocultar"];
    assert_eq!(t, quiere);
}

#[test]
fn el_menu_ensena_lo_elegido_y_lo_marcado_sin_cambiar_de_tamano() {
    let (a, b, c) =
        (componer_menu(&menu(false), None), componer_menu(&menu(true), None), componer_menu(&menu(false), Some(1)));
    assert_ne!(a.0.trazos, b.0.trazos);
    assert_ne!(a.0.trazos, c.0.trazos);
    assert!(a.0.caja == b.0.caja && a.0.caja == c.0.caja && a.1 == b.1);
}

#[test]
fn todas_las_cabeceras_e_iconos_se_dibujan() {
    let mut vistos = vec![];
    let cabeceras = [Cabecera::Vitral, Cabecera::Reloj, Cabecera::Grupo, Cabecera::Otro(Cual::Clima)];
    for c in cabeceras {
        let t = componer_menu(&Menu { cabecera: c, ..menu(false) }, None).0.trazos;
        assert!(!vistos.contains(&t));
        vistos.push(t);
    }
    for i in IconoMenu::TODOS {
        let m = Menu { opciones: vec![op(i, "x", "", None)], ..menu(false) };
        let t = componer_menu(&m, None).0.trazos;
        assert!(!vistos.contains(&t), "{i:?}");
        vistos.push(t);
    }
}
