use std::{fs, path::PathBuf};
use vitral_nucleo::{Ajustes, Estilo, fondo_activo};

fn carpeta(n: &str) -> PathBuf {
    let c = std::env::temp_dir().join(format!("vitral-ajustes-{n}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&c);
    c
}

#[test]
fn iniciales_sin_archivo() {
    let (a, roto) = Ajustes::leer(&carpeta("vacia")).unwrap();
    assert!(roto.is_none());
    assert_eq!((a.estilo, a.detalle, a.tamano), (Estilo::Pixel, 0xe07a55, 100));
    assert!(a.visible && a.fecha && a.mascota_visible && !a.bloqueado && !a.h24);
    assert_eq!(a.mascota, "cuco");
}

#[test]
fn guardar_y_leer() {
    let c = carpeta("ida");
    let mut a = Ajustes { estilo: Estilo::Orbita, tamano: 85, h24: true, ..Default::default() };
    a.recordar(Some(r"C:\fondos\F40 «rojo».json"), (1290.0, 50.5));
    a.guardar(&c).unwrap();
    assert_eq!(Ajustes::leer(&c).unwrap().0, a);
    a.guardar(&c).unwrap(); // sobre uno que ya existe
}

#[test]
fn danado_se_aparta() {
    let c = carpeta("roto");
    fs::create_dir_all(&c).unwrap();
    fs::write(c.join("ajustes.toml"), "esto = = no").unwrap();
    let (a, roto) = Ajustes::leer(&c).unwrap();
    assert_eq!(a, Ajustes::default());
    assert_eq!(fs::read_to_string(roto.unwrap()).unwrap(), "esto = = no");
    assert!(!c.join("ajustes.toml").exists());
}

#[test]
fn campos_ausentes_o_desconocidos() {
    let c = carpeta("campos");
    fs::create_dir_all(&c).unwrap();
    fs::write(c.join("ajustes.toml"), "tamano = 5\nfuturo = 'x'\n").unwrap();
    let (a, roto) = Ajustes::leer(&c).unwrap();
    assert!(roto.is_none());
    assert_eq!((a.tamano, a.estilo), (60, Estilo::Pixel));
    fs::write(c.join("ajustes.toml"), "tamano = 200").unwrap();
    assert_eq!(Ajustes::leer(&c).unwrap().0.tamano, 130);
}

#[test]
fn posicion_por_fondo() {
    let mut a = Ajustes::default();
    assert_eq!(a.posicion(Some("x")), None);
    a.recordar(Some("x"), (1.0, 2.0));
    a.recordar(Some("y"), (3.0, 4.0));
    assert_eq!(a.posicion(Some("x")), Some((1.0, 2.0)));
    assert_eq!(a.posicion(Some("nuevo")), Some((3.0, 4.0)));
    assert_eq!(a.posicion(None), Some((3.0, 4.0)));
}

#[test]
fn fondo_de_wallpaper_engine() {
    let j = r#"{"?installdirectory":"C:/x","ana":{"general":{
        "wallpaperconfigscreensaver":{"selectedwallpapers":{"Monitor0":{"file":"MAL"}}},
        "wallpaperconfig":{"selectedwallpapers":{"Monitor0":{"file":"C:/f/scene.pkg"}}}}}}"#;
    assert_eq!(fondo_activo(j).as_deref(), Some("C:/f/scene.pkg"));
    assert_eq!(fondo_activo("{roto"), None);
    assert_eq!(fondo_activo(r#"{"ana":{"general":{}}}"#), None);
}

#[test]
fn si_no_se_puede_leer_es_un_error_y_no_valores_vacios() {
    // Una carpeta con el nombre del archivo: existe, pero no se deja leer
    let d = std::env::temp_dir().join(format!("vitral-ilegible-{}", std::process::id()));
    std::fs::create_dir_all(d.join("ajustes.toml")).unwrap();
    assert!(Ajustes::leer(&d).is_err());
}

#[test]
fn dos_a_la_vez_no_se_pisan() {
    let d = std::env::temp_dir().join(format!("vitral-a-la-vez-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let hilos: Vec<_> = (0..4)
        .map(|h| {
            let d = d.clone();
            std::thread::spawn(move || {
                for i in 0..15 {
                    vitral_nucleo::Grupos::cambiar(&d, |g| {
                        g.crear(&format!("{h}-{i}"), &[]);
                    })
                    .unwrap();
                }
            })
        })
        .collect();
    hilos.into_iter().for_each(|h| h.join().unwrap());
    assert_eq!(vitral_nucleo::Grupos::leer(&d).unwrap().0.grupos.len(), 60);
}

#[test]
fn color_de_windows() {
    // Windows lo guarda como 0xAABBGGRR
    assert_eq!(vitral_nucleo::acento(0xffd47800), 0x0078d4);
    assert_eq!(vitral_nucleo::acento(0x000000ff), 0xff0000);
    let d = carpeta("windows");
    assert!(!Ajustes::default().color_windows);
    Ajustes::cambiar(&d, |a| a.color_windows = true).unwrap();
    assert!(Ajustes::leer(&d).unwrap().0.color_windows);
}

#[test]
fn los_bordes_empiezan_en_circulo_y_no_se_salen() {
    let c = carpeta("bordes");
    assert_eq!(Ajustes::leer(&c).unwrap().0.bordes, vitral_nucleo::REDONDO);
    Ajustes::cambiar(&c, |a| a.bordes = 0).unwrap();
    assert_eq!(Ajustes::leer(&c).unwrap().0.bordes, 0);
    Ajustes::cambiar(&c, |a| a.bordes = 200).unwrap();
    assert_eq!(Ajustes::leer(&c).unwrap().0.bordes, vitral_nucleo::REDONDO);
}
