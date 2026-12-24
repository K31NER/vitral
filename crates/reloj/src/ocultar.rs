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
    /// Ruta completa al ocultarla, por si después cambia de sitio el Escritorio.
    ruta: String,
    /// Se quitó del grupo sin que apareciera la carpeta.
    suelta: bool,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Registro {
    ocultas: Vec<Oculta>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Sitios {
    sitios: Vec<(String, (i32, i32))>,
}

#[derive(Default, Debug)]
pub struct Cambio {
    pub cambios: usize,
    /// Carpetas que vuelven a verse y dónde estaba su icono.
    pub mostradas: Vec<(String, (i32, i32))>,
    pub fallos: Vec<String>,
    /// Nombres que ya no son la carpeta que se agrupó: la han renombrado o hay otra en su lugar.
    pub fuera: Vec<String>,
    /// Dónde ha quedado el registro si estaba dañado.
    pub roto: Option<PathBuf>,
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
    // La misma ruta con las dos marcas: la han restaurado y tiene otro identificador
    let anterior = PathBuf::from(&o.ruta);
    if let Some(r) = [r, anterior].into_iter().find(|r| atributos(r).is_some_and(|a| a & AMBOS == AMBOS)) {
        return Some(r);
    }
    let mut hijas = fs::read_dir(escritorio).ok()?.flatten().map(|h| h.path());
    hijas.find(|h| atributos(h).is_some() && identificador(h).as_ref() == Some(&o.id))
}

/// Deja ocultas exactamente las `deseadas` y devuelve las demás a como estaban.
/// `conocidas` son todas las agrupadas: se enseñan aunque se haya perdido el registro.
pub fn aplicar(
    escritorio: &Path,
    datos: &Path,
    deseadas: &[String],
    conocidas: &[String],
    posicion: impl Fn(&str) -> Option<(i32, i32)>,
) -> Cambio {
    let mut c = Cambio::default();
    let Ok((mut reg, roto)) = leer_toml::<Registro>(datos, "ocultas") else {
        // Sin saber qué hay apuntado no se toca nada
        c.fallos = if deseadas.is_empty() { conocidas.to_vec() } else { deseadas.to_vec() };
        if c.fallos.is_empty() {
            c.fallos.push("ocultas.toml".into());
        }
        return c;
    };
    c.roto = roto;
    let mut cambiado = false;
    let deseada = |n: &str| deseadas.iter().any(|d| d.to_lowercase() == n.to_lowercase());

    let habia = reg.ocultas.len();
    reg.ocultas.retain_mut(|o| {
        // Que no aparezca no significa que se haya borrado: se conserva el apunte, salvo que haya que
        // apuntar otra carpeta con ese nombre
        let Some(r) = buscar(escritorio, o) else {
            if !deseada(&o.nombre) {
                cambiado |= !o.suelta;
                o.suelta = true;
                return true;
            }
            if atributos(&escritorio.join(&o.nombre)).is_none() {
                return true;
            }
            // Hay otra carpeta con ese nombre: solo entra si la persona la ha elegido después
            if !o.suelta {
                c.fuera.push(o.nombre.clone());
            }
            return false;
        };
        let nombre = r.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if deseada(&nombre) && r.parent() == Some(escritorio) {
            return true;
        }
        if deseada(&o.nombre) && nombre.to_lowercase() != o.nombre.to_lowercase() {
            c.fuera.push(o.nombre.clone());
        }
        if !marcar(&r, o.antes) {
            c.fallos.push(nombre);
            return true;
        }
        c.cambios += 1;
        c.mostradas.extend(o.posicion.map(|p| (nombre, p)));
        false
    });

    for n in conocidas.iter().filter(|n| !deseada(n)) {
        let r = escritorio.join(n);
        if atributos(&r).is_some_and(|a| a & AMBOS == AMBOS) && !c.fallos.contains(n) {
            if marcar(&r, 0) {
                c.cambios += 1;
            } else {
                c.fallos.push(n.clone());
            }
        }
    }

    let mut nuevas = Vec::new();
    let fuera = c.fuera.clone();
    for n in deseadas.iter().filter(|n| !fuera.iter().any(|f| f.to_lowercase() == n.to_lowercase())) {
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
        nuevas.push(Oculta {
            nombre: n.clone(),
            antes,
            id,
            posicion: posicion(n),
            ruta: r.to_string_lossy().into_owned(),
            suelta: false,
        });
    }
    if nuevas.is_empty() {
        if cambiado || reg.ocultas.len() != habia {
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

/// Deja apuntado dónde estaban los iconos, para devolverlos la próxima vez que se abra Vitral.
pub fn apuntar_sitios(datos: &Path, sitios: &[(String, (i32, i32))]) {
    if !sitios.is_empty() {
        let _ = guardar_toml(datos, "sitios", &Sitios { sitios: sitios.to_vec() });
    }
}

/// Los apuntados al apagar; solo se entregan una vez.
pub fn recoger_sitios(datos: &Path) -> Vec<(String, (i32, i32))> {
    let s = leer_toml::<Sitios>(datos, "sitios").map(|(s, _)| s.sitios).unwrap_or_default();
    let _ = fs::remove_file(datos.join("sitios.toml"));
    s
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
        let c = aplicar(&e, &d, &v(&["uno"]), &[], |_| Some((17, 2)));
        assert_eq!((c.cambios, bits(&e.join("uno")), bits(&e.join("dos"))), (1, 6, 0));
        assert_eq!(fs::read_to_string(e.join("uno/nota.txt")).unwrap(), "hola");
        assert_eq!(aplicar(&e, &d, &v(&["uno"]), &[], |_| None).cambios, 0, "ya estaba: no se toca");
        let c = aplicar(&e, &d, &[], &[], |_| None);
        assert_eq!((c.cambios, bits(&e.join("uno"))), (1, 0));
        assert_eq!(c.mostradas, [("uno".to_string(), (17, 2))]);
        assert_eq!(aplicar(&e, &d, &[], &[], |_| None).cambios, 0);
    }

    #[test]
    fn respeta_los_atributos_que_tenia() {
        let (e, d) = sitio("previos", &["oculta", "lectura"]);
        pon(&e.join("oculta"), 2);
        pon(&e.join("lectura"), 1);
        aplicar(&e, &d, &v(&["oculta", "lectura"]), &[], |_| None);
        assert_eq!((bits(&e.join("oculta")), bits(&e.join("lectura"))), (6, 7));
        aplicar(&e, &d, &[], &[], |_| None);
        assert_eq!((bits(&e.join("oculta")), bits(&e.join("lectura"))), (2, 1));
        pon(&e.join("lectura"), 0);
    }

    #[test]
    fn si_no_puede_apuntarlo_no_oculta() {
        let (e, d) = sitio("sin-registro", &["uno"]);
        fs::write(&d, "un archivo donde iría la carpeta de datos").unwrap();
        let c = aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        assert_eq!((c.cambios, c.fallos, bits(&e.join("uno"))), (0, v(&["uno"]), 0));
    }

    #[test]
    fn renombrada_mientras_estaba_oculta() {
        let (e, d) = sitio("renombrada", &["uno"]);
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        fs::rename(e.join("uno"), e.join("nuevo")).unwrap();
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        assert_eq!(bits(&e.join("nuevo")), 0);
    }

    #[test]
    fn borrada_o_inexistente() {
        let (e, d) = sitio("borrada", &["uno", "dos"]);
        assert_eq!(aplicar(&e, &d, &v(&["uno", "dos", "no existe"]), &[], |_| None).cambios, 2);
        fs::remove_dir(e.join("uno")).unwrap();
        let c = aplicar(&e, &d, &[], &[], |_| None);
        assert!(c.fallos.is_empty());
        assert_eq!(bits(&e.join("dos")), 0);
    }

    #[test]
    fn registro_perdido_tras_ocultar() {
        let (e, d) = sitio("perdido", &["uno"]);
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        fs::remove_dir_all(&d).unwrap();
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        aplicar(&e, &d, &[], &[], |_| None);
        assert_eq!(bits(&e.join("uno")), 0);
    }

    #[test]
    fn los_archivos_no_se_tocan() {
        let (e, d) = sitio("archivo", &["uno"]);
        fs::write(e.join("nota"), "x").unwrap();
        assert_eq!(aplicar(&e, &d, &v(&["nota"]), &[], |_| None).cambios, 0);
        assert_eq!(bits(&e.join("nota")), 0);
    }

    #[test]
    fn registro_perdido_y_se_muestra_todo() {
        let (e, d) = sitio("perdido-mostrar", &["uno", "ajena"]);
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        pon(&e.join("ajena"), 2);
        fs::remove_dir_all(&d).unwrap();
        aplicar(&e, &d, &[], &v(&["uno", "ajena"]), |_| None);
        assert_eq!((bits(&e.join("uno")), bits(&e.join("ajena"))), (0, 2));
    }

    #[test]
    fn no_encontrarla_no_borra_el_registro() {
        let (e, d) = sitio("ausente", &["uno"]);
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        let fuera = e.with_file_name("fuera");
        fs::rename(e.join("uno"), &fuera).unwrap();
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        fs::rename(&fuera, e.join("uno")).unwrap();
        aplicar(&e, &d, &[], &[], |_| None);
        assert_eq!(bits(&e.join("uno")), 0);
    }

    #[test]
    fn cambia_el_sitio_del_escritorio() {
        let (e, d) = sitio("otro-escritorio", &["uno"]);
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        let otro = e.with_file_name("otro");
        fs::create_dir(&otro).unwrap();
        aplicar(&otro, &d, &v(&["uno"]), &[], |_| None);
        assert_eq!(bits(&e.join("uno")), 0, "se quedó en el escritorio viejo: se enseña");
    }

    #[test]
    fn restaurada_con_otro_identificador() {
        let (e, d) = sitio("restaurada", &["uno"]);
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        fs::rename(e.join("uno"), e.with_file_name("vieja")).unwrap();
        fs::create_dir(e.join("uno")).unwrap();
        pon(&e.join("uno"), 6);
        aplicar(&e, &d, &[], &[], |_| None);
        assert_eq!(bits(&e.join("uno")), 0);
    }

    #[test]
    fn registro_ilegible_no_se_pisa() {
        let (e, d) = sitio("bloqueado", &["uno", "dos"]);
        aplicar(&e, &d, &v(&["uno"]), &[], |_| Some((1, 2)));
        let antes = fs::read(d.join("ocultas.toml")).unwrap();
        let f = fs::OpenOptions::new().read(true).share_mode(0).open(d.join("ocultas.toml")).unwrap();
        let c = aplicar(&e, &d, &v(&["uno", "dos"]), &[], |_| None);
        assert_eq!((c.fallos.len(), bits(&e.join("dos"))), (2, 0));
        assert_eq!(aplicar(&e, &d, &[], &v(&["uno"]), |_| None).fallos.len(), 1, "no puede decir que todo fue bien");
        drop(f);
        assert_eq!(fs::read(d.join("ocultas.toml")).unwrap(), antes);
    }

    #[test]
    fn otra_carpeta_con_el_nombre_antiguo_no_entra() {
        let (e, d) = sitio("nombre-viejo", &["uno"]);
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        fs::rename(e.join("uno"), e.join("mi proyecto")).unwrap();
        fs::create_dir(e.join("uno")).unwrap();
        let c = aplicar(&e, &d, &v(&["uno"]), &v(&["uno"]), |_| None);
        assert_eq!(c.fuera, ["uno"]);
        assert_eq!((bits(&e.join("uno")), bits(&e.join("mi proyecto"))), (0, 0));
    }

    #[test]
    fn borrada_y_creada_de_nuevo_no_entra_salvo_que_se_elija() {
        let (e, d) = sitio("nueva", &["uno"]);
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        fs::rename(e.join("uno"), e.with_file_name("lejos")).unwrap();
        fs::create_dir(e.join("uno")).unwrap();
        assert_eq!(aplicar(&e, &d, &v(&["uno"]), &[], |_| None).fuera, ["uno"]);
        assert_eq!(bits(&e.join("uno")), 0);
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None); // la persona la elige en el panel
        assert_eq!(bits(&e.join("uno")), 6);
    }

    #[test]
    fn elegirla_tras_haberla_sacado_del_grupo() {
        let (e, d) = sitio("reelegida", &["uno"]);
        aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        fs::rename(e.join("uno"), e.with_file_name("lejos")).unwrap();
        aplicar(&e, &d, &[], &[], |_| None);
        fs::create_dir(e.join("uno")).unwrap();
        let c = aplicar(&e, &d, &v(&["uno"]), &[], |_| None);
        assert!(c.fuera.is_empty());
        assert_eq!(bits(&e.join("uno")), 6);
    }

    #[test]
    fn avisa_si_el_registro_estaba_roto() {
        let (e, d) = sitio("registro-roto", &["uno"]);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("ocultas.toml"), "]]").unwrap();
        assert!(aplicar(&e, &d, &v(&["uno"]), &[], |_| None).roto.is_some());
    }

    #[test]
    fn los_sitios_se_recogen_una_vez() {
        let (_, d) = sitio("sitios", &[]);
        let s = vec![("uno".to_string(), (302, 124))];
        apuntar_sitios(&d, &s);
        assert_eq!(recoger_sitios(&d), s);
        assert!(recoger_sitios(&d).is_empty());
    }
}
