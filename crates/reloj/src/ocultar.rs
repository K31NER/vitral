//! Quita de la vista las carpetas agrupadas sin moverlas: las marca como ocultas y de sistema.
//! Antes apunta en `ocultas.toml` cómo estaban, para poder deshacerlo siempre.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
    path::{Path, PathBuf},
};
use vitral_nucleo::{guardar_toml, leer_toml};
use windows::{
    Win32::{Foundation::HANDLE, Storage::FileSystem::*},
    core::HSTRING,
};

const AMBOS: u32 = FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Oculta {
    nombre: String,
    /// Cuáles de los dos atributos tenía antes.
    antes: u32,
    /// Identificador de NTFS en hexadecimal: la encuentra aunque la hayan renombrado.
    id: String,
    posicion: Option<(i32, i32)>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Registro {
    ocultas: Vec<Oculta>,
}

#[derive(Default, Debug)]
pub struct Cambio {
    pub cambios: usize,
    /// Carpetas que vuelven a verse y dónde estaba su icono.
    pub mostradas: Vec<(String, (i32, i32))>,
    pub fallos: Vec<String>,
}

fn atributos(r: &Path) -> Option<u32> {
    let a = unsafe { GetFileAttributesW(&HSTRING::from(r)) };
    (a != INVALID_FILE_ATTRIBUTES && a & FILE_ATTRIBUTE_DIRECTORY.0 != 0).then_some(a)
}

/// Cambia solo los dos atributos; el resto se queda como esté.
fn marcar(r: &Path, bits: u32) -> bool {
    let Some(a) = atributos(r) else { return false };
    unsafe { SetFileAttributesW(&HSTRING::from(r), FILE_FLAGS_AND_ATTRIBUTES(a & !AMBOS | bits)).is_ok() }
}

fn identificador(r: &Path) -> Option<String> {
    let f = fs::OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES.0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0 | FILE_FLAG_OPEN_REPARSE_POINT.0)
        .open(r)
        .ok()?;
    let mut i = BY_HANDLE_FILE_INFORMATION::default();
    unsafe { GetFileInformationByHandle(HANDLE(f.as_raw_handle()), &mut i).ok()? };
    Some(format!("{:x}-{:08x}{:08x}", i.dwVolumeSerialNumber, i.nFileIndexHigh, i.nFileIndexLow))
}

fn buscar(escritorio: &Path, o: &Oculta) -> Option<PathBuf> {
    let r = escritorio.join(&o.nombre);
    if atributos(&r).is_some() && (o.id.is_empty() || identificador(&r).as_ref() == Some(&o.id)) {
        return Some(r);
    }
    let mut hijas = fs::read_dir(escritorio).ok()?.flatten().map(|h| h.path());
    hijas.find(|h| atributos(h).is_some() && identificador(h).as_ref() == Some(&o.id))
}

