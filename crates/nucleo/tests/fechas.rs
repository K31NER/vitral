use vitral_nucleo::*;

const HOY: Fecha = Fecha { ano: 2026, mes: 12, dia: 25 };

#[test]
fn dias_y_semanas() {
    assert_eq!(HOY.hasta(Fecha::new(2027, 1, 1)), 7);
    assert_eq!(HOY.hasta(HOY), 0);
    assert_eq!(Fecha::new(2028, 2, 28).hasta(Fecha::new(2028, 3, 1)), 2);
    // Lunes es 0
    assert_eq!(HOY.dia_semana(), 4);
    assert_eq!(Fecha::new(2024, 2, 29).dia_semana(), 3);
    assert_eq!(HOY.sumar(7), Fecha::new(2027, 1, 1));
    assert_eq!(HOY.sumar(-25), Fecha::new(2026, 11, 30));
}

#[test]
fn meses_y_sus_dias() {
    assert_eq!(HOY.mes_a(1), Fecha::new(2027, 1, 1));
    assert_eq!(HOY.mes_a(-12), Fecha::new(2025, 12, 1));
    assert_eq!(
        [(2024, 2), (2026, 2), (2100, 2), (2026, 4), (2026, 12)].map(|(a, m)| Fecha::new(a, m, 1).dias_del_mes()),
        [29, 28, 28, 30, 31]
    );
}

#[test]
fn leer_lo_escrito_a_mano() {
    let l = |t| Fecha::leer(t, HOY);
    for t in ["1/1/2027", "01-01-2027", " 1.1.27 ", "2027-01-01", "1/1"] {
        assert_eq!(l(t), Some(Fecha::new(2027, 1, 1)), "{t}");
    }
    // Sin año, la próxima vez que llegue; hoy también vale
    assert_eq!(l("25/12"), Some(HOY));
    assert_eq!(l("24/12"), Some(Fecha::new(2027, 12, 24)));
    for t in
        ["", "31/4/2027", "29/2/2027", "0/1/2027", "1/13/2027", "hola", "1/1/2027/3", "1", "-1/1/2027", "1/1/99999"]
    {
        assert_eq!(l(t), None, "{t}");
    }
    assert_eq!(Fecha::new(2027, 1, 5).texto(), "2027-01-05");
}

#[test]
fn cuentas_atras_guardadas() {
    let c = std::env::temp_dir().join(format!("vitral-fechas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&c);
    // La primera vez hay un ejemplo
    let (f, _) = Fechas::leer(&c, HOY).unwrap();
    assert_eq!(f.proximas(HOY), [(0, "Año nuevo".to_string(), 7)]);
    let (f, _) = Fechas::cambiar(&c, HOY, |f| {
        assert!(f.anadir("  Examen\r\n final ", Fecha::new(2026, 12, 28)));
        assert!(!f.anadir("  ", HOY));
        assert!(f.anadir(&"ñ".repeat(80), Fecha::new(2020, 1, 1)));
    })
    .unwrap();
    // Ordenadas, sin las pasadas y con su sitio en la lista
    assert_eq!(f.proximas(HOY), [(1, "Examen final".to_string(), 3), (0, "Año nuevo".to_string(), 7)]);
    assert_eq!(f.fechas[2].nombre.chars().count(), 30);
    let (f, _) = Fechas::cambiar(&c, HOY, |f| {
        f.quitar(9);
        f.quitar(0);
        f.quitar(0);
        f.quitar(0);
    })
    .unwrap();
    assert!(f.fechas.is_empty());
    // Vaciarla no hace que vuelva el ejemplo
    assert_eq!(Fechas::leer(&c, HOY).unwrap().0, f);
}
