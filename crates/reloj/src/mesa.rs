//! El volumen de cada programa. Un hilo que duerme hasta que Windows avisa de un cambio.
use std::{
    collections::HashMap,
    sync::mpsc::{Receiver, Sender, channel},
    sync::{Arc, Mutex},
    time::Duration,
};
use vitral_nucleo::{Canal, Sonido};
use windows::Win32::Devices::FunctionDiscovery::{PKEY_Device_DeviceDesc, PKEY_Device_FriendlyName};
use windows::Win32::Foundation::*;
use windows::Win32::Media::Audio::Endpoints::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::System::Com::*;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{BOOL, GUID, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, Ref, Result};
use windows_core::{implement, interface};

enum Aviso {
    /// Ha cambiado un volumen.
    Cambio,
    /// Ha empezado o acabado de sonar un programa.
    Sesiones,
    /// Otra salida, o han cambiado las que hay.
    Aparato,
    Volumen(usize, String, u8),
    Silenciar(usize, String),
    Salida(usize),
    Fin,
}

/// Al soltarla deja de escuchar.
pub struct Mesa {
    avisos: Sender<Aviso>,
    ultimo: Arc<Mutex<Sonido>>,
}

impl Mesa {
    /// Manda `mensaje` a `v` cada vez que cambia algo.
    pub fn nueva(v: HWND, mensaje: u32) -> Self {
        let (avisos, llegan) = channel();
        let ultimo = Arc::new(Mutex::new(Sonido::default()));
        let (suyo, tx, v) = (ultimo.clone(), avisos.clone(), v.0 as usize);
        std::thread::spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() {
                let _ = escuchar(&tx, &llegan, |s| {
                    if let Ok(mut u) = suyo.lock()
                        && *u != s
                    {
                        *u = s;
                        let _ = PostMessageW(Some(HWND(v as *mut _)), mensaje, WPARAM(0), LPARAM(0));
                    }
                });
                CoUninitialize();
            }
        });
        Mesa { avisos, ultimo }
    }
    pub fn ultimo(&self) -> Sonido {
        self.ultimo.lock().map(|u| u.clone()).unwrap_or_default()
    }
    /// El nombre evita tocar otro programa si la lista acaba de cambiar.
    pub fn volumen(&self, canal: usize, nombre: &str, v: u8) {
        let _ = self.avisos.send(Aviso::Volumen(canal, nombre.into(), v));
    }
    pub fn silenciar(&self, canal: usize, nombre: &str) {
        let _ = self.avisos.send(Aviso::Silenciar(canal, nombre.into()));
    }
    pub fn salida(&self, i: usize) {
        let _ = self.avisos.send(Aviso::Salida(i));
    }
}
impl Drop for Mesa {
    fn drop(&mut self) {
        let _ = self.avisos.send(Aviso::Fin);
    }
}

/// Recibe todos los avisos de Windows y los deja en la cola.
#[implement(IAudioEndpointVolumeCallback, IAudioSessionNotification, IAudioSessionEvents, IMMNotificationClient)]
struct Oido(Sender<Aviso>);

