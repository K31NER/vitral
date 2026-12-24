//! Mascotas propias: convierte cada SVG en un PNG que el reloj puede pintar sin más.
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::{ImageHrefResolver, Options, Resolvers, Tree},
};
use std::{
    fmt, fs, io,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
};
use vitral_nucleo::Pose;
use windows::{Win32::UI::Shell::*, core::PCWSTR};

const PESO_MAXIMO: u64 = 1024 * 1024;
const ANCHO: u32 = 576;
const ALTO: u32 = 448;

pub struct Importada {
    pub id: String,
    pub poses: usize,
    /// Nombres de los archivos que no han servido.
    pub descartados: Vec<String>,
}

/// Faltaba `base.svg` o no servía.
#[derive(Debug)]
pub struct FaltaBase;

impl fmt::Display for FaltaBase {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Falta un dibujo base.svg que se pueda leer y pese menos de 1 MB.")
    }
}

fn pose(nombre: &str) -> Option<Pose> {
    let n = nombre.to_lowercase().replace('é', "e").replace('ú', "u").replace(['\u{301}'], "");
    Pose::TODAS.into_iter().find(|p| p.archivo() == n)
}

/// Dibuja el SVG centrado y apoyado abajo. No carga nada de fuera del propio archivo.
#[allow(clippy::field_reassign_with_default)] // los demás campos dependen de la compilación
fn dibujar(ruta: &Path) -> Option<Pixmap> {
    if fs::metadata(ruta).ok()?.len() > PESO_MAXIMO {
        return None;
    }
    let mut fuentes = Resolvers::default();
    fuentes.image_href = ImageHrefResolver {
        resolve_data: ImageHrefResolver::default_data_resolver(),
        resolve_string: Box::new(|_, _, _| None),
    };
    let arbol = Tree::from_data(&fs::read(ruta).ok()?, &Options::default(), &fuentes).ok()?;
    let t = arbol.size();
    let k = (ANCHO as f32 / t.width()).min(ALTO as f32 / t.height());
    let (x, y) = ((ANCHO as f32 - t.width() * k) / 2.0, ALTO as f32 - t.height() * k);
    let mut p = Pixmap::new(ANCHO, ALTO)?;
    resvg::render(&arbol, Transform::from_scale(k, k).post_translate(x, y), &mut p.as_mut());
    Some(p)
}

fn nombre(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

pub fn importar(archivos: &[PathBuf], datos: &Path) -> Result<Importada, FaltaBase> {
    let mut listas: Vec<(Pose, &PathBuf, Pixmap)> = Vec::new();
    let mut descartados = Vec::new();
    for a in archivos {
        let tallo = a.file_stem().unwrap_or_default().to_string_lossy();
        let p = if archivos.len() == 1 { Some(Pose::Base) } else { pose(&tallo) };
        match p.filter(|p| !listas.iter().any(|l| l.0 == *p)).and_then(|p| Some((p, a, dibujar(a)?))) {
            Some(l) => listas.push(l),
            None => descartados.push(nombre(a)),
        }
    }
    if !listas.iter().any(|l| l.0 == Pose::Base) {
        return Err(FaltaBase);
    }
    // Uno solo se llama como el archivo; un set, como la carpeta de donde sale
    let de = &archivos[0];
    let origen = if archivos.len() == 1 { de.file_stem() } else { de.parent().and_then(Path::file_name) };
    let limpio: String = origen.unwrap_or_default().to_string_lossy().chars().take(40).collect();
    let limpio = match limpio.trim().trim_start_matches('.') {
        "" => "Mascota".to_string(),
        n => n.to_string(),
    };
    let todas = datos.join("mascotas");
    let (mut id, mut n) = (limpio.clone(), 1);
    while id.to_lowercase() == "claude" || todas.join(&id).exists() {
        n += 1;
        id = format!("{limpio} {n}");
    }
    let destino = todas.join(&id);
    let guardar = || -> io::Result<()> {
        fs::create_dir_all(&destino)?;
        for (p, origen, dibujo) in &listas {
            fs::copy(origen, destino.join(format!("{}.svg", p.archivo())))?;
            dibujo.save_png(destino.join(format!("{}.png", p.archivo()))).map_err(io::Error::other)?;
        }
        Ok(())
    };
    if guardar().is_err() {
        let _ = fs::remove_dir_all(&destino);
        return Err(FaltaBase);
    }
    Ok(Importada { id, poses: listas.len(), descartados })
}

/// Cambia un dibujo de un set que ya existe. Si no se puede leer, se queda el que había.
pub fn poner_dibujo(id: &str, pose: Pose, archivo: &Path, datos: &Path) -> io::Result<()> {
    let c = propio(id, datos)?;
    let dibujo = dibujar(archivo).ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))?;
    let ruta = |fin: &str| c.join(format!("{}.{fin}", pose.archivo()));
    dibujo.save_png(ruta("png.nuevo")).map_err(io::Error::other)?;
    if archivo != ruta("svg") {
        fs::copy(archivo, ruta("svg"))?;
    }
    fs::rename(ruta("png.nuevo"), ruta("png"))
}