/// Deja ocultas exactamente las `deseadas` y devuelve las demás a como estaban.
pub fn aplicar(
    escritorio: &Path,
    datos: &Path,
    deseadas: &[String],
    posicion: impl Fn(&str) -> Option<(i32, i32)>,
) -> Cambio {
    let mut c = Cambio::default();
    let (mut reg, _): (Registro, _) = leer_toml(datos, "ocultas");
    let habia = reg.ocultas.len();
    let deseada = |n: &str| deseadas.iter().any(|d| d.to_lowercase() == n.to_lowercase());

    reg.ocultas.retain(|o| {
        let Some(r) = buscar(escritorio, o) else { return false }; // borrada
        let nombre = r.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if deseada(&nombre) {
            return true;
        }
        if !marcar(&r, o.antes) {
            c.fallos.push(nombre);
            return true;
        }
        c.cambios += 1;
        c.mostradas.extend(o.posicion.map(|p| (nombre, p)));
        false
    });

    let mut nuevas = Vec::new();
    for n in deseadas {
        let r = escritorio.join(n);
        let Some(a) = atributos(&r) else { continue };
        if reg.ocultas.iter().any(|o| o.nombre.to_lowercase() == n.to_lowercase()) {
            if a & AMBOS != AMBOS && marcar(&r, AMBOS) {
                c.cambios += 1;
            }
            continue;
        }
        // Con los dos y sin apuntar: la ocultó Vitral y se perdió el registro
        let antes = if a & AMBOS == AMBOS { 0 } else { a & AMBOS };
        let id = identificador(&r).unwrap_or_default();
        nuevas.push(Oculta { nombre: n.clone(), antes, id, posicion: posicion(n) });
    }
    if nuevas.is_empty() {
        if reg.ocultas.len() != habia {
            let _ = guardar_toml(datos, "ocultas", &reg);
        }
        return c;
    }
    reg.ocultas.extend(nuevas.iter().cloned());
    if guardar_toml(datos, "ocultas", &reg).is_err() {
        c.fallos.extend(nuevas.into_iter().map(|o| o.nombre));
        return c;
    }
    for o in nuevas {
        if marcar(&escritorio.join(&o.nombre), AMBOS) {
            c.cambios += 1;
        } else {
            reg.ocultas.retain(|x| x.nombre != o.nombre);
            let _ = guardar_toml(datos, "ocultas", &reg);
            c.fallos.push(o.nombre);
        }
    }
    c
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::{fs, path::PathBuf};
    use windows::core::HSTRING;

    /// Escritorio y carpeta de datos temporales, nunca los del usuario.
    fn sitio(n: &str, carpetas: &[&str]) -> (PathBuf, PathBuf) {
        let base = std::env::temp_dir().join(format!("vitral-ocultar-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        for c in carpetas {
            fs::create_dir_all(base.join("escritorio").join(c)).unwrap();
        }
        (base.join("escritorio"), base.join("datos"))
    }
    fn bits(r: &Path) -> u32 {
        unsafe { GetFileAttributesW(&HSTRING::from(r)) & 7 }
    }
    fn pon(r: &Path, b: u32) {
        unsafe { SetFileAttributesW(&HSTRING::from(r), FILE_FLAGS_AND_ATTRIBUTES(b)).unwrap() }
    }
    fn v(n: &[&str]) -> Vec<String> {
        n.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn oculta_y_muestra() {
        let (e, d) = sitio("ida", &["uno", "dos"]);
        fs::write(e.join("uno/nota.txt"), "hola").unwrap();
        let c = aplicar(&e, &d, &v(&["uno"]), |_| Some((17, 2)));
        assert_eq!((c.cambios, bits(&e.join("uno")), bits(&e.join("dos"))), (1, 6, 0));
        assert_eq!(fs::read_to_string(e.join("uno/nota.txt")).unwrap(), "hola");
        assert_eq!(aplicar(&e, &d, &v(&["uno"]), |_| None).cambios, 0, "ya estaba: no se toca");
        let c = aplicar(&e, &d, &[], |_| None);
        assert_eq!((c.cambios, bits(&e.join("uno"))), (1, 0));
        assert_eq!(c.mostradas, [("uno".to_string(), (17, 2))]);
        assert_eq!(aplicar(&e, &d, &[], |_| None).cambios, 0);
    }

    #[test]
    fn respeta_los_atributos_que_tenia() {
        let (e, d) = sitio("previos", &["oculta", "lectura"]);
        pon(&e.join("oculta"), 2);
        pon(&e.join("lectura"), 1);
        aplicar(&e, &d, &v(&["oculta", "lectura"]), |_| None);
        assert_eq!((bits(&e.join("oculta")), bits(&e.join("lectura"))), (6, 7));
        aplicar(&e, &d, &[], |_| None);
        assert_eq!((bits(&e.join("oculta")), bits(&e.join("lectura"))), (2, 1));
        pon(&e.join("lectura"), 0);
    }

    #[test]
    fn si_no_puede_apuntarlo_no_oculta() {
        let (e, d) = sitio("sin-registro", &["uno"]);
        fs::write(&d, "un archivo donde iría la carpeta de datos").unwrap();
        let c = aplicar(&e, &d, &v(&["uno"]), |_| None);
        assert_eq!((c.cambios, c.fallos, bits(&e.join("uno"))), (0, v(&["uno"]), 0));
    }

    #[test]
    fn renombrada_mientras_estaba_oculta() {
        let (e, d) = sitio("renombrada", &["uno"]);
        aplicar(&e, &d, &v(&["uno"]), |_| None);
        fs::rename(e.join("uno"), e.join("nuevo")).unwrap();
        aplicar(&e, &d, &v(&["uno"]), |_| None);
        assert_eq!(bits(&e.join("nuevo")), 0);
    }

    #[test]
    fn borrada_o_inexistente() {
        let (e, d) = sitio("borrada", &["uno", "dos"]);
        assert_eq!(aplicar(&e, &d, &v(&["uno", "dos", "no existe"]), |_| None).cambios, 2);
        fs::remove_dir(e.join("uno")).unwrap();
        let c = aplicar(&e, &d, &[], |_| None);
        assert!(c.fallos.is_empty());
        assert_eq!(bits(&e.join("dos")), 0);
    }

    #[test]
    fn registro_perdido_tras_ocultar() {
        let (e, d) = sitio("perdido", &["uno"]);
        aplicar(&e, &d, &v(&["uno"]), |_| None);
        fs::remove_dir_all(&d).unwrap();
        aplicar(&e, &d, &v(&["uno"]), |_| None);
        aplicar(&e, &d, &[], |_| None);
        assert_eq!(bits(&e.join("uno")), 0);
    }

    #[test]
    fn los_archivos_no_se_tocan() {
        let (e, d) = sitio("archivo", &["uno"]);
        fs::write(e.join("nota"), "x").unwrap();
        assert_eq!(aplicar(&e, &d, &v(&["nota"]), |_| None).cambios, 0);
        assert_eq!(bits(&e.join("nota")), 0);
    }
}
