//! Arranque con Windows, solo para este usuario.
use std::path::Path;
use windows::{
    Win32::{Foundation::ERROR_FILE_NOT_FOUND, System::Registry::*},
    core::{HSTRING, Result, w},
};

const CLAVE: windows::core::PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");

pub fn valor(nombre: &str) -> Option<String> {
    let mut b = [0u16; 1024];
    let mut n = size_of_val(&b) as u32;
    let nombre = HSTRING::from(nombre);
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, CLAVE, &nombre, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr().cast()), Some(&mut n))
            .ok()
            .ok()?;
    }
    Some(String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]))
}

/// Aquí apunta el Administrador de tareas lo que se desactiva, sin quitarlo de `Run`.
const PERMISO: windows::core::PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");

fn desactivado(nombre: &HSTRING) -> bool {
    let mut b = [0u8; 64];
    let mut n = b.len() as u32;
    let r = unsafe {
        let destino = Some(b.as_mut_ptr().cast());
        RegGetValueW(HKEY_CURRENT_USER, PERMISO, nombre, RRF_RT_REG_BINARY, None, destino, Some(&mut n))
    };
    r.is_ok() && b[0] & 1 == 1
}

pub fn activo(nombre: &str) -> bool {
    valor(nombre).is_some() && !desactivado(&HSTRING::from(nombre))
}

/// Con un programa, lo arranca con Windows; con `None`, deja de hacerlo.
pub fn poner(nombre: &str, programa: Option<&Path>) -> Result<()> {
    let nombre = HSTRING::from(nombre);
    let Some(p) = programa else {
        let r = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, CLAVE, &nombre) };
        return if r == ERROR_FILE_NOT_FOUND { Ok(()) } else { r.ok() };
    };
    if desactivado(&nombre) {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, PERMISO, &nombre).ok()? };
    }
    let v: Vec<u16> = format!("\"{}\"", p.display()).encode_utf16().chain([0]).collect();
    let bytes = v.len() as u32 * 2;
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, CLAVE, &nombre, REG_SZ.0, Some(v.as_ptr().cast()), bytes).ok() }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn activar_y_desactivar_deja_la_clave_como_estaba() {
        let n = format!("VitralPrueba{}", std::process::id());
        assert!(!activo(&n));
        poner(&n, Some(std::path::Path::new(r"C:\con espacios\vitral.exe"))).unwrap();
        assert!(activo(&n));
        assert_eq!(valor(&n).as_deref(), Some("\"C:\\con espacios\\vitral.exe\""));
        poner(&n, None).unwrap();
        assert!(!activo(&n));
        poner(&n, None).unwrap(); // quitar lo que no está no es un error
    }

    #[test]
    fn respeta_lo_que_diga_el_administrador_de_tareas() {
        let n = format!("VitralPruebaB{}", std::process::id());
        let yo = Some(std::path::Path::new("vitral.exe"));
        poner(&n, yo).unwrap();
        let v = [3u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let clave = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
        let nombre = HSTRING::from(&n);
        unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, clave, &nombre, REG_BINARY.0, Some(v.as_ptr().cast()), 12).ok().unwrap();
        }
        let desactivado = !activo(&n);
        poner(&n, yo).unwrap();
        let reactivado = activo(&n);
        poner(&n, None).unwrap();
        unsafe {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, clave, &nombre);
        }
        assert_eq!((desactivado, reactivado), (true, true));
    }
}