/// Vuelve al dibujo por defecto en ese horario.
pub fn quitar_dibujo(id: &str, pose: Pose, datos: &Path) -> io::Result<()> {
    let c = propio(id, datos)?;
    if pose == Pose::Base {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }
    fs::remove_file(c.join(format!("{}.png", pose.archivo())))?;
    let _ = fs::remove_file(c.join(format!("{}.svg", pose.archivo())));
    Ok(())
}

/// Carpeta de un set propio.
fn propio(id: &str, datos: &Path) -> io::Result<PathBuf> {
    if !lista(datos).iter().any(|n| n == id) {
        return Err(io::Error::from(io::ErrorKind::NotFound));
    }
    Ok(datos.join("mascotas").join(id))
}

/// Sets propios, por orden alfabético.
pub fn lista(datos: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(datos.join("mascotas"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("base.png").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort_by_key(|n| n.to_lowercase());
    v
}

/// Manda un set propio a la papelera. Claude no se puede quitar.
pub fn quitar(id: &str, datos: &Path) -> io::Result<()> {
    let ruta = propio(id, datos)?;
    let origen: Vec<u16> = ruta.as_os_str().encode_wide().chain([0, 0]).collect();
    let mut o = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(origen.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT).0 as u16,
        ..Default::default()
    };
    match unsafe { SHFileOperationW(&mut o) } {
        0 => Ok(()),
        c => Err(io::Error::from_raw_os_error(c)),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use resvg::tiny_skia::Pixmap;
    use vitral_nucleo::{Pose, imagen_mascota};

    const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="#f00"/></svg>"##;

    fn sitio(n: &str, archivos: &[(&str, &str)]) -> (Vec<PathBuf>, PathBuf) {
        let b = std::env::temp_dir().join(format!("vitral-importar-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&b);
        let o = b.join("Mi gato");
        fs::create_dir_all(&o).unwrap();
        let v = archivos.iter().map(|(n, t)| (o.join(n), t)).map(|(r, t)| (fs::write(&r, t).unwrap(), r).1).collect();
        (v, b.join("datos"))
    }

    #[test]
    fn un_archivo_es_la_base() {
        let (a, d) = sitio("uno", &[("Zorro rojo.svg", SVG)]);
        let i = importar(&a, &d).unwrap();
        assert_eq!((i.id.as_str(), i.poses), ("Zorro rojo", 1));
        let p = Pixmap::load_png(imagen_mascota(&i.id, Pose::Cafe, &d).unwrap()).unwrap();
        assert_eq!((p.width(), p.height()), (576, 448));
        // Cuadrado de 448, centrado y apoyado abajo
        assert_eq!(p.pixel(10, 440).unwrap().alpha(), 0);
        assert_eq!(p.pixel(288, 445).unwrap().red(), 255);
        assert_eq!(p.pixel(70, 445).unwrap().red(), 255);
    }

    #[test]
    fn varios_con_acentos_y_mayusculas() {
        let (a, d) = sitio("varios", &[("BASE.svg", SVG), ("Café.svg", SVG), ("música.svg", SVG), ("raro.svg", SVG)]);
        let i = importar(&a, &d).unwrap();
        assert_eq!((i.id.as_str(), i.poses, i.descartados.len()), ("Mi gato", 3, 1));
        assert!(imagen_mascota(&i.id, Pose::Cafe, &d).unwrap().ends_with("cafe.png"));
        assert!(imagen_mascota(&i.id, Pose::Musica, &d).unwrap().ends_with("musica.png"));
    }

    #[test]
    fn varios_sin_base() {
        let (a, d) = sitio("sin-base", &[("cafe.svg", SVG), ("come.svg", SVG)]);
        assert!(importar(&a, &d).is_err());
        assert!(!d.join("mascotas").join("Mi gato").exists());
    }

    #[test]
    fn peso_maximo() {
        let justo = format!("{SVG}{}", " ".repeat(1_048_576 - SVG.len()));
        let (a, d) = sitio("peso", &[("base.svg", &justo), ("cafe.svg", &format!("{justo} "))]);
        let i = importar(&a, &d).unwrap();
        assert_eq!((i.poses, i.descartados.as_slice()), (1, &["cafe.svg".to_string()][..]));
    }

    #[test]
    fn el_roto_se_descarta() {
        let (a, d) = sitio("roto", &[("base.svg", SVG), ("come.svg", "<svg")]);
        let i = importar(&a, &d).unwrap();
        assert_eq!((i.poses, i.descartados.len()), (1, 1));
        let (a, d) = sitio("roto2", &[("solo.svg", "no es un svg")]);
        assert!(importar(&a, &d).is_err());
    }

    #[test]
    fn dos_con_el_mismo_nombre() {
        let (a, d) = sitio("iguales", &[("gato.svg", SVG)]);
        let (uno, dos) = (importar(&a, &d).unwrap().id, importar(&a, &d).unwrap().id);
        assert_ne!(uno, dos);
        assert_eq!(lista(&d), [uno, dos]);
        let (a, d) = sitio("claude", &[("Claude.svg", SVG)]);
        assert_ne!(importar(&a, &d).unwrap().id.to_lowercase(), "claude");
    }

    #[test]
    fn no_lee_archivos_externos() {
        let (mut a, d) = sitio("externo", &[("base.svg", "")]);
        let secreto = a[0].with_file_name("secreto.png");
        let mut p = Pixmap::new(10, 10).unwrap();
        p.fill(resvg::tiny_skia::Color::from_rgba8(0, 255, 0, 255));
        p.save_png(&secreto).unwrap();
        for (i, h) in [secreto.display().to_string().replace('\\', "/"), "secreto.png".into()].iter().enumerate() {
            a[0] = a[0].with_file_name(format!("e{i}.svg"));
            let s = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="1" height="1"/><image href="{h}" width="10" height="10"/></svg>"##
            );
            fs::write(&a[0], s).unwrap();
            let m = importar(&a, &d).unwrap();
            let p = Pixmap::load_png(imagen_mascota(&m.id, Pose::Base, &d).unwrap()).unwrap();
            assert!(p.pixels().iter().all(|c| c.green() == 0), "se dibujó {h}");
        }
    }

    #[test]
    fn un_dibujo_por_horario() {
        let azul = SVG.replace("#f00", "#00f");
        let (a, d) = sitio("horario", &[("gato.svg", SVG), ("otro.svg", &azul), ("roto.svg", "<svg")]);
        let id = importar(&a[..1], &d).unwrap().id;
        let color = |p| {
            let i = Pixmap::load_png(imagen_mascota(&id, p, &d).unwrap()).unwrap();
            i.pixel(288, 445).map(|c| (c.red(), c.blue())).unwrap()
        };
        poner_dibujo(&id, Pose::Cafe, &a[1], &d).unwrap();
        assert_eq!((color(Pose::Cafe), color(Pose::Come)), ((0, 255), (255, 0)));
        assert!(poner_dibujo(&id, Pose::Cafe, &a[2], &d).is_err());
        assert_eq!(color(Pose::Cafe), (0, 255));
        quitar_dibujo(&id, Pose::Cafe, &d).unwrap();
        assert_eq!(color(Pose::Cafe), (255, 0));
        // El de por defecto se cambia, pero no se quita
        assert!(quitar_dibujo(&id, Pose::Base, &d).is_err());
        poner_dibujo(&id, Pose::Base, &a[1], &d).unwrap();
        assert_eq!(color(Pose::Musica), (0, 255));
        for id in ["claude", "", ".."] {
            assert!(poner_dibujo(id, Pose::Base, &a[1], &d).is_err());
        }
    }

    #[test]
    fn claude_no_se_quita() {
        let (_, d) = sitio("quitar", &[]);
        for id in ["claude", "", "..", r"..\..\algo"] {
            assert!(quitar(id, &d).is_err(), "{id}");
        }
    }
}
