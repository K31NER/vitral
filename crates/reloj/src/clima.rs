//! Pregunta el tiempo a Open-Meteo. Corre en otro proceso, para que el reloj no cargue nada de red.
use std::ffi::c_void;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use vitral_nucleo::{Ajustes, Clima, en_direccion, guardar_toml, lugar};
use windows::Win32::Networking::WinHttp::*;
use windows::core::{HSTRING, PCWSTR, w};

/// Ninguna de las dos respuestas pasa de unos pocos KB.
const TOPE: usize = 1 << 20;

pub fn segundos() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Se cierra solo.
struct Asa(*mut c_void);
impl Asa {
    fn nueva(a: *mut c_void) -> Option<Self> {
        (!a.is_null()).then_some(Asa(a))
    }
}
impl Drop for Asa {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn pedir(servidor: PCWSTR, ruta: &str) -> Option<String> {
    unsafe {
        let s = Asa::nueva(WinHttpOpen(
            w!("WinHTTP"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ))?;
        let _ = WinHttpSetTimeouts(s.0, 10_000, 10_000, 10_000, 15_000);
        let c = Asa::nueva(WinHttpConnect(s.0, servidor, INTERNET_DEFAULT_HTTPS_PORT, 0))?;
        let ruta = HSTRING::from(ruta);
        let nada = PCWSTR::null();
        let r = WinHttpOpenRequest(c.0, w!("GET"), &ruta, nada, nada, std::ptr::null(), WINHTTP_FLAG_SECURE);
        let r = Asa::nueva(r)?;
        WinHttpSendRequest(r.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).ok()?;
        let mut v = Vec::new();
        let mut trozo = [0u8; 8192];
        loop {
            let mut n = 0;
            WinHttpReadData(r.0, trozo.as_mut_ptr().cast(), trozo.len() as u32, &mut n).ok()?;
            if n == 0 {
                return String::from_utf8(v).ok();
            }
            v.extend_from_slice(&trozo[..n as usize]);
            if v.len() > TOPE {
                return None;
            }
        }
    }
}

/// Lo que se envía es la ciudad escrita y, después, las coordenadas que devuelve el buscador.
fn preguntar(ciudad: &str) -> Option<Clima> {
    let ruta = format!("/v1/search?count=1&language=es&format=json&name={}", en_direccion(ciudad));
    match lugar(&pedir(w!("geocoding-api.open-meteo.com"), &ruta)?) {
        Err(true) => Some(Clima { ciudad: ciudad.into(), desconocida: true, cuando: segundos(), ..Default::default() }),
        Err(false) => None,
        Ok((lat, lon)) => {
            let ruta = format!(
                "/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,weather_code,is_day&hourly=temperature_2m&daily=temperature_2m_max&timezone=auto&forecast_days=5"
            );
            Clima::de_json(ciudad, &pedir(w!("api.open-meteo.com"), &ruta)?, segundos())
        }
    }
}

/// Guarda el tiempo de la ciudad de los ajustes en `clima.toml`. Si no se puede, deja lo que hubiera.
pub fn actualizar(datos: &Path) -> bool {
    let Ok((a, _)) = Ajustes::leer(datos) else { return false };
    let ciudad = a.ciudad.trim();
    !ciudad.is_empty() && preguntar(ciudad).is_some_and(|c| guardar_toml(datos, "clima", &c).is_ok())
}
