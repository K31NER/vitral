//! Repositorios y carpetas de compilación: buscarlos, medirlas y borrarlas. Todo corre en hilos aparte que
//! acaban al terminar; nada vigila el disco.
use std::{
    fs, io,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Mutex,
    time::SystemTime,
};
use vitral_nucleo::{Ir, Lenguaje, Proyecto, Resto};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

/// Niveles de carpetas que se miran desde la elegida.
const HONDO: usize = 5;
/// Por si se elige una carpeta enorme.
const MAX_CARPETAS: usize = 20_000;
const MAX_REPOS: usize = 40;
/// Lo que se está borrando lleva este final: si se corta la luz, se reconoce y se puede acabar.
const A_MEDIAS: &str = ".vitral-borrar";

pub enum Hecho {
    Medido(Vec<Resto>),
    /// Lo que queda de cada carpeta, por su ruta, y las que no se han podido borrar.
    Borrado(Vec<(String, u64)>, Vec<String>),
    Repos(Vec<Proyecto>),
}

static HECHOS: Mutex<Vec<Hecho>> = Mutex::new(vec![]);

/// Hace `f` en un hilo y manda `mensaje` a `v` al acabar. `calma` es para lo que nadie está esperando.
pub fn aparte(v: HWND, mensaje: u32, calma: bool, f: impl FnOnce() -> Hecho + Send + 'static) {
    let v = v.0 as usize;
    std::thread::spawn(move || {
        if calma {
            // También baja la prioridad del disco: no molesta a lo que se esté haciendo
            let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) };
        }
        let h = f();
        if let Ok(mut l) = HECHOS.lock() {
            l.push(h);
        }
        let _ = unsafe { PostMessageW(Some(HWND(v as *mut _)), mensaje, WPARAM(0), LPARAM(0)) };
    });
}
pub fn hechos() -> Vec<Hecho> {
    HECHOS.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default()
}

#[derive(Default)]
struct Hallado {
    repos: Vec<PathBuf>,
    restos: Vec<(String, PathBuf, Lenguaje)>,
}

/// De quién es la carpeta `c`, si se puede borrar y volver a crear.
fn de_quien(c: &Path) -> Option<Lenguaje> {
    let (junto, n) = (c.parent()?, c.file_name()?.to_str()?);
    let n = n.strip_suffix(A_MEDIAS).unwrap_or(n);
    let l = Lenguaje::de_resto(n, |f| junto.join(f).is_file())?;
    // Un enlace no es la carpeta: lo de dentro puede ser de otro sitio
    let m = fs::symlink_metadata(c).ok()?;
    (m.is_dir() && !m.is_symlink()).then_some(l)
}

