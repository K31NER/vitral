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
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{GUID, Result, w};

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
            }
            return Ok(());
        }
        if mostrar {
            std::process::exit(!app::mostrar_todo(&escritorio, &datos) as i32);
        }
        app::iniciar(escritorio, datos)
    }
}
