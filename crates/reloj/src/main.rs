//! Vitral: reloj y grupos de carpetas sobre el escritorio.
#![windows_subsystem = "windows"]
mod app;
mod clima;
mod iconos;
mod imagen;
mod mesa;
mod musica;
mod ocultar;
mod pintor;
mod sistema;
mod soltar;
mod sonido;
mod tiempo;
mod trabajo;

use std::path::PathBuf;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{GUID, HSTRING, PCWSTR, Result, w};

pub fn carpeta(id: &GUID) -> Result<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
        let r = PathBuf::from(p.to_string().unwrap_or_default());
        CoTaskMemFree(Some(p.0 as *const _));
        Ok(r)
    }
}

/// El escritorio de la persona y el común a todos los usuarios.
pub fn lugares() -> Result<Vec<PathBuf>> {
    Ok([carpeta(&FOLDERID_Desktop)?].into_iter().chain(carpeta(&FOLDERID_PublicDesktop)).collect())
}

fn main() -> Result<()> {
    let mostrar = std::env::args().any(|a| a == "--mostrar-todo");
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let mut args = std::env::args_os().skip(1);
        let orden = args.next().unwrap_or_default();
        if orden == "--abrir" || orden == "--web" {
            let dato = args.next().unwrap_or_default();
            let (ruta, verbo) = if orden == "--web" {
                // Solo un número de puerto: nunca una dirección que venga de fuera
                let Some(p) = dato.to_str().and_then(|p| p.parse::<u16>().ok()) else { return Ok(()) };
                (HSTRING::from(format!("http://localhost:{p}")), w!("open"))
            } else {
                // Un acceso directo se abre como con doble clic, permiso de administrador incluido
                let verbo = if std::path::Path::new(&dato).is_dir() { w!("explore") } else { w!("open") };
                (HSTRING::from(dato), verbo)
            };
            return ShellExecuteExW(&mut SHELLEXECUTEINFOW {
                cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
                fMask: SEE_MASK_NOASYNC,
                lpVerb: verbo,
                lpFile: PCWSTR(ruta.as_ptr()),
                nShow: SW_SHOWNORMAL.0,
                ..Default::default()
            });
        }
        if orden == "--sonar" {
            // En un hilo aparte: este, sin atender mensajes, dejaría esperando al reproductor
            let args: Vec<HSTRING> = args.map(HSTRING::from).collect();
            let hilo = std::thread::spawn(move || {
                CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
                sonido::sonar(&args)
            });
            return hilo.join().unwrap_or(Ok(()));
        }
        let lugares = lugares()?;
        // `VITRAL_DATOS` sirve para probar sin tocar los ajustes de verdad
        let datos = match std::env::var_os("VITRAL_DATOS") {
            Some(d) => d.into(),
            None => carpeta(&FOLDERID_RoamingAppData)?.join("Vitral"),
        };
        if orden == "--clima" {
            if clima::actualizar(&datos)
                && let Ok(v) = FindWindowW(app::CLASE_VIGIA, None)
            {
                PostMessageW(Some(v), app::MSJ_CLIMA, WPARAM(0), LPARAM(0))?;
            }
            return Ok(());
        }
        let _unica = CreateMutexW(None, false, w!("Vitral.Reloj"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let m = if mostrar { app::MSJ_SALIR } else { app::MSJ_PANEL };
            if let Ok(v) = FindWindowW(app::CLASE_VIGIA, None) {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
                PostMessageW(Some(v), m, WPARAM(0), LPARAM(0))?;
                // El instalador necesita que haya terminado de verdad
                if mostrar {
                    let mut id = 0;
                    GetWindowThreadProcessId(v, Some(&mut id));
                    // Si ya no se puede abrir es que acaba de terminar
                    let listo = OpenProcess(PROCESS_SYNCHRONIZE, false, id).map_or(true, |p| {
                        let r = WaitForSingleObject(p, 10_000);
                        let _ = CloseHandle(p);
                        r == WAIT_OBJECT_0
                    });
                    // Y se comprueba que no haya quedado ninguna oculta
                    std::process::exit(!(listo && app::mostrar_todo(&lugares, &datos)) as i32);
                }
            }
            return Ok(());
        }
        if mostrar {
            std::process::exit(!app::mostrar_todo(&lugares, &datos) as i32);
        }
        app::iniciar(lugares, datos)
    }
}
