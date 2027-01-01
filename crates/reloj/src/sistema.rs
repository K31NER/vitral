//! Lo que enseñan Puertos y Equipo, preguntado a Windows.
use std::{collections::HashMap, ffi::c_void, path::Path};
use vitral_nucleo::{Equipo, Puerto, servidor};
use windows::Wdk::System::Threading::{NtQueryInformationProcess, ProcessBasicInformation};
use windows::Win32::Foundation::*;
use windows::Win32::NetworkManagement::IpHelper::*;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::*;
use windows::core::{HSTRING, PWSTR, Result};

/// Se cierra sola.
pub struct Proceso(HANDLE);
impl Drop for Proceso {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}
impl Proceso {
    pub fn abrir(pid: u32, permiso: PROCESS_ACCESS_RIGHTS) -> Result<Self> {
        unsafe { OpenProcess(permiso, false, pid) }.map(Proceso)
    }
    pub fn terminar(&self) -> Result<()> {
        unsafe { TerminateProcess(self.0, 1) }
    }
}

const CON_DUENO: TCP_TABLE_CLASS = TCP_TABLE_OWNER_PID_LISTENER;

/// Filas de una de las tablas de Windows: un contador seguido de `n` filas.
fn tabla<F: Copy>(familia: u32, fila: impl Fn(&F) -> (u32, u32)) -> Vec<(u16, u32)> {
    let mut n = 0u32;
    unsafe {
        GetExtendedTcpTable(None, &mut n, false, familia, CON_DUENO, 0);
        for _ in 0..4 {
            // De u32 para que las filas queden alineadas; con aire por si crece entre las dos llamadas
            let mut b = vec![0u32; n as usize / 4 + 64];
            n = b.len() as u32 * 4;
            let r = GetExtendedTcpTable(Some(b.as_mut_ptr().cast()), &mut n, false, familia, CON_DUENO, 0);
            if r == ERROR_INSUFFICIENT_BUFFER.0 {
                continue;
            }
            if r != 0 {
                break;
            }
            let caben = (b.len() - 1) * 4 / size_of::<F>();
            let filas = std::slice::from_raw_parts(b.as_ptr().add(1).cast::<F>(), (b[0] as usize).min(caben));
            return filas.iter().map(fila).map(|(p, id)| ((p as u16).swap_bytes(), id)).collect();
        }
    }
    vec![]
}

/// Puertos en escucha y el programa de cada uno, ordenados y sin repetir.
pub fn escuchas() -> Vec<(u16, u32)> {
    let mut v = tabla(2, |f: &MIB_TCPROW_OWNER_PID| (f.dwLocalPort, f.dwOwningPid));
    v.extend(tabla(23, |f: &MIB_TCP6ROW_OWNER_PID| (f.dwLocalPort, f.dwOwningPid)));
    v.sort_unstable();
    v.dedup();
    v
}

fn programas() -> HashMap<u32, String> {
    let mut m = HashMap::new();
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return m };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut hay = Process32FirstW(s, &mut e).is_ok();
        while hay {
            let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            m.insert(e.th32ProcessID, String::from_utf16_lossy(&e.szExeFile[..n]));
            hay = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
    }
    m
}

pub fn ruta(pid: u32) -> Option<String> {
    let p = Proceso::abrir(pid, PROCESS_QUERY_LIMITED_INFORMATION).ok()?;
    let mut b = [0u16; 1024];
    let mut n = b.len() as u32;
    unsafe { QueryFullProcessImageNameW(p.0, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n) }.ok()?;
    Some(String::from_utf16_lossy(&b[..n as usize]))
}

/// Carpeta de trabajo de otro programa. Windows no tiene función para esto: se lee de sus parámetros, en el
/// sitio donde están en todos los Windows de 64 bits.
#[cfg(target_pointer_width = "64")]
fn carpeta_de_trabajo(pid: u32) -> Option<String> {
    let p = Proceso::abrir(pid, PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ).ok()?;
    let leer = |de: u64, a: *mut c_void, n: usize| unsafe {
        let mut leidos = 0;
        ReadProcessMemory(p.0, de as *const c_void, a, n, Some(&mut leidos)).ok().filter(|_| leidos == n)
    };
    let mut info = PROCESS_BASIC_INFORMATION::default();
    let n = size_of_val(&info) as u32;
    let r = unsafe { NtQueryInformationProcess(p.0, ProcessBasicInformation, (&raw mut info).cast(), n, &mut 0) };
    r.is_ok().then_some(())?;
    let mut parametros = 0u64;
    leer(info.PebBaseAddress as u64 + 0x20, (&raw mut parametros).cast(), 8)?;
    // UNICODE_STRING: largo en bytes, y a los 8 bytes la dirección del texto
    let mut texto = [0u64; 2];
    leer(parametros + 0x38, texto.as_mut_ptr().cast(), 16)?;
    let mut b = vec![0u16; (texto[0] & 0xffff) as usize / 2];
    leer(texto[1], b.as_mut_ptr().cast(), b.len() * 2)?;
    String::from_utf16(&b).ok()
}

