//! Vitral: reloj y grupos de carpetas sobre el escritorio.
#![windows_subsystem = "windows"]
mod app;
mod iconos;
mod ocultar;
mod pintor;
mod tiempo;

use std::path::PathBuf;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{GUID, HSTRING, PCWSTR, Result, w};

fn carpeta(id: &GUID) -> Result<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
        let r = PathBuf::from(p.to_string().unwrap_or_default());
        CoTaskMemFree(Some(p.0 as *const _));
        Ok(r)
    }
}

fn main() -> Result<()> {
    let mostrar = std::env::args().any(|a| a == "--mostrar-todo");
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let mut args = std::env::args_os().skip(1);
        if args.next().is_some_and(|a| a == "--abrir") {
            let ruta = HSTRING::from(args.next().unwrap_or_default());
            return ShellExecuteExW(&mut SHELLEXECUTEINFOW {
                cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
                fMask: SEE_MASK_NOASYNC,
                lpVerb: w!("explore"),
                lpFile: PCWSTR(ruta.as_ptr()),
                nShow: SW_SHOWNORMAL.0,
                ..Default::default()
            });
        }
        let escritorio = carpeta(&FOLDERID_Desktop)?;
        // `VITRAL_DATOS` sirve para probar sin tocar los ajustes de verdad
        let datos = match std::env::var_os("VITRAL_DATOS") {
            Some(d) => d.into(),
            None => carpeta(&FOLDERID_RoamingAppData)?.join("Vitral"),
        };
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
                    let p = OpenProcess(PROCESS_SYNCHRONIZE, false, id)?;
                    let r = WaitForSingleObject(p, 10_000);
                    CloseHandle(p)?;
                    std::process::exit((r != WAIT_OBJECT_0) as i32);
                }
            }
            return Ok(());
        }
        if mostrar {
            std::process::exit(!app::mostrar_todo(&escritorio, &datos) as i32);
        }
        app::iniciar(escritorio, datos)
    }
}