fn nombre(c: &Path) -> String {
    c.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn buscar(raiz: &Path) -> Hallado {
    const AJENAS: [&str; 7] = ["node_modules", "target", "venv", "dist", "build", "appdata", "$recycle.bin"];
    let mut h = Hallado::default();
    // Carpeta, nivel y repositorio al que pertenece
    let mut cola: Vec<(PathBuf, usize, Option<PathBuf>)> = vec![(raiz.into(), 0, None)];
    let mut vistas = 0;
    while let Some((c, nivel, mut repo)) = cola.pop() {
        vistas += 1;
        if vistas > MAX_CARPETAS {
            break;
        }
        if c.join(".git").exists() {
            h.repos.push(c.clone());
            repo = Some(c.clone());
        }
        let Ok(dentro) = fs::read_dir(&c) else { continue };
        for e in dentro.flatten() {
            // `is_dir` es falso en los enlaces: no se siguen
            if !e.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let ruta = e.path();
            let n = nombre(&ruta).to_lowercase();
            if let Some(l) = de_quien(&ruta) {
                let suyo = nombre(&c);
                let n = match &repo {
                    Some(r) if *r != c => format!("{}/{suyo}", nombre(r)),
                    _ => suyo,
                };
                h.restos.push((n, ruta, l));
            } else if nivel < HONDO && !n.starts_with('.') && !AJENAS.contains(&n.as_str()) {
                cola.push((ruta, nivel + 1, repo.clone()));
            }
        }
    }
    h
}

fn pesa(c: &Path) -> u64 {
    let (mut total, mut cola) = (0, vec![c.to_path_buf()]);
    while let Some(c) = cola.pop() {
        for e in fs::read_dir(&c).into_iter().flatten().flatten() {
            match e.file_type() {
                Ok(t) if t.is_dir() => cola.push(e.path()),
                Ok(t) if t.is_file() => total += e.metadata().map_or(0, |m| m.len()),
                _ => {}
            }
        }
    }
    total
}

/// Las carpetas de compilación que hay dentro de `raiz`, de la que más ocupa a la que menos.
pub fn medir(raiz: &Path) -> Vec<Resto> {
    let v = buscar(raiz).restos.into_iter();
    let mut v: Vec<Resto> = v
        .map(|(nombre, c, lenguaje)| {
            let bytes = pesa(&c);
            Resto { nombre, ruta: c.to_string_lossy().into_owned(), lenguaje, bytes }
        })
        .filter(|r| r.bytes > 0)
        .collect();
    v.sort_by_key(|r| std::cmp::Reverse(r.bytes));
    v
}

fn borrar_una(c: &Path) -> io::Result<()> {
    // Puede haber pasado mucho desde que se midió
    if de_quien(c).is_none() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let n = nombre(c);
    let va = if n.ends_with(A_MEDIAS) { c.to_path_buf() } else { c.with_file_name(n + A_MEDIAS) };
    // Con algo abierto dentro, Windows no deja cambiarle el nombre: así no se queda a medio borrar
    if va != c {
        fs::rename(c, &va)?;
    }
    // No sigue los enlaces que haya dentro
    fs::remove_dir_all(&va)
}

/// Borra para siempre cada carpeta, después de volver a comprobar que es de las que se pueden crear otra vez.
pub fn borrar(rutas: Vec<(String, String)>) -> Hecho {
    let (mut quedan, mut fallos) = (vec![], vec![]);
    for (nombre, ruta) in rutas {
        let c = Path::new(&ruta);
        if c.exists() && borrar_una(c).is_err() {
            fallos.push(nombre);
            quedan.push((ruta.clone(), pesa(c)));
        } else {
            quedan.push((ruta, 0));
        }
    }
    Hecho::Borrado(quedan, fallos)
}

/// Lo que dice `git status --porcelain -b -z`: la rama y los archivos cambiados.
fn leer_estado(t: &str) -> (String, Vec<&str>) {
    let (mut rama, mut v) = (String::new(), vec![]);
    let mut partes = t.split('\0').filter(|p| !p.is_empty());
    while let Some(p) = partes.next() {
        if let Some(r) = p.strip_prefix("## ") {
            let r = r.strip_prefix("No commits yet on ").unwrap_or(r);
            rama = match r.split("...").next().unwrap_or(r) {
                "HEAD (no branch)" => "sin rama".into(),
                r => r.to_string(),
            };
        } else if let (Some(tipo), Some(ruta)) = (p.get(..2), p.get(3..)) {
            v.push(ruta);
            // Después viene el nombre que tenía antes
            if tipo.contains(['R', 'C']) {
                partes.next();
            }
        }
    }
    (rama, v)
}

const SIN_VENTANA: u32 = CREATE_NO_WINDOW.0;

fn mirar(repo: &Path) -> Option<Proyecto> {
    // Solo lee: ni refresca el índice ni arranca lo que diga la configuración del repositorio
    let s = Command::new("git")
        .args(["--no-optional-locks", "-c", "core.fsmonitor=false", "-C"])
        .arg(repo)
        .args(["status", "--porcelain", "-b", "-z", "--ignore-submodules=dirty"])
        .stdin(Stdio::null())
        .creation_flags(SIN_VENTANA)
        .output()
        .ok()
        .filter(|s| s.status.success())?;
    let t = String::from_utf8_lossy(&s.stdout);
    let (rama, v) = leer_estado(&t);
    let cuando = |p: PathBuf| fs::metadata(p).and_then(|m| m.modified()).ok();
    let git = [".git/logs/HEAD", ".git/HEAD"].into_iter().find_map(|p| cuando(repo.join(p)));
    let ultimo = v.iter().take(200).filter_map(|p| cuando(repo.join(p))).chain(git).max();
    let pasado = ultimo.and_then(|u| SystemTime::now().duration_since(u).ok()).unwrap_or_default();
    Some(Proyecto {
        nombre: nombre(repo),
        ruta: repo.to_string_lossy().into_owned(),
        rama,
        cambios: v.len(),
        minutos: pasado.as_secs() / 60,
    })
}

/// Los repositorios que hay dentro de `raiz`, del tocado más recientemente al que menos.
pub fn repos(raiz: &Path) -> Vec<Proyecto> {
    let mut v: Vec<Proyecto> = buscar(raiz).repos.iter().take(MAX_REPOS).filter_map(|r| mirar(r)).collect();
    v.sort_by_key(|p| p.minutos);
    v
}

fn editor() -> Option<PathBuf> {
    const CUALES: [&str; 6] = [
        r"Microsoft VS Code\Code.exe",
        r"cursor\Cursor.exe",
        r"Windsurf\Windsurf.exe",
        r"Antigravity\Antigravity.exe",
        r"VSCodium\VSCodium.exe",
        r"Zed\Zed.exe",
    ];
    let propios = std::env::var_os("LOCALAPPDATA").map(|l| Path::new(&l).join("Programs"));
    let comunes = std::env::var_os("ProgramFiles").map(PathBuf::from);
    let sitios: Vec<PathBuf> = [propios, comunes].into_iter().flatten().collect();
    CUALES.iter().flat_map(|c| sitios.iter().map(move |s| s.join(c))).find(|p| p.is_file())
}

/// Abre un proyecto en el editor o en la terminal; si no se puede, dice por qué.
pub fn abrir(ruta: &str, donde: Ir) -> Result<(), &'static str> {
    if !Path::new(ruta).is_dir() {
        return Err("Esa carpeta ya no está.");
    }
    if donde == Ir::Editor {
        let e = editor().ok_or("No se encuentra ningún editor (VS Code, Cursor, Windsurf o Zed).")?;
        let r = Command::new(e).arg(ruta).env_remove("ELECTRON_RUN_AS_NODE").spawn();
        return r.map(drop).map_err(|_| "No se ha podido abrir el editor.");
    }
    // Para Windows Terminal el punto y coma separa órdenes
    if Command::new("wt.exe").arg("-d").arg(ruta.replace(';', r"\;")).spawn().is_ok() {
        return Ok(());
    }
    let r = Command::new("powershell.exe").current_dir(ruta).creation_flags(CREATE_NEW_CONSOLE.0).spawn();
    r.map(drop).map_err(|_| "No se ha podido abrir la terminal.")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn sitio(n: &str) -> PathBuf {
        let c = std::env::temp_dir().join(format!("vitral-trabajo-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&c);
        fs::create_dir_all(&c).unwrap();
        c
    }
    fn pon(c: &Path, archivo: &str, n: usize) {
        let a = c.join(archivo);
        fs::create_dir_all(a.parent().unwrap()).unwrap();
        fs::write(a, vec![b'x'; n]).unwrap();
    }
    fn enlace(de: &Path, a: &Path) {
        let s = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(de).arg(a).output().unwrap();
        assert!(s.status.success());
    }
    fn borra(c: &Path) -> (u64, usize) {
        let Hecho::Borrado(q, f) = borrar(vec![("x".into(), c.to_string_lossy().into_owned())]) else { panic!() };
        (q[0].1, f.len())
    }

    #[test]
    fn encuentra_solo_lo_que_se_puede_volver_a_crear() {
        let c = sitio("busca");
        pon(&c, r"tienda\Cargo.toml", 1);
        pon(&c, r"tienda\target\debug\a.exe", 3000);
        fs::create_dir_all(c.join(r"web\.git")).unwrap();
        pon(&c, r"web\frontend\package.json", 1);
        pon(&c, r"web\frontend\node_modules\a\package.json", 500);
        pon(&c, r"web\frontend\node_modules\a\node_modules\b\x.js", 500);
        pon(&c, r"ia\requirements.txt", 1);
        pon(&c, r"ia\.venv\Lib\x.py", 200);
        // Se llaman igual, pero no hay con qué volver a crearlas
        pon(&c, r"fotos\target\verano.jpg", 9000);
        pon(&c, r"suelto\.venv\x.py", 9000);
        let v = medir(&c);
        let r: Vec<_> = v.iter().map(|r| (r.nombre.as_str(), r.bytes, r.lenguaje)).collect();
        assert_eq!(
            r,
            [
                ("tienda", 3000, Lenguaje::Rust),
                ("web/frontend", 1000, Lenguaje::JavaScript),
                ("ia", 200, Lenguaje::Python)
            ]
        );
        fs::remove_dir_all(c).unwrap();
    }

    #[test]
    fn borra_la_carpeta_y_nada_mas() {
        let c = sitio("borra");
        pon(&c, r"p\Cargo.toml", 1);
        pon(&c, r"p\src\main.rs", 10);
        pon(&c, r"p\target\debug\a.exe", 3000);
        pon(&c, r"fuera\importante.txt", 50);
        enlace(&c.join(r"p\target\enlace"), &c.join("fuera"));
        assert_eq!(pesa(&c.join(r"p\target")), 3000);
        assert_eq!(borra(&c.join(r"p\target")), (0, 0));
        let quedan: Vec<_> = fs::read_dir(c.join("p")).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(quedan, ["Cargo.toml", "src"]);
        assert!(c.join(r"fuera\importante.txt").is_file());
        fs::remove_dir_all(c).unwrap();
    }

    #[test]
    fn no_borra_lo_que_no_debe() {
        let c = sitio("no");
        pon(&c, r"p\Cargo.toml", 1);
        pon(&c, r"p\src\main.rs", 10);
        pon(&c, r"otro\target\a.txt", 10);
        // `target` es un enlace a los documentos de alguien
        enlace(&c.join(r"p\target"), &c.join("otro"));
        for r in [r"p\src", r"p", r"otro\target", r"p\target"] {
            assert_eq!(borra(&c.join(r)).1, 1, "{r}");
        }
        assert!(c.join(r"p\src\main.rs").is_file() && c.join(r"otro\target\a.txt").is_file());
        assert!(medir(&c).is_empty());
        fs::remove_dir(c.join(r"p\target")).unwrap();
        fs::remove_dir_all(c).unwrap();
    }

    #[test]
    fn en_uso_se_queda_entera() {
        let c = sitio("uso");
        pon(&c, r"p\package.json", 1);
        pon(&c, r"p\node_modules\a.js", 100);
        pon(&c, r"p\node_modules\z.js", 100);
        let abierto = fs::File::open(c.join(r"p\node_modules\z.js")).unwrap();
        assert_eq!(borra(&c.join(r"p\node_modules")), (200, 1));
        drop(abierto);
        // Uno que se quedó a medias se reconoce y se acaba
        fs::rename(c.join(r"p\node_modules"), c.join(format!(r"p\node_modules{A_MEDIAS}"))).unwrap();
        let v = medir(&c);
        assert_eq!((v.len(), v[0].bytes), (1, 200));
        assert_eq!(borra(Path::new(&v[0].ruta)), (0, 0));
        assert!(medir(&c).is_empty());
        fs::remove_dir_all(c).unwrap();
    }

    #[test]
    fn estado_de_git() {
        let t = "## main...origin/main [ahead 1]\0 M a.txt\0R  nuevo.txt\0viejo.txt\0?? con espacio.txt\0";
        assert_eq!(leer_estado(t), ("main".into(), vec!["a.txt", "nuevo.txt", "con espacio.txt"]));
        assert_eq!(leer_estado("## No commits yet on pagos\0").0, "pagos");
        assert_eq!(leer_estado("## HEAD (no branch)\0").0, "sin rama");
    }

    #[test]
    fn mira_un_repositorio_sin_tocarlo() {
        let c = sitio("git");
        let g = |a: &[&str]| assert!(Command::new("git").arg("-C").arg(&c).args(a).output().unwrap().status.success());
        g(&["init", "-b", "pagos"]);
        pon(&c, "a.txt", 3);
        pon(&c, "b.txt", 3);
        let v = repos(&c);
        assert_eq!((v.len(), v[0].rama.as_str(), v[0].cambios, v[0].minutos), (1, "pagos", 2, 0));
        assert!(!c.join(r".git\index").exists());
        fs::remove_dir_all(c).unwrap();
    }
}