/// Nombre de la carpeta de trabajo, si parece un proyecto y no el sitio donde vive el programa.
fn proyecto(carpeta: &str, programa: Option<&str>, usuario: Option<&str>) -> String {
    let igual = |a: &Path, b: &str| a.to_string_lossy().to_lowercase() == b.trim_end_matches('\\').to_lowercase();
    let c = Path::new(carpeta.trim_end_matches('\\'));
    let suya = programa.and_then(|p| Path::new(p).parent()?.to_str()).is_some_and(|p| igual(c, p));
    let minuscula = carpeta.to_lowercase();
    let ajena = [r":\windows\", r":\program files"].iter().any(|a| minuscula.contains(a));
    if suya || ajena || usuario.is_some_and(|u| igual(c, u)) {
        return String::new();
    }
    c.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Los servidores de desarrollo que hay entre los puertos en escucha.
pub fn puertos(escuchas: &[(u16, u32)]) -> Vec<Puerto> {
    let nombres = programas();
    let usuario = std::env::var("USERPROFILE").ok();
    let mut v: Vec<Puerto> = Vec::new();
    for &(puerto, pid) in escuchas {
        let Some(n) = nombres.get(&pid) else { continue };
        let r = ruta(pid);
        let Some(s) = servidor(n, r.as_deref(), puerto) else { continue };
        let carpeta = carpeta_de_trabajo(pid).unwrap_or_default();
        let nuevo = Puerto {
            puerto,
            pid,
            programa: n.strip_suffix(".exe").unwrap_or(n).to_string(),
            proyecto: if s.propio { proyecto(&carpeta, r.as_deref(), usuario.as_deref()) } else { String::new() },
            web: s.web,
            cerrable: s.propio && Proceso::abrir(pid, PROCESS_TERMINATE).is_ok(),
        };
        // Docker escucha el mismo puerto desde dos programas: basta con uno
        match v.last_mut().filter(|u| u.puerto == puerto) {
            Some(u) if !u.cerrable && nuevo.cerrable => *u = nuevo,
            Some(_) => {}
            None => v.push(nuevo),
        }
    }
    v
}

pub fn equipo() -> Equipo {
    let mut e = Equipo::default();
    unsafe {
        let mut s = SYSTEM_POWER_STATUS::default();
        // 128: no tiene batería; 255: no se sabe
        if GetSystemPowerStatus(&mut s).is_ok() && s.BatteryFlag & 128 == 0 && s.BatteryLifePercent <= 100 {
            e.bateria = Some(s.BatteryLifePercent);
        }
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        if GlobalMemoryStatusEx(&mut m).is_ok() {
            e.memoria = m.dwMemoryLoad.min(100) as u8;
        }
        let disco = HSTRING::from(std::env::var("SystemDrive").unwrap_or("C:".into()) + "\\");
        let (mut total, mut libre) = (0u64, 0u64);
        if GetDiskFreeSpaceExW(&disco, None, Some(&mut total), Some(&mut libre)).is_ok() && total > 0 {
            e.disco = ((total - libre) as f64 / total as f64 * 100.0).round() as u8;
        }
    }
    e
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn encuentra_un_puerto_propio() {
        let s = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let p = s.local_addr().unwrap().port();
        let yo = std::process::id();
        assert!(escuchas().contains(&(p, yo)));
        // Las pruebas viven en target\debug, fuera de las carpetas del sistema
        let v = puertos(&[(8123, yo)]);
        assert_eq!((v.len(), v[0].puerto, v[0].cerrable), (1, 8123, true));
        let aqui = std::env::current_dir().unwrap();
        assert_eq!(v[0].proyecto, aqui.file_name().unwrap().to_string_lossy());
        drop(s);
        assert!(!escuchas().contains(&(p, yo)));
    }

    #[test]
    fn nombre_del_proyecto() {
        let p = |c, e| proyecto(c, e, Some(r"C:\Users\x"));
        assert_eq!(p(r"C:\Users\x\Desktop\tienda\", Some(r"C:\Program Files\nodejs\node.exe")), "tienda");
        for c in [r"C:\Users\x\", r"C:\", "", r"C:\Windows\System32\", r"D:\pg\bin\"] {
            assert_eq!(p(c, Some(r"D:\pg\bin\postgres.exe")), "", "{c}");
        }
    }

    #[test]
    fn medidas_razonables() {
        let e = equipo();
        assert!((1..=100).contains(&e.memoria) && (1..=100).contains(&e.disco));
    }
}
