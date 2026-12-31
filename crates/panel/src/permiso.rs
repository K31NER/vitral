//! Permiso para esconder un acceso directo del escritorio común, si Windows no lo da de serie.
use std::{os::windows::fs::OpenOptionsExt, path::Path};
use windows::{
    Win32::{
        Foundation::CloseHandle,
        Storage::FileSystem::FILE_WRITE_ATTRIBUTES,
        System::Threading::WaitForSingleObject,
        UI::{Shell::*, WindowsAndMessaging::SW_HIDE},
    },
    core::{HSTRING, PCWSTR, w},
};

/// Si se le pueden cambiar los atributos. Solo lo comprueba, no los toca.
pub fn hay(r: &Path) -> bool {
    std::fs::OpenOptions::new().access_mode(FILE_WRITE_ATTRIBUTES.0).open(r).is_ok()
}

/// Solo cambiar los atributos (WA) y solo de ese archivo: ni su contenido ni borrarlo.
fn orden(r: &Path, usuario: &str) -> String {
    format!("\"{}\" /grant \"{usuario}:(WA)\"", r.display())
}

/// Enseña la ventana de administrador de Windows. Lo hace `icacls`, del propio Windows, para no dar ese
/// permiso a Vitral entero.
pub fn pedir(r: &Path) -> bool {
    let var = |n| std::env::var(n).unwrap_or_default();
    let programa = HSTRING::from(format!(r"{}\System32\icacls.exe", var("SystemRoot")));
    let orden = HSTRING::from(orden(r, &format!(r"{}\{}", var("USERDOMAIN"), var("USERNAME"))));
    let mut i = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(programa.as_ptr()),
        lpParameters: PCWSTR(orden.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        if ShellExecuteExW(&mut i).is_ok() && !i.hProcess.is_invalid() {
            WaitForSingleObject(i.hProcess, 10_000);
            let _ = CloseHandle(i.hProcess);
        }
    }
    hay(r)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_permiso_que_se_pide_es_el_que_hace_falta() {
        let r = std::env::temp_dir().join(format!("vitral permiso {}.lnk", std::process::id()));
        std::fs::write(&r, "x").unwrap();
        let icacls = |resto: &str| {
            use std::os::windows::process::CommandExt;
            let s = std::process::Command::new("icacls").raw_arg(resto).output().unwrap();
            assert!(s.status.success(), "{resto}");
        };
        let yo = format!(r"{}\{}", std::env::var("USERDOMAIN").unwrap(), std::env::var("USERNAME").unwrap());
        assert!(hay(&r));
        icacls(&format!("\"{}\" /grant *S-1-5-32-545:F *S-1-5-32-544:F", r.display()));
        icacls(&format!("\"{}\" /inheritance:r /grant:r \"{yo}:(RX,WDAC)\"", r.display()));
        // Según la carpeta, administradores, sistema y usuarios tienen permisos propios y no heredados
        icacls(&format!("\"{}\" /remove:g *S-1-5-32-544 *S-1-5-18 *S-1-5-32-545", r.display()));
        let antes = hay(&r);
        icacls(&orden(&r, &yo));
        let (despues, escribir) = (hay(&r), std::fs::write(&r, "y").is_ok());
        icacls(&format!("\"{}\" /grant \"{yo}:F\"", r.display()));
        std::fs::remove_file(&r).unwrap();
        assert_eq!((antes, despues, escribir), (false, true, false));
    }
}