impl Oido {
    fn di(&self, a: Aviso) -> Result<()> {
        let _ = self.0.send(a);
        Ok(())
    }
}
impl IAudioEndpointVolumeCallback_Impl for Oido_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        self.di(Aviso::Cambio)
    }
}
impl IAudioSessionNotification_Impl for Oido_Impl {
    fn OnSessionCreated(&self, _: Ref<IAudioSessionControl>) -> Result<()> {
        self.di(Aviso::Sesiones)
    }
}
impl IAudioSessionEvents_Impl for Oido_Impl {
    fn OnDisplayNameChanged(&self, _: &PCWSTR, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnIconPathChanged(&self, _: &PCWSTR, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnSimpleVolumeChanged(&self, _: f32, _: BOOL, _: *const GUID) -> Result<()> {
        self.di(Aviso::Cambio)
    }
    fn OnChannelVolumeChanged(&self, _: u32, _: *const f32, _: u32, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnGroupingParamChanged(&self, _: *const GUID, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnStateChanged(&self, e: AudioSessionState) -> Result<()> {
        if e == AudioSessionStateExpired { self.di(Aviso::Sesiones) } else { Ok(()) }
    }
    fn OnSessionDisconnected(&self, _: AudioSessionDisconnectReason) -> Result<()> {
        self.di(Aviso::Sesiones)
    }
}
impl IMMNotificationClient_Impl for Oido_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        self.di(Aviso::Aparato)
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        self.di(Aviso::Aparato)
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        self.di(Aviso::Aparato)
    }
    fn OnDefaultDeviceChanged(&self, flujo: EDataFlow, _: ERole, _: &PCWSTR) -> Result<()> {
        if flujo == eRender { self.di(Aviso::Aparato) } else { Ok(()) }
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

/// Windows no ofrece una función pública para cambiar la salida: es la que usa su propio panel de sonido,
/// igual desde Windows 7. Solo interesa la undécima; las demás están para que quede en su sitio.
#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn a1(&self) -> HRESULT;
    fn a2(&self) -> HRESULT;
    fn a3(&self) -> HRESULT;
    fn a4(&self) -> HRESULT;
    fn a5(&self) -> HRESULT;
    fn a6(&self) -> HRESULT;
    fn a7(&self) -> HRESULT;
    fn a8(&self) -> HRESULT;
    fn a9(&self) -> HRESULT;
    fn a10(&self) -> HRESULT;
    fn poner_salida(&self, id: PCWSTR, uso: ERole) -> HRESULT;
}
const POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

fn elegir_salida(id: &HSTRING) -> Result<()> {
    unsafe {
        let p: IPolicyConfig = CoCreateInstance(&POLICY_CONFIG, None, CLSCTX_ALL)?;
        // La de llamadas puede ser otra, elegida aparte
        for uso in [eConsole, eMultimedia] {
            p.poner_salida(PCWSTR(id.as_ptr()), uso).ok()?;
        }
    }
    Ok(())
}

/// Un programa puede tener varias sesiones; se mueven juntas.
struct Programa {
    nombre: String,
    volumen: Vec<ISimpleAudioVolume>,
    controles: Vec<IAudioSessionControl2>,
}

struct Aparato {
    general: IAudioEndpointVolume,
    gestor: IAudioSessionManager2,
}

fn escuchar(tx: &Sender<Aviso>, llegan: &Receiver<Aviso>, contar: impl Fn(Sonido)) -> Result<()> {
    let oido = windows_core::ComObject::new(Oido(tx.clone()));
    let (cb, ses, eventos): (IAudioEndpointVolumeCallback, IAudioSessionNotification, IAudioSessionEvents) =
        (oido.to_interface(), oido.to_interface(), oido.to_interface());
    let clientes: IMMNotificationClient = oido.to_interface();
    let mut nombres = HashMap::new();
    unsafe {
        let lista: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        lista.RegisterEndpointNotificationCallback(&clientes)?;
        let mut sigue = true;
        while sigue {
            let (salidas, salida) = salidas(&lista).unwrap_or_default();
            let aparato = abrir(&lista).ok();
            if let Some(a) = &aparato {
                let _ = a.general.RegisterControlChangeNotify(&cb);
                let _ = a.gestor.RegisterSessionNotification(&ses);
            }
            let mut programas = vec![];
            let mut buscar = true;
            loop {
                if std::mem::take(&mut buscar) {
                    callar(&programas, &eventos);
                    programas = aparato.as_ref().map(|a| sesiones(a, &mut nombres)).unwrap_or_default();
                    for c in programas.iter().flat_map(|p| &p.controles) {
                        let _ = c.RegisterAudioSessionNotification(&eventos);
                    }
                }
                contar(Sonido {
                    canales: aparato.as_ref().map(|a| canales(a, &programas)).unwrap_or_default(),
                    salidas: salidas.iter().map(|s| s.1.clone()).collect(),
                    salida,
                });
                let Ok(mut a) = llegan.recv() else {
                    sigue = false;
                    break;
                };
                let mut otro = false;
                // Al arrastrar llegan muchos seguidos: se aplican todos y se cuenta una vez
                loop {
                    match a {
                        Aviso::Fin => {
                            sigue = false;
                            break;
                        }
                        Aviso::Cambio => {}
                        Aviso::Sesiones => buscar = true,
                        Aviso::Aparato => otro = true,
                        Aviso::Salida(i) => {
                            if let Some(s) = salidas.get(i) {
                                let _ = elegir_salida(&s.0);
                            }
                        }
                        Aviso::Volumen(i, n, v) => {
                            let v = v as f32 / 100.0;
                            if let (0, Some(a)) = (i, &aparato) {
                                let _ = a.general.SetMasterVolumeLevelScalar(v, std::ptr::null());
                                let _ = a.general.SetMute(false, std::ptr::null());
                            }
                            for p in programas.iter().filter(|p| i > 0 && p.nombre == n).flat_map(|p| &p.volumen) {
                                let _ = p.SetMasterVolume(v, std::ptr::null());
                                let _ = p.SetMute(false, std::ptr::null());
                            }
                        }
                        Aviso::Silenciar(i, n) => {
                            if let (0, Some(a)) = (i, &aparato) {
                                let m = a.general.GetMute().is_ok_and(|m| m.as_bool());
                                let _ = a.general.SetMute(!m, std::ptr::null());
                            }
                            if let Some(p) = programas.iter().find(|p| i > 0 && p.nombre == n) {
                                let m = mudo(p);
                                for v in &p.volumen {
                                    let _ = v.SetMute(!m, std::ptr::null());
                                }
                            }
                        }
                    }
                    match llegan.recv_timeout(Duration::from_millis(40)) {
                        Ok(b) => a = b,
                        Err(_) => break,
                    }
                }
                if otro || !sigue {
                    break;
                }
            }
            callar(&programas, &eventos);
            if let Some(a) = &aparato {
                let _ = a.gestor.UnregisterSessionNotification(&ses);
                let _ = a.general.UnregisterControlChangeNotify(&cb);
            }
        }
        lista.UnregisterEndpointNotificationCallback(&clientes)
    }
}

fn callar(v: &[Programa], eventos: &IAudioSessionEvents) {
    for c in v.iter().flat_map(|p| &p.controles) {
        let _ = unsafe { c.UnregisterAudioSessionNotification(eventos) };
    }
}

fn abrir(lista: &IMMDeviceEnumerator) -> Result<Aparato> {
    unsafe {
        let d = lista.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        Ok(Aparato { general: d.Activate(CLSCTX_ALL, None)?, gestor: d.Activate(CLSCTX_ALL, None)? })
    }
}

fn mudo(p: &Programa) -> bool {
    p.volumen.first().is_some_and(|v| unsafe { v.GetMute() }.is_ok_and(|m| m.as_bool()))
}

fn canales(a: &Aparato, v: &[Programa]) -> Vec<Canal> {
    let cien = |v: Result<f32>| (v.unwrap_or_default().clamp(0.0, 1.0) * 100.0).round() as u8;
    let (volumen, m) = unsafe { (cien(a.general.GetMasterVolumeLevelScalar()), a.general.GetMute()) };
    let general = Canal { nombre: "General".into(), volumen, mudo: m.is_ok_and(|m| m.as_bool()) };
    let otros = v.iter().map(|p| Canal {
        nombre: p.nombre.clone(),
        volumen: p.volumen.first().map_or(0, |v| cien(unsafe { v.GetMasterVolume() })),
        mudo: mudo(p),
    });
    [general].into_iter().chain(otros).collect()
}

const DE_WINDOWS: &str = "Sistema";

fn sesiones(a: &Aparato, nombres: &mut HashMap<u32, String>) -> Vec<Programa> {
    let mut v: Vec<Programa> = vec![];
    unsafe {
        let Ok(l) = a.gestor.GetSessionEnumerator() else { return v };
        for i in 0..l.GetCount().unwrap_or(0) {
            let Ok(c) = l.GetSession(i).and_then(|c| c.cast::<IAudioSessionControl2>()) else { continue };
            let Ok(volumen) = c.cast::<ISimpleAudioVolume>() else { continue };
            if c.GetState().is_ok_and(|e| e == AudioSessionStateExpired) {
                continue;
            }
            let nombre = if c.IsSystemSoundsSession() == S_OK {
                DE_WINDOWS.to_string()
            } else {
                let Ok(pid) = c.GetProcessId() else { continue };
                nombres.entry(pid).or_insert_with(|| nombre(pid)).clone()
            };
            if nombre.is_empty() {
                continue;
            }
            match v.iter_mut().find(|p| p.nombre == nombre) {
                Some(p) => {
                    p.volumen.push(volumen);
                    p.controles.push(c);
                }
                None => v.push(Programa { nombre, volumen: vec![volumen], controles: vec![c] }),
            }
        }
    }
    // Siempre en el mismo orden, para que no se muevan al tocarlos
    v.sort_by_key(|p| (p.nombre == DE_WINDOWS, p.nombre.to_lowercase()));
    v
}

/// Cómo se llama un programa a sí mismo; si no lo dice, el nombre de su archivo.
fn nombre(pid: u32) -> String {
    let Some(ruta) = crate::sistema::ruta(pid) else { return String::new() };
    let archivo = ruta.rsplit('\\').next().unwrap_or(&ruta);
    descripcion(&ruta).unwrap_or_else(|| archivo.strip_suffix(".exe").unwrap_or(archivo).to_string())
}
fn descripcion(ruta: &str) -> Option<String> {
    let ruta = HSTRING::from(ruta);
    unsafe {
        let n = GetFileVersionInfoSizeW(&ruta, None);
        if n == 0 {
            return None;
        }
        let mut b = vec![0u8; n as usize];
        GetFileVersionInfoW(&ruta, None, n, b.as_mut_ptr().cast()).ok()?;
        let dato = |clave: &str| {
            let (mut p, mut n) = (std::ptr::null_mut(), 0u32);
            let si = VerQueryValueW(b.as_ptr().cast(), &HSTRING::from(clave), &mut p, &mut n).as_bool();
            (si && !p.is_null() && n > 0).then_some((p, n as usize))
        };
        let (p, _) = dato(r"\VarFileInfo\Translation").filter(|d| d.1 >= 4)?;
        let idioma = std::slice::from_raw_parts(p.cast::<u16>(), 2);
        let clave = format!(r"\StringFileInfo\{:04x}{:04x}\FileDescription", idioma[0], idioma[1]);
        let (p, n) = dato(&clave)?;
        let t = String::from_utf16_lossy(std::slice::from_raw_parts(p.cast::<u16>(), n));
        let t = t.trim_end_matches('\0').trim();
        (!t.is_empty()).then(|| t.to_string())
    }
}

/// «Altavoces (Marca X)» es «Marca X».
fn entre_parentesis(t: &str) -> Option<String> {
    let (_, t) = t.split_once('(')?;
    Some(t.strip_suffix(')')?.trim().to_string()).filter(|t| !t.is_empty())
}

/// Las salidas conectadas, con su identificador, y cuál está en uso.
fn salidas(lista: &IMMDeviceEnumerator) -> Result<(Vec<(HSTRING, String)>, usize)> {
    unsafe {
        let id = |d: &IMMDevice| -> Result<HSTRING> {
            let p = d.GetId()?;
            let t = HSTRING::from_wide(p.as_wide());
            CoTaskMemFree(Some(p.0 as *const _));
            Ok(t)
        };
        let usada = lista.GetDefaultAudioEndpoint(eRender, eMultimedia).and_then(|d| id(&d)).unwrap_or_default();
        let l = lista.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        let mut v = vec![];
        for i in 0..l.GetCount()? {
            let d = l.Item(i)?;
            let p = d.OpenPropertyStore(STGM_READ)?;
            let t = |k| p.GetValue(&raw const k).map(|t| t.to_string()).unwrap_or_default();
            v.push((id(&d)?, t(PKEY_Device_DeviceDesc), t(PKEY_Device_FriendlyName)));
        }
        let i = v.iter().position(|s| s.0 == usada).unwrap_or(0);
        // Dos «Altavoces» se distinguen por el aparato
        let repetido = |n: &str| v.iter().filter(|s| s.1 == n).count() > 1;
        let largo: Vec<bool> = v.iter().map(|s| s.1.is_empty() || repetido(&s.1)).collect();
        let nombre = |l, corto, entero: String| if l { entre_parentesis(&entero).unwrap_or(entero) } else { corto };
        Ok((v.into_iter().zip(largo).map(|(s, l)| (s.0, nombre(l, s.1, s.2))).collect(), i))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_el_sonido_sin_cambiarlo() {
        let m = Mesa::nueva(HWND::default(), 0);
        std::thread::sleep(Duration::from_millis(900));
        let s = m.ultimo();
        // En un equipo sin salida de audio no hay nada que leer
        if !s.salidas.is_empty() {
            assert_eq!(s.canales[0].nombre, "General");
            assert!(s.salida < s.salidas.len() && s.salidas.iter().all(|t| !t.is_empty()), "{s:?}");
        }
        println!("{s:?}");
    }

    /// Vuelve a elegir la salida que ya se usa. A mano, porque toca el sonido del equipo.
    #[test]
    #[ignore]
    fn elige_la_salida() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let lista: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).unwrap();
            let id = |uso| {
                let p = lista.GetDefaultAudioEndpoint(eRender, uso).unwrap().GetId().unwrap();
                HSTRING::from_wide(p.as_wide())
            };
            let (usada, llamadas) = (id(eMultimedia), id(eCommunications));
            assert!(id(eConsole) == usada, "cambiaría algo");
            elegir_salida(&usada).unwrap();
            assert_eq!((id(eMultimedia), id(eCommunications)), (usada, llamadas));
        }
    }

    #[test]
    fn aparato_entre_parentesis() {
        assert_eq!(entre_parentesis("Altavoces (Marca (R) X)").as_deref(), Some("Marca (R) X"));
        assert_eq!(entre_parentesis("Altavoces"), None);
    }

    #[test]
    fn nombre_de_un_programa() {
        let w = std::env::var("SystemRoot").unwrap();
        assert!(descripcion(&format!(r"{w}\explorer.exe")).is_some_and(|d| !d.is_empty()));
        assert_eq!(descripcion(r"C:\no\existe.exe"), None);
    }
}
